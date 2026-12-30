//! FEN parsing and emission for Position.

use core::fmt;
use core::str::FromStr;

use crate::position::Position;
use crate::types::*;

/// Errors returned by Position::from_fen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FenError {
    /// Fewer than six space-separated fields.
    MissingField,
    /// More than six space-separated fields.
    ExtraField,
    /// Malformed piece placement (ranks, widths, characters).
    BadPlacement,
    /// Side field is not w or b.
    BadSide,
    /// Castling field is not - or a subset of KQkq.
    BadCastling,
    /// En-passant field is not - or a square a1..h8.
    BadEpSquare,
    /// Halfmove (> 255) or fullmove (0 or > 65535) is not a valid number.
    BadNumber,
    /// A position must contain exactly one king of each colour.
    BadKingCount,
}

impl fmt::Display for FenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            FenError::MissingField => "missing FEN field",
            FenError::ExtraField => "extra FEN field",
            FenError::BadPlacement => "bad piece placement",
            FenError::BadSide => "bad side to move",
            FenError::BadCastling => "bad castling field",
            FenError::BadEpSquare => "bad en-passant square",
            FenError::BadNumber => "bad halfmove/fullmove number",
            FenError::BadKingCount => "position must have one king per side",
        };
        f.write_str(s)
    }
}

impl Position {
    /// Parse a six-field FEN string.
    ///
    /// Validation: piece placement structure, side, castling characters,
    /// en-passant square syntax, halfmove in 0..=255, fullmove in 1..=65535, and
    /// exactly one king per colour. Unreachable-piece arrangements (e.g. pawns on
    /// back ranks) and castling-right consistency with rook placement are not
    /// rejected; move generation handles missing rooks gracefully.
    pub fn from_fen(fen: &str) -> Result<Position, FenError> {
        let mut parts = fen.split_ascii_whitespace();
        let placement = parts.next().ok_or(FenError::MissingField)?;
        let side_s = parts.next().ok_or(FenError::MissingField)?;
        let castle_s = parts.next().ok_or(FenError::MissingField)?;
        let ep_s = parts.next().ok_or(FenError::MissingField)?;
        let half_s = parts.next().ok_or(FenError::MissingField)?;
        let full_s = parts.next().ok_or(FenError::MissingField)?;
        if parts.next().is_some() {
            return Err(FenError::ExtraField);
        }

        let mut pos = Position::empty();

        // Rank 8 first in FEN; store at index rank*8 + file.
        let mut rank: i8 = 7;
        let mut file: usize = 0;
        for &c in placement.as_bytes() {
            if c == b'/' {
                if file != 8 || rank == 0 {
                    return Err(FenError::BadPlacement);
                }
                rank -= 1;
                file = 0;
            } else if c.is_ascii_digit() {
                let d = (c - b'0') as usize;
                if !(1..=8).contains(&d) || file + d > 8 {
                    return Err(FenError::BadPlacement);
                }
                file += d;
            } else {
                let st = state_from_char(c).ok_or(FenError::BadPlacement)?;
                if file >= 8 {
                    return Err(FenError::BadPlacement);
                }
                pos.board[rank as usize * 8 + file] = st;
                file += 1;
            }
        }
        if rank != 0 || file != 8 {
            return Err(FenError::BadPlacement);
        }

        // Exactly one king per colour.
        let mut wking = NO_SQUARE;
        let mut bking = NO_SQUARE;
        for (sq, &st) in pos.board.iter().enumerate() {
            if st == KING {
                if wking != NO_SQUARE {
                    return Err(FenError::BadKingCount);
                }
                wking = sq as u8;
            } else if st == black_piece(KING) {
                if bking != NO_SQUARE {
                    return Err(FenError::BadKingCount);
                }
                bking = sq as u8;
            }
        }
        if wking == NO_SQUARE || bking == NO_SQUARE {
            return Err(FenError::BadKingCount);
        }
        pos.king = [wking, bking];

        pos.side = match side_s.as_bytes() {
            b"w" => WHITE,
            b"b" => BLACK,
            _ => return Err(FenError::BadSide),
        };

        if castle_s == "-" {
            pos.castling = 0;
        } else {
            let mut rights = 0u8;
            for c in castle_s.bytes() {
                let bit = match c {
                    b'K' => CASTLE_WK,
                    b'Q' => CASTLE_WQ,
                    b'k' => CASTLE_BK,
                    b'q' => CASTLE_BQ,
                    _ => return Err(FenError::BadCastling),
                };
                rights |= bit;
            }
            pos.castling = rights;
        }

        pos.ep = if ep_s == "-" {
            NO_SQUARE
        } else {
            parse_square(ep_s).ok_or(FenError::BadEpSquare)?
        };

        let half: u16 = half_s.parse().map_err(|_| FenError::BadNumber)?;
        if half > 255 {
            return Err(FenError::BadNumber);
        }
        pos.halfmove = half as u8;

        let full: u16 = full_s.parse().map_err(|_| FenError::BadNumber)?;
        if full == 0 {
            return Err(FenError::BadNumber);
        }
        pos.fullmove = full;

        Ok(pos)
    }
}

impl FromStr for Position {
    type Err = FenError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Position::from_fen(s)
    }
}

impl fmt::Display for Position {
    /// Emit the six-field FEN. Castling rights are written in canonical KQkq order.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut rank: i8 = 7;
        while rank >= 0 {
            let mut empty = 0u8;
            let mut file = 0usize;
            while file < 8 {
                let st = self.board[rank as usize * 8 + file];
                if st == EMPTY {
                    empty += 1;
                } else {
                    if empty > 0 {
                        write!(f, "{}", empty)?;
                        empty = 0;
                    }
                    write!(f, "{}", piece_letter(st) as char)?;
                }
                file += 1;
            }
            if empty > 0 {
                write!(f, "{}", empty)?;
            }
            if rank > 0 {
                write!(f, "/")?;
            }
            rank -= 1;
        }

        write!(f, " {} ", if self.side == WHITE { 'w' } else { 'b' })?;

        if self.castling == 0 {
            write!(f, "-")?;
        } else {
            if self.castling & CASTLE_WK != 0 {
                write!(f, "K")?;
            }
            if self.castling & CASTLE_WQ != 0 {
                write!(f, "Q")?;
            }
            if self.castling & CASTLE_BK != 0 {
                write!(f, "k")?;
            }
            if self.castling & CASTLE_BQ != 0 {
                write!(f, "q")?;
            }
        }

        write!(f, " ")?;
        if (self.ep as usize) < NUM_SQUARES {
            write!(
                f,
                "{}{}",
                (b'a' + file_of(self.ep)) as char,
                (b'1' + rank_of(self.ep)) as char
            )?;
        } else {
            write!(f, "-")?;
        }

        write!(f, " {} {}", self.halfmove, self.fullmove)
    }
}
