//! Pseudo-legal and legal move generation, check/checkmate/stalemate detection.

use crate::moves::{Move, MoveList, FLAG_CAPTURE, FLAG_PROMOTION, FLAG_QUIET};
use crate::position::Position;
use crate::types::*;

/// State of the side to move with respect to check and legal moves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// Side to move has legal moves and is not in check.
    Ongoing,
    /// Side to move is in check and has at least one legal move.
    Check,
    /// Side to move is in check and has no legal move.
    Checkmate,
    /// Side to move is not in check and has no legal move.
    Stalemate,
}

impl Position {
    /// Generate all pseudo-legal moves (king safety not yet checked).
    pub fn generate_pseudo(&self, list: &mut MoveList) {
        list.clear();
        let us = self.side;
        let them = us ^ 1;

        for from in 0..NUM_SQUARES {
            let from = from as u8;
            let piece = self.board[from as usize];
            if piece == EMPTY || color_of_state(piece) != us {
                continue;
            }
            let kind = kind_of_state(piece);
            let f = file_of(from);
            let r = rank_of(from);
            let fi = f as i8;
            let ri = r as i8;

            match kind {
                PAWN => self.gen_pawn(list, us, them, from, f, r),
                KNIGHT => {
                    for &(df, dr) in KNIGHT_DELTAS.iter() {
                        let nf = fi + df;
                        let nr = ri + dr;
                        if (0..8).contains(&nf) && (0..8).contains(&nr) {
                            let to = (nr * 8 + nf) as u8;
                            self.push_target(list, them, from, to);
                        }
                    }
                }
                BISHOP => self.gen_slides(list, them, from, fi, ri, &BISHOP_DIRS),
                ROOK => self.gen_slides(list, them, from, fi, ri, &ROOK_DIRS),
                QUEEN => self.gen_slides(list, them, from, fi, ri, &QUEEN_DIRS),
                KING => {
                    for &(df, dr) in KING_DELTAS.iter() {
                        let nf = fi + df;
                        let nr = ri + dr;
                        if (0..8).contains(&nf) && (0..8).contains(&nr) {
                            let to = (nr * 8 + nf) as u8;
                            self.push_target(list, them, from, to);
                        }
                    }
                    self.gen_castling(list, us, from);
                }
                _ => {}
            }
        }
    }

    fn push_target(&self, list: &mut MoveList, them: u8, from: u8, to: u8) {
        let target = self.board[to as usize];
        if target == EMPTY {
            list.push(Move::quiet(from, to));
        } else if color_of_state(target) == them {
            list.push(Move::capture(from, to));
        }
    }

    fn gen_slides(
        &self,
        list: &mut MoveList,
        them: u8,
        from: u8,
        fi: i8,
        ri: i8,
        dirs: &[(i8, i8)],
    ) {
        for &(df, dr) in dirs.iter() {
            let mut nf = fi + df;
            let mut nr = ri + dr;
            while (0..8).contains(&nf) && (0..8).contains(&nr) {
                let to = (nr * 8 + nf) as u8;
                let target = self.board[to as usize];
                if target == EMPTY {
                    list.push(Move::quiet(from, to));
                } else {
                    if color_of_state(target) == them {
                        list.push(Move::capture(from, to));
                    }
                    break;
                }
                nf += df;
                nr += dr;
            }
        }
    }

