//! Fixed-shape numeric feature view ("tensor view") of a position.
//!
//! Layout: 20 planes x 64 squares of i8, plane-major:
//! data[plane * 64 + square], square = rank * 8 + file (a1 = 0 .. h8 = 63).
//! Total size: 20 * 64 = 1280 bytes (i8 per element).
//!
//! | plane | content | values |
//! |-------|---------|--------|
//! | 0..=12 | piece-state one-hot, plane = state code (0=empty, 1..6 white P,N,B,R,Q,K, 7..12 black P,N,B,R,Q,K) | 0 or 1 |
//! | 13 | side to move, all 64 squares | +1 White, -1 Black |
//! | 14 | White kingside castling right, all squares | 1 or 0 |
//! | 15 | White queenside castling right, all squares | 1 or 0 |
//! | 16 | Black kingside castling right, all squares | 1 or 0 |
//! | 17 | Black queenside castling right, all squares | 1 or 0 |
//! | 18 | en-passant target square | 1 at target, 0 elsewhere |
//! | 19 | halfmove clock (min(halfmove, 100)), all squares | 0..=100 |
//!
//! The bit-packed companion Position::state_bitboards() returns 13 u64 = 104 B
//! (bit s of word k set when square s holds state k).

use crate::hash::{fnv1a64_update, FNV_OFFSET_BASIS};
use crate::position::Position;
use crate::types::*;

pub const TENSOR_SQUARES: usize = NUM_SQUARES;
pub const TENSOR_PLANES: usize = 20;
/// Bytes in a TensorView (1280).
pub const TENSOR_BYTES: usize = TENSOR_SQUARES * TENSOR_PLANES;
/// Elements in a TensorView (1280 i8 values, 1 byte each).
pub const TENSOR_LEN: usize = TENSOR_BYTES;

pub const PLANE_STATE_BASE: usize = 0;
pub const PLANE_SIDE: usize = 13;
pub const PLANE_CASTLE_WK: usize = 14;
pub const PLANE_CASTLE_WQ: usize = 15;
pub const PLANE_CASTLE_BK: usize = 16;
pub const PLANE_CASTLE_BQ: usize = 17;
pub const PLANE_EP: usize = 18;
pub const PLANE_CLOCK: usize = 19;

/// Halfmove-clock values above this are clamped in the tensor view.
pub const CLOCK_MAX: u8 = 100;

/// Fixed-shape numeric feature view: 20 x 64 i8 = 1280 bytes.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TensorView {
    pub data: [i8; TENSOR_LEN],
}

fn fill_plane(t: &mut TensorView, plane: usize, value: i8) {
    let start = plane * TENSOR_SQUARES;
    for x in &mut t.data[start..start + TENSOR_SQUARES] {
        *x = value;
    }
}

impl TensorView {
    pub const fn zero() -> TensorView {
        TensorView {
            data: [0; TENSOR_LEN],
        }
    }

    /// Build the tensor view for a position.
    pub fn from_position(pos: &Position) -> TensorView {
        let mut t = TensorView::zero();

        // Planes 0..=12: one-hot state per square.
        for (sq, &st) in pos.board.iter().enumerate() {
            t.data[(st as usize) * TENSOR_SQUARES + sq] = 1;
        }

        // Plane 13: side to move (+1 White, -1 Black).
        fill_plane(&mut t, PLANE_SIDE, if pos.side == WHITE { 1 } else { -1 });

        // Planes 14..=17: castling rights.
        fill_plane(
            &mut t,
            PLANE_CASTLE_WK,
            if pos.castling & CASTLE_WK != 0 { 1 } else { 0 },
        );
        fill_plane(
            &mut t,
            PLANE_CASTLE_WQ,
            if pos.castling & CASTLE_WQ != 0 { 1 } else { 0 },
        );
        fill_plane(
            &mut t,
            PLANE_CASTLE_BK,
            if pos.castling & CASTLE_BK != 0 { 1 } else { 0 },
        );
        fill_plane(
            &mut t,
            PLANE_CASTLE_BQ,
            if pos.castling & CASTLE_BQ != 0 { 1 } else { 0 },
        );

        // Plane 18: en-passant target square.
        if (pos.ep as usize) < TENSOR_SQUARES {
            t.data[PLANE_EP * TENSOR_SQUARES + pos.ep as usize] = 1;
        }

        // Plane 19: halfmove clock clamped to 0..=100.
        let clock = if pos.halfmove > CLOCK_MAX {
            CLOCK_MAX
        } else {
            pos.halfmove
        } as i8;
        fill_plane(&mut t, PLANE_CLOCK, clock);

        t
    }

    /// Raw slice for one plane (64 values), or None when plane >= 20.
    pub fn plane(&self, plane: usize) -> Option<&[i8]> {
        if plane >= TENSOR_PLANES {
            return None;
        }
        Some(&self.data[plane * TENSOR_SQUARES..(plane + 1) * TENSOR_SQUARES])
    }

    /// Value at (plane, square), or None when out of range.
    pub fn get(&self, plane: usize, sq: usize) -> Option<i8> {
        if plane >= TENSOR_PLANES || sq >= TENSOR_SQUARES {
            return None;
        }
        Some(self.data[plane * TENSOR_SQUARES + sq])
    }

    /// FNV-1a 64 digest over the 1280 i8 values (each mapped to a byte).
    pub fn digest(&self) -> u64 {
        let mut h = FNV_OFFSET_BASIS;
        for &v in self.data.iter() {
            h = fnv1a64_update(h, &[v as u8]);
        }
        h
    }
}

impl Default for TensorView {
    fn default() -> Self {
        TensorView::zero()
    }
}

impl core::fmt::Debug for TensorView {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "TensorView({} bytes, digest={:#018x})",
            TENSOR_BYTES,
            self.digest()
        )
    }
}

impl Position {
    /// Bit-packed 13-state occupancy: 13 u64 words = 104 bytes. Bit s of word k
    /// is set when square s (a1 = 0) holds state k (0 = empty, 1..6 white, 7..12 black).
    pub fn state_bitboards(&self) -> [u64; NUM_STATES] {
        let mut bb = [0u64; NUM_STATES];
        for (sq, &st) in self.board.iter().enumerate() {
            bb[st as usize] |= 1u64 << sq;
        }
        bb
    }
}
