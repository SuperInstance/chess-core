//! Compact single-letter move tokens and UCI-style long tokens.
//!
//! Short token grammar (speech form, piece letter case = colour):
//!
//! - castling: O-O or O-O-O
//! - otherwise: `<piece letter><disambiguation?><destination square>[=<promo letter>]`
//!   - piece letter: K,Q,R,B,N,P for White; k,q,r,b,n,p for Black
//!   - destination square: a1..h8
//!   - promotion suffix: =Q, =R, =B, =N (White) or =q, =r, =b, =n (Black)
//!   - disambiguation appears only when another legal move of the same piece kind
//!     (and same promotion choice) can reach the same destination square: origin
//!     file if all candidate files differ (Nbd2), else origin rank if all
//!     candidate ranks differ (R1a2), else file+rank (Nb1d2).
//!
//! Long token grammar (canonical UCI form, always lowercase):
//!
//! - `<from square><to square>[promo letter n/b/r/q]`
//! - castling is written as the king's two-square move, e.g. e1g1.
//!
//! Parsing precedence: a token matching the long-token syntax
//! (`[a-h][1-8][a-h][1-8][nbrq]?`) is always parsed as a long token. The short
//! encoder never emits that shape: a short token that would collide (a Black
//! bishop needing rank disambiguation, e.g. b1c2) falls back to file+rank
//! disambiguation (bb1c2). Decoding is always checked against the legal moves of
//! the given position, so illegal or ambiguous tokens are rejected.

use core::fmt;

use crate::moves::{Move, FLAG_PROMOTION};
use crate::position::Position;
use crate::types::*;

/// Maximum ASCII bytes in a token (longest short token is 7, e.g. Nb1d2=Q).
pub const TOKEN_MAX: usize = 8;

/// Errors from Move::from_token.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenError {
    /// The token does not match the short or long grammar.
    Syntax,
    /// Well-formed but no matching legal move exists in this position.
    Illegal,
    /// More than one legal move matches the token (short token without needed
    /// disambiguation).
    Ambiguous,
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            TokenError::Syntax => "token syntax error",
            TokenError::Illegal => "token matches no legal move",
            TokenError::Ambiguous => "token is ambiguous",
        };
        f.write_str(s)
    }
}

/// Fixed inline ASCII token (9 bytes: 8-byte buffer + length).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Token {
    buf: [u8; TOKEN_MAX],
    len: u8,
}

impl Token {
    pub const fn empty() -> Token {
        Token {
            buf: [0; TOKEN_MAX],
            len: 0,
        }
    }

    /// Build a token from ASCII text; bytes beyond TOKEN_MAX are dropped.
    pub fn from_ascii(s: &str) -> Token {
        let mut t = Token::empty();
        for &b in s.as_bytes() {
            t.push(b);
        }
        t
    }

    fn push(&mut self, b: u8) {
        if (self.len as usize) < TOKEN_MAX {
            self.buf[self.len as usize] = b;
            self.len += 1;
        }
    }

    fn truncate(&mut self, len: u8) {
        self.len = len;
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len as usize]).unwrap_or("")
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.len as usize]
    }
}

impl Default for Token {
    fn default() -> Self {
        Token::empty()
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\"{}\"", self.as_str())
    }
}

