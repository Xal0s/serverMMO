use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::types::PlayerInfo;

pub type Connections = Arc<Mutex<HashMap<String, PlayerInfo>>>;

pub fn add_player(connections: &Connections, player: PlayerInfo) {
    let mut map = connections.lock().unwrap();
    map.insert(player.username.clone(), player);
}

pub fn get_player(connections: &Connections, username: &str) -> Option<PlayerInfo> {
    let map = connections.lock().unwrap();
    map.get(username).cloned()
}

pub fn remove_player(connections: &Connections, username: &str) {
    let mut map = connections.lock().unwrap();
    map.remove(username);
}
