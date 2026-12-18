use crate::board::Board;
use crate::moves::ChessMove;
use crate::types::{col, row, Bitboard, Color, PieceType};

const KNIGHT_OFFSETS: [(i8, i8); 8] = [
    (2, 1),
    (2, -1),
    (-2, 1),
    (-2, -1),
    (1, 2),
    (1, -2),
    (-1, 2),
    (-1, -2),
];

const KING_OFFSETS: [(i8, i8); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

const BISHOP_DIRECTIONS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const ROOK_DIRECTIONS: [(i8, i8); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn step_moves(
    sq: u8,
    own_occ: Bitboard,
    enemy_occ: Bitboard,
    offsets: &[(i8, i8)],
) -> Vec<ChessMove> {
    let mut moves = Vec::new();
    let r = row(sq) as i8;
    let c = col(sq) as i8;

    for (dr, dc) in offsets {
        let nr = r + dr;
        let nc = c + dc;
        if nr >= 0 && nr < 8 && nc >= 0 && nc < 8 {
            let target_sq = (nr * 8 + nc) as u8;
            let bit = 1u64 << target_sq;
            if (own_occ & bit) == 0 {
                let flag = if (enemy_occ & bit) != 0 {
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

pub fn knight_moves(sq: u8, own_occ: Bitboard, enemy_occ: Bitboard) -> Vec<ChessMove> {
    step_moves(sq, own_occ, enemy_occ, &KNIGHT_OFFSETS)
}

pub fn king_moves(sq: u8, own_occ: Bitboard, enemy_occ: Bitboard) -> Vec<ChessMove> {
    step_moves(sq, own_occ, enemy_occ, &KING_OFFSETS)
}

fn sliding_moves(
    sq: u8,
    own_occ: Bitboard,
    enemy_occ: Bitboard,
    directions: &[(i8, i8)],
) -> Vec<ChessMove> {
    let mut moves = Vec::new();
    let start_row = row(sq) as i8;
    let start_col = col(sq) as i8;

    for (dr, dc) in directions {
        let mut r = start_row + dr;
        let mut c = start_col + dc;

        while (0..8).contains(&r) && (0..8).contains(&c) {
            let target_sq = (r * 8 + c) as u8;
            let bit = 1u64 << target_sq;
            if (own_occ & bit) != 0 {
                break;
            }

            let is_capture = (enemy_occ & bit) != 0;
            let flag = if is_capture {
                ChessMove::FLAG_CAPTURE
            } else {
                ChessMove::FLAG_QUIET
            };
            moves.push(ChessMove::new(sq, target_sq, flag));

            if is_capture {
                break;
            }

            r += dr;
            c += dc;
        }
    }

    moves
}

pub fn bishop_moves(sq: u8, own_occ: Bitboard, enemy_occ: Bitboard) -> Vec<ChessMove> {
    sliding_moves(sq, own_occ, enemy_occ, &BISHOP_DIRECTIONS)
}

pub fn rook_moves(sq: u8, own_occ: Bitboard, enemy_occ: Bitboard) -> Vec<ChessMove> {
    sliding_moves(sq, own_occ, enemy_occ, &ROOK_DIRECTIONS)
}

pub fn queen_moves(sq: u8, own_occ: Bitboard, enemy_occ: Bitboard) -> Vec<ChessMove> {
    sliding_moves(
        sq,
        own_occ,
        enemy_occ,
        &[
            BISHOP_DIRECTIONS[0],
            BISHOP_DIRECTIONS[1],
            BISHOP_DIRECTIONS[2],
            BISHOP_DIRECTIONS[3],
            ROOK_DIRECTIONS[0],
            ROOK_DIRECTIONS[1],
            ROOK_DIRECTIONS[2],
            ROOK_DIRECTIONS[3],
        ],
    )
}

pub fn is_square_attacked(board: &Board, sq: u8, by_color: Color) -> bool {
    let target_row = row(sq) as i8;
    let target_col = col(sq) as i8;
    let pawn_source_row = target_row - if by_color == Color::White { 1 } else { -1 };

    for source_col in [target_col - 1, target_col + 1] {
        if (0..8).contains(&pawn_source_row) && (0..8).contains(&source_col) {
            let source_sq = (pawn_source_row * 8 + source_col) as u8;
            if board.pieces[by_color.index()][PieceType::Pawn.index()] & (1u64 << source_sq) != 0 {
                return true;
            }
        }
    }

    for (dr, dc) in KNIGHT_OFFSETS {
        let source_row = target_row + dr;
        let source_col = target_col + dc;
        if (0..8).contains(&source_row) && (0..8).contains(&source_col) {
            let source_sq = (source_row * 8 + source_col) as u8;
            if board.pieces[by_color.index()][PieceType::Knight.index()] & (1u64 << source_sq) != 0
            {
                return true;
            }
        }
    }

    for (dr, dc) in KING_OFFSETS {
        let source_row = target_row + dr;
        let source_col = target_col + dc;
        if (0..8).contains(&source_row) && (0..8).contains(&source_col) {
            let source_sq = (source_row * 8 + source_col) as u8;
            if board.pieces[by_color.index()][PieceType::King.index()] & (1u64 << source_sq) != 0 {
                return true;
            }
        }
    }

    for (directions, slider_types) in [
        (
            &BISHOP_DIRECTIONS[..],
            [PieceType::Bishop, PieceType::Queen],
        ),
        (&ROOK_DIRECTIONS[..], [PieceType::Rook, PieceType::Queen]),
    ] {
        for (dr, dc) in directions {
            let mut r = target_row + dr;
            let mut c = target_col + dc;
            while (0..8).contains(&r) && (0..8).contains(&c) {
                let source_sq = (r * 8 + c) as u8;
                if let Some((color, piece)) = board.piece_at(source_sq) {
                    if color == by_color && slider_types.contains(&piece) {
                        return true;
                    }
                    break;
                }
                r += dr;
                c += dc;
            }
        }
    }

    false
}

pub fn checked_king_square(board: &Board, color: Color) -> Option<u8> {
    let king_bb = board.pieces[color.index()][PieceType::King.index()];
    if king_bb == 0 {
        return None;
    }

    let king_sq = king_bb.trailing_zeros() as u8;
    is_square_attacked(board, king_sq, color.opposite()).then_some(king_sq)
}

fn piece_moves(
    board: &Board,
    piece: PieceType,
    generator: fn(u8, Bitboard, Bitboard) -> Vec<ChessMove>,
) -> Vec<ChessMove> {
    let us = board.side_to_move;
    let own_occ = board.occupancy[us.index()];
    let enemy_occ = board.occupancy[us.opposite().index()];
    let piece_bb = board.pieces[us.index()][piece.index()];
    let mut moves = Vec::new();

    for sq in 0..64 {
        if (piece_bb & (1u64 << sq)) != 0 {
            moves.extend(generator(sq, own_occ, enemy_occ));
        }
    }

    moves
}

pub fn generate_pseudo_legal_moves(board: &Board) -> Vec<ChessMove> {
    let mut moves = Vec::new();
    let us = board.side_to_move;
    let them = us.opposite();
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
                    let ep_capture_sq = match us {
                        Color::White => to_cap.checked_sub(8),
                        Color::Black => to_cap.checked_add(8).filter(|sq| *sq < 64),
                    };
                    let is_ep = board.en_passant_sq == Some(to_cap)
                        && ep_capture_sq.and_then(|capture_sq| board.piece_at(capture_sq))
                            == Some((them, PieceType::Pawn));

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

    // 2. Leaping and sliding pieces
    moves.extend(piece_moves(board, PieceType::Knight, knight_moves));
    moves.extend(piece_moves(board, PieceType::Bishop, bishop_moves));
    moves.extend(piece_moves(board, PieceType::Rook, rook_moves));
    moves.extend(piece_moves(board, PieceType::Queen, queen_moves));
    moves.extend(piece_moves(board, PieceType::King, king_moves));

    moves.retain(|mv| board.piece_at(mv.to()) != Some((them, PieceType::King)));

    moves
}

pub fn generate_legal_moves(board: &Board) -> Vec<ChessMove> {
    let us = board.side_to_move;

    generate_pseudo_legal_moves(board)
        .into_iter()
        .filter(|mv| {
            let mut next_board = *board;
            let Some((color, piece)) = next_board.remove_piece(mv.from()) else {
                return false;
            };
            if mv.flag() == ChessMove::FLAG_EP {
                let captured_sq = if color == Color::White {
                    mv.to() - 8
                } else {
                    mv.to() + 8
                };
                next_board.remove_piece(captured_sq);
            } else {
                next_board.remove_piece(mv.to());
            }
            next_board.set_piece(color, piece, mv.to());

            checked_king_square(&next_board, us).is_none()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_board_move_counts_match_piece_patterns() {
        assert_eq!(knight_moves(27, 0, 0).len(), 8);
        assert_eq!(bishop_moves(27, 0, 0).len(), 13);
        assert_eq!(rook_moves(27, 0, 0).len(), 14);
        assert_eq!(queen_moves(27, 0, 0).len(), 27);
        assert_eq!(king_moves(27, 0, 0).len(), 8);
    }

    #[test]
    fn sliding_moves_stop_at_pieces_and_mark_captures() {
        let own_occ = 1u64 << 16;
        let enemy_occ = 1u64 << 3;
        let moves = rook_moves(0, own_occ, enemy_occ);

        assert!(moves.iter().any(|mv| mv.to() == 8));
        assert!(!moves.iter().any(|mv| mv.to() == 16));
        assert!(moves
            .iter()
            .any(|mv| { mv.to() == 3 && mv.flag() == ChessMove::FLAG_CAPTURE }));
        assert!(!moves.iter().any(|mv| mv.to() == 4));
    }

    #[test]
    fn pawn_attacks_empty_squares() {
        let mut board = Board::empty();
        board.set_piece(Color::Black, PieceType::Pawn, 35);

        assert!(is_square_attacked(&board, 28, Color::Black));
    }

    #[test]
    fn king_cannot_move_into_a_rook_attack() {
        let mut board = Board::empty();
        board.set_piece(Color::White, PieceType::King, 27);
        board.set_piece(Color::Black, PieceType::Rook, 59);
        board.set_piece(Color::Black, PieceType::King, 63);

        let moves = generate_legal_moves(&board);
        assert!(!moves.iter().any(|mv| mv.from() == 27 && mv.to() == 35));
        assert!(moves.iter().any(|mv| mv.from() == 27 && mv.to() == 26));
    }

    #[test]
    fn king_cannot_capture_a_piece_defended_by_a_slider() {
        let mut board = Board::empty();
        board.set_piece(Color::White, PieceType::King, 1);
        board.set_piece(Color::Black, PieceType::Rook, 0);
        board.set_piece(Color::Black, PieceType::Bishop, 54);
        board.set_piece(Color::Black, PieceType::King, 63);

        let moves = generate_legal_moves(&board);
        assert!(!moves.iter().any(|mv| mv.from() == 1 && mv.to() == 0));
    }

    #[test]
    fn non_king_move_must_resolve_check() {
        let mut board = Board::empty();
        board.set_piece(Color::White, PieceType::King, 4);
        board.set_piece(Color::White, PieceType::Bishop, 18);
        board.set_piece(Color::Black, PieceType::Rook, 60);
        board.set_piece(Color::Black, PieceType::King, 56);

        let moves = generate_legal_moves(&board);
        assert!(moves.iter().any(|mv| mv.from() == 18 && mv.to() == 36));
        assert!(!moves.iter().any(|mv| mv.from() == 18 && mv.to() == 25));
    }

    #[test]
    fn pinned_piece_cannot_expose_its_king() {
        let mut board = Board::empty();
        board.set_piece(Color::White, PieceType::King, 4);
        board.set_piece(Color::White, PieceType::Rook, 12);
        board.set_piece(Color::Black, PieceType::Rook, 60);
        board.set_piece(Color::Black, PieceType::King, 56);

        let moves = generate_legal_moves(&board);
        assert!(!moves.iter().any(|mv| mv.from() == 12 && mv.to() == 13));
        assert!(moves.iter().any(|mv| mv.from() == 12 && mv.to() == 20));
    }

    #[test]
    fn en_passant_move_is_generated() {
        let mut board = Board::empty();
        board.set_piece(Color::White, PieceType::King, 4);
        board.set_piece(Color::White, PieceType::Pawn, 36);
        board.set_piece(Color::Black, PieceType::Pawn, 35);
        board.set_piece(Color::Black, PieceType::King, 60);
        board.en_passant_sq = Some(43);

        let moves = generate_legal_moves(&board);
        assert!(moves
            .iter()
            .any(|mv| { mv.from() == 36 && mv.to() == 43 && mv.flag() == ChessMove::FLAG_EP }));
    }

    #[test]
    fn en_passant_is_rejected_if_removing_the_pawn_exposes_the_king() {
        let mut board = Board::empty();
        board.set_piece(Color::White, PieceType::King, 36);
        board.set_piece(Color::White, PieceType::Pawn, 37);
        board.set_piece(Color::Black, PieceType::Pawn, 38);
        board.set_piece(Color::Black, PieceType::Rook, 39);
        board.set_piece(Color::Black, PieceType::King, 56);
        board.en_passant_sq = Some(46);

        let moves = generate_legal_moves(&board);
        assert!(!moves
            .iter()
            .any(|mv| { mv.from() == 37 && mv.to() == 46 && mv.flag() == ChessMove::FLAG_EP }));
    }
}
