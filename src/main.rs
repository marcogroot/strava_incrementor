mod api;
mod server;
mod service;

#[tokio::main]
async fn main() {
    server::server::setup_http_server().await;
}
