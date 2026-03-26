//! Chatbot Demo Example
//! 
//! This example demonstrates how to use the chatbot system for player assistance.

use rust_game_platform::chatbot::*;
use rust_game_platform::yolo_vision::{DetectedObject, BoundingBox};
use rust_game_platform::common::Position2D;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Chatbot Demo");
    println!("============\n");
    
    // Create chatbot manager
    let manager = ChatbotManager::new();
    
    // Register local chatbot
    manager.register("local", Box::new(LocalChatbot::new())).await;
    
    // Create a conversation
    let conversation_id = "player1";
    
    // Simulate detected objects (from YOLO)
    let detected_objects = vec![
        DetectedObject {
            class: "person".to_string(),
            confidence: 0.92,
            bbox: BoundingBox::new(100.0, 100.0, 50.0, 100.0),
            center: Position2D::new(125.0, 150.0),
        },
        DetectedObject {
            class: "sword".to_string(),
            confidence: 0.87,
            bbox: BoundingBox::new(200.0, 200.0, 30.0, 10.0),
            center: Position2D::new(215.0, 205.0),
        },
    ];
    
    // Update game context
    let context = GameContext {
        game_state: "exploring".to_string(),
        player_info: serde_json::json!({
            "name": "Hero",
            "level": 5,
            "health": 80,
        }),
        detected_objects,
        available_commands: vec![
            "move".to_string(),
            "attack".to_string(),
            "pickup".to_string(),
            "inventory".to_string(),
        ],
    };
    
    manager.update_context(conversation_id, context).await?;
    
    // Chat with the bot
    let messages = vec![
        "hello",
        "what do you see?",
        "how do I attack?",
        "what commands are available?",
        "thank you",
    ];
    
    for msg in messages {
        println!("Player: {}", msg);
        
        match manager.chat(conversation_id, msg, Some("local")).await {
            Ok(response) => println!("Bot: {}\n", response),
            Err(e) => println!("Error: {:?}\n", e),
        }
    }
    
    println!("Demo complete!");
    
    Ok(())
}
