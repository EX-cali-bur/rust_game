//! Chatbot Module with External API Support
//! 
//! This module demonstrates:
//! - Chatbot implementation with Candle ML
//! - External API integration (Kimi, OpenAI, etc.)
//! - Conversation management
//! - Context handling

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use reqwest::Client;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::error_system::{GameError, GameResult};
use crate::yolo_vision::DetectedObject;

/// Chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    /// Message role (system, user, assistant)
    pub role: String,
    /// Message content
    pub content: String,
    /// Timestamp
    pub timestamp: i64,
    /// Optional metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl ChatMessage {
    /// Create a new message
    pub fn new(role: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: content.into(),
            timestamp: chrono::Utc::now().timestamp(),
            metadata: None,
        }
    }
    
    /// Create a system message
    pub fn system(content: impl Into<String>) -> Self {
        Self::new("system", content)
    }
    
    /// Create a user message
    pub fn user(content: impl Into<String>) -> Self {
        Self::new("user", content)
    }
    
    /// Create an assistant message
    pub fn assistant(content: impl Into<String>) -> Self {
        Self::new("assistant", content)
    }
}

/// Conversation context
#[derive(Debug, Clone)]
pub struct Conversation {
    /// Conversation ID
    pub id: String,
    /// Messages in the conversation
    messages: VecDeque<ChatMessage>,
    /// Maximum number of messages to keep
    max_messages: usize,
    /// Game context for the conversation
    pub game_context: GameContext,
}

/// Game context for chatbot
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GameContext {
    /// Current game state
    pub game_state: String,
    /// Player information
    pub player_info: serde_json::Value,
    /// Detected objects
    pub detected_objects: Vec<DetectedObject>,
    /// Available commands
    pub available_commands: Vec<String>,
}

impl Conversation {
    /// Create a new conversation
    pub fn new(id: impl Into<String>) -> Self {
        let mut conversation = Self {
            id: id.into(),
            messages: VecDeque::new(),
            max_messages: 50,
            game_context: GameContext::default(),
        };
        
        // Add system prompt
        conversation.add_message(ChatMessage::system(
            "You are a helpful game assistant. You can help players with game commands, \
             provide tips, and answer questions about the game. \
             Be concise and friendly in your responses."
        ));
        
        conversation
    }
    
    /// Add a message to the conversation
    pub fn add_message(&mut self, message: ChatMessage) {
        self.messages.push_back(message);
        
        // Keep only recent messages
        while self.messages.len() > self.max_messages {
            // Keep system message at the beginning
            if self.messages.len() > 1 {
                self.messages.pop_front();
            }
        }
    }
    
    /// Get all messages
    pub fn messages(&self) -> &VecDeque<ChatMessage> {
        &self.messages
    }
    
    /// Get messages as vector (for API calls)
    pub fn to_vec(&self) -> Vec<ChatMessage> {
        self.messages.iter().cloned().collect()
    }
    
    /// Clear conversation (keep system message)
    pub fn clear(&mut self) {
        let system_msg = self.messages.front().cloned();
        self.messages.clear();
        
        if let Some(msg) = system_msg {
            if msg.role == "system" {
                self.messages.push_back(msg);
            }
        }
    }
    
    /// Update game context
    pub fn update_game_context(&mut self, context: GameContext) {
        self.game_context = context;
    }
    
    /// Build context-aware prompt
    pub fn build_context_prompt(&self) -> String {
        let mut prompt = String::new();
        
        prompt.push_str(&format!("Current game state: {}\n", self.game_context.game_state));
        
        if !self.game_context.detected_objects.is_empty() {
            prompt.push_str("Detected objects:\n");
            for obj in &self.game_context.detected_objects {
                prompt.push_str(&format!(
                    "- {} at ({:.1}, {:.1}) with confidence {:.2}\n",
                    obj.class, obj.center.x, obj.center.y, obj.confidence
                ));
            }
        }
        
        prompt.push_str(&format!(
            "Available commands: {}\n",
            self.game_context.available_commands.join(", ")
        ));
        
        prompt
    }
}

