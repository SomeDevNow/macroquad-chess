// this is a reusable library file for handling a specific section of a sprite atlas

use macroquad::prelude::*;

pub struct Quad {
    texture: Texture2D, // make sure to clone the texture when creating a quad
    texture_rect: Rect,
}

impl Quad {
    pub fn new(texture: Texture2D, texture_rect: Rect) -> Self {
        return Self {
            texture: texture,
            texture_rect: texture_rect,
        };
    }

    pub fn draw(&self, pos: Vec2) {
        draw_texture_ex(
            &self.texture,
            pos.x,
            pos.y,
            WHITE,
            DrawTextureParams {
                source: Some(self.texture_rect),
                ..Default::default()
            },
        );
    }
}
