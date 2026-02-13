use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    #[serde(rename = "login")]
    Login { username: String, password: String },

    #[serde(rename = "move")]
    Move { dx: f32, dy: f32, dz: f32 },
}

#[derive(Serialize, Deserialize)]
pub enum LoginResponse {
    LoginAccepted,
    LoginDenied,
}

#[derive(Clone)]
pub struct PlayerInfo {
    pub username: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