    fn gen_pawn(&self, list: &mut MoveList, us: u8, them: u8, from: u8, f: u8, r: u8) {
        let step: i8 = if us == WHITE { 1 } else { -1 };
        let promo_rank = if us == WHITE { RANK_8 } else { RANK_1 };
        let start_rank = if us == WHITE { 1 } else { 6 };
        // Guard against malformed positions with a pawn already on its last rank.
        if r == promo_rank {
            return;
        }
        let one_rank_i = r as i8 + step;
        if !(0..8).contains(&one_rank_i) {
            return;
        }
        let one_rank = one_rank_i as u8;
        let one = one_rank * 8 + f;

        // Forward push, possibly promotion or double push.
        if self.board[one as usize] == EMPTY {
            if one_rank == promo_rank {
                for promo in 0..4u8 {
                    list.push(Move::promotion(from, one, promo));
                }
            } else {
                list.push(Move::quiet(from, one));
                if r == start_rank {
                    let two_rank = (r as i8 + 2 * step) as u8;
                    let two = two_rank * 8 + f;
                    if self.board[two as usize] == EMPTY {
                        list.push(Move::double_push(from, two));
                    }
                }
            }
        }

        // Diagonal captures (including en passant and capturing promotions).
        for df in [-1i8, 1i8] {
            let cf = f as i8 + df;
            if !(0..8).contains(&cf) {
                continue;
            }
            let cf = cf as u8;
            let to = one_rank * 8 + cf;
            let target = self.board[to as usize];
            let is_promo = one_rank == promo_rank;
            if target != EMPTY {
                if color_of_state(target) == them {
                    if is_promo {
                        for promo in 0..4u8 {
                            list.push(Move::promotion(from, to, promo));
                        }
                    } else {
                        list.push(Move::capture(from, to));
                    }
                }
            } else if self.ep == to && self.ep < NUM_SQUARES as u8 {
                let cap_sq = square(cf, r);
                if self.board[cap_sq as usize] == state_of(them, PAWN) {
                    list.push(Move::capture(from, to));
                }
            }
        }
    }

    fn gen_castling(&self, list: &mut MoveList, us: u8, from: u8) {
        if us == WHITE {
            if from != 4 {
                return;
            }
            if self.castling & CASTLE_WK != 0
                && self.board[5] == EMPTY
                && self.board[6] == EMPTY
                && self.board[7] == white_piece(ROOK)
            {
                list.push(Move::quiet(4, 6));
            }
            if self.castling & CASTLE_WQ != 0
                && self.board[3] == EMPTY
                && self.board[2] == EMPTY
                && self.board[1] == EMPTY
                && self.board[0] == white_piece(ROOK)
            {
                list.push(Move::quiet(4, 2));
            }
        } else {
            if from != 60 {
                return;
            }
            if self.castling & CASTLE_BK != 0
                && self.board[61] == EMPTY
                && self.board[62] == EMPTY
                && self.board[63] == black_piece(ROOK)
            {
                list.push(Move::quiet(60, 62));
            }
            if self.castling & CASTLE_BQ != 0
                && self.board[59] == EMPTY
                && self.board[58] == EMPTY
                && self.board[57] == EMPTY
                && self.board[56] == black_piece(ROOK)
            {
                list.push(Move::quiet(60, 58));
            }
        }
    }

    /// Generate all legal moves into list; returns the count.
    pub fn generate_legal(&self, list: &mut MoveList) -> usize {
        self.generate_pseudo(list);
        let total = list.len();
        let mut i = 0usize;
        let mut n = 0usize;
        while i < total {
            let mv = list.moves[i];
            if self.king_safe_after_pseudo(mv) {
                list.moves[n] = mv;
                n += 1;
            }
            i += 1;
        }
        list.len = n as u16;
        n
    }

    /// Convenience: return a MoveList of all legal moves.
    pub fn legal_moves(&self) -> MoveList {
        let mut list = MoveList::new();
        self.generate_legal(&mut list);
        list
    }

    /// Convenience: return a MoveList of all pseudo-legal moves.
    pub fn pseudo_legal_moves(&self) -> MoveList {
        let mut list = MoveList::new();
        self.generate_pseudo(&mut list);
        list
    }

