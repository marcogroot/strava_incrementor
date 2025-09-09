use axum::{routing::post, Router};

async fn register_auth() -> &'static str {
    return "auth_registered";
}

async fn new_activity() -> &'static str {
    return "new_activity_registered";
}

pub async fn setup_http_server() {
    println!("Setting up HTTP server");
    let app = Router::new()
        .route("/auth", post(register_auth))
        .route("/activity", post(new_activity));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
