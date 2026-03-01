use actix_web::web::{self, BytesMut};
use futures::StreamExt;

pub async fn payload_to_bytes(mut payload: web::Payload) -> BytesMut {
    let mut body = web::BytesMut::new();
    while let Some(chunk) = payload.next().await {
        let chunk = chunk.unwrap();
        body.extend_from_slice(&chunk);
    }
    body
}