impl PartialEq<&str> for Token {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<str> for Token {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

fn push_square(t: &mut Token, sq: u8) {
    t.push(b'a' + file_of(sq));
    t.push(b'1' + rank_of(sq));
}

fn promo_letter(promo: u8, upper: bool) -> u8 {
    let c = match promo {
        0 => b'N',
        1 => b'B',
        2 => b'R',
        _ => b'Q',
    };
    if upper {
        c
    } else {
        c + 32
    }
}

fn promo_from_lower(c: u8) -> Option<u8> {
    match c {
        b'n' => Some(0),
        b'b' => Some(1),
        b'r' => Some(2),
        b'q' => Some(3),
        _ => None,
    }
}

fn promo_from_letter(c: u8, upper: bool) -> Option<u8> {
    if !c.is_ascii_alphabetic() || c.is_ascii_uppercase() != upper {
        return None;
    }
    promo_from_lower(c.to_ascii_lowercase())
}

fn piece_from_letter(c: u8) -> Option<(u8, u8)> {
    let kind = match c.to_ascii_lowercase() {
        b'p' => PAWN,
        b'n' => KNIGHT,
        b'b' => BISHOP,
        b'r' => ROOK,
        b'q' => QUEEN,
        b'k' => KING,
        _ => return None,
    };
    let color = if c.is_ascii_uppercase() { WHITE } else { BLACK };
    Some((color, kind))
}

/// True when the bytes match the long-token syntax [a-h][1-8][a-h][1-8][nbrq]?.
pub(crate) fn looks_like_long(b: &[u8]) -> bool {
    if b.len() != 4 && b.len() != 5 {
        return false;
    }
    if parse_square_bytes(&b[0..2]).is_none() || parse_square_bytes(&b[2..4]).is_none() {
        return false;
    }
    if b.len() == 5 && !matches!(b[4], b'n' | b'b' | b'r' | b'q') {
        return false;
    }
    true
}

impl Move {
    /// UCI-style long token: `<from><to>[promo]`, e.g. e2e4, e1g1, e7e8q.
    pub fn long_token(self) -> Token {
        let mut t = Token::empty();
        push_square(&mut t, self.from());
        push_square(&mut t, self.to());
        if self.flags() == FLAG_PROMOTION {
            t.push(promo_letter(self.promo(), false));
        }
        t
    }

    /// Compact single-letter token for a legal move in pos, e.g. Nf3, Pa4,
    /// O-O, Pe8=Q, Nbd2. Uses the position for castling and disambiguation.
    pub fn short_token(self, pos: &Position) -> Token {
        let from = self.from();
        let to = self.to();
        if (from as usize) >= NUM_SQUARES || (to as usize) >= NUM_SQUARES {
            return Token::empty();
        }
        let us = pos.side;
        let piece = pos.board[from as usize];
        let kind = kind_of_state(piece);
        let home_rank = if us == WHITE { RANK_1 } else { RANK_8 };

        // Castling has a dedicated token (also decodable as Kg1/Kc1 etc.).
        if piece == state_of(us, KING) && from == square(4, home_rank) && rank_of(to) == home_rank {
            if file_of(to) == 6 {
                return Token::from_ascii("O-O");
            }
            if file_of(to) == 2 {
                return Token::from_ascii("O-O-O");
            }
        }

        let mut t = Token::empty();
        t.push(piece_letter(piece));
        let is_promo = self.flags() == FLAG_PROMOTION;

        // Collect legal moves of the same kind, same destination and same
        // promotion choice to decide whether disambiguation is needed. At most 8
        // such moves can exist by geometry (one per ray/step to one square).
        let list = pos.legal_moves();
        let mut cands = [NO_SQUARE; 8];
        let mut nc = 0usize;
        for &m in list.as_slice() {
            let mp = pos.board[m.from() as usize];
            if kind_of_state(mp) != kind || m.to() != to {
                continue;
            }
            let m_promo = m.flags() == FLAG_PROMOTION;
            if m_promo != is_promo {
                continue;
            }
            if is_promo && m.promo() != self.promo() {
                continue;
            }
            if nc < cands.len() {
                cands[nc] = m.from();
                nc += 1;
            }
        }

        if nc > 1 {
            let f = file_of(from);
            let r = rank_of(from);
            let mut files_unique = true;
            let mut ranks_unique = true;
            let mut i = 0usize;
            while i < nc {
                let mut j = i + 1;
                while j < nc {
                    if file_of(cands[i]) == file_of(cands[j]) {
                        files_unique = false;
                    }
                    if rank_of(cands[i]) == rank_of(cands[j]) {
                        ranks_unique = false;
                    }
                    j += 1;
                }
                i += 1;
            }
            if files_unique {
                t.push(b'a' + f);
            } else if ranks_unique {
                t.push(b'1' + r);
                // Avoid colliding with the long-token grammar (e.g. Black bishop
                // token b1c2); fall back to full origin-square disambiguation.
                // Probe the token as it would look after appending the destination.
                let mut probe = t;
                push_square(&mut probe, to);
                if !is_promo && looks_like_long(probe.as_bytes()) {
                    t.truncate(1);
                    t.push(b'a' + f);
                    t.push(b'1' + r);
                }
            } else {
                t.push(b'a' + f);
                t.push(b'1' + r);
            }
        }

        push_square(&mut t, to);
        if is_promo {
            t.push(b'=');
            t.push(promo_letter(self.promo(), us == WHITE));
        }
        t
    }

