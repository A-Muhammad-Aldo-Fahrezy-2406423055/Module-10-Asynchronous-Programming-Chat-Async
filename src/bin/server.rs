use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, oneshot};
use tokio_websockets::{Message, ServerBuilder, WebSocketStream};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
enum MsgType {
    Users,
    Register,
    Message,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MsgType,
    #[serde(skip_serializing_if = "Option::is_none")]
    data_array: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ChatMessage {
    from: String,
    message: String,
    time: u128,
}

struct UserState {
    nick: String,
    evict_tx: oneshot::Sender<()>,
}

type UserMap = Arc<Mutex<HashMap<SocketAddr, UserState>>>;

async fn handle_connection(
    addr: SocketAddr,
    mut ws_stream: WebSocketStream<TcpStream>,
    bcast_tx: broadcast::Sender<String>,
    users: UserMap,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut bcast_rx = bcast_tx.subscribe();
    let (evict_tx, mut evict_rx) = oneshot::channel::<()>();
    let mut current_evict_tx = Some(evict_tx);

    loop {
        tokio::select! {
            // Check if we've been evicted by a newer login with the same nickname
            _ = &mut evict_rx => {
                println!("Connection at {:?} evicted (newer login)", addr);
                break;
            }
            // Process incoming messages from the client
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if let Some(text) = msg.as_text() {
                            if let Ok(ws_msg) = serde_json::from_str::<WebSocketMessage>(text) {
                                match ws_msg.message_type {
                                    MsgType::Register => {
                                        if let Some(nick) = ws_msg.data {
                                            println!("Registering user: {} at {:?}", nick, addr);
                                            {
                                                let mut users_guard = users.lock().unwrap();
                                                
                                                // Unique nickname fix: Evict existing connections with same nickname
                                                let to_evict: Vec<SocketAddr> = users_guard
                                                    .iter()
                                                    .filter(|(a, s)| s.nick == nick && **a != addr)
                                                    .map(|(a, _)| *a)
                                                    .collect();
                                                
                                                for old_addr in to_evict {
                                                    if let Some(old_state) = users_guard.remove(&old_addr) {
                                                        let _ = old_state.evict_tx.send(());
                                                    }
                                                }
                                                
                                                // Register this connection
                                                if let Some(tx) = current_evict_tx.take() {
                                                    users_guard.insert(addr, UserState {
                                                        nick: nick.clone(),
                                                        evict_tx: tx,
                                                    });
                                                }
                                                
                                                // Broadcast updated user list
                                                let nicks: Vec<String> = users_guard.values().map(|s| s.nick.clone()).collect();
                                                let users_msg = WebSocketMessage {
                                                    message_type: MsgType::Users,
                                                    data_array: Some(nicks),
                                                    data: None,
                                                };
                                                let _ = bcast_tx.send(serde_json::to_string(&users_msg)?);
                                            }
                                        }
                                    }
                                    MsgType::Message => {
                                        if let Some(msg_content) = ws_msg.data {
                                            let nick = {
                                                let users_guard = users.lock().unwrap();
                                                users_guard.get(&addr).map(|s| s.nick.clone()).unwrap_or_else(|| "Unknown".to_string())
                                            };
                                            
                                            let chat_msg = ChatMessage {
                                                from: nick,
                                                message: msg_content,
                                                time: std::time::SystemTime::now()
                                                    .duration_since(std::time::UNIX_EPOCH)?
                                                    .as_millis(),
                                            };
                                            
                                            let response_msg = WebSocketMessage {
                                                message_type: MsgType::Message,
                                                data: Some(serde_json::to_string(&chat_msg)?),
                                                data_array: None,
                                            };
                                            
                                            let _ = bcast_tx.send(serde_json::to_string(&response_msg)?);
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    _ => break, // Client disconnected
                }
            }
            // Listen for broadcasted messages and send them to this client
            msg = bcast_rx.recv() => {
                if let Ok(text) = msg {
                    ws_stream.send(Message::text(text)).await?;
                }
            }
        }
    }

    // Clean up user from the global map on disconnect
    {
        let mut users_guard = users.lock().unwrap();
        if users_guard.remove(&addr).is_some() {
            println!("User at {:?} disconnected", addr);
            let nicks: Vec<String> = users_guard.values().map(|s| s.nick.clone()).collect();
            let users_msg = WebSocketMessage {
                message_type: MsgType::Users,
                data_array: Some(nicks),
                data: None,
            };
            let _ = bcast_tx.send(serde_json::to_string(&users_msg)?);
        }
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (bcast_tx, _) = broadcast::channel::<String>(100);
    let users: UserMap = Arc::new(Mutex::new(HashMap::new()));

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Rust WebSocket Server for YewChat listening on port 8080");

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("New connection from {:?}", addr);
        
        let bcast_tx = bcast_tx.clone();
        let users = Arc::clone(&users);
        
        tokio::spawn(async move {
            if let Ok((_req, ws_stream)) = ServerBuilder::new().accept(socket).await {
                if let Err(e) = handle_connection(addr, ws_stream, bcast_tx, users).await {
                    eprintln!("Error handling connection from {:?}: {:?}", addr, e);
                }
            }
        });
    }
}
