# Rust Game Platform

A comprehensive Web Game Platform built with Rust, integrating various technologies and patterns from the Rust ecosystem.

## 🎯 Overview

This project demonstrates the integration of multiple Rust technologies and concepts:

- **Error Handling System** - Custom error types with `thiserror`
- **Entity System** - Declarative macros for game entities
- **Lifetime Examples** - Advanced lifetime patterns
- **Tokio Async Programming** - Task management and channels
- **Axum Web Backend** - RESTful API and WebSocket support
- **YOLOv8 Image Recognition** - Object detection with Candle ML
- **Chatbot** - AI assistant with external API integration
- **Bevy Game Engine** - ECS-based game development
- **Slint GUI** - Modern user interface
- **Nom Parser** - Command parsing and DSL
- **Unsafe Programming** - Raw pointers and memory management

## 📁 Project Structure

```
rust_game_platform/
├── Cargo.toml              # Project configuration
├── README.md               # This file
├── src/
│   ├── main.rs             # Main entry point
│   ├── lib.rs              # Library exports
│   ├── common/             # Common types and utilities
│   │   └── mod.rs
│   ├── error_system/       # Error handling
│   │   └── mod.rs
│   ├── entity_system/      # Entity macros and ECS
│   │   └── mod.rs
│   ├── lifetime_examples/  # Lifetime patterns
│   │   └── mod.rs
│   ├── tokio_core/         # Async programming
│   │   └── mod.rs
│   ├── web_backend/        # Axum web server
│   │   └── mod.rs
│   ├── yolo_vision/        # Image recognition
│   │   └── mod.rs
│   ├── chatbot/            # AI chatbot
│   │   └── mod.rs
│   ├── bevy_game/          # Game engine
│   │   └── mod.rs
│   ├── slint_gui/          # GUI interface
│   │   └── mod.rs
│   ├── parser/             # Nom parser
│   │   └── mod.rs
│   └── unsafe_examples/    # Unsafe Rust
│       └── mod.rs
├── templates/              # HTML templates
│   └── index.html
├── static/                 # Static assets
├── tests/                  # Integration tests
├── examples/               # Example code
└── docs/                   # Documentation
```

## 🚀 Quick Start

### Prerequisites

- Rust 1.70+ (latest stable recommended)
- Cargo

### Installation

```bash
# Clone the repository
git clone https://github.com/example/rust_game_platform.git
cd rust_game_platform

# Build the project
cargo build --release

# Run all demos
cargo run

# Run specific demo
cargo run -- demo
```

### Running the Server

```bash
# Start the web server
cargo run -- server --port 3000

# Or with debug logging
cargo run -- server --port 3000 --debug
```

Then visit: http://localhost:3000

## 📚 Module Documentation

### Error System

Custom error handling with `thiserror`:

```rust
use rust_game_platform::error_system::{GameError, GameResult};

fn risky_operation() -> GameResult<i32> {
    // Returns GameError on failure
    Err(GameError::game_logic("Invalid move", 2001))
}
```

### Entity System

Declarative macros for creating game entities:

```rust
use rust_game_platform::entity_system::*;

// Create entity with macro
let player = entity!("Player", pos: (100.0, 200.0), {
    Health { current: 100, max: 100 },
    Player { player_id: 1, score: 0 }
});

// Define component with macro
component! {
    Weapon {
        damage: i32 = 10,
        range: f32 = 100.0
    }
}
```

### Tokio Async

Task management and channel communication:

```rust
use rust_game_platform::tokio_core::*;

let task_manager = TaskManager::new();

task_manager.spawn("background_task", async {
    // Async work here
}).await;

let (bus, receiver) = MessageBus::new();
bus.broadcast(GameMessage::System { 
    message: "Game started".to_string() 
})?;
```

### Web Backend

Axum-based REST API:

```rust
use rust_game_platform::web_backend::*;

let config = GameConfig::default();
let state = AppState::new(config);

start_server(state, 3000).await?;
```

### YOLO Vision

Object detection with Candle ML:

```rust
use rust_game_platform::yolo_vision::*;

let config = YoloConfig::default();
let detector = YoloDetector::new(config)?;

let image = load_image("scene.jpg")?;
let detections = detector.detect(&image)?;

for det in detections {
    println!("{} at ({}, {})", det.class, det.center.x, det.center.y);
}
```

### Chatbot

AI assistant with context awareness:

```rust
use rust_game_platform::chatbot::*;

let manager = ChatbotManager::new();
manager.register("local", Box::new(LocalChatbot::new())).await;

let response = manager.chat("user1", "hello", Some("local")).await?;
println!("Bot: {}", response);
```

