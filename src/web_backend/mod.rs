//! Axum Web Backend
//! 
//! This module demonstrates:
//! - Route handling
//! - Extractors (Query, Path, Json, Form)
//! - Middleware
//! - WebSocket support
//! - State management
//! - Template rendering

use axum::{
    extract::{Path, Query, State, WebSocketUpgrade},
    response::{Html, IntoResponse, Json, Redirect},
    routing::{get, post, put, delete},
    Router,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use tracing::{info, debug, error};

use crate::common::{GameId, UserId, GameConfig};
use crate::error_system::{GameError, GameResult};

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    /// Database connection pool
    pub db_pool: Arc<RwLock<HashMap<String, String>>>,
    /// Active games
    pub games: Arc<RwLock<HashMap<GameId, GameInfo>>>,
    /// Connected users
    pub users: Arc<RwLock<HashMap<UserId, UserInfo>>>,
    /// Configuration
    pub config: Arc<GameConfig>,
}

impl AppState {
    /// Create new app state
    pub fn new(config: GameConfig) -> Self {
        Self {
            db_pool: Arc::new(RwLock::new(HashMap::new())),
            games: Arc::new(RwLock::new(HashMap::new())),
            users: Arc::new(RwLock::new(HashMap::new())),
            config: Arc::new(config),
        }
    }
}

/// Game information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameInfo {
    pub id: GameId,
    pub name: String,
    pub host_id: UserId,
    pub players: Vec<UserId>,
    pub status: GameStatus,
    pub created_at: i64,
}

/// Game status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameStatus {
    Waiting,
    Playing,
    Paused,
    Finished,
}

/// User information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: UserId,
    pub username: String,
    pub email: String,
    pub online: bool,
    pub last_seen: i64,
}

/// Create the main router
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Health check
        .route("/health", get(health_check))
        
        // Static files
        .route("/", get(index_handler))
        .route("/static/*path", get(static_handler))
        
        // API routes
        .nest("/api", api_routes())
        
        // WebSocket
        .route("/ws", get(websocket_handler))
        
        // Fallback
        .fallback(handler_404)
        
        // Add state
        .with_state(state)
}

/// API routes
fn api_routes() -> Router<AppState> {
    Router::new()
        // User routes
        .route("/users", get(list_users).post(create_user))
        .route("/users/:id", get(get_user).put(update_user).delete(delete_user))
        
        // Game routes
        .route("/games", get(list_games).post(create_game))
        .route("/games/:id", get(get_game).put(update_game).delete(delete_game))
        .route("/games/:id/join", post(join_game))
        .route("/games/:id/leave", post(leave_game))
        
        // Chat routes
        .route("/chat", post(send_chat))
        .route("/chat/history", get(chat_history))
}

/// Health check handler
async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().timestamp(),
        "version": crate::VERSION,
    }))
}

/// Index handler
async fn index_handler() -> impl IntoResponse {
    Html(include_str!("../../templates/index.html"))
}

/// Static file handler
async fn static_handler(Path(path): Path<String>) -> impl IntoResponse {
    // In production, this would serve actual files
    (StatusCode::OK, format!("Static file: {}", path))
}

/// 404 handler
async fn handler_404() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "404 - Not Found")
}

// ============== User Handlers ==============

/// Query parameters for listing users
#[derive(Debug, Deserialize)]
pub struct ListUsersQuery {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub online_only: Option<bool>,
}

/// List all users
async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<ListUsersQuery>,
) -> impl IntoResponse {
    let users = state.users.read().await;
    
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    let online_only = query.online_only.unwrap_or(false);
    
    let user_list: Vec<&UserInfo> = users
        .values()
        .filter(|u| !online_only || u.online)
        .skip(((page - 1) * per_page) as usize)
        .take(per_page as usize)
        .collect();
    
    Json(serde_json::json!({
        "users": user_list,
        "page": page,
        "per_page": per_page,
        "total": users.len(),
    }))
}

/// Create user request
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

/// Create a new user
async fn create_user(
    State(state): State<AppState>,
    Json(request): Json<CreateUserRequest>,
) -> impl IntoResponse {
    debug!("Creating user: {}", request.username);
    
    // Validate input
    if request.username.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "Username cannot be empty"
            })),
        );
    }
    
    let user = UserInfo {
        id: UserId::new(),
        username: request.username,
        email: request.email,
        online: true,
        last_seen: chrono::Utc::now().timestamp(),
    };
    
    let mut users = state.users.write().await;
    let user_id = user.id;
    users.insert(user_id, user.clone());
    
    info!("User created: {:?}", user_id);
    
    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "user": user,
            "message": "User created successfully"
        })),
    )
}

