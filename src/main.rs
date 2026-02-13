mod types;
mod connections;
mod handlers;

use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use types::ClientMessage;
use connections::Connections;
use handlers::{handle_login, handle_move};
use serde_json;

#[tokio::main]
async fn main() {
    // Création du dictionnaire partagé de joueurs
    let connections: Connections = std::sync::Arc::new(std::sync::Mutex::new(std::collections::HashMap::new()));

    // Écoute TCP
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    println!("Listening on 127.0.0.1:8080");

    loop {
        // Accepter un nouveau client
        let (mut socket, addr) = listener.accept().await.unwrap();
        println!("New client: {:?}", addr);

        // Cloner l'Arc pour cette tâche
        let client_connections = connections.clone();

        tokio::spawn(async move {
            let mut buffer = [0; 1024];
            let mut current_username: Option<String> = None;

            loop {
                let n = match socket.read(&mut buffer).await {
                    Ok(0) => {
                        println!("Client disconnected: {:?}", addr);
                        break;
                    }
                    Ok(n) => n,
                    Err(e) => {
                        println!("Error reading from socket: {:?}", e);
                        break;
                    }
                };

                let msg = match std::str::from_utf8(&buffer[..n]) {
                    Ok(s) => s,
                    Err(_) => {
                        println!("Invalid UTF-8 message");
                        continue;
                    }
                };

                match serde_json::from_str::<ClientMessage>(msg) {
                    Ok(ClientMessage::Login { username, password }) => {
                        // Handle login via handlers.rs
                        let response = handle_login(username.clone(), password, &client_connections);
                        if let crate::types::LoginResponse::LoginAccepted = response {
                            current_username = Some(username);
                        }
                        let resp_json = serde_json::to_string(&response).unwrap();
                        socket.write_all(resp_json.as_bytes()).await.unwrap();
                    }

                    Ok(ClientMessage::Move { dx, dy, dz }) => {
                        if let Some(ref username) = current_username {
                            // Handle move via handlers.rs
                            handle_move(username, dx, dy, dz, &client_connections);
                        } else {
                            println!("Move received before login, ignoring");
                        }
                    }

                    Err(_) => println!("Invalid message format: {}", msg),
                }
            }
        });
    }
}
