//! Bevy Game Engine Integration
//! 
//! This module demonstrates:
//! - Bevy ECS (Entity Component System)
//! - Game state management
//! - Input handling
//! - Rendering
//! - Asset management

use bevy::prelude::*;
use bevy::sprite::SpriteBundle;
use bevy::input::keyboard::KeyCode;
use bevy::time::FixedTimestep;
use serde::{Deserialize, Serialize};

use crate::common::{Position2D, Color as GameColor};
use crate::entity_system::{Entity as GameEntity, World as GameWorld, Component};

/// Game state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    /// Loading assets
    Loading,
    /// Main menu
    Menu,
    /// Playing game
    Playing,
    /// Paused
    Paused,
    /// Game over
    GameOver,
}

impl Default for GameState {
    fn default() -> Self {
        Self::Loading
    }
}

/// Player component
#[derive(Component, Debug)]
pub struct Player {
    pub speed: f32,
    pub health: i32,
    pub max_health: i32,
    pub score: u32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            speed: 200.0,
            health: 100,
            max_health: 100,
            score: 0,
        }
    }
}

/// Enemy component
#[derive(Component, Debug)]
pub struct Enemy {
    pub enemy_type: EnemyType,
    pub health: i32,
    pub damage: i32,
    pub speed: f32,
}

/// Enemy types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyType {
    Goblin,
    Orc,
    Dragon,
}

/// Projectile component
#[derive(Component, Debug)]
pub struct Projectile {
    pub velocity: Vec2,
    pub damage: i32,
    pub lifetime: f32,
}

/// Animation component
#[derive(Component, Debug)]
pub struct Animation {
    pub frames: Vec<usize>,
    pub current_frame: usize,
    pub timer: Timer,
}

/// Health component
#[derive(Component, Debug)]
pub struct Health {
    pub current: i32,
    pub max: i32,
}

impl Health {
    /// Take damage
    pub fn take_damage(&mut self, damage: i32) {
        self.current = (self.current - damage).max(0);
    }
    
    /// Heal
    pub fn heal(&mut self, amount: i32) {
        self.current = (self.current + amount).min(self.max);
    }
    
    /// Check if dead
    pub fn is_dead(&self) -> bool {
        self.current <= 0
    }
}

/// Velocity component
#[derive(Component, Debug, Default)]
pub struct Velocity {
    pub value: Vec2,
}

/// Game resources

/// Player input resource
#[derive(Resource, Debug, Default)]
pub struct PlayerInput {
    pub movement: Vec2,
    pub fire: bool,
    pub fire_direction: Vec2,
}

/// Game score resource
#[derive(Resource, Debug, Default)]
pub struct GameScore {
    pub score: u32,
    pub high_score: u32,
}

/// Game configuration resource
#[derive(Resource, Debug, Clone)]
pub struct GameConfig {
    pub player_speed: f32,
    pub enemy_spawn_rate: f32,
    pub projectile_speed: f32,
    pub screen_bounds: Vec2,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            player_speed: 300.0,
            enemy_spawn_rate: 2.0,
            projectile_speed: 500.0,
            screen_bounds: Vec2::new(800.0, 600.0),
        }
    }
}

/// Plugin for the game
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // Add default plugins
            // .add_plugins(DefaultPlugins)
            
            // Insert resources
            .insert_resource(GameConfig::default())
            .insert_resource(PlayerInput::default())
            .insert_resource(GameScore::default())
            .insert_resource(ClearColor(Color::rgb(0.1, 0.1, 0.1)))
            
            // Add state
            .add_state::<GameState>()
            
            // Setup systems
            .add_systems(Startup, setup)
            
            // Update systems
            .add_systems(Update, (
                player_input,
                player_movement,
                enemy_movement,
                projectile_movement,
                collision_detection,
                health_system,
                score_system,
            ))
            
            // Fixed timestep systems
            .add_systems(
                FixedUpdate,
                (enemy_spawning,)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

/// Setup the game
fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    config: Res<GameConfig>,
) {
    // Spawn camera
    commands.spawn(Camera2dBundle::default());
    
    // Spawn player
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.0, 0.8, 0.0),
                custom_size: Some(Vec2::new(32.0, 32.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
            ..default()
        },
        Player::default(),
        Health { current: 100, max: 100 },
        Velocity::default(),
    ));
    
    // Spawn some initial enemies
    for i in 0..5 {
        let x = (i as f32 - 2.0) * 100.0;
        spawn_enemy(&mut commands, Vec2::new(x, 200.0), EnemyType::Goblin);
    }
}