/// Get user by ID
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let users = state.users.read().await;
    
    // Parse UUID from string
    let user_id = match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => UserId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid user ID format"
                })),
            );
        }
    };
    
    match users.get(&user_id) {
        Some(user) => (
            StatusCode::OK,
            Json(serde_json::json!({ "user": user })),
        ),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "User not found"
            })),
        ),
    }
}

/// Update user request
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub username: Option<String>,
    pub email: Option<String>,
}

/// Update user
async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateUserRequest>,
) -> impl IntoResponse {
    let mut users = state.users.write().await;
    
    let user_id = match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => UserId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid user ID format"
                })),
            );
        }
    };
    
    match users.get_mut(&user_id) {
        Some(user) => {
            if let Some(username) = request.username {
                user.username = username;
            }
            if let Some(email) = request.email {
                user.email = email;
            }
            user.last_seen = chrono::Utc::now().timestamp();
            
            (
                StatusCode::OK,
                Json(serde_json::json!({ "user": user })),
            )
        }
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "User not found"
            })),
        ),
    }
}

/// Delete user
async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let mut users = state.users.write().await;
    
    let user_id = match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => UserId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid user ID format"
                })),
            );
        }
    };
    
    match users.remove(&user_id) {
        Some(_) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "message": "User deleted successfully"
            })),
        ),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "User not found"
            })),
        ),
    }
}

// ============== Game Handlers ==============

/// Query parameters for listing games
#[derive(Debug, Deserialize)]
pub struct ListGamesQuery {
    pub status: Option<String>,
    pub host_id: Option<String>,
}

/// List all games
async fn list_games(
    State(state): State<AppState>,
    Query(query): Query<ListGamesQuery>,
) -> impl IntoResponse {
    let games = state.games.read().await;
    
    let game_list: Vec<&GameInfo> = games
        .values()
        .filter(|g| {
            if let Some(ref status) = query.status {
                format!("{:?}", g.status).to_lowercase() == *status
            } else {
                true
            }
        })
        .collect();
    
    Json(serde_json::json!({
        "games": game_list,
        "total": game_list.len(),
    }))
}

/// Create game request
#[derive(Debug, Deserialize)]
pub struct CreateGameRequest {
    pub name: String,
    pub host_id: String,
}

/// Create a new game
async fn create_game(
    State(state): State<AppState>,
    Json(request): Json<CreateGameRequest>,
) -> impl IntoResponse {
    let host_id = match uuid::Uuid::parse_str(&request.host_id) {
        Ok(uuid) => UserId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid host ID format"
                })),
            );
        }
    };
    
    let game = GameInfo {
        id: GameId::new(),
        name: request.name,
        host_id,
        players: vec![host_id],
        status: GameStatus::Waiting,
        created_at: chrono::Utc::now().timestamp(),
    };
    
    let mut games = state.games.write().await;
    let game_id = game.id;
    games.insert(game_id, game.clone());
    
    info!("Game created: {:?}", game_id);
    
    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "game": game,
            "message": "Game created successfully"
        })),
    )
}

/// Get game by ID
async fn get_game(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let games = state.games.read().await;
    
    let game_id = match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => GameId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid game ID format"
                })),
            );
        }
    };
    
    match games.get(&game_id) {
        Some(game) => (
            StatusCode::OK,
            Json(serde_json::json!({ "game": game })),
        ),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "Game not found"
            })),
        ),
    }
}

/// Update game request
#[derive(Debug, Deserialize)]
pub struct UpdateGameRequest {
    pub name: Option<String>,
    pub status: Option<GameStatus>,
}

/// Update game
async fn update_game(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateGameRequest>,
) -> impl IntoResponse {
    let mut games = state.games.write().await;
    
    let game_id = match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => GameId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid game ID format"
                })),
            );
        }
    };
    
    match games.get_mut(&game_id) {
        Some(game) => {
            if let Some(name) = request.name {
                game.name = name;
            }
            if let Some(status) = request.status {
                game.status = status;
            }
            
            (
                StatusCode::OK,
                Json(serde_json::json!({ "game": game })),
            )
        }
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "Game not found"
            })),
        ),
    }
}

