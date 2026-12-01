use crate::engine::app::Component;
use crate::engine::app::Context;
use crate::engine::general::camera::Camera;
use crate::engine::general::coordination::Coords;
use crate::engine::general::entity::entity::Entity;
use crate::engine::general::entity::entity::WORLD;
use crate::engine::general::entity::entity_hierarchy::EntityHierarchy;
use crate::engine::general::inputing::input::Input;
use crate::engine::general::objects2d::sprite::{Sprite, sprite_group};
use crate::engine::general::time::Time;
use std::collections::HashMap;

pub struct Scene {
    id: usize,
    pub entities: Vec<Entity>,
    pub cameras: Vec<Camera>,
    entity_sprite_map: HashMap<Entity, usize>,
    global_coords: Coords,
}

impl Scene {
    pub fn new(id: usize, name: String) -> Self {
        Self {
            id,
            entities: Vec::new(),
            cameras: Vec::new(),
            entity_sprite_map: HashMap::new(),
            global_coords: Coords {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        }
    }

    pub fn update_camera_to_follow_sprite(&mut self, entity: Entity, camera_index: usize) {
        if let Some((x, y, z)) = entity.get_position() {
            if let Some(camera) = self.cameras.get_mut(camera_index) {
                camera.update_position(x, y, z);
            }
        }
    }

    pub fn add_sprite(&mut self, sprite: &Sprite) -> Entity {
        let entity = sprite.get_entity();
        self.entities.push(entity);

        let sprites = sprite_group.lock().unwrap();
        if let Some(index) = sprites.iter().position(|s| s.entity == entity) {
            self.entity_sprite_map.insert(entity, index);
        }

        entity
    }

    pub fn add_camera(&mut self, camera: Camera) {
        self.cameras.push(camera);
    }

    pub fn start(&mut self, input: &Input, time: &mut Time, hierarchy: &mut EntityHierarchy) {
        let entities_snapshot: Vec<Entity> = self.entities.clone();

        let mut taken: Vec<(Entity, Vec<Box<dyn Component + Send + Sync>>)> =
            Vec::with_capacity(entities_snapshot.len());

        {
            let mut world = WORLD.lock().unwrap();
            for &entity in &entities_snapshot {
                if let Some(data) = world.get_mut(&entity) {
                    let comps = std::mem::take(&mut data.components);
                    if !comps.is_empty() {
                        taken.push((entity, comps));
                    }
                }
            }
        }

        for (_owner, comps) in taken.iter_mut() {
            let mut ctx = Context {
                input,
                time,
                entities: &mut self.entities,
                cameras: &mut self.cameras,
                hierarchy,
            };
            for component in comps.iter_mut() {
                component.start(&mut ctx);
            }
        }

        {
            let mut world = WORLD.lock().unwrap();
            for (entity, comps) in taken {
                if let Some(data) = world.get_mut(&entity) {
                    data.components = comps;
                }
            }
        }
    }

    pub fn update(&mut self, input: &Input, time: &mut Time, hierarchy: &mut EntityHierarchy) {
        let entities_snapshot: Vec<Entity> = self.entities.clone();

        let mut taken: Vec<(Entity, Vec<Box<dyn Component + Send + Sync>>)> =
            Vec::with_capacity(entities_snapshot.len());

        {
            let mut world = WORLD.lock().unwrap();
            for &entity in &entities_snapshot {
                if let Some(data) = world.get_mut(&entity) {
                    let comps = std::mem::take(&mut data.components);
                    if !comps.is_empty() {
                        taken.push((entity, comps));
                    }
                }
            }
        }

        for (_owner, comps) in taken.iter_mut() {
            let mut ctx = Context {
                input,
                time,
                entities: &mut self.entities,
                cameras: &mut self.cameras,
                hierarchy,
            };

            for component in comps.iter_mut() {
                component.update(&mut ctx);
            }
        }

        {
            let mut world = WORLD.lock().unwrap();
            for (entity, comps) in taken {
                if let Some(data) = world.get_mut(&entity) {
                    data.components = comps;
                }
            }
        }
    }

    pub fn get_id(&self) -> usize {
        self.id
    }

    pub fn get_entities(&self) -> &Vec<Entity> {
        &self.entities
    }
}
