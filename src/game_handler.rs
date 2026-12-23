
use crate::chess_engine::main::ChessEngine;
use crate::utils::spritesheet::Spritesheet;

use macroquad::prelude::*;

const GRID_SPACE: Vec2 = Vec2::new(0.0, 0.0);
const GRID_OFFSET: Vec2 = Vec2::new(192.0, 52.0);
const GRID_SIZE: f32 = 32.0;
const GRID_SCALE: f32 = 1.0;
const GRID_COLOR_1: Color = Color::from_hex(0xe0d3c8);
const GRID_COLOR_2: Color = Color::from_hex(0x8a5865);

pub struct GameHandler {
    spritesheet_texture: Texture2D,
    chess_engine: ChessEngine,
}

impl GameHandler {
    pub fn new() -> Self {
        let spritesheet_texture = Texture2D::from_file_with_format(
            include_bytes!("../assets/graphics/spritesheet.png"),
            Some(ImageFormat::Png),
        );

        let spritesheet_vec = Spritesheet::create(spritesheet_texture.clone(), Vec2::new(24.0, 24.0));
        let mut chess_engine = ChessEngine::new(spritesheet_vec);

        return Self {
            spritesheet_texture,
            chess_engine,
        };
    }

    pub fn update(&mut self, scale:f32, pillar_x: f32, pillar_y: f32) {
        self.chess_engine.update(scale, pillar_x, pillar_y);
    }

    pub fn draw(&self) {
        //draw grid
        for i in 0..8 {
            for j in 0..8 {
                draw_rectangle(
                    GRID_OFFSET.x + GRID_SCALE * ((GRID_SPACE.x + GRID_SIZE) * i as f32),
                    GRID_OFFSET.y + GRID_SCALE * ((GRID_SPACE.y + GRID_SIZE) * j as f32),
                    GRID_SCALE * GRID_SIZE,
                    GRID_SCALE * GRID_SIZE,
                    if (i + j) % 2 == 0 {
                        GRID_COLOR_1
                    } else {
                        GRID_COLOR_2
                    },
                );
            }
        }

        //draw chess spritesheet
        self.chess_engine.draw();
    }
}
