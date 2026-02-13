use crate::types::*;
use crate::connections::{Connections, add_player};

pub fn handle_login(username: String, password: String, connections: &Connections) -> LoginResponse {
    if username == "admin" && password == "coucou" {
        add_player(connections, PlayerInfo {
            username,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        LoginResponse::LoginAccepted
    } else {
        LoginResponse::LoginDenied
    }
}

pub fn handle_move(username: &str, dx: f32, dy: f32, dz: f32, connections: &Connections) {
    let mut map = connections.lock().unwrap();
    if let Some(player) = map.get_mut(username) {
        player.x += dx;
        player.y += dy;
        player.z += dz;
        println!("Player {} moved to x={} y={} z={}", player.username, player.x, player.y, player.z);
    }
}
