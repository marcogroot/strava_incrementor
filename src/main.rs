mod api;
mod service;

#[tokio::main]
async fn main() {
    let activity_count = service::incrementor::get_activity_count().await;
    activity_count.print();
}
