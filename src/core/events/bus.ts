import type {
  ChatCancelledEvent,
  ChatFailedEvent,
  ChatFinishedEvent,
  ChatStartedEvent,
  ChatTokenEvent,
} from "../contracts/types";

export type KnownEvent =
  | ChatStartedEvent
  | ChatTokenEvent
  | ChatFinishedEvent
  | ChatFailedEvent
  | ChatCancelledEvent;

type Listener = (event: KnownEvent) => void;

class FrontendEventBus {
  private listeners = new Set<Listener>();

  subscribe(listener: Listener) {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  emit(event: KnownEvent) {
    this.listeners.forEach((listener) => listener(event));
  }
}

export const frontendEventBus = new FrontendEventBus();
