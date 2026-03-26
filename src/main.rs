//! Rust Game Platform - Main Entry Point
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

use clap::{Parser, Subcommand};
use tracing::{info, warn, error};

use rust_game_platform::{
    init,
    error_system::{GameError, GameResult},
    common::GameConfig,
    web_backend::{AppState, start_server},
    chatbot::{ChatbotManager, LocalChatbot, ExternalApiChatbot},
    yolo_vision::{YoloDetector, YoloConfig},
    entity_system::{World, Entity, MovementSystem, HealthSystem, Transform, Velocity, Health, Player},
    tokio_core::TaskManager,
    parser::parse_game_command,
};

/// CLI arguments
#[derive(Parser)]
#[command(name = "rust_game_platform")]
#[command(about = "A comprehensive Web Game Platform built with Rust")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    
    /// Server port
    #[arg(short, long, default_value = "3000")]
    port: u16,
    
    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,
}

/// Available commands
#[derive(Subcommand)]
enum Commands {
    /// Start the web server
    Server {
        /// Port to listen on
        #[arg(short, long, default_value = "3000")]
        port: u16,
    },
    
    /// Run chatbot demo
    Chatbot {
        /// Message to send
        #[arg(short, long)]
        message: Option<String>,
        
        /// Use external API (Kimi)
        #[arg(short, long)]
        external: bool,
    },
    
    /// Run YOLO detection demo
    Yolo {
        /// Image path
        #[arg(short, long)]
        image: Option<String>,
    },
    
    /// Run entity system demo
    Entity,
    
    /// Run tokio async demo
    Async,
    
    /// Parse a game command
    Parse {
        /// Command to parse
        command: String,
    },
    
    /// Run all demos
    Demo,
}