    /// True when the pseudo-legal move leaves own king unattacked and does not
    /// castle through check. Castling transit squares are checked here; the final
    /// square is checked on the resulting position.
    pub(crate) fn king_safe_after_pseudo(&self, mv: Move) -> bool {
        let us = self.side;
        let from = mv.from();
        let to = mv.to();
        if (from as usize) >= NUM_SQUARES || (to as usize) >= NUM_SQUARES {
            return false;
        }
        let piece = self.board[from as usize];
        let king_sq = self.king[us as usize];
        if (king_sq as usize) >= NUM_SQUARES {
            return false;
        }
        let king_piece = state_of(us, KING);
        let new_king = if piece == king_piece { to } else { king_sq };
        if self.is_castling(mv) {
            if self.is_attacked(from, us ^ 1) {
                return false;
            }
            let home_rank = rank_of(from);
            let transit_file = if file_of(to) == 6 { 5 } else { 3 };
            if self.is_attacked(square(transit_file, home_rank), us ^ 1) {
                return false;
            }
        }
        let mut next = *self;
        next.make_move(mv);
        !next.is_attacked(new_king, us ^ 1)
    }

    /// True when mv is a legal move in this position (shape, canonical flags and
    /// king safety). Cost: generates pseudo-legal moves once, then checks king safety.
    pub fn is_legal(&self, mv: Move) -> bool {
        if (mv.from() as usize) >= NUM_SQUARES || (mv.to() as usize) >= NUM_SQUARES {
            return false;
        }
        let mut list = MoveList::new();
        self.generate_pseudo(&mut list);
        list.contains(mv) && self.king_safe_after_pseudo(mv)
    }

    /// True when mv is the castling move of the side to move (board-aware; a
    /// 16-bit Move alone cannot distinguish castling from a two-file slide).
    pub fn is_castling(&self, mv: Move) -> bool {
        let from = mv.from();
        let to = mv.to();
        if (from as usize) >= NUM_SQUARES || (to as usize) >= NUM_SQUARES {
            return false;
        }
        let home_rank = if self.side == WHITE { RANK_1 } else { RANK_8 };
        self.board[from as usize] == state_of(self.side, KING)
            && from == square(4, home_rank)
            && rank_of(to) == home_rank
            && (file_of(to) == 6 || file_of(to) == 2)
            && mv.flags() == FLAG_QUIET
    }

    /// True when mv is an en-passant capture (pawn capture into an empty square).
    pub fn is_en_passant(&self, mv: Move) -> bool {
        let from = mv.from();
        let to = mv.to();
        if (from as usize) >= NUM_SQUARES || (to as usize) >= NUM_SQUARES {
            return false;
        }
        mv.flags() == FLAG_CAPTURE
            && self.board[from as usize] == state_of(self.side, PAWN)
            && file_of(from) != file_of(to)
            && self.board[to as usize] == EMPTY
    }

    /// True when mv captures a piece (normal capture, en passant, or capture-promotion).
    pub fn is_capture(&self, mv: Move) -> bool {
        if (mv.to() as usize) >= NUM_SQUARES {
            return false;
        }
        if mv.flags() == FLAG_CAPTURE {
            return true;
        }
        mv.flags() == FLAG_PROMOTION && self.board[mv.to() as usize] != EMPTY
    }

    /// True when the side to move's king is attacked.
    pub fn in_check(&self) -> bool {
        let k = self.king[(self.side & 1) as usize];
        if (k as usize) >= NUM_SQUARES {
            return false;
        }
        self.is_attacked(k, self.side ^ 1)
    }

    /// Check / checkmate / stalemate status of the side to move.
    pub fn status(&self) -> Status {
        let mut list = MoveList::new();
        let n = self.generate_legal(&mut list);
        let check = self.in_check();
        if n == 0 {
            if check {
                Status::Checkmate
            } else {
                Status::Stalemate
            }
        } else if check {
            Status::Check
        } else {
            Status::Ongoing
        }
    }

    pub fn is_checkmate(&self) -> bool {
        self.status() == Status::Checkmate
    }

    pub fn is_stalemate(&self) -> bool {
        self.status() == Status::Stalemate
    }

    /// Simplified 50-move rule: true once the halfmove clock reaches 100 plies.
    /// Threefold repetition and insufficient material are not implemented.
    pub fn is_fifty_move_draw(&self) -> bool {
        self.halfmove >= 100
    }
}
