//! Tokio Async Programming Core
//! 
//! This module demonstrates:
//! - Async/await patterns
//! - Task spawning and management
//! - Channels for inter-task communication
//! - TCP networking with Frame codec
//! - Time-based operations

use tokio::{
    sync::{mpsc, oneshot, broadcast, watch},
    task::JoinHandle,
    time::{self, Duration, Instant, Interval},
};
use futures::{SinkExt, StreamExt};
use bytes::Bytes;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Message types for the game platform
#[derive(Debug, Clone)]
pub enum GameMessage {
    /// Player joined
    PlayerJoined { player_id: String, name: String },
    /// Player left
    PlayerLeft { player_id: String },
    /// Game state update
    StateUpdate { game_id: String, state: String },
    /// Chat message
    Chat { from: String, message: String },
    /// System notification
    System { message: String },
}

/// Task manager for handling async tasks
pub struct TaskManager {
    tasks: Arc<RwLock<HashMap<String, JoinHandle<()>>>>,
}

impl TaskManager {
    /// Create a new task manager
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Spawn a named task
    pub async fn spawn<F>(&self, name: impl Into<String>, future: F) -> String
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        let name = name.into();
        let handle = tokio::spawn(future);
        
        let mut tasks = self.tasks.write().await;
        tasks.insert(name.clone(), handle);
        
        name
    }
    
    /// Cancel a task by name
    pub async fn cancel(&self, name: &str) -> bool {
        let mut tasks = self.tasks.write().await;
        
        if let Some(handle) = tasks.remove(name) {
            handle.abort();
            true
        } else {
            false
        }
    }
    
    /// Cancel all tasks
    pub async fn cancel_all(&self) {
        let mut tasks = self.tasks.write().await;
        
        for (name, handle) in tasks.drain() {
            handle.abort();
            tracing::info!("Cancelled task: {}", name);
        }
    }
    
    /// Check if a task exists
    pub async fn has_task(&self, name: &str) -> bool {
        let tasks = self.tasks.read().await;
        tasks.contains_key(name)
    }
    
    /// Get number of running tasks
    pub async fn task_count(&self) -> usize {
        let tasks = self.tasks.read().await;
        tasks.len()
    }
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Channel-based message bus for the game platform
pub struct MessageBus {
    /// Broadcast channel for game events
    broadcast_tx: broadcast::Sender<GameMessage>,
    /// MPSC channel for commands
    command_tx: mpsc::Sender<Command>,
    /// Watch channel for state updates
    state_tx: watch::Sender<String>,
}

/// Command types
#[derive(Debug)]
pub enum Command {
    /// Start a game
    StartGame { game_id: String },
    /// End a game
    EndGame { game_id: String },
    /// Send chat message
    SendChat { from: String, message: String },
    /// Shutdown
    Shutdown,
}

impl MessageBus {
    /// Create a new message bus
    pub fn new() -> (Self, MessageBusReceiver) {
        let (broadcast_tx, broadcast_rx) = broadcast::channel(100);
        let (command_tx, command_rx) = mpsc::channel(100);
        let (state_tx, state_rx) = watch::channel("{}".to_string());
        
        let bus = Self {
            broadcast_tx,
            command_tx,
            state_tx,
        };
        
        let receiver = MessageBusReceiver {
            broadcast_rx,
            command_rx,
            state_rx,
        };
        
        (bus, receiver)
    }
    
    /// Broadcast a message
    pub fn broadcast(&self, message: GameMessage) -> Result<(), broadcast::error::SendError<GameMessage>> {
        self.broadcast_tx.send(message)
    }
    
    /// Send a command
    pub async fn send_command(&self, command: Command) -> Result<(), mpsc::error::SendError<Command>> {
        self.command_tx.send(command).await
    }
    
    /// Update state
    pub fn update_state(&self, state: String) -> Result<(), watch::error::SendError<String>> {
        self.state_tx.send(state)
    }
    
    /// Subscribe to broadcast messages
    pub fn subscribe(&self) -> broadcast::Receiver<GameMessage> {
        self.broadcast_tx.subscribe()
    }
    
    /// Get state receiver
    pub fn state_receiver(&self) -> watch::Receiver<String> {
        self.state_tx.subscribe()
    }
}

