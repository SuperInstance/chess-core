//! Deterministic game record with a PGN-ish text export.

use core::fmt;

use crate::fen::FenError;
use crate::movegen::Status;
use crate::moves::Move;
use crate::position::Position;
use crate::token::TokenError;
use crate::types::WHITE;

/// Maximum plies stored in a Game record (512 moves = 1024 bytes of storage).
pub const MAX_PLIES: usize = 512;

/// Errors from Game::play / Game::play_token / Game::from_fen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameError {
    /// The move is not legal in the current position.
    IllegalMove,
    /// The fixed-size move record is full.
    RecordFull,
    /// FEN parse failure.
    Fen(FenError),
    /// Token parse/decoding failure.
    Token(TokenError),
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GameError::IllegalMove => f.write_str("illegal move"),
            GameError::RecordFull => f.write_str("game record full"),
            GameError::Fen(e) => write!(f, "fen: {}", e),
            GameError::Token(e) => write!(f, "token: {}", e),
        }
    }
}

/// Fixed-capacity game record (1170 bytes): starting position, current
/// position, move list and ply count. No heap; a single move history of up to
/// MAX_PLIES moves. Supports token-based play and a PGN-ish text rendering.
#[derive(Clone, PartialEq, Eq)]
#[repr(C)]
pub struct Game {
    start: Position,
    current: Position,
    moves: [Move; MAX_PLIES],
    len: u16,
}

impl Game {
    /// New game from the standard starting position.
    pub fn new() -> Game {
        Game::from_position(Position::startpos())
    }

    /// New game from any position (which becomes the PGN start position).
    pub fn from_position(start: Position) -> Game {
        Game {
            start,
            current: start,
            moves: [Move::NULL; MAX_PLIES],
            len: 0,
        }
    }

    /// New game from a FEN start position.
    pub fn from_fen(fen: &str) -> Result<Game, FenError> {
        Ok(Game::from_position(Position::from_fen(fen)?))
    }

    /// Play a legal move (checked with Position::is_legal).
    pub fn play(&mut self, mv: Move) -> Result<(), GameError> {
        if (self.len as usize) >= MAX_PLIES {
            return Err(GameError::RecordFull);
        }
        if !self.current.is_legal(mv) {
            return Err(GameError::IllegalMove);
        }
        self.current.make_move(mv);
        self.moves[self.len as usize] = mv;
        self.len += 1;
        Ok(())
    }

    /// Parse a short or long token in the current position and play it.
    pub fn play_token(&mut self, token: &str) -> Result<Move, GameError> {
        let mv = Move::from_token(&self.current, token).map_err(GameError::Token)?;
        self.play(mv)?;
        Ok(mv)
    }

    pub fn position(&self) -> &Position {
        &self.current
    }

    pub fn start_position(&self) -> &Position {
        &self.start
    }

    pub fn moves(&self) -> &[Move] {
        &self.moves[..self.len as usize]
    }

    pub fn len(&self) -> usize {
        self.len as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Status of the current position for the side to move.
    pub fn status(&self) -> Status {
        self.current.status()
    }

    /// PGN result token: 1-0, 0-1, 1/2-1/2, or * when the game is not over.
    pub fn result(&self) -> &'static str {
        match self.current.status() {
            Status::Checkmate => {
                if self.current.side == WHITE {
                    "0-1"
                } else {
                    "1-0"
                }
            }
            Status::Stalemate => "1/2-1/2",
            Status::Ongoing | Status::Check => "*",
        }
    }

    /// Position reached after ply plies of this game (None when ply > len).
    pub fn position_at(&self, ply: usize) -> Option<Position> {
        if ply > self.len as usize {
            return None;
        }
        let mut pos = self.start;
        for &mv in &self.moves[..ply] {
            pos.make_move(mv);
        }
        Some(pos)
    }
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}

impl fmt::Debug for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Game({} plies, {})", self.len, self.current)
    }
}

impl fmt::Display for Game {
    /// PGN-ish rendering: seven-tag header (plus SetUp/FEN for custom starts),
    /// a blank line, then movetext using compact short tokens (with explicit
    /// pawn letter, e.g. Pe4) and the result terminator.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let result = self.result();
        writeln!(f, "[Event \"chess-core\"]")?;
        writeln!(f, "[Site \"local\"]")?;
        writeln!(f, "[Date \"????.??.??\"]")?;
        writeln!(f, "[Round \"-\"]")?;
        writeln!(f, "[White \"?\"]")?;
        writeln!(f, "[Black \"?\"]")?;
        writeln!(f, "[Result \"{}\"]", result)?;
        if self.start != Position::startpos() {
            writeln!(f, "[SetUp \"1\"]")?;
            writeln!(f, "[FEN \"{}\"]", self.start)?;
        }
        writeln!(f)?;

        let mut pos = self.start;
        for (i, &mv) in self.moves.iter().take(self.len as usize).enumerate() {
            let token = mv.short_token(&pos);
            if pos.side == WHITE {
                if i > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{}. {}", pos.fullmove, token)?;
            } else if i == 0 {
                write!(f, "{}... {}", pos.fullmove, token)?;
            } else {
                write!(f, " {}", token)?;
            }
            pos.make_move(mv);
        }
        if self.len > 0 {
            write!(f, " {}", result)
        } else {
            write!(f, "{}", result)
        }
    }
}