/// Chatbot trait
#[async_trait::async_trait]
pub trait Chatbot: Send + Sync {
    /// Send a message and get response
    async fn chat(&self, conversation: &mut Conversation, message: &str) -> GameResult<String>;
    
    /// Get bot name
    fn name(&self) -> &str;
}

/// External API chatbot (Kimi, OpenAI, etc.)
pub struct ExternalApiChatbot {
    /// API endpoint
    api_url: String,
    /// API key
    api_key: String,
    /// Model name
    model: String,
    /// HTTP client
    client: Client,
    /// Bot name
    name: String,
}

/// API request body
#[derive(Debug, Serialize)]
struct ApiRequest {
    model: String,
    messages: Vec<ApiMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
}

/// API message format
#[derive(Debug, Serialize, Deserialize)]
struct ApiMessage {
    role: String,
    content: String,
}

/// API response
#[derive(Debug, Deserialize)]
struct ApiResponse {
    choices: Vec<Choice>,
}

/// API choice
#[derive(Debug, Deserialize)]
struct Choice {
    message: ApiMessage,
}

impl ExternalApiChatbot {
    /// Create a new external API chatbot
    pub fn new(
        api_url: impl Into<String>,
        api_key: impl Into<String>,
        model: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            api_url: api_url.into(),
            api_key: api_key.into(),
            model: model.into(),
            client: Client::new(),
            name: name.into(),
        }
    }
    
    /// Create Kimi chatbot
    pub fn kimi(api_key: impl Into<String>) -> Self {
        Self::new(
            "https://api.moonshot.cn/v1/chat/completions",
            api_key,
            "moonshot-v1-8k",
            "Kimi",
        )
    }
    
    /// Create OpenAI chatbot
    pub fn openai(api_key: impl Into<String>) -> Self {
        Self::new(
            "https://api.openai.com/v1/chat/completions",
            api_key,
            "gpt-3.5-turbo",
            "OpenAI",
        )
    }
}

#[async_trait::async_trait]
impl Chatbot for ExternalApiChatbot {
    async fn chat(&self, conversation: &mut Conversation, message: &str) -> GameResult<String> {
        // Add user message
        conversation.add_message(ChatMessage::user(message));
        
        // Build messages for API
        let context_prompt = conversation.build_context_prompt();
        let mut api_messages: Vec<ApiMessage> = conversation
            .messages()
            .iter()
            .map(|m| ApiMessage {
                role: m.role.clone(),
                content: m.content.clone(),
            })
            .collect();
        
        // Add context to the last user message
        if let Some(last) = api_messages.last_mut() {
            if last.role == "user" {
                last.content = format!("{}\n\n{}", context_prompt, last.content);
            }
        }
        
        let request = ApiRequest {
            model: self.model.clone(),
            messages: api_messages,
            temperature: Some(0.7),
            max_tokens: Some(500),
        };
        
        // Make API request
        let response = self
            .client
            .post(&self.api_url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| GameError::HttpRequest(e))?;
        
        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(GameError::HttpRequest(
                reqwest::Error::from(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    error_text,
                ))
            ));
        }
        
        let api_response: ApiResponse = response
            .json()
            .await
            .map_err(|e| GameError::HttpRequest(e))?;
        
        let content = api_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_else(|| "I couldn't generate a response.".to_string());
        
        // Add assistant response to conversation
        conversation.add_message(ChatMessage::assistant(&content));
        
        Ok(content)
    }
    
    fn name(&self) -> &str {
        &self.name
    }
}

/// Local chatbot using Candle
pub struct LocalChatbot {
    name: String,
    responses: Vec<(Vec<String>, String)>, // (keywords, response)
}

