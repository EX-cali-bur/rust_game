//! Entity System with Declarative Macros
//! 
//! This module demonstrates Rust's macro system:
//! - Declarative macros with macro_rules!
//! - Creating entities with macros
//! - Entity relationships
//! - Component system

/// Macro to create a simple entity with components
#[macro_export]
macro_rules! entity {
    // Create entity with name only
    ($name:expr) => {
        $crate::entity_system::Entity::new($name)
    };
    
    // Create entity with name and components
    ($name:expr, { $($component:expr),* }) => {{
        let mut entity = $crate::entity_system::Entity::new($name);
        $(
            entity.add_component($component);
        )*
        entity
    }};
    
    // Create entity with name, position and components
    ($name:expr, pos: ($x:expr, $y:expr), { $($component:expr),* }) => {{
        let mut entity = $crate::entity_system::Entity::new($name);
        entity.set_position($crate::common::Position2D::new($x as f32, $y as f32));
        $(
            entity.add_component($component);
        )*
        entity
    }};
}

/// Macro to define a component struct with default implementations
#[macro_export]
macro_rules! component {
    // Simple component with fields
    ($name:ident { $($field:ident: $type:ty),* }) => {
        #[derive(Debug, Clone)]
        pub struct $name {
            $(
                pub $field: $type,
            )*
        }
        
        impl $crate::entity_system::Component for $name {
            fn name(&self) -> &'static str {
                stringify!($name)
            }
            
            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
            
            fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
                self
            }
        }
    };
    
    // Component with default values
    ($name:ident { $($field:ident: $type:ty = $default:expr),* }) => {
        #[derive(Debug, Clone)]
        pub struct $name {
            $(
                pub $field: $type,
            )*
        }
        
        impl Default for $name {
            fn default() -> Self {
                Self {
                    $(
                        $field: $default,
                    )*
                }
            }
        }
        
        impl $crate::entity_system::Component for $name {
            fn name(&self) -> &'static str {
                stringify!($name)
            }
            
            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
            
            fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
                self
            }
        }
    };
}

/// Macro to create multiple entities
#[macro_export]
macro_rules! entities {
    ($($name:expr),*) => {{
        let mut vec = Vec::new();
        $(
            vec.push($crate::entity_system::Entity::new($name));
        )*
        vec
    }};
}

/// Macro to define a system that operates on components
#[macro_export]
macro_rules! system {
    ($name:ident, |$world:ident, $dt:ident| $body:tt) => {
        pub struct $name;
        
        impl $crate::entity_system::System for $name {
            fn run(&$crate::entity_system::System::self, $world: &mut $crate::entity_system::World, $dt: f32) $body
            
            fn name(&self) -> &'static str {
                stringify!($name)
            }
        }
    };
}

use crate::common::{Position2D, Color};
use std::any::Any;
use std::collections::HashMap;

/// Trait for components
pub trait Component: Send + Sync + Any {
    /// Get component name
    fn name(&self) -> &'static str;
    
    /// Convert to Any for downcasting
    fn as_any(&self) -> &dyn Any;
    
    /// Convert to mutable Any for downcasting
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Component storage
type ComponentStorage = HashMap<std::any::TypeId, Box<dyn Component>>;

/// Entity ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId(pub u64);

impl EntityId {
    /// Create a new entity ID
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// Entity represents a game object with components
#[derive(Debug)]
pub struct Entity {
    /// Entity ID
    pub id: EntityId,
    /// Entity name
    pub name: String,
    /// Entity position
    pub position: Position2D,
    /// Entity components
    components: ComponentStorage,
    /// Whether entity is active
    pub active: bool,
}

impl Entity {
    /// Create a new entity
    pub fn new(name: impl Into<String>) -> Self {
        static mut NEXT_ID: u64 = 0;
        
        let id = unsafe {
            let id = NEXT_ID;
            NEXT_ID += 1;
            EntityId::new(id)
        };
        
        Self {
            id,
            name: name.into(),
            position: Position2D::default(),
            components: HashMap::new(),
            active: true,
        }
    }
    
    /// Set entity position
    pub fn set_position(&mut self, position: Position2D) {
        self.position = position;
    }
    
    /// Add a component to the entity
    pub fn add_component<T: Component>(&mut self, component: T) {
        let type_id = std::any::TypeId::of::<T>();
        self.components.insert(type_id, Box::new(component));
    }
    
    /// Get a component reference
    pub fn get_component<T: Component>(&self) -> Option<&T> {
        let type_id = std::any::TypeId::of::<T>();
        self.components
            .get(&type_id)
            .and_then(|c| c.as_any().downcast_ref::<T>())
    }
    
    /// Get a mutable component reference
    pub fn get_component_mut<T: Component>(&mut self) -> Option<&mut T> {
        let type_id = std::any::TypeId::of::<T>();
        self.components
            .get_mut(&type_id)
            .and_then(|c| c.as_any_mut().downcast_mut::<T>())
    }
    
    /// Remove a component
    pub fn remove_component<T: Component>(&mut self) -> Option<Box<dyn Component>> {
        let type_id = std::any::TypeId::of::<T>();
        self.components.remove(&type_id)
    }
    
    /// Check if entity has a component
    pub fn has_component<T: Component>(&self) -> bool {
        let type_id = std::any::TypeId::of::<T>();
        self.components.contains_key(&type_id)
    }
    
    /// Get all component names
    pub fn component_names(&self) -> Vec<&'static str> {
        self.components
            .values()
            .map(|c| c.name())
            .collect()
    }
    
    /// Activate entity
    pub fn activate(&mut self) {
        self.active = true;
    }
    
