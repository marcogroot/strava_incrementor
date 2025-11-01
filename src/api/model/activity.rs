use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MiniAthlete {
    id: u64,
    resource_state: u8,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GeoMap {
    id: String,
    summary_polyline: String,
    resource_state: u8,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum ActivityType {
    Run,
    Ride,
    Swim,
    Walk,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Activity {
    resource_state: u8,
    athlete: MiniAthlete,
    pub name: String,
    distance: f64,
    moving_time: u64,
    elapsed_time: u64,
    total_elevation_gain: f64,
    #[serde(rename = "type")]
    pub activity_type: ActivityType,
    pub id: u64,
    sport_type: String,
    workout_type: Option<u64>,
    start_date: String,
    start_date_local: String,
    timezone: String,
    location_city: Option<String>,
    location_state: Option<String>,
    location_country: Option<String>,
    achievement_count: u64,
    kudos_count: u64,
    comment_count: u64,
    athlete_count: u64,
    photo_count: u64,
    map: GeoMap,
    private: bool,
    visibility: String,
    flagged: bool,
    average_speed: f64,
    max_speed: f64,
    kilojoules: Option<f64>,
}
