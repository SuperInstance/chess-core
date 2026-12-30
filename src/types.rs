//! Basic chess vocabulary: colours, piece/state codes, squares, castling bits.
//!
//! State encoding matches chess-plato/matrix-sim:
//! 0 = empty, 1..=6 = white P,N,B,R,Q,K, 7..=12 = black P,N,B,R,Q,K.
//! Square index is rank * 8 + file with a1 = 0, h8 = 63.

pub const WHITE: u8 = 0;
pub const BLACK: u8 = 1;

pub const EMPTY: u8 = 0;
pub const PAWN: u8 = 1;
pub const KNIGHT: u8 = 2;
pub const BISHOP: u8 = 3;
pub const ROOK: u8 = 4;
pub const QUEEN: u8 = 5;
pub const KING: u8 = 6;

pub const NUM_STATES: usize = 13;
pub const NUM_SQUARES: usize = 64;
pub const NUM_KINDS: usize = 6;

/// Sentinel used for "no en-passant target" and "king not present".
pub const NO_SQUARE: u8 = 64;

pub const FILE_A: u8 = 0;
pub const FILE_H: u8 = 7;
pub const RANK_1: u8 = 0;
pub const RANK_8: u8 = 7;

pub const CASTLE_WK: u8 = 1;
pub const CASTLE_WQ: u8 = 2;
pub const CASTLE_BK: u8 = 4;
pub const CASTLE_BQ: u8 = 8;
pub const CASTLE_ALL: u8 = 15;

/// White piece state for kind (1..=6).
pub const fn white_piece(kind: u8) -> u8 {
    kind
}

/// Black piece state for kind (1..=6).
pub const fn black_piece(kind: u8) -> u8 {
    6 + kind
}

/// State byte for a colour (WHITE/BLACK) and piece kind (1..=6).
pub const fn state_of(color: u8, kind: u8) -> u8 {
    if color == WHITE {
        kind
    } else {
        6 + kind
    }
}

/// Colour of a piece state (1..=12). State 0 maps to WHITE; callers guard empty.
pub const fn color_of_state(state: u8) -> u8 {
    if state > 6 {
        BLACK
    } else {
        WHITE
    }
}

/// Piece kind (1..=6) of a state (1..=12); state 0 maps to 0.
pub const fn kind_of_state(state: u8) -> u8 {
    if state > 6 {
        state - 6
    } else {
        state
    }
}

/// True for the 12 occupied piece states.
pub const fn is_piece_state(state: u8) -> bool {
    state >= 1 && state <= 12
}

/// Square index from file (0..=7 = a..h) and rank (0..=7 = 1..8).
pub const fn square(file: u8, rank: u8) -> u8 {
    rank * 8 + file
}

pub const fn file_of(sq: u8) -> u8 {
    sq & 7
}

pub const fn rank_of(sq: u8) -> u8 {
    sq >> 3
}

/// Parse a1..h8 into a square index.
pub fn parse_square(s: &str) -> Option<u8> {
    parse_square_bytes(s.as_bytes())
}

pub(crate) fn parse_square_bytes(b: &[u8]) -> Option<u8> {
    if b.len() != 2 {
        return None;
    }
    let f = b[0];
    let r = b[1];
    if !(b'a'..=b'h').contains(&f) || !(b'1'..=b'8').contains(&r) {
        return None;
    }
    Some((r - b'1') * 8 + (f - b'a'))
}

/// Piece letter for a kind: K,Q,R,B,N,P (upper) or k,q,r,b,n,p (lower).
pub const fn kind_letter(kind: u8, upper: bool) -> u8 {
    let base = match kind {
        PAWN => b'P',
        KNIGHT => b'N',
        BISHOP => b'B',
        ROOK => b'R',
        QUEEN => b'Q',
        _ => b'K',
    };
    if upper {
        base
    } else {
        base + 32
    }
}

/// Letter for a state: uppercase for white, lowercase for black.
pub const fn piece_letter(state: u8) -> u8 {
    kind_letter(kind_of_state(state), state <= 6)
}

/// Parse a FEN piece letter into its state byte.
pub fn state_from_char(c: u8) -> Option<u8> {
    let kind = match c.to_ascii_lowercase() {
        b'p' => PAWN,
        b'n' => KNIGHT,
        b'b' => BISHOP,
        b'r' => ROOK,
        b'q' => QUEEN,
        b'k' => KING,
        _ => return None,
    };
    Some(if c.is_ascii_uppercase() {
        kind
    } else {
        6 + kind
    })
}

pub(crate) const KNIGHT_DELTAS: [(i8, i8); 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];

pub(crate) const KING_DELTAS: [(i8, i8); 8] = [
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];

pub(crate) const ROOK_DIRS: [(i8, i8); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

pub(crate) const BISHOP_DIRS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];

pub(crate) const QUEEN_DIRS: [(i8, i8); 8] = [
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];
