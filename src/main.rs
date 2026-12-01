//! Main File
//! main.rs
//!
//! - Ther Main file is file which set everything from engine in unit,
//! - The Main file which containts Scenes, Scripts Structure headers,
//! - The Main file launch all application,
//! - Containts imports.
mod engine;
use crate::engine::app::Context;
use crate::engine::general::camera::Camera;
use crate::engine::general::entity::entity::Entity;
use crate::engine::general::inputing::keys::Key;
use crate::engine::general::objects2d::sprite::Sprite;
use engine::app::Component;
use engine::app::GameApp;
use engine::general::scene::scene::Scene;

pub struct PlayerController {
    speed: f32,
    player_entity: Entity,
    camera_index: usize,
}

impl PlayerController {
    pub fn new(player_entity: Entity, camera_index: usize) -> Self {
        Self {
            speed: 3.0,
            player_entity,
            camera_index,
        }
    }
}

impl Component for PlayerController {
    fn start(&mut self, ctx: &mut Context) {
        println!("Player started!");
    }

    fn update(&mut self, ctx: &mut Context) {
        let delta_time = ctx.time.get_delta_time() as f32;
        let speed = self.speed * delta_time;

        let mut dx = 0.0;
        let mut dy = 0.0;
        let mut dz = 0.0;

        if ctx.input.is_key_pressed(Key::Space) {
            dz += speed;
        }
        if ctx.input.is_key_pressed(Key::Shift) {
            dz -= speed;
        }
        if ctx.input.is_key_pressed(Key::S) {
            dy += speed;
        }
        if ctx.input.is_key_pressed(Key::W) {
            dy -= speed;
        }
        if ctx.input.is_key_pressed(Key::A) {
            dx -= speed;
        }
        if ctx.input.is_key_pressed(Key::D) {
            dx += speed;
        }

        if dx != 0.0 || dy != 0.0 || dz != 0.0 {
            ctx.hierarchy
                .translate_entity(self.player_entity, dx, dy, dz);

            if let Some(camera) = ctx.cameras.get_mut(self.camera_index) {
                if let Some((x, y, z)) = camera.entity.get_position() {
                    camera.update_position(x, y, z);
                }
            }
        }
    }
}

fn main() {
    let mut app = GameApp::new("Engine");
    let mut level_1 = Scene::new(1, "Level 1".to_string());

    let camera = Camera::new((0.0, 0.0, 5.0), -90.0, 0.0, 2.5, 0.1, 45.0);
    level_1.add_camera(camera.clone());

    let player_sprite = Sprite::new(0.0, 0.0, 0.0, 1.0, 1.0, "rs");
    let test_sprite = Sprite::new(2.0, 0.0, 0.0, 1.0, 1.0, "linus");

    let player_entity = level_1.add_sprite(&player_sprite);
    let test_entity = level_1.add_sprite(&test_sprite);

    app.hierarchy.add_entity_for_hierarchy(player_entity);
    app.hierarchy.add_entity_for_hierarchy(test_entity);
    app.hierarchy.add_entity_for_hierarchy(camera.entity);

    for x in 1..=2 {
        for y in 1..=3 {
            let sp = Sprite::new(0.0 + x as f32, 0.0 + y as f32, 0.0, 1.0, 1.0, "rs");
            let sp_entity = level_1.add_sprite(&sp);
            app.hierarchy.add_entity_for_hierarchy(sp_entity);
        }
    }

    app.hierarchy
        .set_children_for_entity(player_entity, camera.entity);
    // 4 TODO: закончить создание иерахии обьектов и сделать это визуализирумым
    // 5 TODO: ДОБАВИТЬ ОБЩИЙ РЕГИСТР ВСЕГО(МАНИФЕСТ)

    let controller = PlayerController::new(player_entity, 0);
    player_entity.add_component(controller);

    app.scene_adaptor.add_scene(level_1);

    println!("{}", app.hierarchy.get_hierarchy_view());

    //app.hierarchy.get_children(player_entity);
    app.run();
}
