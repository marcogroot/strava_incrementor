mod api;
mod server;

#[tokio::main]
async fn main() {
    server::server::setup_http_server().await;
}