impl Default for MessageBus {
    fn default() -> Self {
        Self::new().0
    }
}

/// Receiver side of the message bus
pub struct MessageBusReceiver {
    broadcast_rx: broadcast::Receiver<GameMessage>,
    command_rx: mpsc::Receiver<Command>,
    state_rx: watch::Receiver<String>,
}

impl MessageBusReceiver {
    /// Receive next broadcast message
    pub async fn recv_broadcast(&mut self) -> Result<GameMessage, broadcast::error::RecvError> {
        self.broadcast_rx.recv().await
    }
    
    /// Receive next command
    pub async fn recv_command(&mut self) -> Option<Command> {
        self.command_rx.recv().await
    }
    
    /// Get state reference
    pub fn state(&self) -> &String {
        &*self.state_rx.borrow()
    }
    
    /// Wait for state change
    pub async fn wait_state_change(&mut self) -> Result<(), watch::error::RecvError> {
        self.state_rx.changed().await
    }
}

/// Timer utilities
pub struct GameTimer {
    interval: Interval,
}

impl GameTimer {
    /// Create a new timer with specified interval
    pub fn new(duration: Duration) -> Self {
        Self {
            interval: time::interval(duration),
        }
    }
    
    /// Wait for next tick
    pub async fn tick(&mut self) -> Instant {
        self.interval.tick().await
    }
}

/// Async function to run a periodic task
pub async fn run_periodic<F, Fut>(duration: Duration, mut f: F) -> JoinHandle<()>
where
    F: FnMut() -> Fut + Send + 'static,
    Fut: std::future::Future<Output = ()> + Send,
{
    tokio::spawn(async move {
        let mut interval = time::interval(duration);
        
        loop {
            interval.tick().await;
            f().await;
        }
    })
}

/// Concurrent task runner
pub struct ConcurrentRunner {
    handles: Vec<JoinHandle<()>>,
}

impl ConcurrentRunner {
    /// Create a new concurrent runner
    pub fn new() -> Self {
        Self { handles: Vec::new() }
    }
    
    /// Add a task
    pub fn add<F>(&mut self, future: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        self.handles.push(tokio::spawn(future));
    }
    
    /// Wait for all tasks to complete
    pub async fn wait_all(mut self) {
        for handle in self.handles {
            let _ = handle.await;
        }
    }
    
    /// Wait for first task to complete and cancel others
    pub async fn race(mut self) -> Option<JoinHandle<()>> {
        let (completed, _, remaining) = futures::future::select_all(self.handles).await;
        
        // Cancel remaining tasks
        for handle in remaining {
            handle.abort();
        }
        
        Some(completed)
    }
}

impl Default for ConcurrentRunner {
    fn default() -> Self {
        Self::new()
    }
}

/// Request-Response pattern using oneshot channels
pub struct RequestHandler<T, R> {
    tx: mpsc::Sender<(T, oneshot::Sender<R>)>,
}

impl<T: Send + 'static, R: Send + 'static> RequestHandler<T, R> {
    /// Create a new request handler
    pub fn new<F, Fut>(mut handler: F) -> Self
    where
        F: FnMut(T) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = R> + Send,
    {
        let (tx, mut rx) = mpsc::channel::<(T, oneshot::Sender<R>)>(100);
        
        tokio::spawn(async move {
            while let Some((request, response_tx)) = rx.recv().await {
                let response = handler(request).await;
                let _ = response_tx.send(response);
            }
        });
        
        Self { tx }
    }
    
    /// Send a request and wait for response
    pub async fn request(&self, request: T) -> Result<R, mpsc::error::SendError<(T, oneshot::Sender<R>)>> {
        let (response_tx, response_rx) = oneshot::channel();
        
        self.tx.send((request, response_tx)).await?;
        
        response_rx.await.map_err(|_| {
            mpsc::error::SendError((request, oneshot::channel().0))
        })
    }
}

/// Example: Async data loader
pub struct DataLoader {
    cache: Arc<RwLock<HashMap<String, Bytes>>>,
}