### Parser

Command parsing with Nom:

```rust
use rust_game_platform::parser::*;

let cmd = parse_game_command("move north 10")?;
match cmd {
    GameCommand::Move { direction, distance } => {
        println!("Moving {:?} by {:?}", direction, distance);
    }
    _ => {}
}
```

## 🎮 Game Commands

The platform supports various in-game commands:

| Command | Description | Example |
|---------|-------------|---------|
| `move <direction>` | Move in a direction | `move north 10` |
| `jump` | Jump | `jump` |
| `attack [target]` | Attack a target | `attack goblin` |
| `interact <object>` | Interact with object | `interact door` |
| `use <item>` | Use an item | `use potion` |
| `equip <item>` | Equip an item | `equip sword` |
| `cast <spell>` | Cast a spell | `cast fireball on enemy` |
| `talk <npc>` | Talk to NPC | `talk merchant` |
| `inventory` | Open inventory | `inv` |
| `stats` | Check stats | `stats` |
| `/w <player> <msg>` | Whisper | `/w friend Hello!` |
| `help [topic]` | Get help | `help commands` |

## 🔌 API Endpoints

### Health
- `GET /health` - Health check

### Users
- `GET /api/users` - List users
- `POST /api/users` - Create user
- `GET /api/users/:id` - Get user
- `PUT /api/users/:id` - Update user
- `DELETE /api/users/:id` - Delete user

### Games
- `GET /api/games` - List games
- `POST /api/games` - Create game
- `GET /api/games/:id` - Get game
- `POST /api/games/:id/join` - Join game
- `POST /api/games/:id/leave` - Leave game

### Chat
- `POST /api/chat` - Send message
- `GET /api/chat/history` - Get history

### WebSocket
- `WS /ws` - Real-time connection

## 🧪 Testing

```bash
# Run all tests
cargo test

# Run specific module tests
cargo test error_system
cargo test entity_system
cargo test parser

# Run with output
cargo test -- --nocapture
```

## 📊 Benchmarks

```bash
# Run benchmarks
cargo bench
```

## 🔧 Configuration

Create a `.env` file:

```env
# Server
SERVER_HOST=0.0.0.0
SERVER_PORT=3000

# Database
DATABASE_URL=postgres://user:pass@localhost/game_platform

# External APIs
KIMI_API_KEY=your_api_key_here
OPENAI_API_KEY=your_api_key_here

# Game
GAME_TICK_RATE=60
MAX_PLAYERS=100
```

## 🛠️ Development

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Check without building
cargo check
```

### Code Quality

```bash
# Format code
cargo fmt

# Run clippy
cargo clippy -- -D warnings

# Generate documentation
cargo doc --open
```

## 📖 Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Rust Game Platform                        │
├─────────────────────────────────────────────────────────────┤
│  Web Layer (Axum)                                           │
│  ├── REST API                                               │
│  ├── WebSocket                                              │
│  └── Static Files                                           │
├─────────────────────────────────────────────────────────────┤
│  Game Layer (Bevy + Custom ECS)                             │
│  ├── Entity System                                          │
│  ├── Physics                                                │
│  └── Rendering                                              │
├─────────────────────────────────────────────────────────────┤
│  AI Layer                                                   │
│  ├── Chatbot (Kimi/OpenAI)                                  │
│  └── YOLO Vision (Candle)                                   │
├─────────────────────────────────────────────────────────────┤
│  Async Layer (Tokio)                                        │
│  ├── Task Management                                        │
│  ├── Channels                                               │
│  └── Networking                                             │
├─────────────────────────────────────────────────────────────┤
│  Core Utilities                                             │
│  ├── Error Handling                                         │
│  ├── Parser (Nom)                                           │
│  └── Unsafe Primitives                                      │
└─────────────────────────────────────────────────────────────┘
```

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## 📄 License

This project is licensed under the MIT License - see LICENSE file for details.

## 🙏 Acknowledgments

- [Tokio](https://tokio.rs/) - Async runtime
- [Axum](https://github.com/tokio-rs/axum) - Web framework
- [Bevy](https://bevyengine.org/) - Game engine
- [Candle](https://github.com/huggingface/candle) - ML framework
- [Slint](https://slint.dev/) - GUI framework
- [Nom](https://github.com/Geal/nom) - Parser library

## 📞 Support

For questions and support:
- Open an issue on GitHub
- Join our Discord community
- Email: support@rustgameplatform.com

---

Built with ❤️ in Rust
# rust_game
