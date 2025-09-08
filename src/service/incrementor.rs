use crate::api::model::activity;
use crate::api::strava_client::StravaClient;

pub struct ActivityCount {
    pub runs: u32,
    pub walks: u32,
    pub swims: u32,
    pub rides: u32,
}

impl ActivityCount {
    pub fn print(&self) {
        println!("Swims: {}", self.swims);
        println!("Runs: {}", self.runs);
        println!("Walks: {}", self.walks);
        println!("Rides: {}", self.rides);
    }
}

pub async fn get_activity_count() -> ActivityCount {
    let http_client = StravaClient::new();

    http_client.print_refresh_token();

    let auth = http_client.get_auth_token().await;
    println!("Auth token! {}", auth.access_token);

    const PAGE_SIZE: u32 = 30;
    let mut aggregated_activities: Vec<crate::api::model::activity::Activity> = Vec::new();
    let mut queried_size = PAGE_SIZE;
    let mut current_page = 1;
    while queried_size == PAGE_SIZE {
        let activities = http_client
            .get_activities(&auth.access_token, current_page, PAGE_SIZE)
            .await;
        queried_size = activities.len() as u32;
        aggregated_activities.extend(activities);
        current_page += 1;
    }

    let mut swims: Vec<activity::Activity> = Vec::new();
    let mut runs: Vec<activity::Activity> = Vec::new();
    let mut walks: Vec<activity::Activity> = Vec::new();
    let mut rides: Vec<activity::Activity> = Vec::new();

    for activity in aggregated_activities {
        match activity.activity_type {
            activity::ActivityType::Swim => swims.push(activity),
            activity::ActivityType::Run => runs.push(activity),
            activity::ActivityType::Walk => walks.push(activity),
            activity::ActivityType::Ride => rides.push(activity),
        }
    }

    return ActivityCount {
        runs: runs.len() as u32,
        walks: walks.len() as u32,
        swims: swims.len() as u32,
        rides: rides.len() as u32,
    };
}
