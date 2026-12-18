use crate::board::{Board, BK_CASTLE, BQ_CASTLE, WK_CASTLE, WQ_CASTLE};
use crate::moves::ChessMove;
use crate::types::{col, row, Bitboard, Color, PieceType};

// Pre-computed step patterns for Knights & Kings
pub fn knight_moves(sq: u8, own_occ: Bitboard) -> Vec<ChessMove> {
    let mut moves = Vec::new();
    let r = row(sq) as i8;
    let c = col(sq) as i8;

    let offsets: [(i8, i8); 8] = [
        (2, 1),
        (2, -1),
        (-2, 1),
        (-2, -1),
        (1, 2),
        (1, -2),
        (-1, 2),
        (-1, -2),
    ];

    for (dr, dc) in offsets {
        let nr = r + dr;
        let nc = c + dc;
        if nr >= 0 && nr < 8 && nc >= 0 && nc < 8 {
            let target_sq = (nr * 8 + nc) as u8;
            let bit = 1u64 << target_sq;
            if (own_occ & bit) == 0 {
                let flag = if (own_occ & bit) != 0 {
                    ChessMove::FLAG_CAPTURE
                } else {
                    ChessMove::FLAG_QUIET
                };
                moves.push(ChessMove::new(sq, target_sq, flag));
            }
        }
    }
    moves
}

pub fn generate_pseudo_legal_moves(board: &Board) -> Vec<ChessMove> {
    let mut moves = Vec::new();
    let us = board.side_to_move;
    let them = us.opposite();
    let own_occ = board.occupancy[us.index()];
    let enemy_occ = board.occupancy[them.index()];
    let all_occ = board.occupancy[2];

    // 1. Pawn Moves
    let pawn_bb = board.pieces[us.index()][PieceType::Pawn.index()];
    for sq in 0..64 {
        if (pawn_bb & (1u64 << sq)) != 0 {
            let r = row(sq);
            let forward_dir: i8 = if us == Color::White { 8 } else { -8 };
            let start_rank = if us == Color::White { 1 } else { 6 };
            let promo_rank = if us == Color::White { 7 } else { 0 };

            // Forward step 1
            let to1 = (sq as i8 + forward_dir) as u8;
            if to1 < 64 && (all_occ & (1u64 << to1)) == 0 {
                if row(to1) == promo_rank {
                    moves.push(ChessMove::new(sq, to1, ChessMove::FLAG_PROMO_Q));
                    moves.push(ChessMove::new(sq, to1, ChessMove::FLAG_PROMO_R));
                    moves.push(ChessMove::new(sq, to1, ChessMove::FLAG_PROMO_B));
                    moves.push(ChessMove::new(sq, to1, ChessMove::FLAG_PROMO_N));
                } else {
                    moves.push(ChessMove::new(sq, to1, ChessMove::FLAG_QUIET));

                    // Double step
                    if r == start_rank {
                        let to2 = (sq as i8 + forward_dir * 2) as u8;
                        if (all_occ & (1u64 << to2)) == 0 {
                            moves.push(ChessMove::new(sq, to2, ChessMove::FLAG_DOUBLE_PAWN));
                        }
                    }
                }
            }

            // Pawn Captures (Left & Right diagonal)
            let cap_offsets: [i8; 2] = if us == Color::White { [7, 9] } else { [-9, -7] };
            for cap_offset in cap_offsets {
                let to_cap = (sq as i8 + cap_offset) as u8;
                if to_cap < 64 && (row(to_cap) as i8 - r as i8).abs() == 1 {
                    let is_enemy = (enemy_occ & (1u64 << to_cap)) != 0;
                    let is_ep = board.en_passant_sq == Some(to_cap);

                    if is_enemy {
                        if row(to_cap) == promo_rank {
                            moves.push(ChessMove::new(sq, to_cap, ChessMove::FLAG_PROMO_CAP_Q));
                            moves.push(ChessMove::new(sq, to_cap, ChessMove::FLAG_PROMO_CAP_R));
                            moves.push(ChessMove::new(sq, to_cap, ChessMove::FLAG_PROMO_CAP_B));
                            moves.push(ChessMove::new(sq, to_cap, ChessMove::FLAG_PROMO_CAP_N));
                        } else {
                            moves.push(ChessMove::new(sq, to_cap, ChessMove::FLAG_CAPTURE));
                        }
                    } else if is_ep {
                        moves.push(ChessMove::new(sq, to_cap, ChessMove::FLAG_EP));
                    }
                }
            }
        }
    }

    // 2. Knight Moves
    let knight_bb = board.pieces[us.index()][PieceType::Knight.index()];
    for sq in 0..64 {
        if (knight_bb & (1u64 << sq)) != 0 {
            moves.extend(knight_moves(sq, own_occ));
        }
    }

    moves
}
