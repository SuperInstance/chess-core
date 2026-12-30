//! Perft node counting over legal moves (bulk counting at depth 1).

use crate::moves::MoveList;
use crate::position::Position;

/// Count leaf nodes of the legal move tree to exactly depth plies.
/// Depth 0 returns 1; depth 1 returns the number of legal moves.
pub fn perft(pos: &Position, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut list = MoveList::new();
    let n = pos.generate_legal(&mut list);
    if depth == 1 {
        return n as u64;
    }
    let mut nodes = 0u64;
    for &mv in list.as_slice() {
        let mut next = *pos;
        next.make_move(mv);
        nodes += perft(&next, depth - 1);
    }
    nodes
}
