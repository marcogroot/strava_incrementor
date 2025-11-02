use crate::api::model::activity::Activity;
use crate::api::model::activity::ActivityType;
use crate::api::model::auth_token::AuthTokenResponse;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct StravaClient {
    client: reqwest::Client,
    refresh_token: String,
    client_token: String,
    runs: i32,
    walks: i32,
    swims: i32,
    rides: i32,
}

impl StravaClient {
    const CLIENT_ID: &str = "175908";
    const GRANT_TYPE_REFRESH_TOKEN: &str = "refresh_token";
    const GET_AUTH_TOKEN_PATH: &str = "https://www.strava.com/oauth/token";
    const GET_ACTIVITIES_PATH: &str =
        "https://www.strava.com/api/v3/athlete/activities?per_page=30";

    const ACTIVITY_PATH: &str = "https://www.strava.com/api/v3/activities/";

    pub fn new() -> Self {
        let reqwest_client = reqwest::Client::new();

        // Read tokens from environment variables with fallback to empty string
        let refresh_token = std::env::var("STRAVA_REFRESH_TOKEN")
            .unwrap_or_else(|_| "".to_string());
        let client_token = std::env::var("STRAVA_CLIENT_TOKEN")
            .unwrap_or_else(|_| "".to_string());

        return StravaClient {
            client: reqwest_client,
            refresh_token,
            client_token,
            runs: -1,
            walks: -1,
            swims: -1,
            rides: -1,
        };
    }

    pub fn register_auth(&mut self, refresh_token: &str, client_token: &str) -> bool {
        self.refresh_token = refresh_token.to_string();
        self.client_token = client_token.to_string();
        true
    }

    pub fn reset_activity_count(&mut self) {
        self.runs = -1;
        self.walks = -1;
        self.swims = -1;
        self.rides = -1;
    }

    pub async fn get_auth_token(&self) -> AuthTokenResponse {
        let mut request = HashMap::new();
        request.insert("client_id", Self::CLIENT_ID);
        request.insert("client_secret", self.client_token.as_str());
        request.insert("grant_type", Self::GRANT_TYPE_REFRESH_TOKEN);
        request.insert("refresh_token", self.refresh_token.as_str());

        println!("Requesting auth token");
        let res = self
            .client
            .post(Self::GET_AUTH_TOKEN_PATH)
            .json(&request)
            .send()
            .await;

        match res {
            Ok(response) => {
                let body = response.text().await.unwrap();
                println!("Successfully got auth token");
                let auth_token_response: AuthTokenResponse = serde_json::from_str(&body).unwrap();
                return auth_token_response;
            }
            Err(_) => {
                println!("Failed to get auth token womp womp");
                return AuthTokenResponse {
                    token_type: String::from("Bearer"),
                    access_token: String::from(""),
                    expires_at: 0,
                    expires_in: 0,
                    refresh_token: self.refresh_token.to_owned(),
                };
            }
        }
    }

    pub async fn get_activity(&self, auth_token: &str, activity_id: &str) -> Activity {
        println!("Getting activity with id {}", activity_id);
        let params = [("include_all_efforts ", true)];
        let path = format!("{}/{}", Self::ACTIVITY_PATH, activity_id);
        let res = self
            .client
            .get(path)
            .query(&params)
            .header("Authorization", format!("Bearer {}", auth_token))
            .send()
            .await;

        match res {
            Ok(response) => {
                let body = response.text().await.unwrap();
                println!("Got activity with id: {:?}", body);
                let activity: Activity = serde_json::from_str(&body).unwrap();
                return activity;
            }
            Err(_) => {
                println!("Failed to get activity details");
                panic!()
            }
        }
    }

    pub async fn update_activity(
        &self,
        auth_token: &str,
        activity: &Activity,
        new_activity_name: &str,
    ) -> Activity {
        println!(
            "Making API call to update activity {} {} to {}",
            activity.id, activity.name, new_activity_name
        );
        let path = format!("{}/{}", Self::ACTIVITY_PATH, activity.id);

        let mut update_body = HashMap::new();
        update_body.insert("name", new_activity_name);

        let res = self
            .client
            .put(path)
            .json(&update_body)
            .header("Authorization", format!("Bearer {}", auth_token))
            .send()
            .await;

        match res {
            Ok(response) => {
                let body = response.text().await.unwrap();
                println!("Successfully updated activity");
                let activity: Activity = serde_json::from_str(&body).unwrap();
                return activity;
            }
            Err(_) => {
                println!("Failed to update activity details");
                panic!()
            }
        }
    }

    pub async fn get_activities_page(
        &self,
        auth_token: &str,
        page: u32,
        per_page: u32,
    ) -> Vec<Activity> {
        println!(
            "Requesting activity page with page: {} and page_size: {}",
            page, per_page
        );
        let params = [("page", page), ("per_page", per_page)];
        let res = self
            .client
            .get(Self::GET_ACTIVITIES_PATH)
            .query(&params)
            .header("Authorization", format!("Bearer {}", auth_token))
            .send()
            .await;

        match res {
            Ok(response) => {
                let body = response.text().await.unwrap();
                println!("Got page {} of activities", page);
                let activities: Vec<Activity> = serde_json::from_str(&body).unwrap();
                return activities;
            }
            Err(_) => {
                println!("Failed to get activities page");
                panic!()
            }
        }
    }

    pub async fn get_all_activities(&self, auth_token: &str) -> Vec<Activity> {
        println!("Getting all activities");
        let mut page = 1;
        let mut page_size = 30;
        const MAX_PAGES: u32 = 100; // Safety limit: max 3000 activities

        let mut activities = Vec::new();

        while page_size >= 30 && page <= MAX_PAGES {
            let activities_page = self.get_activities_page(auth_token, page, page_size).await;
            page_size = activities_page.len() as u32;
            activities.extend(activities_page);
            page += 1;
        }

        let activity_count = activities.len();
        println!("Got {} activities", activity_count);

        return activities;
    }

    pub async fn rename_new_activity(&mut self, auth_token: &str, activity_id: &str) -> String {
        if self.runs == -1 {
            println!("Activity count not calculated, fetching and updating");
            let activities = self.get_all_activities(auth_token).await;
            for activity in activities {
                match activity.activity_type {
                    ActivityType::Swim => self.swims += 1,
                    ActivityType::Run => self.runs += 1,
                    ActivityType::Walk => self.walks += 1,
                    ActivityType::Ride => self.rides += 1,
                }
            }
            println!("Updated activity count");
        }
        let activity = self.get_activity(auth_token, activity_id).await;
        let new_activity_name = match activity.activity_type {
            ActivityType::Ride => {
                self.rides += 1;
                format!("Ride {}", self.rides)
            }
            ActivityType::Swim => {
                self.swims += 1;
                format!("Swim {}", self.swims)
            }
            ActivityType::Walk => {
                self.walks += 1;
                format!("Walk {}", self.walks)
            }
            ActivityType::Run => {
                self.runs += 1;
                format!("Run {}", self.runs)
            }
        };

        println!("Updating new activity with name {}", new_activity_name);

        self.update_activity(auth_token, &activity, new_activity_name.as_str())
            .await;

        return new_activity_name;
    }
}
