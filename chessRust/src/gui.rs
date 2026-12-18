use crate::board::Board;
use crate::generator::{checked_king_square, generate_legal_moves};
use crate::moves::ChessMove;
use crate::types::{Color, PieceType};
use eframe::egui;

pub struct ChessApp {
    pub board: Board,
    pub selected: Option<u8>,
    pub legal_moves: Vec<ChessMove>,
}

impl ChessApp {
    pub fn new() -> Self {
        let board = Board::start_pos();
        Self {
            board,
            selected: None,
            legal_moves: Vec::new(),
        }
    }

    fn piece_symbol(&self, sq: u8) -> &'static str {
        match self.board.piece_at(sq) {
            Some((Color::White, PieceType::Pawn)) => "♙",
            Some((Color::White, PieceType::Knight)) => "♘",
            Some((Color::White, PieceType::Bishop)) => "♗",
            Some((Color::White, PieceType::Rook)) => "♖",
            Some((Color::White, PieceType::Queen)) => "♕",
            Some((Color::White, PieceType::King)) => "♔",

            Some((Color::Black, PieceType::Pawn)) => "♟",
            Some((Color::Black, PieceType::Knight)) => "♞",
            Some((Color::Black, PieceType::Bishop)) => "♝",
            Some((Color::Black, PieceType::Rook)) => "♜",
            Some((Color::Black, PieceType::Queen)) => "♛",
            Some((Color::Black, PieceType::King)) => "♚",

            None => "",
        }
    }

    fn click_square(&mut self, sq: u8) {
        if let Some(selected_sq) = self.selected {
            // Check if clicking a destination square for selected piece
            if let Some(mv) = self
                .legal_moves
                .iter()
                .find(|m| m.from() == selected_sq && m.to() == sq)
                .cloned()
            {
                // Make move (Simplified update for demo)
                if let Some((color, piece)) = self.board.remove_piece(selected_sq) {
                    if mv.flag() == ChessMove::FLAG_EP {
                        let captured_sq = if color == Color::White {
                            sq - 8
                        } else {
                            sq + 8
                        };
                        self.board.remove_piece(captured_sq);
                    } else {
                        self.board.remove_piece(sq); // capture if any
                    }
                    self.board.set_piece(color, piece, sq);
                    self.board.en_passant_sq = if mv.flag() == ChessMove::FLAG_DOUBLE_PAWN {
                        Some(if color == Color::White {
                            selected_sq + 8
                        } else {
                            selected_sq - 8
                        })
                    } else {
                        None
                    };
                    self.board.side_to_move = self.board.side_to_move.opposite();
                }

                self.selected = None;
                self.legal_moves.clear();
                return;
            }

            // Re-select another own piece
            if let Some((color, _)) = self.board.piece_at(sq) {
                if color == self.board.side_to_move {
                    self.selected = Some(sq);
                    let all_moves = generate_legal_moves(&self.board);
                    self.legal_moves = all_moves.into_iter().filter(|m| m.from() == sq).collect();
                    return;
                }
            }

            self.selected = None;
            self.legal_moves.clear();
        } else {
            // Select piece
            if let Some((color, _)) = self.board.piece_at(sq) {
                if color == self.board.side_to_move {
                    self.selected = Some(sq);
                    let all_moves = generate_legal_moves(&self.board);
                    self.legal_moves = all_moves.into_iter().filter(|m| m.from() == sq).collect();
                }
            }
        }
    }
}

impl eframe::App for ChessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let checked_king = checked_king_square(&self.board, self.board.side_to_move);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Chess Rust GUI Engine");
            ui.label(format!("Turn: {:?}", self.board.side_to_move));

            ui.add_space(10.0);

            ui.spacing_mut().item_spacing.y = 0.0; // Remove spacing between squares

            let square_size = (ui.available_width() / 8.0).min(60.0);
            for row in (0..8).rev() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0; // Remove spacing between squares
                    for col in 0..8 {
                        let sq = (row * 8 + col) as u8;

                        let color = if (row + col) % 2 == 0 {
                            egui::Color32::from_rgb(181, 136, 99)
                        } else {
                            egui::Color32::from_rgb(240, 217, 181)
                        };

                        let size = egui::vec2(square_size, square_size);
                        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

                        ui.painter().rect_filled(rect, 0.0, color);
                        if Some(sq) == checked_king {
                            ui.painter().rect_filled(rect, 0.0, egui::Color32::RED);
                        } else if Some(sq) == self.selected {
                            ui.painter().rect_filled(rect, 0.0, egui::Color32::YELLOW);
                        } else if self.legal_moves.iter().any(|m| m.to() == sq) {
                            let green = egui::Color32::from_rgba_unmultiplied(144, 238, 144, 20);
                            ui.painter().rect_filled(rect, 0.0, green);
                        }

                        let symbol = self.piece_symbol(sq);
                        if !symbol.is_empty() {
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                symbol,
                                egui::FontId::proportional(square_size * 0.6),
                                egui::Color32::BLACK,
                            );
                        }

                        if response.clicked() {
                            self.click_square(sq);
                        }
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_pawn_push_sets_en_passant_target() {
        let mut app = ChessApp::new();
        app.selected = Some(12);
        app.legal_moves = generate_legal_moves(&app.board)
            .into_iter()
            .filter(|mv| mv.from() == 12)
            .collect();

        app.click_square(28);

        assert_eq!(app.board.en_passant_sq, Some(20));
        assert_eq!(app.board.side_to_move, Color::Black);
    }

    #[test]
    fn en_passant_capture_removes_the_pawn_and_clears_the_target() {
        let mut app = ChessApp::new();
        app.board = Board::empty();
        app.board.set_piece(Color::White, PieceType::King, 4);
        app.board.set_piece(Color::White, PieceType::Pawn, 36);
        app.board.set_piece(Color::Black, PieceType::Pawn, 35);
        app.board.set_piece(Color::Black, PieceType::King, 60);
        app.board.en_passant_sq = Some(43);
        app.selected = Some(36);
        app.legal_moves = generate_legal_moves(&app.board)
            .into_iter()
            .filter(|mv| mv.from() == 36)
            .collect();

        app.click_square(43);

        assert_eq!(
            app.board.piece_at(43),
            Some((Color::White, PieceType::Pawn))
        );
        assert_eq!(app.board.piece_at(35), None);
        assert_eq!(app.board.en_passant_sq, None);
        assert_eq!(app.board.side_to_move, Color::Black);
    }
}
