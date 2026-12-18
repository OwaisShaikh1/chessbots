use crate::board::Board;
use crate::types::{Color, PieceType};

// Standard Piece Values in Centipawns
pub const PAWN_VALUE: i32 = 100;
pub const KNIGHT_VALUE: i32 = 320;
pub const BISHOP_VALUE: i32 = 330;
pub const ROOK_VALUE: i32 = 500;
pub const QUEEN_VALUE: i32 = 900;
pub const KING_VALUE: i32 = 20000;

pub fn evaluate(board: &Board) -> i32 {
    let mut score = 0;

    for p_type in [
        (PieceType::Pawn, PAWN_VALUE),
        (PieceType::Knight, KNIGHT_VALUE),
        (PieceType::Bishop, BISHOP_VALUE),
        (PieceType::Rook, ROOK_VALUE),
        (PieceType::Queen, QUEEN_VALUE),
        (PieceType::King, KING_VALUE),
    ] {
        let white_count = board.pieces[Color::White.index()][p_type.0.index()].count_ones() as i32;
        let black_count = board.pieces[Color::Black.index()][p_type.0.index()].count_ones() as i32;

        score += (white_count - black_count) * p_type.1;
    }

    if board.side_to_move == Color::White {
        score
    } else {
        -score
    }
}
