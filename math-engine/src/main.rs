mod ast;
mod classify;
mod compose;
mod desmos;
mod extract;
mod generate;
mod parser;
mod pipeline;
mod server;
mod verify;
mod vision;

use tracing::info;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let addr = "0.0.0.0:3001";
    let router = server::router();

    info!("math-engine starting on http://{addr}");
    info!("pipeline: parse → classify → verify → generate → compose");
    info!("endpoints: /health /parse /pipeline/run /pipeline/image /pipeline/stream");
    info!("image pipeline: multipart upload → metadata → parse → verify → generate → dual output");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, router).await.unwrap();
}
