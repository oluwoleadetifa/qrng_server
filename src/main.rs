mod qrng;
mod server;

use axum::{serve, Router};
use server::create_router;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app: Router = create_router();

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    println!("🚀 QRNG server running at http://{}/random/{{n}}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();
    serve(listener, app).await.unwrap();
}
