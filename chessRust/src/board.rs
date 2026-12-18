use crate::types::{col, row, sq_to_str, Bitboard, Color, PieceType};

// Castling Bit Flags
pub const WK_CASTLE: u8 = 1 << 0;
pub const WQ_CASTLE: u8 = 1 << 1;
pub const BK_CASTLE: u8 = 1 << 2;
pub const BQ_CASTLE: u8 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Board {
    pub pieces: [[Bitboard; 6]; 2], // [Color][PieceType]
    pub occupancy: [Bitboard; 3],   // [White, Black, Both]
    pub side_to_move: Color,
    pub en_passant_sq: Option<u8>,
    pub castling_rights: u8,
    pub halfmove_clock: u8,
    pub fullmove_number: u16,
}

impl Board {
    pub fn empty() -> Self {
        Self {
            pieces: [[0; 6]; 2],
            occupancy: [0; 3],
            side_to_move: Color::White,
            en_passant_sq: None,
            castling_rights: 0,
            halfmove_clock: 0,
            fullmove_number: 1,
        }
    }

    pub fn set_piece(&mut self, color: Color, piece: PieceType, sq: u8) {
        let bit = 1u64 << sq;
        self.pieces[color.index()][piece.index()] |= bit;
        self.occupancy[color.index()] |= bit;
        self.occupancy[2] |= bit;
    }

    pub fn remove_piece(&mut self, sq: u8) -> Option<(Color, PieceType)> {
        let bit = 1u64 << sq;
        if (self.occupancy[2] & bit) == 0 {
            return None;
        }

        for c in [Color::White, Color::Black] {
            if (self.occupancy[c.index()] & bit) != 0 {
                for p in [
                    PieceType::Pawn,
                    PieceType::Knight,
                    PieceType::Bishop,
                    PieceType::Rook,
                    PieceType::Queen,
                    PieceType::King,
                ] {
                    if (self.pieces[c.index()][p.index()] & bit) != 0 {
                        self.pieces[c.index()][p.index()] &= !bit;
                        self.occupancy[c.index()] &= !bit;
                        self.occupancy[2] &= !bit;
                        return Some((c, p));
                    }
                }
            }
        }
        None
    }

    pub fn piece_at(&self, sq: u8) -> Option<(Color, PieceType)> {
        let bit = 1u64 << sq;
        if (self.occupancy[2] & bit) == 0 {
            return None;
        }

        for c in [Color::White, Color::Black] {
            if (self.occupancy[c.index()] & bit) != 0 {
                for p in [
                    PieceType::Pawn,
                    PieceType::Knight,
                    PieceType::Bishop,
                    PieceType::Rook,
                    PieceType::Queen,
                    PieceType::King,
                ] {
                    if (self.pieces[c.index()][p.index()] & bit) != 0 {
                        return Some((c, p));
                    }
                }
            }
        }
        None
    }

    pub fn start_pos() -> Self {
        let mut b = Self::empty();
        b.side_to_move = Color::White;
        b.castling_rights = WK_CASTLE | WQ_CASTLE | BK_CASTLE | BQ_CASTLE;

        // Pawns
        for c in 0..8 {
            b.set_piece(Color::White, PieceType::Pawn, 8 + c);
            b.set_piece(Color::Black, PieceType::Pawn, 48 + c);
        }

        // Rooks
        b.set_piece(Color::White, PieceType::Rook, 0);
        b.set_piece(Color::White, PieceType::Rook, 7);
        b.set_piece(Color::Black, PieceType::Rook, 56);
        b.set_piece(Color::Black, PieceType::Rook, 63);

        // Knights
        b.set_piece(Color::White, PieceType::Knight, 1);
        b.set_piece(Color::White, PieceType::Knight, 6);
        b.set_piece(Color::Black, PieceType::Knight, 57);
        b.set_piece(Color::Black, PieceType::Knight, 62);

        // Bishops
        b.set_piece(Color::White, PieceType::Bishop, 2);
        b.set_piece(Color::White, PieceType::Bishop, 5);
        b.set_piece(Color::Black, PieceType::Bishop, 58);
        b.set_piece(Color::Black, PieceType::Bishop, 61);

        // Queens
        b.set_piece(Color::White, PieceType::Queen, 3);
        b.set_piece(Color::Black, PieceType::Queen, 59);

        // Kings
        b.set_piece(Color::White, PieceType::King, 4);
        b.set_piece(Color::Black, PieceType::King, 60);

        b
    }

    pub fn print_ascii(&self) {
        println!("\n  +---+---+---+---+---+---+---+---+");
        for r in (0..8).rev() {
            print!("{} |", r + 1);
            for c in 0..8 {
                let sq = (r * 8 + c) as u8;
                let ch = match self.piece_at(sq) {
                    Some((Color::White, PieceType::Pawn)) => 'P',
                    Some((Color::White, PieceType::Knight)) => 'N',
                    Some((Color::White, PieceType::Bishop)) => 'B',
                    Some((Color::White, PieceType::Rook)) => 'R',
                    Some((Color::White, PieceType::Queen)) => 'Q',
                    Some((Color::White, PieceType::King)) => 'K',
                    Some((Color::Black, PieceType::Pawn)) => 'p',
                    Some((Color::Black, PieceType::Knight)) => 'n',
                    Some((Color::Black, PieceType::Bishop)) => 'b',
                    Some((Color::Black, PieceType::Rook)) => 'r',
                    Some((Color::Black, PieceType::Queen)) => 'q',
                    Some((Color::Black, PieceType::King)) => 'k',
                    None => ' ',
                };
                print!(" {} |", ch);
            }
            println!("\n  +---+---+---+---+---+---+---+---+");
        }
        println!("    a   b   c   d   e   f   g   h\n");
        println!("Turn: {:?}", self.side_to_move);
    }
}
