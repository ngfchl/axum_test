mod logger;
use axum::{Router, routing};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    logger::init();
    let router = Router::new().route("/", routing::get(index));
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("Listening on http://{}", listener.local_addr().unwrap());
    axum::serve(listener, router).await.unwrap();
}

#[axum::debug_handler]
async fn index() -> &'static str {
    "Hello, World!"
}
