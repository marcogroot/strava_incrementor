use crate::api::model::activity::Activity;
use crate::api::model::auth_token::AuthTokenResponse;
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone)]
pub struct StravaClient {
    client: reqwest::Client,
    refresh_token: String,
    client_token: String,
}

impl StravaClient {
    const CLIENT_ID: &str = "175908";
    const GRANT_TYPE_REFRESH_TOKEN: &str = "refresh_token";
    const GET_AUTH_TOKEN_PATH: &str = "https://www.strava.com/oauth/token";
    const GET_ACTIVITIES_PATH: &str =
        "https://www.strava.com/api/v3/athlete/activities?per_page=30";

    pub fn new() -> Self {
        let reqwest_client = reqwest::Client::new();
        return StravaClient {
            client: reqwest_client,
            refresh_token: "".to_string(),
            client_token: "".to_string(),
        };
    }

    pub fn register_auth(&mut self, refresh_token: &str, client_token: &str) -> bool {
        self.refresh_token = refresh_token.to_string();
        self.client_token = client_token.to_string();
        true
    }

    pub async fn get_auth_token(&self) -> AuthTokenResponse {
        let mut request = HashMap::new();
        request.insert("client_id", Self::CLIENT_ID);
        request.insert("client_secret", self.client_token.as_str());
        request.insert("grant_type", Self::GRANT_TYPE_REFRESH_TOKEN);
        request.insert("refresh_token", self.refresh_token.as_str());

        println!("Request: {:?}", request);
        let res = self
            .client
            .post(Self::GET_AUTH_TOKEN_PATH)
            .json(&request)
            .send()
            .await;

        match res {
            Ok(response) => {
                let body = response.text().await.unwrap();
                println!("response: {:?}", body);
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

    pub async fn get_activities_page(
        &self,
        auth_token: &str,
        page: u32,
        per_page: u32,
    ) -> Vec<Activity> {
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
                println!("response: {:?}", body);
                let activities: Vec<Activity> = serde_json::from_str(&body).unwrap();
                return activities;
            }
            Err(_) => {
                println!("Failed to get athlete details");
                panic!()
            }
        }
    }

    pub async fn get_all_activities(&self, auth_token: &str) -> Vec<Activity> {
        let mut page = 1;
        let mut page_size = 30;

        let mut activities = Vec::new();

        while page_size >= 30 {
            let activities_page = self.get_activities_page(auth_token, page, page_size).await;
            page_size = activities_page.len() as u32;
            activities.extend(activities_page);
            page += 1;
        }

        return activities;
    }

    // pub async fn update_activity(&self, auth_token: &str, activity: Activity) -> bool {
    //     let params = [("page", page), ("per_page", per_page)];
    //     let res = self
    //         .client
    //         .get(Self::GET_ACTIVITIES_PATH)
    //         .query(&params)
    //         .header("Authorization", format!("Bearer {}", auth_token))
    //         .send()
    //         .await;

    //     match res {
    //         Ok(response) => {
    //             let body = response.text().await.unwrap();
    //             let activities: Vec<Activity> = serde_json::from_str(&body).unwrap();
    //             return activities;
    //         }
    //         Err(_) => {
    //             println!("Failed to get athlete details");
    //             panic!()
    //         }
    //     }
    // }
}