    /// Deactivate entity
    pub fn deactivate(&mut self) {
        self.active = false;
    }
}

/// Define components using the component! macro
component! {
    Transform {
        scale: f32 = 1.0,
        rotation: f32 = 0.0
    }
}

component! {
    Sprite {
        color: Color = Color::WHITE,
        visible: bool = true
    }
}

component! {
    Velocity {
        vx: f32 = 0.0,
        vy: f32 = 0.0
    }
}

component! {
    Health {
        current: i32 = 100,
        max: i32 = 100
    }
}

component! {
    Player {
        player_id: u32 = 0,
        score: u32 = 0
    }
}

component! {
    Enemy {
        enemy_type: String = String::new(),
        damage: i32 = 10
    }
}

/// System trait for game logic
pub trait System {
    /// Run the system
    fn run(&self, world: &mut World, dt: f32);
    
    /// Get system name
    fn name(&self) -> &'static str;
}

/// World contains all entities and systems
pub struct World {
    /// All entities in the world
    entities: HashMap<EntityId, Entity>,
    /// All systems
    systems: Vec<Box<dyn System>>,
    /// Entity relationships (parent -> children)
    relationships: HashMap<EntityId, Vec<EntityId>>,
}

impl World {
    /// Create a new world
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
            systems: Vec::new(),
            relationships: HashMap::new(),
        }
    }
    
    /// Add an entity to the world
    pub fn add_entity(&mut self, entity: Entity) -> EntityId {
        let id = entity.id;
        self.entities.insert(id, entity);
        id
    }
    
    /// Remove an entity from the world
    pub fn remove_entity(&mut self, id: EntityId) -> Option<Entity> {
        // Remove from relationships
        self.relationships.remove(&id);
        for children in self.relationships.values_mut() {
            children.retain(|&child_id| child_id != id);
        }
        
        self.entities.remove(&id)
    }
    
    /// Get an entity reference
    pub fn get_entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }
    
    /// Get a mutable entity reference
    pub fn get_entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.get_mut(&id)
    }
    
    /// Get all entities
    pub fn entities(&self) -> &HashMap<EntityId, Entity> {
        &self.entities
    }
    
    /// Get all mutable entities
    pub fn entities_mut(&mut self) -> &mut HashMap<EntityId, Entity> {
        &mut self.entities
    }
    
    /// Get entities with a specific component
    pub fn entities_with_component<T: Component>(&self) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|e| e.has_component::<T>())
            .collect()
    }
    
    /// Add a system
    pub fn add_system(&mut self, system: Box<dyn System>) {
        self.systems.push(system);
    }
    
    /// Update all systems
    pub fn update(&mut self, dt: f32) {
        // Collect system references to avoid borrow issues
        let system_names: Vec<&str> = self.systems.iter().map(|s| s.name()).collect();
        
        for (i, system) in self.systems.iter().enumerate() {
            tracing::debug!("Running system: {}", system_names[i]);
            system.run(self, dt);
        }
    }
    
    /// Set parent-child relationship
    pub fn set_parent(&mut self, child: EntityId, parent: EntityId) {
        self.relationships
            .entry(parent)
            .or_insert_with(Vec::new)
            .push(child);
    }
    
    /// Get children of an entity
    pub fn get_children(&self, parent: EntityId) -> Option<&Vec<EntityId>> {
        self.relationships.get(&parent)
    }
    
    /// Get all active entities
    pub fn active_entities(&self) -> Vec<&Entity> {
        self.entities
            .values()
            .filter(|e| e.active)
            .collect()
    }
    
    /// Clear all entities and systems
    pub fn clear(&mut self) {
        self.entities.clear();
        self.systems.clear();
        self.relationships.clear();
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

/// Movement system implementation
pub struct MovementSystem;

impl System for MovementSystem {
    fn run(&self, world: &mut World, dt: f32) {
        for entity in world.entities_mut().values_mut() {
            if let Some(velocity) = entity.get_component::<Velocity>() {
                let vx = velocity.vx;
                let vy = velocity.vy;
                entity.position.x += vx * dt;
                entity.position.y += vy * dt;
            }
        }
    }
    
    fn name(&self) -> &'static str {
        "MovementSystem"
    }
}

/// Health system implementation
pub struct HealthSystem;

impl System for HealthSystem {
    fn run(&self, world: &mut World, _dt: f32) {
        let mut to_remove = Vec::new();
        
        for (id, entity) in world.entities() {
            if let Some(health) = entity.get_component::<Health>() {
                if health.current <= 0 {
                    to_remove.push(*id);
                }
            }
        }
        
        for id in to_remove {
            world.remove_entity(id);
            tracing::info!("Entity {:?} removed (health <= 0)", id);
        }
    }
    
    fn name(&self) -> &'static str {
        "HealthSystem"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_creation() {
        let entity = Entity::new("Player");
        assert_eq!(entity.name, "Player");
        assert!(entity.active);
    }

    #[test]
    fn test_component_add_get() {
        let mut entity = Entity::new("Player");
        entity.add_component(Health { current: 100, max: 100 });
        
        let health = entity.get_component::<Health>().unwrap();
        assert_eq!(health.current, 100);
    }

    #[test]
    fn test_macro_entity() {
        let entity = entity!("Enemy", pos: (10.0, 20.0), {
            Health { current: 50, max: 50 },
            Enemy { enemy_type: "Goblin".to_string(), damage: 5 }
        });
        
        assert_eq!(entity.name, "Enemy");
        assert!(entity.has_component::<Health>());
        assert!(entity.has_component::<Enemy>());
    }

    #[test]
    fn test_world() {
        let mut world = World::new();
        let entity = Entity::new("Test");
        let id = world.add_entity(entity);
        
        assert!(world.get_entity(id).is_some());
        
        world.remove_entity(id);
        assert!(world.get_entity(id).is_none());
    }
}
