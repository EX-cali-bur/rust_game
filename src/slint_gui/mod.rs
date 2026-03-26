//! Slint GUI Module
//! 
//! This module demonstrates:
//! - Slint UI framework integration
//! - Chatbot UI
//! - YOLO detection visualization
//! - Game control interface

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::sync::{Arc, Mutex};
use std::rc::Rc;

use crate::chatbot::{ChatMessage, Conversation, GameContext};
use crate::yolo_vision::{DetectedObject, BoundingBox};
use crate::common::Position2D;

// Slint UI definition
slint::slint! {
    // Chatbot UI
    export component ChatbotWindow inherits Window {
        in property <[ChatMessage]> messages: [];
        in property <string> status: "Ready";
        
        callback send_message(string);
        
        width: 400px;
        height: 600px;
        title: "Game Chatbot";
        
        VerticalLayout {
            padding: 10px;
            spacing: 10px;
            
            // Status bar
            Rectangle {
                height: 30px;
                background: #333;
                Text {
                    text: status;
                    color: #0f0;
                    horizontal-alignment: center;
                }
            }
            
            // Messages area
            ScrollView {
                height: 500px;
                
                VerticalLayout {
                    spacing: 5px;
                    
                    for message in messages: Rectangle {
                        height: 40px;
                        background: message.role == "user" ? #1a1a2e : #16213e;
                        
                        HorizontalLayout {
                            padding: 5px;
                            spacing: 5px;
                            
                            Text {
                                text: message.role + ":";
                                color: message.role == "user" ? #e94560 : #0f3460;
                                font-weight: 700;
                            }
                            
                            Text {
                                text: message.content;
                                color: #fff;
                                wrap: word-wrap;
                            }
                        }
                    }
                }
            }
            
            // Input area
            HorizontalLayout {
                spacing: 5px;
                
                input := LineEdit {
                    height: 40px;
                    placeholder-text: "Type your message...";
                }
                
                Button {
                    text: "Send";
                    clicked => {
                        send_message(input.text);
                        input.text = "";
                    }
                }
            }
        }
    }
    
    // Chat message structure
    struct ChatMessage {
        role: string,
        content: string,
    }
    
    // YOLO Detection UI
    export component YoloWindow inherits Window {
        in property <[Detection]> detections: [];
        in property <image> camera-feed;
        in property <string> fps: "0";
        
        callback toggle_detection();
        
        width: 800px;
        height: 600px;
        title: "YOLO Object Detection";
        
        VerticalLayout {
            padding: 10px;
            spacing: 10px;
            
            // Toolbar
            HorizontalLayout {
                spacing: 10px;
                
                Button {
                    text: "Toggle Detection";
                    clicked => { toggle_detection(); }
                }
                
                Text {
                    text: "FPS: " + fps;
                    color: #0f0;
                }
            }
            
            // Camera feed with overlays
            Rectangle {
                height: 450px;
                background: #000;
                
                Image {
                    source: camera-feed;
                    width: 100%;
                    height: 100%;
                }
                
                // Detection overlays
                for detection in detections: Rectangle {
                    x: detection.bbox.x * parent.width;
                    y: detection.bbox.y * parent.height;
                    width: detection.bbox.width * parent.width;
                    height: detection.bbox.height * parent.height;
                    
                    border-width: 2px;
                    border-color: #0f0;
                    
                    Text {
                        text: detection.class + " (" + detection.confidence + "%)";
                        color: #0f0;
                        font-size: 12px;
                    }
                }
            }
            
            // Detection list
            ScrollView {
                height: 100px;
                
                VerticalLayout {
                    spacing: 2px;
                    
                    for detection in detections: Rectangle {
                        height: 25px;
                        background: #1a1a2e;
                        
                        HorizontalLayout {
                            padding: 5px;
                            spacing: 10px;
                            
                            Text {
                                text: detection.class;
                                color: #fff;
                                width: 100px;
                            }
                            
                            Text {
                                text: detection.confidence + "%";
                                color: #0f0;
                            }
                        }
                    }
                }
            }
        }
    }
    
    // Detection structure
    struct Detection {
        class: string,
        confidence: string,
        bbox: BoundingBox,
    }
    
    struct BoundingBox {
        x: float,
        y: float,
        width: float,
        height: float,
    }
    
    // Game Control UI
    export component GameControlWindow inherits Window {
        in property <string> game-status: "Stopped";
        in property <int> score: 0;
        in property <int> health: 100;
        in property <int> max-health: 100;
        
        callback start_game();
        callback pause_game();
        callback stop_game();
        callback send_command(string);
        
        width: 600px;
        height: 400px;
        title: "Game Control";
        
        VerticalLayout {
            padding: 20px;
            spacing: 15px;
            
            // Status bar
            Rectangle {
                height: 50px;
                background: #1a1a2e;
                border-radius: 5px;
                
                HorizontalLayout {
                    padding: 10px;
                    spacing: 20px;
                    
                    Text {
                        text: "Status: " + game-status;
                        color: game-status == "Playing" ? #0f0 : #ff0;
                    }
                    
                    Text {
                        text: "Score: " + score;
                        color: #0f0;
                    }
                    
                    Text {
                        text: "Health: " + health + "/" + max-health;
                        color: health > 50 ? #0f0 : #f00;
                    }
                }
            }
            
            // Control buttons
            HorizontalLayout {
                spacing: 10px;
                
                Button {
                    text: "Start";
                    clicked => { start_game(); }
                }
                
                Button {
                    text: "Pause";
                    clicked => { pause_game(); }
                }
                
                Button {
                    text: "Stop";
                    clicked => { stop_game(); }
                }
            }
            
            // Quick commands
            GridLayout {
                spacing: 5px;
                
                Row {
                    Button {
                        text: "Move Up";
                        clicked => { send_command("move up"); }
                    }
                    Button {
                        text: "Move Down";
                        clicked => { send_command("move down"); }
                    }
                }
                
                Row {
                    Button {
                        text: "Move Left";
                        clicked => { send_command("move left"); }
                    }
                    Button {
                        text: "Move Right";
                        clicked => { send_command("move right"); }
                    }
                }
                
                Row {
                    Button {
                        text: "Attack";
                        clicked => { send_command("attack"); }
                    }
                    Button {
                        text: "Defend";
                        clicked => { send_command("defend"); }
                    }
                }
            }
            
            // Health bar
            Rectangle {
                height: 30px;
                background: #333;
                border-radius: 5px;
                
                Rectangle {
                    width: parent.width * (health / max-health);
                    height: 100%;
                    background: health > 50 ? #0f0 : #f00;
                    border-radius: 5px;
                }
                
                Text {
                    text: health + " HP";
                    color: #fff;
                    horizontal-alignment: center;
                }
            }
        }
    }
    
    // Main Dashboard
    export component MainDashboard inherits Window {
        in property <string> server-status: "Offline";
        in property <int> connected-players: 0;
        in property <int> active-games: 0;
        
        callback open_chatbot();
        callback open_yolo();
        callback open_game();
        callback open_settings();
        
        width: 900px;
        height: 600px;
        title: "Rust Game Platform Dashboard";
        
        VerticalLayout {
            padding: 20px;
            spacing: 20px;
            
            // Header
            Text {
                text: "Rust Game Platform";
                font-size: 32px;
                font-weight: 700;
                color: #e94560;
            }
            
            // Status cards
            HorizontalLayout {
                spacing: 15px;
                
                StatusCard {
                    title: "Server";
                    value: server-status;
                    color: server-status == "Online" ? #0f0 : #f00;
                }
                
                StatusCard {
                    title: "Players";
                    value: connected-players;
                    color: #0f0;
                }
                
                StatusCard {
                    title: "Games";
                    value: active-games;
                    color: #0f0;
                }
            }
            
            // Module buttons
            GridLayout {
                spacing: 15px;
                
                Row {
                    ModuleButton {
                        title: "Chatbot";
                        description: "AI-powered game assistant";
                        clicked => { open_chatbot(); }
                    }
                    
                    ModuleButton {
                        title: "YOLO Vision";
                        description: "Real-time object detection";
                        clicked => { open_yolo(); }
                    }
                }
                
                Row {
                    ModuleButton {
                        title: "Game";
                        description: "Launch game client";
                        clicked => { open_game(); }
                    }
                    
                    ModuleButton {
                        title: "Settings";
                        description: "Configure platform";
                        clicked => { open_settings(); }
                    }
                }
            }
        }
    }
    
    // Status card component
    component StatusCard inherits Rectangle {
        in property <string> title;
        in property <string> value;
        in property <color> color;
        
        width: 150px;
        height: 100px;
        background: #1a1a2e;
        border-radius: 10px;
        
        VerticalLayout {
            padding: 10px;
            spacing: 5px;
            
            Text {
                text: title;
                font-size: 14px;
                color: #888;
            }
            
            Text {
                text: value;
                font-size: 24px;
                font-weight: 700;
                color: root.color;
            }
        }
    }
    
    // Module button component
    component ModuleButton inherits Rectangle {
        in property <string> title;
        in property <string> description;
        
        callback clicked();
        
        height: 120px;
        background: touch-area.pressed ? #0f3460 : #16213e;
        border-radius: 10px;
        
        touch-area := TouchArea {
            clicked => { root.clicked(); }
        }
        
        VerticalLayout {
            padding: 15px;
            spacing: 5px;
            
            Text {
                text: title;
                font-size: 20px;
                font-weight: 700;
                color: #e94560;
            }
            
            Text {
                text: description;
                font-size: 14px;
                color: #888;
                wrap: word-wrap;
            }
        }
    }
}

