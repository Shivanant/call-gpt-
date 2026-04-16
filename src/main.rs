mod auth;
mod capture;
mod config;
mod input;

use std::sync::Arc;
use std::time::Duration;

use axum::{
    extract::{
        ws::{Message, WebSocket},
        Json, State, WebSocketUpgrade,
    },
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use tokio::sync::{watch, Mutex};
use tower_http::services::ServeDir;

use auth::AuthManager;
use config::{CAPTURE_FPS, HOST, PORT, TOKEN_EXPIRY_HOURS};
use input::{InputCommand, InputHandler};

/// Shared server state.
struct AppState {
    frame_rx: watch::Receiver<Arc<Vec<u8>>>,
    input: Mutex<InputHandler>,
    auth: AuthManager,
    screen_width: usize,
    screen_height: usize,
}

// Safety: InputHandler (enigo) is only accessed behind a Mutex, and frame_rx is Send+Sync.
unsafe impl Send for AppState {}
unsafe impl Sync for AppState {}

#[tokio::main]
async fn main() {
    println!("=== call_GPT Remote Desktop Server ===\n");

    // Start screen capture on a dedicated thread
    let (screen_info, frame_rx) =
        capture::start_capture_thread().expect("Failed to start screen capture");
    println!("Screen: {}x{}", screen_info.width, screen_info.height);

    // Wait for first frame to confirm capture works
    let mut test_rx = frame_rx.clone();
    tokio::time::timeout(Duration::from_secs(5), test_rx.changed())
        .await
        .expect("Timeout waiting for first frame")
        .expect("Capture thread died");
    println!("Screen capture OK");

    // Initialize input handler
    let input_handler = InputHandler::new().expect("Failed to initialize input handler");
    println!("Input handler OK");

    // Initialize auth
    let auth = AuthManager::new(TOKEN_EXPIRY_HOURS);
    let pin = auth.get_pin().await;
    println!("\n--- PAIRING PIN: {} ---\n", pin);
    println!("Enter this PIN in the mobile app to connect.\n");

    let state = Arc::new(AppState {
        frame_rx,
        input: Mutex::new(input_handler),
        auth,
        screen_width: screen_info.width,
        screen_height: screen_info.height,
    });

    // Build routes
    let app = Router::new()
        .route("/api/pair", post(handle_pair))
        .route("/api/info", get(handle_info))
        .route("/ws/screen", get(handle_screen_ws))
        .route("/ws/input", get(handle_input_ws))
        .fallback_service(ServeDir::new("client"))
        .with_state(state);

    let addr = format!("{}:{}", HOST, PORT);
    println!("Server listening on http://{}", addr);
    println!("Open this URL on your phone (same network) to connect.\n");

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");
    axum::serve(listener, app)
        .await
        .expect("Server error");
}

// --- API Handlers ---

#[derive(Deserialize)]
struct PairRequest {
    pin: String,
}

#[derive(Serialize)]
struct PairResponse {
    token: Option<String>,
    error: Option<String>,
}

async fn handle_pair(
    State(state): State<Arc<AppState>>,
    Json(body): Json<PairRequest>,
) -> impl IntoResponse {
    match state.auth.verify_pin(&body.pin).await {
        Some(token) => {
            let new_pin = state.auth.get_pin().await;
            println!("Device paired! New PIN: {}", new_pin);
            Json(PairResponse {
                token: Some(token),
                error: None,
            })
        }
        None => Json(PairResponse {
            token: None,
            error: Some("Invalid PIN".to_string()),
        }),
    }
}

#[derive(Serialize)]
struct InfoResponse {
    screen_width: usize,
    screen_height: usize,
    scale: f32,
    fps: u32,
}

async fn handle_info(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(InfoResponse {
        screen_width: state.screen_width,
        screen_height: state.screen_height,
        scale: config::CAPTURE_SCALE,
        fps: CAPTURE_FPS,
    })
}

/// WebSocket: streams JPEG frames to the client.
async fn handle_screen_ws(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| screen_stream(socket, state))
}

async fn screen_stream(mut socket: WebSocket, state: Arc<AppState>) {
    // Auth: first message must be a valid token
    let authed = match socket.recv().await {
        Some(Ok(Message::Text(token))) => state.auth.validate_token(&token).await,
        _ => false,
    };

    if !authed {
        let _ = socket.send(Message::Text("Unauthorized".into())).await;
        return;
    }
    let _ = socket.send(Message::Text("OK".into())).await;

    let mut rx = state.frame_rx.clone();

    loop {
        // Wait for a new frame from the capture thread
        if rx.changed().await.is_err() {
            break; // Capture thread stopped
        }

        let frame = rx.borrow_and_update().clone();
        if frame.is_empty() {
            continue;
        }

        // Send cursor position as a text message before the frame
        let (cx, cy) = capture::get_cursor_pos();
        let cursor_msg = format!("{{\"cursor\":{{\"x\":{},\"y\":{}}}}}", cx, cy);
        if socket.send(Message::Text(cursor_msg.into())).await.is_err() {
            break;
        }

        if socket
            .send(Message::Binary(frame.as_ref().clone().into()))
            .await
            .is_err()
        {
            break; // Client disconnected
        }
    }

    println!("Screen stream client disconnected");
}

/// WebSocket: receives input commands from the client.
async fn handle_input_ws(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| input_stream(socket, state))
}

async fn input_stream(mut socket: WebSocket, state: Arc<AppState>) {
    let authed = match socket.recv().await {
        Some(Ok(Message::Text(token))) => state.auth.validate_token(&token).await,
        _ => false,
    };

    if !authed {
        let _ = socket.send(Message::Text("Unauthorized".into())).await;
        return;
    }
    let _ = socket.send(Message::Text("OK".into())).await;

    while let Some(Ok(msg)) = socket.recv().await {
        if let Message::Text(text) = msg {
            match serde_json::from_str::<InputCommand>(&text) {
                Ok(cmd) => {
                    let mut handler = state.input.lock().await;
                    if let Err(e) = handler.execute(cmd) {
                        eprintln!("Input error: {}", e);
                    }
                }
                Err(e) => {
                    eprintln!("Bad input command: {}", e);
                }
            }
        }
    }

    println!("Input stream client disconnected");
}
