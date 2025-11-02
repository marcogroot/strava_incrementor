use axum::{extract::Query, extract::State, routing::get, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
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
    event_time: i64,
    object_id: i64,
    object_type: String,
    owner_id: i64,
    subscription_id: i64,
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
    let mut strava_client = server_state.strava_client.lock().await;
    let auth_token = strava_client.get_auth_token().await;
    let activity_id = "16296445176";
    let new_activity_name = strava_client
        .rename_new_activity(&auth_token.access_token, activity_id)
        .await;

    println!("Renamed Activity with new name: {:?}", new_activity_name);
    return new_activity_name;
}

async fn handle_webhook(
    State(server_state): State<ServerState>,
    Json(webhook_event): Json<WebhookEvent>,
) -> &'static str {
    if webhook_event.aspect_type == "update" || webhook_event.object_type != "activity" {
        println!("Got update or non-activity event. Ignoring");
        return "ignored";
    }

    if webhook_event.aspect_type == "delete" {
        println!("Got delete event. Resetting activity count");
        let mut strava_client = server_state.strava_client.lock().await;
        strava_client.reset_activity_count();
        return "reset";
    }

    println!("Got new activity. Spawning rename task");
    let activity_id = webhook_event.object_id.to_string();

    // Spawn background task to avoid blocking webhook response
    tokio::spawn(async move {
        let mut strava_client = server_state.strava_client.lock().await;
        let auth_token = strava_client.get_auth_token().await;

        let new_activity_name = strava_client
            .rename_new_activity(&auth_token.access_token, &activity_id)
            .await;

        println!(
            "Processed and updated new activity name {:?}",
            new_activity_name
        );
    });

    return "processing";
}

async fn get_latest_activity(State(server_state): State<ServerState>) -> String {
    let strava_client = server_state.strava_client.lock().await;
    let auth_token = strava_client.get_auth_token().await;
    let activities = strava_client
        .get_activities_page(&auth_token.access_token, 1, 1)
        .await;

    let activity = &activities[0];
    println!("Got Activity: {:?}", activity);

    return serde_json::to_string(&activity).unwrap();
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

async fn subscribe_to_webhook(
    State(_server_state): State<ServerState>,
    Query(params): Query<HashMap<String, String>>,
) -> Json<serde_json::Value> {
    let hub_challenge = params.get("hub.challenge").unwrap();
    println!(
        "Received webhook subscription request with hub.challenge {}",
        hub_challenge
    );

    Json(serde_json::json!({
        "hub.challenge": hub_challenge
    }))
}

pub async fn setup_http_server() {
    println!("Setting up HTTP server");

    let strava_client = Arc::new(Mutex::new(StravaClient::new()));
    let server_state = ServerState { strava_client };

    let routes = Router::new()
        .route("/auth", post(register_auth))
        .route("/activities", get(get_activities))
        .route("/latest_activity", get(get_latest_activity))
        .route("/activity", get(get_activity))
        .route("/update_activity", post(update_activity))
        .route("/rename_new_activity", post(rename_new_activity))
        .route("/webhook", post(handle_webhook))
        .route("/webhook", get(subscribe_to_webhook))
        .with_state(server_state);

    // Read port from environment variable (Cloud Run sets PORT=8080)
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{}", port);

    println!("Starting server on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, routes).await.unwrap();
}
