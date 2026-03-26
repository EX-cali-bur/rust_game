//! Integration Tests for Rust Game Platform

use rust_game_platform::{
    error_system::{GameError, GameResult},
    entity_system::*,
    parser::{parse_game_command, GameCommand, Direction},
    common::{Position2D, GameConfig},
};

#[test]
fn test_error_creation() {
    let err = GameError::game_logic("Test error", 1001);
    assert_eq!(err.code(), 1001);
    assert!(err.to_string().contains("Test error"));
}

#[test]
fn test_entity_creation() {
    let mut world = World::new();
    
    let entity = Entity::new("TestEntity");
    let id = world.add_entity(entity);
    
    assert!(world.get_entity(id).is_some());
    assert_eq!(world.entities().len(), 1);
}

#[test]
fn test_component_add_remove() {
    let mut entity = Entity::new("Test");
    
    entity.add_component(Health { current: 100, max: 100 });
    assert!(entity.has_component::<Health>());
    
    entity.remove_component::<Health>();
    assert!(!entity.has_component::<Health>());
}

#[test]
fn test_parse_move_command() {
    let cmd = parse_game_command("move north 10").unwrap();
    
    match cmd {
        GameCommand::Move { direction, distance } => {
            assert_eq!(direction, Direction::North);
            assert_eq!(distance, Some(10));
        }
        _ => panic!("Expected Move command"),
    }
}

#[test]
fn test_parse_attack_command() {
    let cmd = parse_game_command("attack goblin").unwrap();
    
    match cmd {
        GameCommand::Attack { target } => {
            assert_eq!(target, Some("goblin".to_string()));
        }
        _ => panic!("Expected Attack command"),
    }
}

#[test]
fn test_parse_inventory_command() {
    let cmd = parse_game_command("inventory").unwrap();
    assert!(matches!(cmd, GameCommand::Inventory));
}

#[test]
fn test_parse_invalid_command() {
    let result = parse_game_command("invalidcommand");
    assert!(result.is_err());
}

#[test]
fn test_position2d_distance() {
    let p1 = Position2D::new(0.0, 0.0);
    let p2 = Position2D::new(3.0, 4.0);
    
    assert_eq!(p1.distance(&p2), 5.0);
}

#[test]
fn test_game_config_default() {
    let config = GameConfig::default();
    
    assert_eq!(config.width, 1280);
    assert_eq!(config.height, 720);
    assert_eq!(config.target_fps, 60);
    assert!(config.vsync);
}

#[test]
fn test_entity_macro() {
    let entity = entity!("Player", pos: (100.0, 200.0), {
        Health { current: 100, max: 100 },
        Player { player_id: 1, score: 0 }
    });
    
    assert_eq!(entity.name, "Player");
    assert!(entity.has_component::<Health>());
    assert!(entity.has_component::<Player>());
}

#[test]
fn test_world_systems() {
    let mut world = World::new();
    
    // Add systems
    world.add_system(Box::new(MovementSystem));
    world.add_system(Box::new(HealthSystem));
    
    // Create entity
    let mut entity = Entity::new("Test");
    entity.add_component(Health { current: 100, max: 100 });
    entity.add_component(Velocity::default());
    
    world.add_entity(entity);
    
    // Update world
    world.update(0.016);
    
    assert_eq!(world.entities().len(), 1);
}

#[test]
fn test_entity_relationships() {
    let mut world = World::new();
    
    let parent = Entity::new("Parent");
    let child = Entity::new("Child");
    
    let parent_id = world.add_entity(parent);
    let child_id = world.add_entity(child);
    
    world.set_parent(child_id, parent_id);
    
    let children = world.get_children(parent_id).unwrap();
    assert!(children.contains(&child_id));
}

#[tokio::test]
async fn test_async_operations() {
    use rust_game_platform::tokio_core::*;
    
    let task_manager = TaskManager::new();
    
    let task_name = task_manager.spawn("test_task", async {
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    }).await;
    
    assert!(task_manager.has_task(&task_name).await);
    
    // Wait for task
    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
}

#[tokio::test]
async fn test_message_bus() {
    use rust_game_platform::tokio_core::*;
    
    let (bus, mut receiver) = MessageBus::new();
    
    bus.broadcast(GameMessage::System {
        message: "Test".to_string(),
    }).unwrap();
    
    let msg = receiver.recv_broadcast().await.unwrap();
    assert!(matches!(msg, GameMessage::System { .. }));
}
