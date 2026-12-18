#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ChessMove {
    // Bits 0-5: From square (0..63)
    // Bits 6-11: To square (0..63)
    // Bits 12-15: Flag (0: quiet, 1: double pawn push, 2: king castle, 3: queen castle,
    //                  4: capture, 5: ep capture, 8..11: promo N,B,R,Q, 12..15: promo capture N,B,R,Q)
    data: u16,
}

impl ChessMove {
    pub const FLAG_QUIET: u8 = 0;
    pub const FLAG_DOUBLE_PAWN: u8 = 1;
    pub const FLAG_KING_CASTLE: u8 = 2;
    pub const FLAG_QUEEN_CASTLE: u8 = 3;
    pub const FLAG_CAPTURE: u8 = 4;
    pub const FLAG_EP: u8 = 5;

    pub const FLAG_PROMO_N: u8 = 8;
    pub const FLAG_PROMO_B: u8 = 9;
    pub const FLAG_PROMO_R: u8 = 10;
    pub const FLAG_PROMO_Q: u8 = 11;

    pub const FLAG_PROMO_CAP_N: u8 = 12;
    pub const FLAG_PROMO_CAP_B: u8 = 13;
    pub const FLAG_PROMO_CAP_R: u8 = 14;
    pub const FLAG_PROMO_CAP_Q: u8 = 15;

    #[inline]
    pub fn new(from: u8, to: u8, flag: u8) -> Self {
        Self {
            data: (from as u16) | ((to as u16) << 6) | ((flag as u16) << 12),
        }
    }

    #[inline]
    pub fn from(self) -> u8 {
        (self.data & 0x3F) as u8
    }

    #[inline]
    pub fn to(self) -> u8 {
        ((self.data >> 6) & 0x3F) as u8
    }

    #[inline]
    pub fn flag(self) -> u8 {
        ((self.data >> 12) & 0x0F) as u8
    }

    #[inline]
    pub fn is_capture(self) -> bool {
        let f = self.flag();
        f == Self::FLAG_CAPTURE || f == Self::FLAG_EP || f >= Self::FLAG_PROMO_CAP_N
    }

    #[inline]
    pub fn is_promotion(self) -> bool {
        self.flag() >= Self::FLAG_PROMO_N
    }

    pub fn to_uci(self) -> String {
        let from_str = crate::types::sq_to_str(self.from());
        let to_str = crate::types::sq_to_str(self.to());
        let promo = match self.flag() {
            Self::FLAG_PROMO_N | Self::FLAG_PROMO_CAP_N => "n",
            Self::FLAG_PROMO_B | Self::FLAG_PROMO_CAP_B => "b",
            Self::FLAG_PROMO_R | Self::FLAG_PROMO_CAP_R => "r",
            Self::FLAG_PROMO_Q | Self::FLAG_PROMO_CAP_Q => "q",
            _ => "",
        };
        format!("{}{}{}", from_str, to_str, promo)
    }
}
