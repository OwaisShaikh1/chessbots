#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White = 0,
    Black = 1,
}

impl Color {
    #[inline]
    pub fn opposite(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }

    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceType {
    Pawn = 0,
    Knight = 1,
    Bishop = 2,
    Rook = 3,
    Queen = 4,
    King = 5,
}

impl PieceType {
    #[inline]
    pub fn index(self) -> usize {
        self as usize
    }
}

pub type Bitboard = u64;

#[inline]
pub fn row(sq: u8) -> usize {
    (sq / 8) as usize
}

#[inline]
pub fn col(sq: u8) -> usize {
    (sq % 8) as usize
}

#[inline]
pub fn sq_to_str(sq: u8) -> String {
    let file = ((sq % 8) + b'a') as char;
    let rank = ((sq / 8) + b'1') as char;
    format!("{}{}", file, rank)
}

pub fn str_to_sq(s: &str) -> Option<u8> {
    if s.len() != 2 {
        return None;
    }
    let bytes = s.as_bytes();
    let file = bytes[0].wrapping_sub(b'a');
    let rank = bytes[1].wrapping_sub(b'1');
    if file < 8 && rank < 8 {
        Some(rank * 8 + file)
    } else {
        None
    }
}
