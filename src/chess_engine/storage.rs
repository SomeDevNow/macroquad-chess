
use crate::chess_engine::piece::*;

pub struct Storage {
    grid_data: [[Option<Piece>; 8]; 8],
}

impl Storage {
    pub fn new() -> Self {
        let mut start_grid:[[Option<Piece>; 8]; 8] = [[None; 8]; 8];

        for i in 0..8 {
            start_grid[1][i] = Some(Piece::new(PieceColor::BLACK, PieceKind::PAWN));  
            start_grid[6][i] = Some(Piece::new(PieceColor::BLACK, PieceKind::PAWN));   

            start_grid[0][i] = Self::set_start_row(PieceColor::BLACK, i);
            start_grid[7][i] = Self::set_start_row(PieceColor::WHITE, i);
        } 

        return Self {grid_data: start_grid};
    }

    fn set_start_row(color: PieceColor, index: usize) -> Option<Piece>{
        match index {
            0 | 7 => return Some(Piece::new(color, PieceKind::ROOK)),
            1 | 6 => return Some(Piece::new(color, PieceKind::KNIGHT)),
            2 | 5 => return Some(Piece::new(color, PieceKind::BISHOP)),
            3 => return Some(Piece::new(color, PieceKind::QUEEN)),
            4 => return Some(Piece::new(color, PieceKind::KING)),
            _ => return None,
        }
    }

    pub fn reset_grid(&mut self) {
        
    }
}   