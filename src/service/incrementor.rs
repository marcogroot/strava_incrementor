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

pub fn get_activity_count(activities: Vec<crate::api::model::activity::Activity>) -> ActivityCount {
    let mut swims: Vec<activity::Activity> = Vec::new();
    let mut runs: Vec<activity::Activity> = Vec::new();
    let mut walks: Vec<activity::Activity> = Vec::new();
    let mut rides: Vec<activity::Activity> = Vec::new();

    for activity in activities {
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
