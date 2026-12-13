
use crate::chess_engine::piece::*;

use macroquad::prelude::*;

pub struct Logic;
    
impl Logic {
    pub fn get_legal_move(piece: Piece, pos: Vec2) -> Vec<Vec2> {
        let mut pos_vec: Vec<Vec2> = Vec::new();

        match piece.kind {
            PieceKind::BISHOP => {
                pos_vec = Self::get_bishop_legal(pos);
            }
            PieceKind::ROOK => {
                pos_vec = Self::get_rook_legal(pos);
            }
            PieceKind::KNIGHT => {
                pos_vec = Self::get_knight_legal(pos);
            }
            PieceKind::KING => {
                for i in -1..=1 {
                    for j in -1..=1 {
                        if !(i==0 && j==0) {
                            pos_vec.push(Vec2::new(pos.x+i as f32, pos.y+j as f32))
                        }
                    }
                }
            }
            PieceKind::QUEEN => {
                pos_vec.append(&mut Self::get_bishop_legal(pos));
                pos_vec.append(&mut Self::get_rook_legal(pos));
            }
            PieceKind::PAWN => {
                
            }
        }

        return pos_vec;
    }

    fn get_bishop_legal(pos: Vec2) -> Vec<Vec2> {
        let mut pos_vec: Vec<Vec2> = Vec::new();

        return pos_vec;
    }

    fn get_rook_legal(pos: Vec2) -> Vec<Vec2>{
        let mut pos_vec: Vec<Vec2> = Vec::new();

        for i in 0..8 {
            if i as f32 != pos.y { pos_vec.push(Vec2::new(pos.x, i as f32)); }
            if i as f32 != pos.x { pos_vec.push(Vec2::new(i as f32, pos.y)); }
        }

        return pos_vec;
    }

    fn get_knight_legal(pos: Vec2) -> Vec<Vec2>{
        let mut pos_vec: Vec<Vec2> = Vec::new();

        for i in -1..1 {
            for j in -1..1 {
                let dir_x: i32 = if i==-1 { -1 } else { 1 };
                let dir_y: i32 = if j==-1 { -1 } else { 1 };
                
                pos_vec.push(Vec2::new(
                    (2 * dir_x) as f32 + pos.x,
                    dir_y as f32 + pos.y
                ));
                pos_vec.push(Vec2::new(
                    dir_x as f32 + pos.x,
                    (2 * dir_y) as f32 + pos.y
                ));
            }
        }
        
        return pos_vec;
    }
}
