
use crate::chess_engine::piece::*;
use crate::utils::quad::Quad;

use macroquad::prelude::*;

pub struct ChessEngine {
    grid_data: [[Option<Piece>; 8]; 8],
    spritesheet: Vec<Quad>,
}

impl ChessEngine {
    pub fn new(spritesheet: Vec<Quad>) -> Self {
        return Self {
            grid_data: Self::create_new_grid(),
            spritesheet: spritesheet,
        };
    }

    fn create_new_grid() -> [[Option<Piece>; 8]; 8] {
        let mut start_grid: [[Option<Piece>; 8]; 8] = [[None; 8]; 8];

        for i in 0..8 {
            start_grid[1][i] = Some(Piece::new(PieceColor::BLACK, PieceKind::PAWN));
            start_grid[6][i] = Some(Piece::new(PieceColor::WHITE, PieceKind::PAWN));
            start_grid[0][i] = Self::set_start_row(PieceColor::BLACK, i);
            start_grid[7][i] = Self::set_start_row(PieceColor::WHITE, i);
        }

        return start_grid;
    }

    fn set_start_row(color: PieceColor, index: usize) -> Option<Piece> {
        match index {
            0 | 7 => return Some(Piece::new(color, PieceKind::ROOK)),
            1 | 6 => return Some(Piece::new(color, PieceKind::KNIGHT)),
            2 | 5 => return Some(Piece::new(color, PieceKind::BISHOP)),
            3 => return Some(Piece::new(color, PieceKind::QUEEN)),
            4 => return Some(Piece::new(color, PieceKind::KING)),
            _ => return None,
        }
    }

    pub fn update(&mut self) {
        
    }
    
    pub fn draw(&self) {
        for i in 0..8 {
            for j in 0..8 {
                if let Some(piece) = &self.grid_data[i][j] {
                    let piece_number = piece.get_number_value() as usize;

                    if let Some(quad) = &self.spritesheet.get(piece_number-1) {
                        let quad_x = 196.0 + (j * 32) as f32;
                        let quad_y = 56.0 + (i * 32) as f32;

                        quad.draw(Vec2::new(quad_x, quad_y));
                    }
                }
            }
        }
    }
}
