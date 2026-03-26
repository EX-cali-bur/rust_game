//! Basic Game Example
//! 
//! This example demonstrates how to use the entity system and game components
//! to create a simple game.

use rust_game_platform::entity_system::*;
use rust_game_platform::common::Position2D;

fn main() {
    println!("Basic Game Example");
    println!("==================\n");
    
    // Create a game world
    let mut world = World::new();
    
    // Create a player entity using the macro
    let player = entity!("Hero", pos: (0.0, 0.0), {
        Health { current: 100, max: 100 },
        Player { player_id: 1, score: 0 },
        Velocity::default(),
        Transform::default()
    });
    
    let player_id = world.add_entity(player);
    println!("Created player entity: {:?}", player_id);
    
    // Create some enemies
    for i in 0..3 {
        let enemy = entity!(
            &format!("Enemy{}", i + 1),
            pos: (100.0 + i as f32 * 50.0, 200.0),
            {
                Health { current: 50, max: 50 },
                Enemy {
                    enemy_type: "Goblin".to_string(),
                    damage: 5,
                    speed: 30.0,
                },
                Velocity::default()
            }
        );
        
        let enemy_id = world.add_entity(enemy);
        println!("Created enemy entity: {:?}", enemy_id);
    }
    
    // Add systems
    world.add_system(Box::new(MovementSystem));
    world.add_system(Box::new(HealthSystem));
    
    // Simulate game loop
    println!("\nSimulating game loop...\n");
    
    let dt = 1.0 / 60.0; // 60 FPS
    
    for frame in 0..10 {
        println!("Frame {}", frame + 1);
        
        // Update player velocity (simulate input)
        if let Some(player) = world.get_entity_mut(player_id) {
            if let Some(velocity) = player.get_component_mut::<Velocity>() {
                velocity.vx = 10.0;
                velocity.vy = 5.0;
            }
        }
        
        // Update world
        world.update(dt);
        
        // Print entity positions
        for (id, entity) in world.entities() {
            println!("  {} at ({:.1}, {:.1})", 
                entity.name, 
                entity.position.x, 
                entity.position.y
            );
        }
    }
    
    println!("\nGame simulation complete!");
    println!("Total entities: {}", world.entities().len());
}
