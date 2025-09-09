mod api;
mod server;
mod service;

async fn fart_test() -> &'static str {
    return "Fart test";
}

#[tokio::main]
async fn main() {
    println!("Getting activity count...");
    //let activity_count = service::incrementor::get_activity_count().await;
    //activity_count.print();

    server::server::setup_http_server().await;
}
