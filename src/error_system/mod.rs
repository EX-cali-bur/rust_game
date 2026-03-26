//! Error Handling System for the Game Platform
//! 
//! This module demonstrates Rust's error handling patterns:
//! - Custom error types using `thiserror`
//! - Error propagation with `?`
//! - Result type aliases
//! - Error conversion and chaining

use thiserror::Error;
use std::fmt;

/// Main error type for the game platform
#[derive(Error, Debug)]
pub enum GameError {
    /// Database errors
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    /// HTTP request errors
    #[error("HTTP request error: {0}")]
    HttpRequest(#[from] reqwest::Error),
    
    /// IO errors
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    /// Serialization errors
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    /// Image processing errors
    #[error("Image processing error: {0}")]
    ImageProcessing(String),
    
    /// Game logic errors
    #[error("Game logic error: {message}")]
    GameLogic {
        /// Error message
        message: String,
        /// Error code
        code: u32,
    },
    
    /// Validation errors
    #[error("Validation error: {field} - {message}")]
    Validation {
        /// Field that failed validation
        field: String,
        /// Validation message
        message: String,
    },
    
    /// Authentication errors
    #[error("Authentication error: {0}")]
    Authentication(String),
    
    /// Authorization errors
    #[error("Authorization error: {0}")]
    Authorization(String),
    
    /// Not found errors
    #[error("Resource not found: {resource} with id {id}")]
    NotFound {
        /// Resource type
        resource: String,
        /// Resource ID
        id: String,
    },
    
    /// WebSocket errors
    #[error("WebSocket error: {0}")]
    WebSocket(String),
    
    /// ML/AI errors
    #[error("ML error: {0}")]
    MachineLearning(String),
    
    /// Parser errors
    #[error("Parser error: {message} at position {position}")]
    Parser {
        /// Error message
        message: String,
        /// Position in input
        position: usize,
    },
    
    /// Configuration errors
    #[error("Configuration error: {0}")]
    Config(String),
    
    /// Custom errors
    #[error("{0}")]
    Custom(String),
}

impl GameError {
    /// Create a new game logic error
    pub fn game_logic(message: impl Into<String>, code: u32) -> Self {
        Self::GameLogic {
            message: message.into(),
            code,
        }
    }
    
    /// Create a new validation error
    pub fn validation(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Validation {
            field: field.into(),
            message: message.into(),
        }
    }
    
    /// Create a new not found error
    pub fn not_found(resource: impl Into<String>, id: impl Into<String>) -> Self {
        Self::NotFound {
            resource: resource.into(),
            id: id.into(),
        }
    }
    
    /// Create a new parser error
    pub fn parser(message: impl Into<String>, position: usize) -> Self {
        Self::Parser {
            message: message.into(),
            position,
        }
    }
    
    /// Create a new custom error
    pub fn custom(message: impl Into<String>) -> Self {
        Self::Custom(message.into())
    }
    
    /// Get error code
    pub fn code(&self) -> u32 {
        match self {
            Self::Database(_) => 1000,
            Self::HttpRequest(_) => 1001,
            Self::Io(_) => 1002,
            Self::Serialization(_) => 1003,
            Self::ImageProcessing(_) => 1004,
            Self::GameLogic { code, .. } => *code,
            Self::Validation { .. } => 1005,
            Self::Authentication(_) => 1006,
            Self::Authorization(_) => 1007,
            Self::NotFound { .. } => 1008,
            Self::WebSocket(_) => 1009,
            Self::MachineLearning(_) => 1010,
            Self::Parser { .. } => 1011,
            Self::Config(_) => 1012,
            Self::Custom(_) => 9999,
        }
    }
    
    /// Check if error is retryable
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::Database(_) | 
            Self::HttpRequest(_) | 
            Self::WebSocket(_) |
            Self::Io(_)
        )
    }
}

/// Result type alias for the game platform
pub type GameResult<T> = Result<T, GameError>;

/// Error context for better error messages
#[derive(Debug)]
pub struct ErrorContext {
    /// Operation being performed
    pub operation: String,
    /// Additional context
    pub context: Vec<(String, String)>,
}

impl ErrorContext {
    /// Create a new error context
    pub fn new(operation: impl Into<String>) -> Self {
        Self {
            operation: operation.into(),
            context: Vec::new(),
        }
    }
    
    /// Add context
    pub fn with_context(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.context.push((key.into(), value.into()));
        self
    }
}

impl fmt::Display for ErrorContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "During operation '{}': ", self.operation)?;
        for (key, value) in &self.context {
            write!(f, "{}={}, ", key, value)?;
        }
        Ok(())
    }
}

/// Extension trait for Result types
pub trait ResultExt<T, E> {
    /// Add context to an error
    fn with_context(self, context: ErrorContext) -> Result<T, GameError>
    where
        E: Into<GameError>;
}

impl<T, E> ResultExt<T, E> for Result<T, E> {
    fn with_context(self, context: ErrorContext) -> Result<T, GameError>
    where
        E: Into<GameError>,
    {
        self.map_err(|e| {
            let game_error: GameError = e.into();
            GameError::custom(format!("{}: {}", context, game_error))
        })
    }
}

/// Error reporter for logging and metrics
pub struct ErrorReporter;

impl ErrorReporter {
    /// Report an error
    pub fn report(error: &GameError) {
        tracing::error!("Error occurred: {:?}, code: {}", error, error.code());
        
        if error.is_retryable() {
            tracing::warn!("Error is retryable");
        }
    }
    
    /// Report with additional context
    pub fn report_with_context(error: &GameError, context: &ErrorContext) {
        tracing::error!(
            "Error occurred: {:?}, code: {}, context: {}",
            error,
            error.code(),
            context
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let err = GameError::game_logic("Invalid move", 2001);
        assert_eq!(err.code(), 2001);
        assert!(err.to_string().contains("Invalid move"));
    }

    #[test]
    fn test_validation_error() {
        let err = GameError::validation("username", "cannot be empty");
        assert!(err.to_string().contains("username"));
        assert!(err.to_string().contains("cannot be empty"));
    }

    #[test]
    fn test_not_found_error() {
        let err = GameError::not_found("User", "12345");
        assert!(err.to_string().contains("User"));
        assert!(err.to_string().contains("12345"));
    }

    #[test]
    fn test_retryable_errors() {
        let io_err = GameError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            "test"
        ));
        assert!(io_err.is_retryable());
        
        let logic_err = GameError::game_logic("test", 1);
        assert!(!logic_err.is_retryable());
    }
}
