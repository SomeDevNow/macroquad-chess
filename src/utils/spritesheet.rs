// this splits an image into multiple Quads for you to draw and use

use crate::utils::quad::Quad;
use macroquad::prelude::*;

pub struct Spritesheet;

impl Spritesheet {
    pub fn create(texture: Texture2D, tile_size: Vec2) -> Vec<Quad> {
        let mut new_quad_vec: Vec<Quad> = Vec::new();
        let texture_tile_height: i32 = (texture.height() / tile_size.y) as i32;
        let texture_tile_width: i32 = (texture.width() / tile_size.x) as i32;

        for i in 0..texture_tile_height {
            for j in 0..texture_tile_width {
                let new_quad_rect = Rect::new(
                    j as f32 * tile_size.x,
                    i as f32 * tile_size.y,
                    tile_size.x,
                    tile_size.y,
                );

                new_quad_vec.push(Quad::new(texture.clone(), new_quad_rect));
            }
        }

        return new_quad_vec;
    }
}