/// Delete game
async fn delete_game(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let mut games = state.games.write().await;
    
    let game_id = match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => GameId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid game ID format"
                })),
            );
        }
    };
    
    match games.remove(&game_id) {
        Some(_) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "message": "Game deleted successfully"
            })),
        ),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "Game not found"
            })),
        ),
    }
}

/// Join game request
#[derive(Debug, Deserialize)]
pub struct JoinGameRequest {
    pub user_id: String,
}

/// Join a game
async fn join_game(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<JoinGameRequest>,
) -> impl IntoResponse {
    let mut games = state.games.write().await;
    
    let game_id = match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => GameId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid game ID format"
                })),
            );
        }
    };
    
    let user_id = match uuid::Uuid::parse_str(&request.user_id) {
        Ok(uuid) => UserId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid user ID format"
                })),
            );
        }
    };
    
    match games.get_mut(&game_id) {
        Some(game) => {
            if !game.players.contains(&user_id) {
                game.players.push(user_id);
            }
            
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "game": game,
                    "message": "Joined game successfully"
                })),
            )
        }
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "Game not found"
            })),
        ),
    }
}

/// Leave game request
#[derive(Debug, Deserialize)]
pub struct LeaveGameRequest {
    pub user_id: String,
}

/// Leave a game
async fn leave_game(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<LeaveGameRequest>,
) -> impl IntoResponse {
    let mut games = state.games.write().await;
    
    let game_id = match uuid::Uuid::parse_str(&id) {
        Ok(uuid) => GameId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid game ID format"
                })),
            );
        }
    };
    
    let user_id = match uuid::Uuid::parse_str(&request.user_id) {
        Ok(uuid) => UserId(uuid),
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid user ID format"
                })),
            );
        }
    };
    
    match games.get_mut(&game_id) {
        Some(game) => {
            game.players.retain(|&p| p != user_id);
            
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "game": game,
                    "message": "Left game successfully"
                })),
            )
        }
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "Game not found"
            })),
        ),
    }
}

// ============== Chat Handlers ==============

/// Send chat request
#[derive(Debug, Deserialize)]
pub struct SendChatRequest {
    pub from: String,
    pub message: String,
    pub room: Option<String>,
}

/// Send a chat message
async fn send_chat(
    Json(request): Json<SendChatRequest>,
) -> impl IntoResponse {
    debug!("Chat from {}: {}", request.from, request.message);
    
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "message": "Message sent",
            "from": request.from,
            "content": request.message,
            "timestamp": chrono::Utc::now().timestamp(),
        })),
    )
}

/// Chat history query
#[derive(Debug, Deserialize)]
pub struct ChatHistoryQuery {
    pub room: Option<String>,
    pub limit: Option<usize>,
}

/// Get chat history
async fn chat_history(
    Query(query): Query<ChatHistoryQuery>,
) -> impl IntoResponse {
    let limit = query.limit.unwrap_or(50);
    
    // In production, this would fetch from database
    let messages: Vec<serde_json::Value> = vec![
        serde_json::json!({
            "from": "System",
            "message": "Welcome to the chat!",
            "timestamp": chrono::Utc::now().timestamp(),
        }),
    ];
    
    Json(serde_json::json!({
        "messages": messages,
        "room": query.room,
        "limit": limit,
    }))
}

// ============== WebSocket Handler ==============

/// WebSocket handler
async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

/// Handle WebSocket connection
async fn handle_socket(
    mut socket: axum::extract::ws::WebSocket,
    _state: AppState,
) {
    info!("WebSocket connection established");
    
    while let Some(msg) = socket.recv().await {
        if let Ok(msg) = msg {
            match msg {
                axum::extract::ws::Message::Text(text) => {
                    debug!("Received: {}", text);
                    
                    // Echo back
                    if socket
                        .send(axum::extract::ws::Message::Text(format!(
                            "Echo: {}",
                            text
                        )))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                axum::extract::ws::Message::Close(_) => {
                    info!("WebSocket connection closed");
                    break;
                }
                _ => {}
            }
        }
    }
}

/// Start the web server
pub async fn start_server(state: AppState, port: u16) -> GameResult<()> {
    let app = create_router(state);
    
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .map_err(GameError::Io)?;
    
    info!("Server listening on port {}", port);
    
    axum::serve(listener, app)
        .await
        .map_err(|e| GameError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string()
        )))?;
    
    Ok(())
}
