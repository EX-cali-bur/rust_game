//! # Rust Game Platform
//! 
//! A comprehensive Web Game Platform built with Rust, integrating:
//! - Error Handling System
//! - Entity Relationship System (with declarative macros)
//! - Lifetime Examples
//! - Tokio Async Programming
//! - Axum Web Backend
//! - YOLOv8 Image Recognition
//! - Chatbot (with external API support)
//! - Bevy Game Engine
//! - Slint GUI
//! - Nom Parser
//! - Unsafe Programming Examples

#![warn(missing_docs)]

pub mod error_system;
pub mod entity_system;
pub mod lifetime_examples;
pub mod tokio_core;
pub mod web_backend;
pub mod yolo_vision;
pub mod chatbot;
pub mod bevy_game;
pub mod slint_gui;
pub mod parser;
pub mod unsafe_examples;
pub mod common;

/// Re-export commonly used types
pub use error_system::{GameError, GameResult};
pub use common::{GameId, Timestamp, UserId};

use tracing::{info, debug};

/// Initialize the game platform
pub async fn init() -> GameResult<()> {
    info!("Initializing Rust Game Platform...");
    
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();
    
    debug!("Tracing initialized");
    
    info!("Rust Game Platform initialized successfully!");
    Ok(())
}

/// Platform version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Platform name
pub const NAME: &str = env!("CARGO_PKG_NAME");
