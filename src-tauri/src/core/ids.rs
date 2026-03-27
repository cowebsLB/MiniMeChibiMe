use uuid::Uuid;

pub fn new_request_id() -> String {
    format!("req_{}", Uuid::new_v4())
}

pub fn new_message_id() -> String {
    format!("msg_{}", Uuid::new_v4())
}

pub fn new_ocr_id() -> String {
    format!("ocr_{}", Uuid::new_v4())
}
