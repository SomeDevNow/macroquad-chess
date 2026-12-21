
use crate::chess_engine::piece::*;

use macroquad::prelude::*;

pub struct Logic;
    
impl Logic {
    pub fn get_legal_move(grid_data: [[Option<Piece>; 8]; 8], pos: Vec2) -> Vec<Vec2> {
        if let Some(piece) = grid_data[pos.y as usize][pos.x as usize] {
            let mut pos_vec: Vec<Vec2> = Vec::new();
    
            match piece.kind {
                PieceKind::Bishop => {
                    pos_vec = Self::get_bishop_legal(grid_data, pos);
                }
                PieceKind::Rook => {
                    pos_vec = Self::get_rook_legal(grid_data, pos);
                }
                PieceKind::Knight => {
                    pos_vec = Self::get_knight_legal(grid_data, pos);
                }
                PieceKind::King => {
                    for i in -1..=1 {
                        for j in -1..=1 {
                            if !(i==0 && j==0) && Self::check_boundaries(grid_data, Vec2::new(pos.x+i as f32, pos.y+j as f32)){
                                pos_vec.push(Vec2::new(pos.x+i as f32, pos.y+j as f32))
                            }
                        }
                    }
                }
                PieceKind::Queen => {
                    pos_vec.append(&mut Self::get_bishop_legal(grid_data, pos));
                    pos_vec.append(&mut Self::get_rook_legal(grid_data, pos));
                }
                PieceKind::Pawn => {
                    match piece.color {
                        PieceColor::White => {
                            if pos.y == 6.0 {
                                pos_vec.push(Vec2::new(pos.x, pos.y - 2.0));
                            }
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x, pos.y - 1.0)) { pos_vec.push(Vec2::new(pos.x, pos.y - 1.0)); }
    
                            // add grid checking for taking but remove later unless take or en pessant
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x - 1.0, pos.y - 1.0)) { pos_vec.push(Vec2::new(pos.x - 1.0, pos.y - 1.0)); }
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x + 1.0, pos.y - 1.0)) { pos_vec.push(Vec2::new(pos.x + 1.0, pos.y - 1.0)); }
                        }
                        PieceColor::Black => {
                            if pos.y == 1.0 {
                                pos_vec.push(Vec2::new(pos.x, pos.y + 2.0));
                            }
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x, pos.y + 1.0)) { pos_vec.push(Vec2::new(pos.x, pos.y + 1.0)); }
    
                            // add grid checking for taking but remove later unless take or en pessant
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x - 1.0, pos.y + 1.0)) { pos_vec.push(Vec2::new(pos.x - 1.0, pos.y + 1.0)); }
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x + 1.0, pos.y + 1.0)) { pos_vec.push(Vec2::new(pos.x + 1.0, pos.y + 1.0)); }
                        }
                    }               
                }
            }
    
            return pos_vec;
        }
        else {
            return Vec::new();
        }
    }

    fn get_bishop_legal(grid_data: [[Option<Piece>; 8]; 8], pos: Vec2) -> Vec<Vec2> {
        let mut pos_vec: Vec<Vec2> = Vec::new();

        for i in 1..8 {
            let new_grid = Vec2::new(pos.x + (1*i) as f32, pos.y + (1*i) as f32);
            if !Self::check_boundaries(grid_data, new_grid) { break; }
            else if Self::check_boundaries(grid_data, new_grid) { pos_vec.push(new_grid)}
        }
        for i in 1..8 {
            let new_grid = Vec2::new(pos.x + (-1*i) as f32, pos.y + (1*i) as f32);
            if !Self::check_boundaries(grid_data, new_grid) { break; }
            else if Self::check_boundaries(grid_data, new_grid) { pos_vec.push(new_grid)}
        }
        for i in 1..8 {
            let new_grid = Vec2::new(pos.x + (1*i) as f32, pos.y + (-1*i) as f32);
            if !Self::check_boundaries(grid_data, new_grid) { break; }
            else if Self::check_boundaries(grid_data, new_grid) { pos_vec.push(new_grid)}
        }
        for i in 1..8 {
            let new_grid = Vec2::new(pos.x + (-1*i) as f32, pos.y + (-1*i) as f32);
            if !Self::check_boundaries(grid_data, new_grid) { break; }
            else if Self::check_boundaries(grid_data, new_grid) { pos_vec.push(new_grid)}
        }
        
        return pos_vec;
    }

    fn get_rook_legal(grid_data: [[Option<Piece>; 8]; 8], pos: Vec2) -> Vec<Vec2> {
        let mut pos_vec: Vec<Vec2> = Vec::new();

        for i in 1..8 {
            let new_grid = Vec2::new(pos.x + (1*i) as f32, pos.y);
            if !Self::check_boundaries(grid_data, new_grid) { break; }
            else if Self::check_boundaries(grid_data, new_grid) { pos_vec.push(new_grid); }
        }
        for i in 1..8 {
            let new_grid = Vec2::new(pos.x + (-1*i) as f32, pos.y);
            if !Self::check_boundaries(grid_data, new_grid) { break; }
            else if Self::check_boundaries(grid_data, new_grid) { pos_vec.push(new_grid); }
        }
        for i in 1..8 {
            let new_grid = Vec2::new(pos.x, pos.y + (1*i) as f32);
            if !Self::check_boundaries(grid_data, new_grid) { break; }
            else if Self::check_boundaries(grid_data, new_grid) { pos_vec.push(new_grid); }
        }
        for i in 1..8 {
            let new_grid = Vec2::new(pos.x, pos.y + (-1*i) as f32);
            if !Self::check_boundaries(grid_data, new_grid) { break; }
            else if Self::check_boundaries(grid_data, new_grid) { pos_vec.push(new_grid); }
        }

        return pos_vec;
    }

    fn get_knight_legal(grid_data: [[Option<Piece>; 8]; 8], pos: Vec2) -> Vec<Vec2> {
        let mut pos_vec: Vec<Vec2> = Vec::new();

        for i in -1..1 {
            for j in -1..1 {
                let dir_x: i32 = if i==-1 { -1 } else { 1 };
                let dir_y: i32 = if j==-1 { -1 } else { 1 };

                if Self::check_boundaries(grid_data, Vec2::new((2 * dir_x) as f32 + pos.x, dir_y as f32 + pos.y)) {
                    pos_vec.push(Vec2::new(
                        (2 * dir_x) as f32 + pos.x,
                        dir_y as f32 + pos.y
                    ));
                }
                if Self::check_boundaries(grid_data, Vec2::new(dir_x as f32 + pos.x, (2 * dir_y) as f32 + pos.y)) {
                    pos_vec.push(Vec2::new(
                        dir_x as f32 + pos.x,
                        (2 * dir_y) as f32 + pos.y
                    ));
                }
            }
        }
        
        return pos_vec;
    }

    fn check_boundaries(grid_data: [[Option<Piece>; 8]; 8], pos: Vec2) -> bool {
        let boundary_check = !(pos.x < 0.0 || pos.x >= 8.0 || pos.y < 0.0 || pos.y >= 8.0);
        return boundary_check;
    }
}
