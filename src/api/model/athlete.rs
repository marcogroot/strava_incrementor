use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Debug)]
pub struct Bike {
    id: String,
    primary: bool,
    name: String,
    resource_state: u64,
    distance: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Shoe {
    id: String,
    primary: bool,
    name: String,
    resource_state: u64,
    distance: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Athlete {
    id: u64,
    resource_state: u64,
    firstname: String,
    lastname: String,
    city: String,
    state: String,
    country: String,
    sex: String,
    created_at: String,
    updated_at: String,
    profile_medium: String,
    profile: String,
}