/// Spawn an enemy
fn spawn_enemy(
    commands: &mut Commands,
    position: Vec2,
    enemy_type: EnemyType,
) {
    let (health, damage, speed, color) = match enemy_type {
        EnemyType::Goblin => (30, 5, 50.0, Color::rgb(0.0, 0.5, 0.0)),
        EnemyType::Orc => (60, 10, 30.0, Color::rgb(0.5, 0.0, 0.0)),
        EnemyType::Dragon => (200, 30, 80.0, Color::rgb(0.8, 0.0, 0.8)),
    };
    
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color,
                custom_size: Some(Vec2::new(24.0, 24.0)),
                ..default()
            },
            transform: Transform::from_xyz(position.x, position.y, 0.0),
            ..default()
        },
        Enemy {
            enemy_type,
            health,
            damage,
            speed,
        },
        Health { current: health, max: health },
        Velocity::default(),
    ));
}

/// Spawn a projectile
fn spawn_projectile(
    commands: &mut Commands,
    position: Vec2,
    direction: Vec2,
    speed: f32,
    damage: i32,
) {
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(1.0, 1.0, 0.0),
                custom_size: Some(Vec2::new(8.0, 8.0)),
                ..default()
            },
            transform: Transform::from_xyz(position.x, position.y, 0.0),
            ..default()
        },
        Projectile {
            velocity: direction.normalize() * speed,
            damage,
            lifetime: 3.0,
        },
    ));
}

/// Handle player input
fn player_input(
    keyboard: Res<Input<KeyCode>>,
    mut player_input: ResMut<PlayerInput>,
) {
    let mut movement = Vec2::ZERO;
    
    if keyboard.pressed(KeyCode::W) || keyboard.pressed(KeyCode::Up) {
        movement.y += 1.0;
    }
    if keyboard.pressed(KeyCode::S) || keyboard.pressed(KeyCode::Down) {
        movement.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::A) || keyboard.pressed(KeyCode::Left) {
        movement.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::D) || keyboard.pressed(KeyCode::Right) {
        movement.x += 1.0;
    }
    
    player_input.movement = movement.normalize_or_zero();
    
    // Fire
    player_input.fire = keyboard.pressed(KeyCode::Space);
    
    // Fire direction (aim with arrow keys or mouse)
    let mut fire_dir = Vec2::ZERO;
    if keyboard.pressed(KeyCode::Up) {
        fire_dir.y += 1.0;
    }
    if keyboard.pressed(KeyCode::Down) {
        fire_dir.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::Left) {
        fire_dir.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::Right) {
        fire_dir.x += 1.0;
    }
    
    player_input.fire_direction = if fire_dir != Vec2::ZERO {
        fire_dir.normalize()
    } else {
        Vec2::Y // Default to up
    };
}

/// Player movement system
fn player_movement(
    time: Res<Time>,
    config: Res<GameConfig>,
    player_input: Res<PlayerInput>,
    mut query: Query<(&mut Transform, &mut Velocity, &Player)>,
) {
    for (mut transform, mut velocity, player) in query.iter_mut() {
        // Update velocity based on input
        velocity.value = player_input.movement * player.speed;
        
        // Apply movement
        transform.translation.x += velocity.value.x * time.delta_seconds();
        transform.translation.y += velocity.value.y * time.delta_seconds();
        
        // Clamp to screen bounds
        let half_bounds = config.screen_bounds / 2.0;
        transform.translation.x = transform
            .translation
            .x
            .clamp(-half_bounds.x, half_bounds.x);
        transform.translation.y = transform
            .translation
            .y
            .clamp(-half_bounds.y, half_bounds.y);
    }
}

/// Enemy movement system
fn enemy_movement(
    time: Res<Time>,
    mut enemies: Query<(&mut Transform, &Enemy)>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
) {
    // Get player position (assuming single player)
    if let Ok(player_transform) = players.get_single() {
        let player_pos = player_transform.translation.truncate();
        
        for (mut transform, enemy) in enemies.iter_mut() {
            let enemy_pos = transform.translation.truncate();
            let direction = (player_pos - enemy_pos).normalize();
            
            // Move towards player
            transform.translation.x += direction.x * enemy.speed * time.delta_seconds();
            transform.translation.y += direction.y * enemy.speed * time.delta_seconds();
        }
    }
}

