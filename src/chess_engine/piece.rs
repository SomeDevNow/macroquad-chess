
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum PieceColor {
    WHITE = 0,
    BLACK = 10,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum PieceKind {
    PAWN = 1,
    KNIGHT,
    BISHOP,
    ROOK,
    QUEEN,
    KING,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Piece { pub color: PieceColor, pub kind: PieceKind }

impl Piece {
    pub fn new(color: PieceColor, kind: PieceKind) -> Self {
        return Self { color: color, kind: kind };
    }

    pub fn get_number_value(&self) -> i32 {
        let color_int = self.color as i32;
        let kind_int = self.kind as i32;

        return color_int + kind_int;
    }
}