impl DataLoader {
    /// Create a new data loader
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Load data (with caching)
    pub async fn load(&self, key: impl Into<String>) -> Option<Bytes> {
        let key = key.into();
        
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(data) = cache.get(&key) {
                return Some(data.clone());
            }
        }
        
        // Simulate async loading
        tokio::time::sleep(Duration::from_millis(100)).await;
        
        let data = Bytes::from(format!("Data for {}", key));
        
        // Store in cache
        {
            let mut cache = self.cache.write().await;
            cache.insert(key.clone(), data.clone());
        }
        
        Some(data)
    }
    
    /// Clear cache
    pub async fn clear_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
    }
}

impl Default for DataLoader {
    fn default() -> Self {
        Self::new()
    }
}

/// Semaphore-based rate limiter
pub struct RateLimiter {
    semaphore: Arc<tokio::sync::Semaphore>,
}

impl RateLimiter {
    /// Create a new rate limiter
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            semaphore: Arc::new(tokio::sync::Semaphore::new(max_concurrent)),
        }
    }
    
    /// Acquire a permit
    pub async fn acquire(&self) -> tokio::sync::SemaphorePermit<'_> {
        self.semaphore.acquire().await.unwrap()
    }
}

/// Example async functions demonstrating patterns

/// Process multiple items concurrently with limit
pub async fn process_concurrent<T, F, Fut>(
    items: Vec<T>,
    limit: usize,
    processor: F,
) -> Vec<Fut::Output>
where
    F: Fn(T) -> Fut + Send + Clone + 'static,
    Fut: std::future::Future + Send,
    T: Send + 'static,
    Fut::Output: Send,
{
    let semaphore = Arc::new(tokio::sync::Semaphore::new(limit));
    let processor = Arc::new(processor);
    
    let handles: Vec<_> = items
        .into_iter()
        .map(|item| {
            let semaphore = semaphore.clone();
            let processor = processor.clone();
            
            tokio::spawn(async move {
                let _permit = semaphore.acquire().await.unwrap();
                processor(item).await
            })
        })
        .collect();
    
    let mut results = Vec::new();
    for handle in handles {
        if let Ok(result) = handle.await {
            results.push(result);
        }
    }
    
    results
}

/// Timeout wrapper
pub async fn with_timeout<T>(
    duration: Duration,
    future: impl std::future::Future<Output = T>,
) -> Result<T, tokio::time::error::Elapsed> {
    tokio::time::timeout(duration, future).await
}

/// Retry mechanism
pub async fn retry<T, E, F, Fut>(
    max_attempts: u32,
    delay: Duration,
    f: F,
) -> Result<T, E>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = Result<T, E>>,
    E: std::fmt::Debug,
{
    let mut attempts = 0;
    
    loop {
        match f().await {
            Ok(result) => return Ok(result),
            Err(e) => {
                attempts += 1;
                if attempts >= max_attempts {
                    return Err(e);
                }
                tracing::warn!("Attempt {} failed: {:?}, retrying...", attempts, e);
                tokio::time::sleep(delay).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_task_manager() {
        let manager = TaskManager::new();
        
        let task_name = manager.spawn("test_task", async {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }).await;
        
        assert!(manager.has_task(&task_name).await);
        
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    #[tokio::test]
    async fn test_message_bus() {
        let (bus, mut receiver) = MessageBus::new();
        
        bus.broadcast(GameMessage::System {
            message: "Test".to_string(),
        }).unwrap();
        
        let msg = receiver.recv_broadcast().await.unwrap();
        match msg {
            GameMessage::System { message } => assert_eq!(message, "Test"),
            _ => panic!("Wrong message type"),
        }
    }

    #[tokio::test]
    async fn test_data_loader() {
        let loader = DataLoader::new();
        
        let data1 = loader.load("key1").await;
        assert!(data1.is_some());
        
        // Second load should be from cache
        let data2 = loader.load("key1").await;
        assert_eq!(data1, data2);
    }

    #[tokio::test]
    async fn test_retry() {
        let mut counter = 0;
        
        let result = retry(3, Duration::from_millis(10), || async {
            counter += 1;
            if counter < 3 {
                Err("not yet")
            } else {
                Ok("success")
            }
        }).await;
        
        assert_eq!(result.unwrap(), "success");
        assert_eq!(counter, 3);
    }
}
