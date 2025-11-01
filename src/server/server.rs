use axum::{extract::State, routing::get, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::api::{
    model::{activity::Activity, auth_token},
    strava_client::{self, StravaClient},
};

#[derive(Clone, Debug)]
struct ServerState {
    strava_client: Arc<Mutex<StravaClient>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AuthObject {
    refresh_token: String,
    client_token: String,
}

async fn register_auth(
    State(server_state): State<ServerState>,
    Json(auth_object): Json<AuthObject>,
) -> &'static str {
    let mut strava_client = server_state.strava_client.lock().await;
    strava_client.register_auth(&auth_object.refresh_token, &auth_object.client_token);

    return "auth_registered";
}

async fn update_activity(State(server_state): State<ServerState>) -> &'static str {
    let strava_client = server_state.strava_client.lock().await;
    let auth_token = strava_client.get_auth_token().await;
    let activities = strava_client
        .get_all_activities(&auth_token.access_token)
        .await;

    for activity in activities {
        println!("Activity: {:?}", activity);
    }

    return "Updated activity ";
}

async fn get_activities(State(server_state): State<ServerState>) -> &'static str {
    let strava_client = server_state.strava_client.lock().await;
    let auth_token = strava_client.get_auth_token().await;
    let activities = strava_client
        .get_all_activities(&auth_token.access_token)
        .await;

    for activity in activities {
        println!("Activity: {:?}", activity);
    }

    return "got all activities";
}

pub async fn setup_http_server() {
    println!("Setting up HTTP server");

    let strava_client = Arc::new(Mutex::new(StravaClient::new()));
    let server_state = ServerState { strava_client };

    let routes = Router::new()
        .route("/auth", post(register_auth))
        .route("/activities", get(get_activities))
        .route("/update_activity", post(update_activity))
        .with_state(server_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, routes).await.unwrap();
}
