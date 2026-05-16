use axum::body::Body;
use axum::response::Response;
use bytes::Bytes;
use serde::Serialize;

pub fn format_sse_data(value: &impl Serialize) -> Bytes {
    let json = serde_json::to_string(value).unwrap_or_else(|_| "{}".into());
    Bytes::from(format!("data: {json}\n\n"))
}

pub fn sse_done() -> Bytes {
    Bytes::from("data: [DONE]\n\n")
}

pub fn sse_response(body: Body) -> Response<Body> {
    Response::builder()
        .status(200)
        .header("Content-Type", "text/event-stream")
        .header("Cache-Control", "no-cache")
        .header("Connection", "keep-alive")
        .body(body)
        .unwrap()
}