/// Chatbot UI controller
pub struct ChatbotUI {
    window: slint::Weak<ChatbotWindow>,
    conversation: Arc<Mutex<Conversation>>,
}

impl ChatbotUI {
    /// Create a new chatbot UI
    pub fn new() -> Self {
        let conversation = Arc::new(Mutex::new(Conversation::new("slint_ui")));
        
        let window = ChatbotWindow::new().unwrap();
        
        // Set up message callback
        let conv_clone = conversation.clone();
        window.on_send_message(move |message: SharedString| {
            let msg = message.to_string();
            
            // Add user message
            if let Ok(mut conv) = conv_clone.lock() {
                conv.add_message(ChatMessage::user(&msg));
            }
            
            // Process message (would call chatbot here)
            // For demo, just echo back
            if let Ok(mut conv) = conv_clone.lock() {
                conv.add_message(ChatMessage::assistant(&format!("Echo: {}", msg)));
            }
        });
        
        Self {
            window: window.as_weak(),
            conversation,
        }
    }
    
    /// Run the UI
    pub fn run(&self) {
        if let Some(window) = self.window.upgrade() {
            window.run().unwrap();
        }
    }
    
    /// Update messages display
    pub fn update_messages(&self) {
        if let Some(window) = self.window.upgrade() {
            if let Ok(conv) = self.conversation.lock() {
                let messages: Vec<slint::ChatMessage> = conv
                    .messages()
                    .iter()
                    .map(|m| slint::ChatMessage {
                        role: m.role.clone().into(),
                        content: m.content.clone().into(),
                    })
                    .collect();
                
                let model = Rc::new(VecModel::from(messages));
                window.set_messages(ModelRc::from(model));
            }
        }
    }
    
