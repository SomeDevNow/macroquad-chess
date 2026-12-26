
use crate::chess_engine::piece::*;
use crate::utils::quad::Quad;
use crate::chess_engine::logic::Logic;

use macroquad::prelude::*;
use std::collections::HashMap;

const GRID_SPACE: Vec2 = Vec2::new(0.0, 0.0);
const GRID_OFFSET: Vec2 = Vec2::new(192.0, 52.0);
const GRID_SIZE: f32 = 32.0;
const GRID_SCALE: f32 = 1.0;
const LOGIC_GRID_COLOR_1: Color = Color::from_hex(0xc6cc54);
const LOGIC_GRID_COLOR_2: Color = Color::from_hex(0x2c5e3b);

pub struct ChessEngine {
    grid_data: [[Option<Piece>; 8]; 8],
    logic_grid: [[bool; 8]; 8],
    remove_hashmap: HashMap<IVec2, Vec2>,
    click_piece: Option<(Piece, Vec2)>,
    current_turn: PieceColor,
    spritesheet: Vec<Quad>,
}

impl ChessEngine {
    pub fn new(spritesheet: Vec<Quad>) -> Self {
        return Self {
            grid_data: Self::create_new_grid(),
            logic_grid: [[false; 8]; 8],
            remove_hashmap: HashMap::new(),
            click_piece: None,
            current_turn: PieceColor::White,
            spritesheet: spritesheet,
        };
    }

    fn create_new_grid() -> [[Option<Piece>; 8]; 8] {
        let mut start_grid: [[Option<Piece>; 8]; 8] = [[None; 8]; 8];

        for i in 0..8 {
            start_grid[1][i] = Some(Piece::new(PieceColor::Black, PieceKind::Pawn));
            start_grid[6][i] = Some(Piece::new(PieceColor::White, PieceKind::Pawn));
            start_grid[0][i] = Self::set_start_row(PieceColor::Black, i);
            start_grid[7][i] = Self::set_start_row(PieceColor::White, i);
        }

        return start_grid;
    }

    fn set_start_row(color: PieceColor, index: usize) -> Option<Piece> {
        match index {
            0 | 7 => return Some(Piece::new(color, PieceKind::Rook)),
            1 | 6 => return Some(Piece::new(color, PieceKind::Knight)),
            2 | 5 => return Some(Piece::new(color, PieceKind::Bishop)),
            3 => return Some(Piece::new(color, PieceKind::Queen)),
            4 => return Some(Piece::new(color, PieceKind::King)),
            _ => return None,
        }
    }

    pub fn update(&mut self, scale: f32, pillar_x: f32, pillar_y: f32) {
        if is_mouse_button_pressed(MouseButton::Left) {         
            let mut mouse_pos = mouse_position();
            mouse_pos.0 = (mouse_pos.0 - pillar_x) / scale;
            mouse_pos.1 = (mouse_pos.1 - pillar_y) / scale;
            mouse_pos.0 -= 196.0;
            mouse_pos.1 -= 56.0;

            if mouse_pos.0 >= 0.0 && mouse_pos.1 >= 0.0 && mouse_pos.0 < 256.0 && mouse_pos.1 < 256.0 {
                let mouse_grid = ((mouse_pos.0/32.0).floor(), (mouse_pos.1/32.0).floor());           
                
                if let Some(piece) = self.grid_data[mouse_grid.1 as usize][mouse_grid.0 as usize] {
                    if piece.color == self.current_turn {
                        self.logic_grid = Self::clear_logic_grid();
                        self.remove_hashmap = HashMap::new();
                        
                        self.click_piece = Some((piece, Vec2::new(mouse_grid.0, mouse_grid.1)));
                        let (logic_pos_vec, logic_rem_vec) = Logic::get_legal_move(self.grid_data, Vec2::new(mouse_grid.0, mouse_grid.1));
        
                        for pos in logic_pos_vec.iter() {
                            self.logic_grid[pos.y as usize][pos.x as usize] = true;
                        }

                        for i in 0..logic_rem_vec.len() {
                            self.remove_hashmap.insert(logic_pos_vec[i+1].as_ivec2(), logic_rem_vec[i]);
                        }
                    }
                }          
                for i in 0..8 {
                    for j in 0..8 {
                        if self.logic_grid[i][j] && mouse_grid.1 == i as f32 && mouse_grid.0 == j as f32 {
                            if let Some(click_piece) = self.click_piece {
                                self.grid_data[click_piece.1.y as usize][click_piece.1.x as usize] = None;
                                self.grid_data[i][j] = Some(click_piece.0.clone());
        
                                self.logic_grid = Self::clear_logic_grid();
                                self.current_turn = if self.current_turn == PieceColor::White { PieceColor::Black } else { PieceColor::White };

                                if let Some(&piece) = self.remove_hashmap.get(&IVec2::new(j as i32, i as i32)) {
                                    self.grid_data[piece.y as usize][piece.x as usize] = None; 
                                }
                                
                                self.remove_hashmap = HashMap::new();

                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    fn clear_logic_grid() -> [[bool; 8]; 8] { return [[false; 8]; 8]; }

    pub fn draw(&self) {
        Self::draw_logic_grids(&self);

        for i in 0..8 {
            for j in 0..8 {
                if let Some(piece) = &self.grid_data[i][j] {
                    let piece_number = piece.get_number_value() as usize;

                    if let Some(quad) = &self.spritesheet.get(piece_number - 1) {
                        let quad_x = 196.0 + (j * 32) as f32;
                        let quad_y = 56.0 + (i * 32) as f32;

                        quad.draw(Vec2::new(quad_x, quad_y));
                    }
                }
            }
        }
    }

    fn draw_logic_grids(&self) {
        for i in 0..8 {
            for j in 0..8 {
                let current_grid = self.logic_grid[i][j];

                if current_grid == true {
                    draw_rectangle(
                        GRID_OFFSET.x + GRID_SCALE * ((GRID_SPACE.x + GRID_SIZE) * j as f32),
                        GRID_OFFSET.y + GRID_SCALE * ((GRID_SPACE.y + GRID_SIZE) * i as f32),
                        GRID_SCALE * GRID_SIZE,
                        GRID_SCALE * GRID_SIZE,
                        if (i + j) % 2 == 0 {
                            LOGIC_GRID_COLOR_1
                        } else {
                            LOGIC_GRID_COLOR_2
                        },
                    );
                }
            }
        }
    }
}
