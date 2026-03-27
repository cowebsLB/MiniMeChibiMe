import { useEffect, useMemo, useState } from "react";
import "./App.css";
import { bridge } from "./core/bridge/backend";
import { frontendEventBus } from "./core/events/bus";
import type { AppConfigSnapshot, AssistantReply, ModelStatus, OcrResult } from "./core/contracts/types";
import { defaultRuntimeState, type RuntimeState } from "./core/state/runtime";
import { newMessageId, newRequestId } from "./core/utils/ids";

type ChatLine = { id: string; role: "user" | "assistant"; text: string };
type AvatarState = "idle" | "blink" | "thinking" | "talk";

function App() {
  const [runtime, setRuntime] = useState<RuntimeState>(defaultRuntimeState);
  const [avatarState, setAvatarState] = useState<AvatarState>("idle");
  const [input, setInput] = useState("");
  const [lines, setLines] = useState<ChatLine[]>([]);
  const [ocrContext, setOcrContext] = useState<OcrResult | null>(null);
  const [attachOcr, setAttachOcr] = useState(true);
  const [modelStatus, setModelStatus] = useState<ModelStatus | null>(null);
  const [appConfig, setAppConfig] = useState<AppConfigSnapshot | null>(null);

  useEffect(() => {
    bridge.getRuntimeState().then((result) => setRuntime(result.runtime));
    bridge.getModelStatus().then(setModelStatus);
    bridge.getAppConfig().then(setAppConfig);
    let stopBridge: (() => void) | null = null;
    bridge.startEventBridge().then((unlisten) => {
      stopBridge = unlisten;
    });

    const timer = setInterval(() => {
      setAvatarState((prev) => (prev === "idle" ? "blink" : prev === "blink" ? "idle" : prev));
    }, 3000);

    const unsubscribe = frontendEventBus.subscribe((event) => {
      if (event.type === "chat_started") setAvatarState("thinking");
      if (event.type === "chat_token") setAvatarState("talk");
      if (event.type === "chat_finished" || event.type === "chat_failed" || event.type === "chat_cancelled") {
        setTimeout(() => setAvatarState("idle"), 250);
      }
    });

    return () => {
      clearInterval(timer);
      unsubscribe();
      if (stopBridge) stopBridge();
    };
  }, []);

  const statusLabel = useMemo(() => `${runtime.phase} / ${runtime.active_task}`, [runtime]);

  const onCaptureOcr = async () => {
    const request_id = newRequestId();
    setAvatarState("thinking");
    const result = await bridge.captureScreenOcr({ request_id });
    setOcrContext(result);
    setAvatarState("idle");
  };

  const onSend = async () => {
    const message = input.trim();
    if (!message) return;

    const request_id = newRequestId();
    const message_id = newMessageId();
    setInput("");
    setLines((current) => [...current, { id: message_id, role: "user", text: message }]);

    if (!bridge.isNative()) {
      frontendEventBus.emit({
        type: "chat_started",
        timestamp: new Date().toISOString(),
        request_id,
        payload: { message_id },
      });
    }

    const reply: AssistantReply = await bridge.invokeChat({
      request_id,
      message_id,
      message,
      attach_ocr_context: attachOcr,
    });

    if (!bridge.isNative()) {
      let streamed = "";
      reply.text.split(" ").forEach((token) => {
        streamed += `${token} `;
        frontendEventBus.emit({
          type: "chat_token",
          timestamp: new Date().toISOString(),
          request_id,
          payload: { message_id, token: `${token} ` },
        });
      });

      frontendEventBus.emit({
        type: "chat_finished",
        timestamp: new Date().toISOString(),
        request_id,
        payload: { message_id, reply },
      });

      setLines((current) => [...current, { id: `${message_id}_assistant`, role: "assistant", text: streamed.trim() }]);
    } else {
      setLines((current) => [...current, { id: `${message_id}_assistant`, role: "assistant", text: reply.text }]);
    }

    if (attachOcr && ocrContext) {
      setOcrContext(null);
    }
  };

  return (
    <main className="app-shell">
      <section className="avatar-panel">
        <div className={`chibi chibi-${avatarState}`} aria-label={`avatar ${avatarState}`}>
          <div className="chibi-face">miniME</div>
        </div>
        <p className="status-line">Status: {statusLabel}</p>
      </section>

      <section className="chat-panel settings-panel">
        <header className="panel-header">Companion Chat</header>

        <div className="ocr-banner">
          <strong>OCR:</strong>{" "}
          {ocrContext ? `context ready (${ocrContext.clipped ? "clipped" : "full"})` : "no context"}
        </div>

        <div className="controls">
          <button onClick={onCaptureOcr}>Capture OCR (Fallback Button)</button>
          <label>
            <input type="checkbox" checked={attachOcr} onChange={(e) => setAttachOcr(e.target.checked)} />
            Attach OCR to next message
          </label>
          <button onClick={() => setOcrContext(null)}>Clear OCR Context</button>
        </div>

        <div className="history">
          {lines.map((line) => (
            <p key={line.id} className={line.role === "user" ? "line-user" : "line-assistant"}>
              <strong>{line.role}:</strong> {line.text}
            </p>
          ))}
        </div>

        <div className="composer">
          <input value={input} onChange={(e) => setInput(e.target.value)} placeholder="Ask miniME..." />
          <button onClick={onSend}>Send</button>
        </div>
      </section>

      <section className="chat-panel">
        <header className="panel-header">Settings & Status</header>
        <p><strong>Configured Hotkey:</strong> {appConfig?.hotkey ?? "unknown"}</p>
        <p><strong>Model Backend:</strong> {modelStatus?.backend ?? appConfig?.backend ?? "unknown"}</p>
        <p><strong>Model Path:</strong> {modelStatus?.model_path ?? appConfig?.model_path ?? "unknown"}</p>
        <p><strong>Model Available:</strong> {String(modelStatus?.available ?? false)}</p>
        <p><strong>Hotkey Capability:</strong> {runtime.capabilities.hotkey}</p>
        <p><strong>OCR Capability:</strong> {runtime.capabilities.ocr}</p>
      </section>
    </main>
  );
}

export default App;