#[tokio::main]
async fn main() -> GameResult<()> {
    // Parse CLI arguments
    let cli = Cli::parse();
    
    // Initialize tracing
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(if cli.debug {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .finish();
    
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");
    
    info!("Starting Rust Game Platform v{}", rust_game_platform::VERSION);
    
    // Initialize the platform
    init().await?;
    
    // Execute command
    match cli.command {
        Some(Commands::Server { port }) => {
            run_server(port).await?;
        }
        Some(Commands::Chatbot { message, external }) => {
            run_chatbot_demo(message, external).await?;
        }
        Some(Commands::Yolo { image }) => {
            run_yolo_demo(image).await?;
        }
        Some(Commands::Entity) => {
            run_entity_demo()?;
        }
        Some(Commands::Async) => {
            run_async_demo().await?;
        }
        Some(Commands::Parse { command }) => {
            run_parse_demo(&command)?;
        }
        Some(Commands::Demo) | None => {
            run_all_demos(cli.port).await?;
        }
    }
    
    Ok(())
}

/// Run the web server
async fn run_server(port: u16) -> GameResult<()> {
    info!("Starting web server on port {}", port);
    
    let config = GameConfig::default();
    let state = AppState::new(config);
    
    start_server(state, port).await?;
    
    Ok(())
}

/// Run chatbot demo
async fn run_chatbot_demo(message: Option<String>, external: bool) -> GameResult<()> {
    info!("Running chatbot demo");
    
    let chatbot_manager = ChatbotManager::new();
    
    // Register chatbots
    chatbot_manager.register("local", Box::new(LocalChatbot::new())).await;
    
    if external {
        // Note: Would need actual API key
        // chatbot_manager.register("kimi", Box::new(ExternalApiChatbot::kimi("api_key"))).await;
        info!("External API chatbot would be registered with valid API key");
    }
    
    let conversation_id = "demo_user";
    
    if let Some(msg) = message {
        let response = chatbot_manager.chat(conversation_id, &msg, Some("local")).await?;
        println!("User: {}", msg);
        println!("Bot: {}", response);
    } else {
        // Interactive demo
        let messages = vec![
            "hello",
            "help",
            "what can you see?",
            "what commands are available?",
        ];
        
        for msg in messages {
            let response = chatbot_manager.chat(conversation_id, msg, Some("local")).await?;
            println!("User: {}", msg);
            println!("Bot: {}", response);
            println!();
        }
    }
    
    Ok(())
}

/// Run YOLO demo
async fn run_yolo_demo(image_path: Option<String>) -> GameResult<()> {
    info!("Running YOLO detection demo");
    
    let config = YoloConfig::default();
    let detector = YoloDetector::new(config)?;
    
    if let Some(path) = image_path {
        info!("Processing image: {}", path);
        
        // Load and process image
        let image = rust_game_platform::yolo_vision::load_image(&path)?;
        let detections = detector.detect(&image)?;
        
        println!("Detected {} objects:", detections.len());
        for det in &detections {
            println!("  - {} (confidence: {:.2}%)", 
                det.class, 
                det.confidence * 100.0
            );
        }
    } else {
        // Demo with mock data
        println!("YOLO Detector Configuration:");
        println!("  Input size: {:?}", detector.config.input_size);
        println!("  Confidence threshold: {}", detector.config.conf_threshold);
        println!("  NMS threshold: {}", detector.config.nms_threshold);
        println!("  Number of classes: {}", detector.config.num_classes);
        
        println!("\nSupported classes (first 10):");
        for i in 0..10.min(rust_game_platform::yolo_vision::COCO_CLASSES.len()) {
            println!("  {}. {}", i + 1, rust_game_platform::yolo_vision::COCO_CLASSES[i]);
        }
    }
    
    Ok(())
}

/// Run entity system demo
fn run_entity_demo() -> GameResult<()> {
    info!("Running entity system demo");
    
    use rust_game_platform::entity_system::*;
    
    let mut world = World::new();
    
    // Create player entity
    let mut player = Entity::new("Player1");
    player.add_component(Transform::default());
    player.add_component(Velocity::default());
    player.add_component(Health { current: 100, max: 100 });
    player.add_component(Player::default());
    
    let player_id = world.add_entity(player);
    info!("Created player entity: {:?}", player_id);
    
    // Create enemy entity
    let mut enemy = Entity::new("Enemy1");
    enemy.add_component(Transform::default());
    enemy.add_component(Health { current: 50, max: 50 });
    enemy.add_component(Enemy {
        enemy_type: "Goblin".to_string(),
        health: 50,
        damage: 5,
        speed: 30.0,
    });
    
    let enemy_id = world.add_entity(enemy);
    info!("Created enemy entity: {:?}", enemy_id);
    
    // Add systems
    world.add_system(Box::new(MovementSystem));
    world.add_system(Box::new(HealthSystem));
    
    // Update world
    world.update(0.016); // ~60 FPS
    
    println!("\nEntity System Demo Results:");
    println!("  Total entities: {}", world.entities().len());
    println!("  Active entities: {}", world.active_entities().len());
    
    // Check components
    if let Some(entity) = world.get_entity(player_id) {
        println!("  Player has Transform: {}", entity.has_component::<Transform>());
        println!("  Player has Health: {}", entity.has_component::<Health>());
        println!("  Player has Player component: {}", entity.has_component::<Player>());
    }
    
    Ok(())
}

/// Run async demo
async fn run_async_demo() -> GameResult<()> {
    info!("Running tokio async demo");
    
    let task_manager = TaskManager::new();
    
    // Spawn some tasks
    let task1 = task_manager.spawn("task1", async {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        println!("Task 1 completed");
    }).await;
    
    let task2 = task_manager.spawn("task2", async {
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        println!("Task 2 completed");
    }).await;
    
    let task3 = task_manager.spawn("task3", async {
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        println!("Task 3 completed");
    }).await;
    
    println!("Spawned {} tasks", task_manager.task_count().await);
    
    // Wait for tasks
    tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
    
    // Cancel a task
    task_manager.cancel(&task2).await;
    
    println!("Remaining tasks: {}", task_manager.task_count().await);
    
    // Cancel all
    task_manager.cancel_all().await;
    
    Ok(())
}

/// Run parse demo
fn run_parse_demo(command: &str) -> GameResult<()> {
    info!("Running parser demo");
    
    println!("Parsing command: '{}'", command);
    
    match parse_game_command(command) {
        Ok(cmd) => {
            println!("Parsed successfully: {:?}", cmd);
        }
        Err(e) => {
            println!("Parse error: {}", e);
            
            // Try to suggest similar commands
            use rust_game_platform::parser::CommandParser;
            if let Err(suggestion) = CommandParser::parse(command) {
                println!("{}", suggestion);
            }
        }
    }
    
    Ok(())
}

/// Run all demos
async fn run_all_demos(port: u16) -> GameResult<()> {
    info!("Running all demos");
    
    println!("\n{}", "=".repeat(60));
    println!("Rust Game Platform - Comprehensive Demo");
    println!("{}", "=".repeat(60));
    
    // Parser demo
    println!("\n1. Parser Demo");
    println!("{}", "-".repeat(40));
    run_parse_demo("move north 10")?;
    run_parse_demo("attack goblin")?;
    run_parse_demo("inventory")?;
    
    // Entity system demo
    println!("\n2. Entity System Demo");
    println!("{}", "-".repeat(40));
    run_entity_demo()?;
    
    // Async demo
    println!("\n3. Async Demo");
    println!("{}", "-".repeat(40));
    run_async_demo().await?;
    
    // Chatbot demo
    println!("\n4. Chatbot Demo");
    println!("{}", "-".repeat(40));
    run_chatbot_demo(Some("hello".to_string()), false).await?;
    
    // YOLO demo
    println!("\n5. YOLO Demo");
    println!("{}", "-".repeat(40));
    run_yolo_demo(None).await?;
    
    // Server info
    println!("\n6. Web Server");
    println!("{}", "-".repeat(40));
    println!("To start the web server, run:");
    println!("  cargo run -- server --port {}", port);
    println!();
    println!("Then visit: http://localhost:{}", port);
    
    println!("\n{}", "=".repeat(60));
    println!("All demos completed successfully!");
    println!("{}", "=".repeat(60));
    
    Ok(())
}
