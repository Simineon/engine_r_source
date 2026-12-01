//! Renderer file
//!
//! This file setting shader program
use crate::engine::general::coordination::Location;
use crate::engine::general::entity::entity::{Entity, WORLD};
use crate::engine::general::objects2d::sprite::{SPRITE_REGISTRY, sprite_group};
use crate::engine::general::scene::scene::Scene;
use crate::engine::graphics::mesh::mesh::Mesh;
use crate::engine::graphics::shader::{Shader, ShaderProgram};
use crate::engine::graphics::texture::Texture;
use crate::engine::graphics::vertex::Vertex;
use std::collections::HashMap;

pub struct Renderer {
    program: ShaderProgram,
}

impl Renderer {
    pub fn new() -> Self {
        // set shader's resources
        let program = unsafe {
            let vs_src = std::fs::read_to_string("static/shader.vert").expect("VS missing");
            let fs_src = std::fs::read_to_string("static/shader.frag").expect("FS missing");
            let vs = Shader::new(&vs_src, gl::VERTEX_SHADER).expect("VS Error");
            let fs = Shader::new(&fs_src, gl::FRAGMENT_SHADER).expect("FS Error");
            ShaderProgram::new(&[vs, fs]).expect("Program Error")
        };

        // init
        unsafe {
            program.apply();
        }

        Self { program }
    }

    pub fn draw(
        &self,
        scene: &Scene,
        mesh: &mut Mesh,
        textures: &[Texture],
        texture_registry: &HashMap<String, u32>,
        projection: &nalgebra_glm::Mat4,
        view: &nalgebra_glm::Mat4,
    ) {
        unsafe {
            gl::ClearColor(0.2, 0.3, 0.3, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);

            // Get vertices
            let mut dynamic_vertices: Vec<Vertex> = Vec::new();
            let mut dynamic_indices: Vec<u32> = Vec::new();
            let mut used_textures = std::collections::HashSet::new();

            let positions: HashMap<Entity, Location> = {
                let world = WORLD.lock().unwrap();
                scene
                    .entities
                    .iter()
                    .filter_map(|&e| world.get(&e).map(|d| (e, d.location.clone())))
                    .collect()
            };

            let registry = SPRITE_REGISTRY.lock().unwrap();
            let all_sprites = sprite_group.lock().unwrap();

            for &entity in scene.entities.iter() {
                if let Some(&sprite_index) = registry.get(&entity) {
                    if let Some(sprite) = all_sprites.get(sprite_index) {
                        if let Some(loc) = positions.get(&entity) {
                            sprite.append_vertices(
                                &mut dynamic_vertices,
                                &mut dynamic_indices,
                                texture_registry,
                                loc,
                            );
                        }
                        if let Some(&index) = texture_registry.get(&sprite.texture_name) {
                            used_textures.insert(index);
                        }
                    }
                }
            }

            mesh.update_vertices(&dynamic_vertices);
            mesh.update_indices(&dynamic_indices);

            // Activate textures
            for &texture_index in used_textures.iter() {
                if texture_index < textures.len() as u32 {
                    textures[texture_index as usize].activate(texture_index as u32);
                }
            }

            // create matrix model for 2d
            let model = nalgebra_glm::identity();

            mesh.draw_with_matrices(projection, view, &model);
        }
    }

    pub fn get_shader_program(&self) -> &ShaderProgram {
        // returning link, don't cloning because shader program general
        &self.program
    }
}