    /// Parse a short token (Nf3, Pa4, O-O, Pe8=Q, Nbd2) or a long token
    /// (e2e4, e1g1, e7e8q) against the legal moves of pos.
    pub fn from_token(pos: &Position, token: &str) -> Result<Move, TokenError> {
        let b = token.as_bytes();
        if b.is_empty() {
            return Err(TokenError::Syntax);
        }
        if token == "O-O" {
            return find_castle(pos, 6);
        }
        if token == "O-O-O" {
            return find_castle(pos, 2);
        }

        // Long token: parsed strictly when it matches the long syntax.
        if looks_like_long(b) {
            let from = parse_square_bytes(&b[0..2]).ok_or(TokenError::Syntax)?;
            let to = parse_square_bytes(&b[2..4]).ok_or(TokenError::Syntax)?;
            let promo = if b.len() == 5 {
                Some(promo_from_lower(b[4]).ok_or(TokenError::Syntax)?)
            } else {
                None
            };
            let list = pos.legal_moves();
            for &m in list.as_slice() {
                if m.from() == from && m.to() == to {
                    let mp = if m.flags() == FLAG_PROMOTION {
                        Some(m.promo())
                    } else {
                        None
                    };
                    if mp == promo {
                        return Ok(m);
                    }
                }
            }
            return Err(TokenError::Illegal);
        }

        // Short token: piece letter, optional disambiguation, destination, promo.
        let (core, promo_req) = match b.iter().position(|&c| c == b'=') {
            Some(eq) => {
                if eq + 2 != b.len() {
                    return Err(TokenError::Syntax);
                }
                let upper = pos.side == WHITE;
                let code = promo_from_letter(b[eq + 1], upper).ok_or(TokenError::Syntax)?;
                (&b[..eq], Some(code))
            }
            None => (b, None),
        };
        if !(3..=5).contains(&core.len()) {
            return Err(TokenError::Syntax);
        }
        let (color, kind) = piece_from_letter(core[0]).ok_or(TokenError::Syntax)?;
        if color != pos.side {
            return Err(TokenError::Illegal);
        }
        let dest = parse_square_bytes(&core[core.len() - 2..]).ok_or(TokenError::Syntax)?;
        let dis = &core[1..core.len() - 2];
        let mut want_file = None;
        let mut want_rank = None;
        match dis.len() {
            0 => {}
            1 => {
                let c = dis[0];
                if (b'a'..=b'h').contains(&c) {
                    want_file = Some(c - b'a');
                } else if (b'1'..=b'8').contains(&c) {
                    want_rank = Some(c - b'1');
                } else {
                    return Err(TokenError::Syntax);
                }
            }
            2 => {
                let (fc, rc) = (dis[0], dis[1]);
                if !(b'a'..=b'h').contains(&fc) || !(b'1'..=b'8').contains(&rc) {
                    return Err(TokenError::Syntax);
                }
                want_file = Some(fc - b'a');
                want_rank = Some(rc - b'1');
            }
            _ => return Err(TokenError::Syntax),
        }

        let list = pos.legal_moves();
        let mut found = Move::NULL;
        let mut count = 0usize;
        for &m in list.as_slice() {
            if m.to() != dest {
                continue;
            }
            let p = pos.board[m.from() as usize];
            if kind_of_state(p) != kind {
                continue;
            }
            let mp = if m.flags() == FLAG_PROMOTION {
                Some(m.promo())
            } else {
                None
            };
            if mp != promo_req {
                continue;
            }
            if let Some(wf) = want_file {
                if file_of(m.from()) != wf {
                    continue;
                }
            }
            if let Some(wr) = want_rank {
                if rank_of(m.from()) != wr {
                    continue;
                }
            }
            found = m;
            count += 1;
        }
        match count {
            0 => Err(TokenError::Illegal),
            1 => Ok(found),
            _ => Err(TokenError::Ambiguous),
        }
    }
}

fn find_castle(pos: &Position, to_file: u8) -> Result<Move, TokenError> {
    let home_rank = if pos.side == WHITE { RANK_1 } else { RANK_8 };
    let from = square(4, home_rank);
    let to = square(to_file, home_rank);
    let list = pos.legal_moves();
    for &m in list.as_slice() {
        if m.from() == from && m.to() == to && kind_of_state(pos.board[from as usize]) == KING {
            return Ok(m);
        }
    }
    Err(TokenError::Illegal)
}