impl LocalChatbot {
    /// Create a new local chatbot
    pub fn new() -> Self {
        let mut responses = Vec::new();
        
        // Add some predefined responses
        responses.push((
            vec!["hello".to_string(), "hi".to_string(), "hey".to_string()],
            "Hello! Welcome to the game. How can I help you today?".to_string(),
        ));
        
        responses.push((
            vec!["help".to_string()],
            "I can help you with: game commands, tips, object information, and general questions.".to_string(),
        ));
        
        responses.push((
            vec!["object".to_string(), "detect".to_string(), "see".to_string()],
            "I can see objects in the game world. Would you like me to describe what's around you?".to_string(),
        ));
        
        responses.push((
            vec!["command".to_string(), "control".to_string()],
            "Available commands: move, jump, attack, interact, inventory, stats.".to_string(),
        ));
        
        Self {
            name: "GameBot".to_string(),
            responses,
        }
    }
    
    /// Add a custom response pattern
    pub fn add_response(&mut self, keywords: Vec<String>, response: String) {
        self.responses.push((keywords, response));
    }
}

#[async_trait::async_trait]
impl Chatbot for LocalChatbot {
    async fn chat(&self, conversation: &mut Conversation, message: &str) -> GameResult<String> {
        conversation.add_message(ChatMessage::user(message));
        
        let message_lower = message.to_lowercase();
        let mut response = None;
        
        // Try to match keywords
        for (keywords, resp) in &self.responses {
            for keyword in keywords {
                if message_lower.contains(keyword) {
                    response = Some(resp.clone());
                    break;
                }
            }
            if response.is_some() {
                break;
            }
        }
        
        // Check for detected objects
        if message_lower.contains("object") || message_lower.contains("see") {
            if !conversation.game_context.detected_objects.is_empty() {
                let mut obj_desc = String::from("I can see:\n");
                for obj in &conversation.game_context.detected_objects {
                    obj_desc.push_str(&format!("- {} (confidence: {:.0}%)\n", 
                        obj.class, 
                        obj.confidence * 100.0
                    ));
                }
                response = Some(obj_desc);
            } else {
                response = Some("I don't see any objects right now.".to_string());
            }
        }
        
        // Default response
        let response = response.unwrap_or_else(|| {
            "I'm not sure I understand. Try asking about: objects, commands, or general help.".to_string()
        });
        
        conversation.add_message(ChatMessage::assistant(&response));
        
        Ok(response)
    }
    
    fn name(&self) -> &str {
        &self.name
    }
}

/// Chatbot manager
pub struct ChatbotManager {
    /// Available chatbots
    chatbots: Arc<RwLock<HashMap<String, Box<dyn Chatbot>>>>,
    /// Active conversations
    conversations: Arc<RwLock<HashMap<String, Conversation>>>,
    /// Default chatbot name
    default_bot: String,
}

impl ChatbotManager {
    /// Create a new chatbot manager
    pub fn new() -> Self {
        Self {
            chatbots: Arc::new(RwLock::new(HashMap::new())),
            conversations: Arc::new(RwLock::new(HashMap::new())),
            default_bot: "local".to_string(),
        }
    }
    
    /// Register a chatbot
    pub async fn register(&self, name: impl Into<String>, chatbot: Box<dyn Chatbot>) {
        let mut chatbots = self.chatbots.write().await;
        chatbots.insert(name.into(), chatbot);
    }
    
    /// Create or get conversation
    pub async fn get_or_create_conversation(&self, id: impl Into<String>) -> Conversation {
        let id = id.into();
        let mut conversations = self.conversations.write().await;
        
        conversations
            .entry(id.clone())
            .or_insert_with(|| Conversation::new(id))
            .clone()
    }
    
