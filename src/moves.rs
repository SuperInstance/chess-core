//! 16-bit move encoding and a fixed-capacity move list.
//!
//! Bit layout (bit 0 is the least significant):
//!
//! | bits | field | meaning |
//! |------|-------|---------|
//! | 0..=5 | from | origin square (0..=63) |
//! | 6..=11 | to | destination square (0..=63) |
//! | 12..=13 | promo | 0=N, 1=B, 2=R, 3=Q (only when flags=PROMOTION) |
//! | 14..=15 | flags | 0=QUIET, 1=CAPTURE, 2=DOUBLE_PUSH, 3=PROMOTION |
//!
//! Castling is a QUIET king move two files along its home rank; en passant is a
//! CAPTURE by a pawn into an empty square. Both are resolved with the board in
//! Position::make_move. Capture-promotion uses the PROMOTION flag and an occupied
//! destination. The move generator produces the canonical encoding of each legal
//! move.

use core::fmt;

use crate::types::{BISHOP, KNIGHT, QUEEN, ROOK};

pub const FLAG_QUIET: u8 = 0;
pub const FLAG_CAPTURE: u8 = 1;
pub const FLAG_DOUBLE_PUSH: u8 = 2;
pub const FLAG_PROMOTION: u8 = 3;

pub const PROMO_N: u8 = 0;
pub const PROMO_B: u8 = 1;
pub const PROMO_R: u8 = 2;
pub const PROMO_Q: u8 = 3;

/// Promotion code -> piece kind.
pub const PROMO_KINDS: [u8; 4] = [KNIGHT, BISHOP, ROOK, QUEEN];

/// Promotion code for a piece kind (N/B/R/Q only).
pub const fn promo_code(kind: u8) -> Option<u8> {
    match kind {
        KNIGHT => Some(PROMO_N),
        BISHOP => Some(PROMO_B),
        ROOK => Some(PROMO_R),
        QUEEN => Some(PROMO_Q),
        _ => None,
    }
}

const FROM_MASK: u16 = 0x003F;
const TO_MASK: u16 = 0x0FC0;
const PROMO_MASK: u16 = 0x3000;
const FLAGS_MASK: u16 = 0xC000;

/// A 16-bit encoded chess move.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Move(pub u16);

impl Move {
    pub const NULL: Move = Move(0);

    pub const fn from_bits(bits: u16) -> Move {
        Move(bits)
    }

    pub const fn bits(self) -> u16 {
        self.0
    }

    pub const fn from(self) -> u8 {
        (self.0 & FROM_MASK) as u8
    }

    pub const fn to(self) -> u8 {
        ((self.0 & TO_MASK) >> 6) as u8
    }

    pub const fn promo(self) -> u8 {
        ((self.0 & PROMO_MASK) >> 12) as u8
    }

    pub const fn flags(self) -> u8 {
        ((self.0 & FLAGS_MASK) >> 14) as u8
    }

    pub const fn new(from: u8, to: u8, promo: u8, flags: u8) -> Move {
        Move(
            ((from as u16) & 0x3F)
                | (((to as u16) & 0x3F) << 6)
                | (((promo as u16) & 0x3) << 12)
                | (((flags as u16) & 0x3) << 14),
        )
    }

    pub const fn quiet(from: u8, to: u8) -> Move {
        Move::new(from, to, 0, FLAG_QUIET)
    }

    pub const fn capture(from: u8, to: u8) -> Move {
        Move::new(from, to, 0, FLAG_CAPTURE)
    }

    pub const fn double_push(from: u8, to: u8) -> Move {
        Move::new(from, to, 0, FLAG_DOUBLE_PUSH)
    }

    pub const fn promotion(from: u8, to: u8, promo: u8) -> Move {
        Move::new(from, to, promo, FLAG_PROMOTION)
    }

    pub const fn is_quiet(self) -> bool {
        self.flags() == FLAG_QUIET
    }

    pub const fn is_double_push(self) -> bool {
        self.flags() == FLAG_DOUBLE_PUSH
    }

    pub const fn is_promotion(self) -> bool {
        self.flags() == FLAG_PROMOTION
    }

    /// Piece kind produced by a promotion move (N/B/R/Q for promo codes 0..=3).
    pub const fn promo_kind(self) -> u8 {
        PROMO_KINDS[self.promo() as usize & 3]
    }
}

impl fmt::Debug for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Move(from={}, to={}, promo={}, flags={})",
            self.from(),
            self.to(),
            self.promo(),
            self.flags()
        )
    }
}

/// Maximum moves stored in a MoveList. The known maximum number of legal moves
/// in a chess position is 218; 256 leaves slack for pseudo-legal generation.
pub const MAX_MOVES: usize = 256;

/// Fixed-capacity list of moves (514 bytes: 256 x 2-byte moves + u16 length).
#[derive(Clone)]
#[repr(C)]
pub struct MoveList {
    pub(crate) moves: [Move; MAX_MOVES],
    pub(crate) len: u16,
}

impl MoveList {
    pub const fn new() -> Self {
        MoveList {
            moves: [Move::NULL; MAX_MOVES],
            len: 0,
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn len(&self) -> usize {
        self.len as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn as_slice(&self) -> &[Move] {
        &self.moves[..self.len as usize]
    }

    /// Append a move; returns false when the fixed capacity is full.
    pub fn push(&mut self, mv: Move) -> bool {
        let i = self.len as usize;
        if i >= MAX_MOVES {
            return false;
        }
        self.moves[i] = mv;
        self.len += 1;
        true
    }

    pub fn contains(&self, mv: Move) -> bool {
        self.as_slice().contains(&mv)
    }
}

impl Default for MoveList {
    fn default() -> Self {
        MoveList::new()
    }
}

impl fmt::Debug for MoveList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.as_slice()).finish()
    }
}
