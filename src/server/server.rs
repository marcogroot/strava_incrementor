use axum::{extract::State, routing::get, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::api::strava_client::StravaClient;

#[derive(Clone, Debug)]
struct ServerState {
    strava_client: Arc<Mutex<StravaClient>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AuthObject {
    refresh_token: String,
    client_token: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct WebhookEvent {
    aspect_type: String,
    event_time: u32,
    object_id: String,
    object_type: String,
    owner_id: u32,
    subscription_id: u32,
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
    let activity_id = "16296445176";
    let strava_client = server_state.strava_client.lock().await;
    let auth_token = strava_client.get_auth_token().await;
    let activity = strava_client
        .get_activity(&auth_token.access_token, activity_id)
        .await;

    strava_client
        .update_activity(&auth_token.access_token, &activity, "New activity")
        .await;

    return "Updated activity";
}

async fn get_activity(State(server_state): State<ServerState>) -> String {
    let strava_client = server_state.strava_client.lock().await;
    let auth_token = strava_client.get_auth_token().await;
    let activity_id = "16296445176";
    let activity = strava_client
        .get_activity(&auth_token.access_token, activity_id)
        .await;

    println!("Got Activity: {:?}", activity);

    return serde_json::to_string(&activity).unwrap();
}

async fn rename_new_activity(State(server_state): State<ServerState>) -> String {
    let strava_client = server_state.strava_client.lock().await;
    let auth_token = strava_client.get_auth_token().await;
    let activity_id = "16296445176";
    let activity = strava_client
        .rename_new_activity(&auth_token.access_token, activity_id)
        .await;

    println!("Got Activity: {:?}", activity);

    return serde_json::to_string(&activity).unwrap();
}

async fn handle_webhook(
    State(server_state): State<ServerState>,
    Json(webhook_event): Json<WebhookEvent>,
) {
    if webhook_event.aspect_type == "update" || webhook_event.object_type != "activity" {
        return;
    }

    let mut strava_client = server_state.strava_client.lock().await;
    let auth_token = strava_client.get_auth_token().await;

    if webhook_event.aspect_type == "delete" {
        strava_client.reset_activity_count();
        return;
    }

    let activity_id = &webhook_event.object_id;
    let activity = strava_client
        .rename_new_activity(&auth_token.access_token, activity_id)
        .await;

    println!(
        "Processed and updated new activity name {:?}",
        activity.name
    );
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
        .route("/activity", get(get_activity))
        .route("/update_activity", post(update_activity))
        .route("/rename_new_activity", post(rename_new_activity))
        .route("/webhook", post(rename_new_activity))
        .with_state(server_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, routes).await.unwrap();
}