/// Projectile movement system
fn projectile_movement(
    time: Res<Time>,
    mut commands: Commands,
    mut projectiles: Query<(Entity, &mut Transform, &mut Projectile)>,
) {
    for (entity, mut transform, mut projectile) in projectiles.iter_mut() {
        // Update position
        transform.translation.x += projectile.velocity.x * time.delta_seconds();
        transform.translation.y += projectile.velocity.y * time.delta_seconds();
        
        // Update lifetime
        projectile.lifetime -= time.delta_seconds();
        
        // Despawn if lifetime expired
        if projectile.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Enemy spawning system
fn enemy_spawning(
    mut commands: Commands,
    time: Res<Time>,
    config: Res<GameConfig>,
) {
    // Simple spawn logic - spawn enemies periodically
    // In a real game, you'd use a timer resource
    
    // Random spawn position
    let x = (rand::random::<f32>() - 0.5) * config.screen_bounds.x;
    let y = config.screen_bounds.y / 2.0 + 50.0;
    
    // Random enemy type
    let enemy_type = match rand::random::<u8>() % 3 {
        0 => EnemyType::Goblin,
        1 => EnemyType::Orc,
        _ => EnemyType::Dragon,
    };
    
    spawn_enemy(&mut commands, Vec2::new(x, y), enemy_type);
}

/// Collision detection system
fn collision_detection(
    mut commands: Commands,
    mut players: Query<(Entity, &Transform, &mut Health), With<Player>>,
    mut enemies: Query<(Entity, &Transform, &mut Health, &Enemy), Without<Player>>,
    projectiles: Query<(Entity, &Transform, &Projectile), Without<Player>>,
) {
    // Player-Enemy collisions
    for (player_entity, player_transform, mut player_health) in players.iter_mut() {
        let player_pos = player_transform.translation.truncate();
        let player_radius = 16.0;
        
        for (enemy_entity, enemy_transform, mut enemy_health, enemy) in enemies.iter_mut() {
            let enemy_pos = enemy_transform.translation.truncate();
            let enemy_radius = 12.0;
            
            let distance = player_pos.distance(enemy_pos);
            
            if distance < player_radius + enemy_radius {
                // Collision detected
                player_health.take_damage(enemy.damage);
                
                // Push enemy back
                let push_direction = (enemy_pos - player_pos).normalize();
                // Apply push (would need mutable transform)
                
                // Check if player died
                if player_health.is_dead() {
                    commands.entity(player_entity).despawn();
                }
            }
        }
    }
    
    // Projectile-Enemy collisions
    for (proj_entity, proj_transform, projectile) in projectiles.iter() {
        let proj_pos = proj_transform.translation.truncate();
        
        for (enemy_entity, enemy_transform, mut enemy_health, _enemy) in enemies.iter_mut() {
            let enemy_pos = enemy_transform.translation.truncate();
            let enemy_radius = 12.0;
            
            let distance = proj_pos.distance(enemy_pos);
            
            if distance < 4.0 + enemy_radius {
                // Hit!
                enemy_health.take_damage(projectile.damage);
                commands.entity(proj_entity).despawn();
                
                // Check if enemy died
                if enemy_health.is_dead() {
                    commands.entity(enemy_entity).despawn();
                    // Add score
                }
                
                break; // Projectile can only hit one enemy
            }
        }
    }
}

/// Health system
fn health_system(
    mut commands: Commands,
    query: Query<(Entity, &Health), Or<(With<Player>, With<Enemy>)>>,
) {
    for (entity, health) in query.iter() {
        if health.is_dead() {
            commands.entity(entity).despawn();
        }
    }
}

/// Score system
fn score_system(
    mut score: ResMut<GameScore>,
    enemies: Query<&Enemy>,
) {
    // Update score based on enemies defeated
    // This is a simplified version
    let enemy_count = enemies.iter().count() as u32;
    
    // In a real game, you'd track which enemies were defeated
    // and update score accordingly
}

/// Integration with entity system
pub fn spawn_from_game_entity(
    commands: &mut Commands,
    game_entity: &GameEntity,
) {
    // Convert game entity to Bevy entity
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.5, 0.5, 0.5),
                custom_size: Some(Vec2::new(16.0, 16.0)),
                ..default()
            },
            transform: Transform::from_xyz(
                game_entity.position.x,
                game_entity.position.y,
                0.0,
            ),
            ..default()
        },
        Velocity::default(),
    ));
}

/// Game builder for easy setup
pub struct GameBuilder {
    app: App,
}

impl GameBuilder {
    /// Create a new game builder
    pub fn new() -> Self {
        let mut app = App::new();
        app.add_plugins(GamePlugin);
        
        Self { app }
    }
    
    /// Add a system
    pub fn add_system<M>(&mut self, system: impl IntoSystemConfigs<M>) -> &mut Self {
        self.app.add_systems(Update, system);
        self
    }
    
    /// Add a resource
    pub fn add_resource<R: Resource>(&mut self, resource: R) -> &mut Self {
        self.app.insert_resource(resource);
        self
    }
    
    /// Run the game
    pub fn run(&mut self) {
        self.app.run();
    }
}

impl Default for GameBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Example: Simple snake game (300 lines as mentioned in course)
pub mod snake_game {
    use super::*;
    