    /// Set status
    pub fn set_status(&self, status: impl Into<SharedString>) {
        if let Some(window) = self.window.upgrade() {
            window.set_status(status.into());
        }
    }
}

/// YOLO UI controller
pub struct YoloUI {
    window: slint::Weak<YoloWindow>,
    detections: Arc<Mutex<Vec<DetectedObject>>>,
    detection_enabled: Arc<Mutex<bool>>,
}

impl YoloUI {
    /// Create a new YOLO UI
    pub fn new() -> Self {
        let detections = Arc::new(Mutex::new(Vec::new()));
        let detection_enabled = Arc::new(Mutex::new(false));
        
        let window = YoloWindow::new().unwrap();
        
        // Set up toggle callback
        let enabled_clone = detection_enabled.clone();
        window.on_toggle_detection(move || {
            if let Ok(mut enabled) = enabled_clone.lock() {
                *enabled = !*enabled;
            }
        });
        
        Self {
            window: window.as_weak(),
            detections,
            detection_enabled,
        }
    }
    
    /// Run the UI
    pub fn run(&self) {
        if let Some(window) = self.window.upgrade() {
            window.run().unwrap();
        }
    }
    
    /// Update detections display
    pub fn update_detections(&self, new_detections: Vec<DetectedObject>) {
        if let Ok(mut detections) = self.detections.lock() {
            *detections = new_detections;
        }
        
        if let Some(window) = self.window.upgrade() {
            if let Ok(detections) = self.detections.lock() {
                let slint_detections: Vec<slint::Detection> = detections
                    .iter()
                    .map(|d| slint::Detection {
                        class: d.class.clone().into(),
                        confidence: format!("{:.1}", d.confidence * 100.0).into(),
                        bbox: slint::BoundingBox {
                            x: d.bbox.x as f32,
                            y: d.bbox.y as f32,
                            width: d.bbox.width as f32,
                            height: d.bbox.height as f32,
                        },
                    })
                    .collect();
                
                let model = Rc::new(VecModel::from(slint_detections));
                window.set_detections(ModelRc::from(model));
            }
        }
    }
    
    /// Set FPS
    pub fn set_fps(&self, fps: u32) {
        if let Some(window) = self.window.upgrade() {
            window.set_fps(fps.to_string().into());
        }
    }
    
    /// Check if detection is enabled
    pub fn is_detection_enabled(&self) -> bool {
        self.detection_enabled
            .lock()
            .map(|e| *e)
            .unwrap_or(false)
    }
}

/// Game Control UI controller
pub struct GameControlUI {
    window: slint::Weak<GameControlWindow>,
    command_callback: Arc<Mutex<Option<Box<dyn Fn(&str) + Send>>>>,
}

