
use crate::chess_engine::piece::*;

use macroquad::prelude::*;

pub struct Logic;
    
impl Logic {
    pub fn get_legal_move(grid_data: [[Option<Piece>; 8]; 8], pos: Vec2) -> (Vec<Vec2>, Vec<Vec2>) {
        if let Some(piece) = grid_data[pos.y as usize][pos.x as usize] {
            let mut pos_vec: Vec<Vec2> = Vec::new();
            let mut rem_vec: Vec<Vec2> = Vec::new();
    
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
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x - 1.0, pos.y - 1.0)) && Self::pawn_take_check(grid_data, Vec2::new(pos.x - 1.0, pos.y - 1.0), piece.color).0 {
                                 pos_vec.push(Vec2::new(pos.x - 1.0, pos.y - 1.0));
                                 if Self::pawn_take_check(grid_data, Vec2::new(pos.x - 1.0, pos.y - 1.0), piece.color).1 {
                                     rem_vec.push(Vec2::new(pos.x - 1.0, pos.y));
                                 }
                            }
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x + 1.0, pos.y - 1.0)) && Self::pawn_take_check(grid_data, Vec2::new(pos.x + 1.0, pos.y - 1.0), piece.color).0 {
                                 pos_vec.push(Vec2::new(pos.x + 1.0, pos.y - 1.0));
                                 if Self::pawn_take_check(grid_data, Vec2::new(pos.x + 1.0, pos.y - 1.0), piece.color).1 {
                                     rem_vec.push(Vec2::new(pos.x + 1.0, pos.y));
                                 }
                            }
                        }
                        PieceColor::Black => {
                            if pos.y == 1.0 {
                                pos_vec.push(Vec2::new(pos.x, pos.y + 2.0));
                            }
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x, pos.y + 1.0)) { pos_vec.push(Vec2::new(pos.x, pos.y + 1.0)); }
    
                            // add grid checking for taking but remove later unless take or en pessant
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x - 1.0, pos.y + 1.0)) && Self::pawn_take_check(grid_data, Vec2::new(pos.x - 1.0, pos.y + 1.0), piece.color).0 {
                                 pos_vec.push(Vec2::new(pos.x - 1.0, pos.y + 1.0));
                                 if Self::pawn_take_check(grid_data, Vec2::new(pos.x - 1.0, pos.y + 1.0), piece.color).1 {
                                     rem_vec.push(Vec2::new(pos.x - 1.0, pos.y));
                                 }
                            }
                            if Self::check_boundaries(grid_data, Vec2::new(pos.x + 1.0, pos.y + 1.0)) && Self::pawn_take_check(grid_data, Vec2::new(pos.x + 1.0, pos.y + 1.0), piece.color).0 {
                                 pos_vec.push(Vec2::new(pos.x + 1.0, pos.y + 1.0));
                                 if Self::pawn_take_check(grid_data, Vec2::new(pos.x + 1.0, pos.y + 1.0), piece.color).1 {
                                     rem_vec.push(Vec2::new(pos.x + 1.0, pos.y));
                                 }
                            }
                        }
                    }               
                }
            }
    
            return (pos_vec, rem_vec);
        }
        else {
            return (Vec::new(), Vec::new());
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
        let mut friendly_fire_check: bool = true;

        if boundary_check { 
            if let Some(piece) = grid_data[pos.y as usize][pos.x as usize] {
                match piece.kind {
                    PieceKind::Pawn | PieceKind::King | PieceKind::Knight => {
                                            
                    }
                    _ => {
                        
                    }
                }
            }
        }
        
        return boundary_check && friendly_fire_check;
    }

    fn check_for_check(grid_data: [[Option<Piece>; 8]; 8], pos: Vec2) -> bool {
        let mut is_in_check: bool = false;

        if let Some(piece) = grid_data[pos.y as usize][pos.x as usize] {       
            let mut self_king_pos: Vec2 = Vec2::new(0.0, 0.0);
            for i in 0..8{
                for j in 0..8 {
                    let i_usize = i as usize;
                    let j_usize = j as usize;

                    if let Some(current_piece) = grid_data[i_usize][j_usize] {
                        if current_piece.kind == PieceKind::King && current_piece.color == piece.color {
                            self_king_pos = Vec2::new(j as f32, i as f32);
                            break;
                        }
                    }
                }
            }

            let new_grid = grid_data.clone();
            new_grid[pos.y as usize][pos.x as usize] == None;
            
        }

        return is_in_check;
    }

    fn pawn_take_check(grid_data: [[Option<Piece>; 8]; 8], pos: Vec2, color: PieceColor) -> (bool, bool) { // two bools, first is take, second is en pessant
        if let Some(piece) = grid_data[pos.y as usize][pos.x as usize] {
            if color != piece.color {
                return (true, false);
            } else {
                return (false, false);
            }
        } else {
            if let Some(piece) = grid_data[(pos.y + 1.0) as usize][pos.x as usize] {
                if piece.kind == PieceKind::Pawn {
                     if color == PieceColor::White && piece.color == PieceColor::Black {
                        if pos.y == 2.0 {
                            return (true, true);
                        }
                    }
                }
            } else if let Some(piece) = grid_data[(pos.y - 1.0) as usize][pos.x as usize] {
                if piece.kind == PieceKind::Pawn {
                    if color == PieceColor::Black && piece.color == PieceColor::White {
                        if pos.y == 5.0 {
                            return (true, true);
                        }
                    }
                }
            }
            return (false, false);
        }
    }
}
