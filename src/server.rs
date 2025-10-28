use axum::{
    extract::Path,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use serde::Serialize;
use crate::qrng;

#[derive(Serialize)]
struct RandomResponse {
    length: usize,
    data_hex: String,
}

async fn get_random(Path(n): Path<usize>) -> impl IntoResponse {
    match qrng::read_qrng_bytes(n) {
        Ok(bytes) => {
            let hex_str = bytes.iter().map(|b| format!("{:02x}", b)).collect::<String>();
            Json(RandomResponse {
                length: n,
                data_hex: hex_str,
            })
            .into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to read from /dev/qrandom0: {e}"),
        )
            .into_response(),
    }
}

pub fn create_router() -> Router {
    Router::new().route("/random/{n}", get(get_random))
}