impl GameControlUI {
    /// Create a new game control UI
    pub fn new() -> Self {
        let command_callback: Arc<Mutex<Option<Box<dyn Fn(&str) + Send>>>> = 
            Arc::new(Mutex::new(None));
        
        let window = GameControlWindow::new().unwrap();
        
        // Set up callbacks
        window.on_start_game(|| {
            println!("Game started!");
        });
        
        window.on_pause_game(|| {
            println!("Game paused!");
        });
        
        window.on_stop_game(|| {
            println!("Game stopped!");
        });
        
        let callback_clone = command_callback.clone();
        window.on_send_command(move |cmd: SharedString| {
            let cmd_str = cmd.to_string();
            if let Ok(callback) = callback_clone.lock() {
                if let Some(ref cb) = *callback {
                    cb(&cmd_str);
                }
            }
        });
        
        Self {
            window: window.as_weak(),
            command_callback,
        }
    }
    
    /// Set command callback
    pub fn on_command<F>(&self, callback: F)
    where
        F: Fn(&str) + Send + 'static,
    {
        if let Ok(mut cb) = self.command_callback.lock() {
            *cb = Some(Box::new(callback));
        }
    }
    
    /// Run the UI
    pub fn run(&self) {
        if let Some(window) = self.window.upgrade() {
            window.run().unwrap();
        }
    }
    
    /// Update game status
    pub fn set_game_status(&self, status: impl Into<SharedString>) {
        if let Some(window) = self.window.upgrade() {
            window.set_game_status(status.into());
        }
    }
    
    /// Update score
    pub fn set_score(&self, score: i32) {
        if let Some(window) = self.window.upgrade() {
            window.set_score(score);
        }
    }
    
    /// Update health
    pub fn set_health(&self, health: i32, max_health: i32) {
        if let Some(window) = self.window.upgrade() {
            window.set_health(health);
            window.set_max_health(max_health);
        }
    }
}

/// Main Dashboard controller
pub struct MainDashboard {
    window: slint::Weak<MainDashboard>,
}

impl MainDashboard {
    /// Create a new main dashboard
    pub fn new() -> Self {
        let window = MainDashboard::new().unwrap();
        
        // Set up callbacks
        window.on_open_chatbot(|| {
            println!("Opening chatbot...");
            // Would open chatbot window
        });
        
        window.on_open_yolo(|| {
            println!("Opening YOLO...");
            // Would open YOLO window
        });
        
        window.on_open_game(|| {
            println!("Opening game...");
            // Would open game window
        });
        
        window.on_open_settings(|| {
            println!("Opening settings...");
            // Would open settings window
        });
        
        Self {
            window: window.as_weak(),
        }
    }
    
    /// Run the UI
    pub fn run(&self) {
        if let Some(window) = self.window.upgrade() {
            window.run().unwrap();
        }
    }
    
    /// Update server status
    pub fn set_server_status(&self, status: impl Into<SharedString>) {
        if let Some(window) = self.window.upgrade() {
            window.set_server_status(status.into());
        }
    }
    
    /// Update connected players
    pub fn set_connected_players(&self, count: i32) {
        if let Some(window) = self.window.upgrade() {
            window.set_connected_players(count);
        }
    }
    
    /// Update active games
    pub fn set_active_games(&self, count: i32) {
        if let Some(window) = self.window.upgrade() {
            window.set_active_games(count);
        }
    }
}

/// UI Manager for coordinating multiple windows
pub struct UIManager {
    chatbot: Option<ChatbotUI>,
    yolo: Option<YoloUI>,
    game_control: Option<GameControlUI>,
    dashboard: Option<MainDashboard>,
}

impl UIManager {
    /// Create a new UI manager
    pub fn new() -> Self {
        Self {
            chatbot: None,
            yolo: None,
            game_control: None,
            dashboard: None,
        }
    }
    
    /// Initialize all UIs
    pub fn init(&mut self) {
        self.chatbot = Some(ChatbotUI::new());
        self.yolo = Some(YoloUI::new());
        self.game_control = Some(GameControlUI::new());
        self.dashboard = Some(MainDashboard::new());
    }
    
    /// Run the dashboard (main window)
    pub fn run_dashboard(&self) {
        if let Some(ref dashboard) = self.dashboard {
            dashboard.run();
        }
    }
    
    /// Get chatbot UI
    pub fn chatbot(&self) -> Option<&ChatbotUI> {
        self.chatbot.as_ref()
    }
    
    /// Get YOLO UI
    pub fn yolo(&self) -> Option<&YoloUI> {
        self.yolo.as_ref()
    }
    
    /// Get game control UI
    pub fn game_control(&self) -> Option<&GameControlUI> {
        self.game_control.as_ref()
    }
    
    /// Get dashboard
    pub fn dashboard(&self) -> Option<&MainDashboard> {
        self.dashboard.as_ref()
    }
}

impl Default for UIManager {
    fn default() -> Self {
        Self::new()
    }
}