    /// Snake segment component
    #[derive(Component)]
    pub struct SnakeSegment {
        pub direction: Vec2,
    }
    
    /// Snake head component
    #[derive(Component)]
    pub struct SnakeHead {
        pub speed: f32,
    }
    
    /// Food component
    #[derive(Component)]
    pub struct Food;
    
    /// Snake game plugin
    pub struct SnakePlugin;
    
    impl Plugin for SnakePlugin {
        fn build(&self, app: &mut App) {
            app
                .insert_resource(SnakeGameState::default())
                .add_systems(Startup, setup_snake)
                .add_systems(Update, (
                    snake_movement,
                    snake_input,
                    food_spawning,
                    snake_eating,
                    snake_growth,
                ));
        }
    }
    
    /// Snake game state
    #[derive(Resource, Default)]
    pub struct SnakeGameState {
        pub score: u32,
        pub game_over: bool,
        pub segment_positions: Vec<Vec2>,
    }
    
    fn setup_snake(mut commands: Commands) {
        // Spawn snake head
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color: Color::rgb(0.0, 1.0, 0.0),
                    custom_size: Some(Vec2::new(20.0, 20.0)),
                    ..default()
                },
                transform: Transform::from_xyz(0.0, 0.0, 0.0),
                ..default()
            },
            SnakeHead { speed: 100.0 },
            SnakeSegment { direction: Vec2::X },
        ));
        
        // Spawn initial food
        spawn_food(&mut commands);
    }
    
    fn spawn_food(commands: &mut Commands) {
        let x = (rand::random::<f32>() - 0.5) * 600.0;
        let y = (rand::random::<f32>() - 0.5) * 400.0;
        
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color: Color::rgb(1.0, 0.0, 0.0),
                    custom_size: Some(Vec2::new(20.0, 20.0)),
                    ..default()
                },
                transform: Transform::from_xyz(x, y, 0.0),
                ..default()
            },
            Food,
        ));
    }
    
    fn snake_input(
        keyboard: Res<Input<KeyCode>>,
        mut query: Query<&mut SnakeSegment, With<SnakeHead>>,
    ) {
        for mut segment in query.iter_mut() {
            if keyboard.pressed(KeyCode::Up) && segment.direction != -Vec2::Y {
                segment.direction = Vec2::Y;
            }
            if keyboard.pressed(KeyCode::Down) && segment.direction != Vec2::Y {
                segment.direction = -Vec2::Y;
            }
            if keyboard.pressed(KeyCode::Left) && segment.direction != Vec2::X {
                segment.direction = -Vec2::X;
            }
            if keyboard.pressed(KeyCode::Right) && segment.direction != -Vec2::X {
                segment.direction = Vec2::X;
            }
        }
    }
    
    fn snake_movement(
        time: Res<Time>,
        mut query: Query<(&mut Transform, &SnakeHead, &SnakeSegment)>,
    ) {
        for (mut transform, head, segment) in query.iter_mut() {
            transform.translation.x += segment.direction.x * head.speed * time.delta_seconds();
            transform.translation.y += segment.direction.y * head.speed * time.delta_seconds();
        }
    }
    
    fn snake_eating(
        mut commands: Commands,
        mut state: ResMut<SnakeGameState>,
        mut heads: Query<&Transform, With<SnakeHead>>,
        foods: Query<(Entity, &Transform), With<Food>>,
    ) {
        for head_transform in heads.iter_mut() {
            let head_pos = head_transform.translation.truncate();
            
            for (food_entity, food_transform) in foods.iter() {
                let food_pos = food_transform.translation.truncate();
                
                if head_pos.distance(food_pos) < 20.0 {
                    commands.entity(food_entity).despawn();
                    state.score += 10;
                    spawn_food(&mut commands);
                }
            }
        }
    }
    
    fn snake_growth(
        mut commands: Commands,
        state: Res<SnakeGameState>,
        heads: Query<&Transform, With<SnakeHead>>,
    ) {
        // Add new segment when food is eaten
        // Simplified implementation
    }
    
    fn food_spawning(
        mut commands: Commands,
        foods: Query<&Food>,
    ) {
        // Ensure there's always food
        if foods.iter().count() == 0 {
            spawn_food(&mut commands);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health() {
        let mut health = Health { current: 100, max: 100 };
        
        health.take_damage(30);
        assert_eq!(health.current, 70);
        
        health.heal(20);
        assert_eq!(health.current, 90);
        
        health.take_damage(100);
        assert!(health.is_dead());
    }

    #[test]
    fn test_bounding_box() {
        // Test collision detection logic
        let pos1 = Vec2::new(0.0, 0.0);
        let pos2 = Vec2::new(10.0, 0.0);
        
        assert!(pos1.distance(pos2) < 20.0);
    }
}