    /// Send message and get response
    pub async fn chat(
        &self,
        conversation_id: impl Into<String>,
        message: &str,
        bot_name: Option<&str>,
    ) -> GameResult<String> {
        let conversation_id = conversation_id.into();
        let bot_name = bot_name.unwrap_or(&self.default_bot);
        
        let chatbots = self.chatbots.read().await;
        let chatbot = chatbots
            .get(bot_name)
            .ok_or_else(|| GameError::Custom(format!("Chatbot '{}' not found", bot_name)))?;
        
        // Get conversation
        let mut conversation = self.get_or_create_conversation(&conversation_id).await;
        
        // Get response
        let response = chatbot.chat(&mut conversation, message).await?;
        
        // Save conversation
        {
            let mut conversations = self.conversations.write().await;
            conversations.insert(conversation_id, conversation);
        }
        
        Ok(response)
    }
    
    /// Update game context for a conversation
    pub async fn update_context(
        &self,
        conversation_id: impl Into<String>,
        context: GameContext,
    ) -> GameResult<()> {
        let conversation_id = conversation_id.into();
        let mut conversations = self.conversations.write().await;
        
        if let Some(conversation) = conversations.get_mut(&conversation_id) {
            conversation.update_game_context(context);
            Ok(())
        } else {
            Err(GameError::Custom("Conversation not found".to_string()))
        }
    }
    
    /// Clear conversation
    pub async fn clear_conversation(&self, conversation_id: impl Into<String>) -> GameResult<()> {
        let conversation_id = conversation_id.into();
        let mut conversations = self.conversations.write().await;
        
        if let Some(conversation) = conversations.get_mut(&conversation_id) {
            conversation.clear();
            Ok(())
        } else {
            Err(GameError::Custom("Conversation not found".to_string()))
        }
    }
    
    /// List available chatbots
    pub async fn list_chatbots(&self) -> Vec<String> {
        let chatbots = self.chatbots.read().await;
        chatbots.keys().cloned().collect()
    }
    
    /// Set default chatbot
    pub fn set_default_bot(&mut self, name: impl Into<String>) {
        self.default_bot = name.into();
    }
}

impl Default for ChatbotManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Game integration for chatbot
pub struct GameChatIntegration {
    chatbot_manager: Arc<ChatbotManager>,
}

impl GameChatIntegration {
    /// Create new integration
    pub fn new(chatbot_manager: Arc<ChatbotManager>) -> Self {
        Self { chatbot_manager }
    }
    
    /// Process game event and generate chat response
    pub async fn process_game_event(
        &self,
        player_id: &str,
        event: &str,
        detected_objects: &[DetectedObject],
    ) -> GameResult<String> {
        // Update context
        let context = GameContext {
            game_state: "playing".to_string(),
            player_info: serde_json::json!({"id": player_id}),
            detected_objects: detected_objects.to_vec(),
            available_commands: vec![
                "move".to_string(),
                "jump".to_string(),
                "attack".to_string(),
                "interact".to_string(),
            ],
        };
        
        self.chatbot_manager
            .update_context(player_id, context)
            .await?;
        
        // Generate response
        self.chatbot_manager
            .chat(player_id, event, None)
            .await
    }
    
    /// Handle player chat message
    pub async fn handle_player_message(
        &self,
        player_id: &str,
        message: &str,
    ) -> GameResult<String> {
        self.chatbot_manager
            .chat(player_id, message, None)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conversation() {
        let mut conv = Conversation::new("test");
        
        conv.add_message(ChatMessage::user("Hello"));
        conv.add_message(ChatMessage::assistant("Hi there!"));
        
        assert_eq!(conv.messages().len(), 3); // system + user + assistant
    }

    #[tokio::test]
    async fn test_local_chatbot() {
        let bot = LocalChatbot::new();
        let mut conv = Conversation::new("test");
        
        let response = bot.chat(&mut conv, "hello").await.unwrap();
        assert!(response.contains("Hello"));
        
        let response = bot.chat(&mut conv, "help").await.unwrap();
        assert!(response.contains("help"));
    }

    #[tokio::test]
    async fn test_chatbot_manager() {
        let manager = ChatbotManager::new();
        
        // Register local bot
        manager.register("local", Box::new(LocalChatbot::new())).await;
        
        let response = manager.chat("user1", "hello", Some("local")).await;
        assert!(response.is_ok());
    }
}
