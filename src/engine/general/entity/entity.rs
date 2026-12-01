use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::Mutex;

use crate::engine::app::Component;
use crate::engine::general::coordination::{Coords, Location};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity(pub u64);

pub struct EntityData {
    pub components: Vec<Box<dyn Component + Send + Sync>>,
    pub location: Location,
}

lazy_static! {
    static ref ENTITY_IDS: Mutex<Vec<u64>> = Mutex::new(Vec::new());
    static ref NEXT_ENTITY_ID: Mutex<u64> = Mutex::new(1);
    pub static ref GAME_OBJECTS: Mutex<Vec<Entity>> = Mutex::new(Vec::new());
    pub static ref WORLD: Mutex<HashMap<Entity, EntityData>> = Mutex::new(HashMap::new());
}

impl Entity {
    pub fn new() -> Self {
        let mut next_id = NEXT_ENTITY_ID.lock().unwrap();
        let id = *next_id;
        *next_id += 1;

        let mut ids = ENTITY_IDS.lock().unwrap();
        ids.push(id);

        let entity = Entity(id);

        let mut world = WORLD.lock().unwrap();
        world.insert(
            entity,
            EntityData {
                components: Vec::new(),
                location: Location {
                    position: Coords {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    local_position: None,
                    rotation: [0.0, 0.0, 0.0, 1.0],
                    scale: [1.0, 1.0, 1.0],
                },
            },
        );

        println!("New entity was created with id: {}", &id);
        entity
    }

    pub fn get_location(&self) -> Option<Location> {
        let world = WORLD.lock().unwrap();
        world.get(self).map(|d| d.location.clone())
    }

    // pub fn set_position(&self, x: f32, y: f32, z: f32) {
    //     let mut world = WORLD.lock().unwrap();
    //     if let Some(data) = world.get_mut(self) {
    //         data.location.position.x = x;
    //         data.location.position.y = y;
    //         data.location.position.z = z;
    //     }
    // }

    pub fn translate(&self, dx: f32, dy: f32, dz: f32) {
        let mut world = WORLD.lock().unwrap();
        if let Some(data) = world.get_mut(self) {
            data.location.position.x += dx;
            data.location.position.y += dy;
            data.location.position.z += dz;
        }
    }

    pub fn get_position(&self) -> Option<(f32, f32, f32)> {
        self.get_location()
            .map(|l| (l.position.x, l.position.y, l.position.z))
    }

    pub fn add_component<T>(&self, component: T)
    where
        T: Component + Send + Sync + 'static,
    {
        let mut world = WORLD.lock().unwrap();
        if let Some(data) = world.get_mut(self) {
            data.components.push(Box::new(component));
        }
    }

    pub fn set_local_position(&self, x: f32, y: f32, z: f32) {
        let mut world = WORLD.lock().unwrap();
        if let Some(data) = world.get_mut(self) {
            data.location.local_position = Some(Coords { x, y, z });
        }
    }

    pub fn set_world_position_raw(&self, x: f32, y: f32, z: f32) {
        let mut world = WORLD.lock().unwrap();
        if let Some(data) = world.get_mut(self) {
            data.location.position = Coords { x, y, z };
        }
    }

    pub fn get_local_position(&self) -> Option<Coords> {
        let world = WORLD.lock().unwrap();
        world
            .get(self)
            .and_then(|d| d.location.local_position.clone())
    }
}

impl std::fmt::Display for Entity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub fn get_all_entity_ids() -> Vec<u64> {
    ENTITY_IDS.lock().unwrap().clone()
}

pub fn get_all_game_objects() -> Vec<Entity> {
    GAME_OBJECTS.lock().unwrap().clone()
}

pub fn register_game_object(entity: Entity) {
    let mut objects = GAME_OBJECTS.lock().unwrap();
    if !objects.contains(&entity) {
        objects.push(entity);
        println!("Game object registered: Entity {}", entity.0);
    }
}

pub fn is_game_object(entity: Entity) -> bool {
    let objects = GAME_OBJECTS.lock().unwrap();
    objects.contains(&entity)
}

// This macro setting another coords from object which we are turn into GameObject(Entity)
#[macro_export]
macro_rules! set_coodinating_for_location {
    () => {};
}

#[macro_export]
macro_rules! register_game_object {
    ($instance:expr) => {{
        let entity = $instance.get_entity();
        $crate::engine::general::entity::entity::register_game_object(entity);
        $instance
    }};
}
