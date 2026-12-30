//! # chess-core
//!
//! A zero-dependency, #![no_std], #![forbid(unsafe_code)] chess rules core for
//! the host and the UNO Q STM32U585 MCU side of chess-plato.
//!
//! - Board: 64-square mailbox, one byte per square (13 states, shared with
//!   chess-plato/matrix-sim), plus side / castling / en-passant / clocks / cached
//!   king squares. Position is 72 bytes, no heap, no wide integers.
//! - Rules: legal move generation (castling, en passant, promotion, pins),
//!   is_legal, check / checkmate / stalemate, simplified 50-move flag.
//! - Move encoding: 16-bit Move = from(6) | to(6) | promo(2) | flags(2).
//! - Tokens: compact single-letter speech tokens (Nf3, Pa4, O-O, Pe8=Q,
//!   disambiguated Nbd2) and UCI-style long tokens (e2e4, e7e8q).
//! - Tensor view: fixed [i8; 1280] (20 planes x 8x8) feature view plus a
//!   bit-packed 13 x u64 (104 B) occupancy companion.
//! - FEN / record: FEN parse + emit, deterministic PGN-ish Game record.
//! - Perft: reference-count perft for regression tests.
//!
//! See README.md for the layouts and RESULTS.md for measured numbers. Nothing
//! here has been run on UNO Q hardware; only host tests and a compile-only check.

#![no_std]
#![forbid(unsafe_code)]

pub mod fen;
pub mod game;
pub mod hash;
pub mod movegen;
pub mod moves;
pub mod perft;
pub mod position;
pub mod tensor;
pub mod token;
pub mod types;

pub use fen::FenError;
pub use game::{Game, GameError, MAX_PLIES};
pub use hash::{fnv1a64, fnv1a64_update, FNV_OFFSET_BASIS, FNV_PRIME};
pub use movegen::Status;
pub use moves::{
    promo_code, Move, MoveList, FLAG_CAPTURE, FLAG_DOUBLE_PUSH, FLAG_PROMOTION, FLAG_QUIET,
    MAX_MOVES, PROMO_B, PROMO_KINDS, PROMO_N, PROMO_Q, PROMO_R,
};
pub use perft::perft;
pub use position::Position;
pub use tensor::{
    TensorView, CLOCK_MAX, PLANE_CASTLE_BK, PLANE_CASTLE_BQ, PLANE_CASTLE_WK, PLANE_CASTLE_WQ,
    PLANE_CLOCK, PLANE_EP, PLANE_SIDE, PLANE_STATE_BASE, TENSOR_BYTES, TENSOR_LEN, TENSOR_PLANES,
    TENSOR_SQUARES,
};
pub use token::{Token, TokenError, TOKEN_MAX};
pub use types::*;

// Compile-time layout pins (documented in README.md / RESULTS.md).
const _: () = assert!(core::mem::size_of::<Position>() == 72);
const _: () = assert!(core::mem::size_of::<Move>() == 2);
const _: () = assert!(core::mem::size_of::<Token>() == 9);
const _: () = assert!(core::mem::size_of::<MoveList>() == 514);
const _: () = assert!(core::mem::size_of::<TensorView>() == TENSOR_BYTES);
const _: () = assert!(core::mem::size_of::<Game>() == 1170);
