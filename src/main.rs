use reqwest::Error;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

pub struct Activity {
    id: u64,
    name: String,
}

pub struct StravaClient {
    client: reqwest::Client,
    refresh_token: String,
    client_token: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AuthTokenResponse {
    token_type: String,
    access_token: String,
    expires_at: u64,
    expires_in: u64,
    refresh_token: String,
}

impl StravaClient {
    const CLIENT_ID: &str = "175908";
    const GRANT_TYPE_REFRESH_TOKEN: &str = "refresh_token";
    const GET_AUTH_TOKEN_PATH: &str = "https://www.strava.com/oauth/token";
    const GET_ATHLETE_PATH: &str = "https://www.strava.com/api/v3/athlete";
    const GET_ACTIVITIES_PATH: &str =
        "https://www.strava.com/api/v3/athlete/activities?before=&after=&page=&per_page=";

    pub async fn get_auth_token(&self) -> AuthTokenResponse {
        let mut request = HashMap::new();
        request.insert("client_id", Self::CLIENT_ID);
        request.insert("client_secret", self.client_token.as_str());
        request.insert("grant_type", Self::GRANT_TYPE_REFRESH_TOKEN);
        request.insert("refresh_token", self.refresh_token.as_str());

        let res = self
            .client
            .post(Self::GET_AUTH_TOKEN_PATH)
            .json(&request)
            .send()
            .await;

        match res {
            Ok(response) => {
                let body = response.text().await.unwrap(); // <-- now call on Response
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

    pub fn print_refresh_token(&self) {
        println!("{}", self.refresh_token);
    }

    pub async fn get_athlete_details(&self, auth_token: &str) -> Result<Vec<Activity>, Error> {
        let res = self
            .client
            .get(Self::GET_ATHLETE_PATH)
            .header("Authorization", format!("Bearer {}", auth_token))
            .send()
            .await;
        println!("{res:?}");
        return Ok(vec![]);
    }

    pub async fn get_activities(&self, auth_token: &str) -> Result<Vec<Activity>, Error> {
        let res = self
            .client
            .get(Self::GET_ATHLETE_PATH)
            .header("Authorization", format!("Bearer {}", auth_token))
            .send()
            .await;
        println!("{res:?}");
        return Ok(vec![]);
    }
}

#[tokio::main]
async fn main() {
    let reqwest_client = reqwest::Client::new();
    let refresh_token = fs::read_to_string("secret/refresh_token.txt")
        .unwrap()
        .trim()
        .to_owned();
    let client_token = fs::read_to_string("secret/client_token.txt")
        .unwrap()
        .trim()
        .to_owned();

    let http_client = StravaClient {
        client: reqwest_client,
        refresh_token: refresh_token,
        client_token: client_token,
    };

    http_client.print_refresh_token();

    let auth = http_client.get_auth_token().await;
    println!("Auth token! {}", auth.access_token);

    let athlete_details = http_client.get_athlete_details(&auth.access_token).await;
    println!("asdfsdfs");
    let activities = http_client.get_activities(&auth.access_token).await;
}
