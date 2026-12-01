// Camera must not have scale

use crate::engine::general::{
    coordination::{Coords, Location},
    entity::entity::{Entity, register_game_object},
};

pub enum Directions {
    Left,
    Right,
    Up,
    Down,
    Forward,
    Backward,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    position: nalgebra_glm::Vec3,
    location: Location,

    // camera positioning parameters
    front: nalgebra_glm::Vec3,
    up: nalgebra_glm::Vec3,
    right: nalgebra_glm::Vec3,
    world_up: nalgebra_glm::Vec3,

    yaw: f32,
    pitch: f32,
    speed: f32,
    sensitivity: f32,
    zoom: f32,

    pub entity: Entity,
}

impl Camera {
    pub fn new(
        position: (f32, f32, f32),
        yaw: f32,
        pitch: f32,
        speed: f32,
        sensitivity: f32,
        zoom: f32,
    ) -> Self {
        let vec3_position = nalgebra_glm::vec3(position.0, position.1, position.2);

        let world_up = nalgebra_glm::vec3(0.0, 1.0, 0.0);
        let front = Camera::calc_front(yaw, pitch);
        let right = Camera::calc_right(&front, &world_up);
        let up = Camera::calc_up(&right, &front);

        let entity = Entity::new();
        register_game_object(entity);

        let location = Location {
            position: Coords {
                x: position.0,
                y: position.1,
                z: position.2,
            },
            local_position: None,
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0, 1.0, 1.0],
        };

        Self {
            entity,
            position: vec3_position,
            location,
            front,
            right,
            up,
            world_up,
            yaw,
            pitch,
            speed,
            sensitivity,
            zoom,
        }
    }

    pub fn update_position(&mut self, x: f32, y: f32, z: f32) {
        self.position.x = x;
        self.position.y = y;
        self.position.z = z;
    }

    pub fn key_interact(&mut self, direction: Directions) {
        let velocity = self.speed * 0.16f32;

        match direction {
            Directions::Forward => {
                self.position += self.front * velocity;
            }
            Directions::Left => {
                self.position -= self.right * velocity;
            }
            Directions::Right => {
                self.position += self.right * velocity;
            }
            Directions::Up => {
                self.position += self.up * velocity;
            }
            Directions::Down => {
                self.position -= self.up * velocity;
            }
            Directions::Backward => {
                self.position -= self.front * velocity;
            }
        }
    }

    pub fn mouse_interact(&mut self, dx: f32, dy: f32) {
        self.yaw = self.yaw + dx * self.sensitivity;
        self.pitch = (self.pitch - dy * self.sensitivity).max(-89.0).min(89.0);

        self.front = Camera::calc_front(self.yaw, self.pitch);
        self.right = Camera::calc_right(&self.front, &self.world_up);
        self.up = Camera::calc_up(&self.right, &self.front);
    }

    pub fn scroll_wheel_interact(&mut self, delta: f32) {
        let new_zoom = (self.zoom + delta).max(1.0).min(55.0);
        //println!("Scroll {} + delta {} => {}", self.zoom, delta, new_zoom );
        self.zoom = new_zoom;
    }

    fn calc_front(yaw: f32, pitch: f32) -> nalgebra_glm::Vec3 {
        let ya = yaw.to_radians();
        let pa = pitch.to_radians();

        nalgebra_glm::vec3(ya.cos() * pa.cos(), pa.sin(), ya.sin() * pa.cos()).normalize()
    }

    fn calc_right(front: &nalgebra_glm::Vec3, world_up: &nalgebra_glm::Vec3) -> nalgebra_glm::Vec3 {
        nalgebra_glm::cross(front, world_up).normalize()
    }

    fn calc_up(right: &nalgebra_glm::Vec3, front: &nalgebra_glm::Vec3) -> nalgebra_glm::Vec3 {
        nalgebra_glm::cross(right, front).normalize()
    }

    pub fn get_zoom(&self) -> f32 {
        self.zoom
    }
    pub fn get_position(&self) -> &nalgebra_glm::Vec3 {
        &self.position
    }
    pub fn get_front(&self) -> &nalgebra_glm::Vec3 {
        &self.front
    }

    pub fn get_view_matrix(&self) -> nalgebra_glm::Mat4 {
        nalgebra_glm::look_at(&self.position, &(self.position + self.front), &self.up)
    }
}
