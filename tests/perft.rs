//! Perft regression tests against widely published reference counts.
//!
//! Sources: the standard six "Chess Programming Wiki" perft positions
//! (startpos + Kiwipete + positions 3..6). Debug builds run shallower depths so
//! `cargo test` stays quick; release builds verify one extra ply.

use chess_core::{perft, Position};

const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
const POS3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
const POS4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
const POS5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
const POS6: &str = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";

fn perft_expected(fen: &str, depth: u32) -> u64 {
    match (fen, depth) {
        (STARTPOS, 1) => 20,
        (STARTPOS, 2) => 400,
        (STARTPOS, 3) => 8902,
        (STARTPOS, 4) => 197_281,
        (STARTPOS, 5) => 4_865_609,
        (KIWIPETE, 1) => 48,
        (KIWIPETE, 2) => 2039,
        (KIWIPETE, 3) => 97_862,
        (KIWIPETE, 4) => 4_085_603,
        (POS3, 1) => 14,
        (POS3, 2) => 191,
        (POS3, 3) => 2812,
        (POS3, 4) => 43_238,
        (POS3, 5) => 674_624,
        (POS4, 1) => 6,
        (POS4, 2) => 264,
        (POS4, 3) => 9467,
        (POS4, 4) => 422_333,
        (POS5, 1) => 44,
        (POS5, 2) => 1486,
        (POS5, 3) => 62_379,
        (POS5, 4) => 2_103_487,
        (POS6, 1) => 46,
        (POS6, 2) => 2079,
        (POS6, 3) => 89_890,
        (POS6, 4) => 3_894_594,
        _ => panic!("no reference count for depth {depth}"),
    }
}

fn run_family(name: &str, fen: &str, debug_depth: u32, release_depth: u32) {
    let pos = Position::from_fen(fen).expect("valid perft FEN");
    let max_depth = if cfg!(debug_assertions) {
        debug_depth
    } else {
        release_depth
    };
    for depth in 1..=max_depth {
        let expected = perft_expected(fen, depth);
        let got = perft(&pos, depth);
        println!("{name} depth {depth}: expected {expected}, observed {got}");
        assert_eq!(got, expected, "{name} depth {depth}");
    }
}

#[test]
fn perft_startpos() {
    run_family("startpos", STARTPOS, 4, 5);
}

#[test]
fn perft_kiwipete() {
    run_family("kiwipete", KIWIPETE, 3, 4);
}

#[test]
fn perft_position3() {
    run_family("pos3", POS3, 4, 5);
}

#[test]
fn perft_position4() {
    run_family("pos4", POS4, 3, 4);
}

#[test]
fn perft_position5() {
    run_family("pos5", POS5, 3, 4);
}

#[test]
fn perft_position6() {
    run_family("pos6", POS6, 3, 4);
}

#[test]
fn perft_depth_zero_is_one() {
    let pos = Position::startpos();
    assert_eq!(perft(&pos, 0), 1);
    assert_eq!(perft(&pos, 1), 20);
}

#[test]
fn perft_deep_release_only() {
    // Deeper verification runs only in release (opt-level 3); debug builds skip it.
    if cfg!(debug_assertions) {
        return;
    }
    let start = Position::startpos();
    assert_eq!(perft(&start, 6), 119_060_324);
    let kiwipete = Position::from_fen(KIWIPETE).unwrap();
    assert_eq!(perft(&kiwipete, 5), 193_690_690);
    let pos3 = Position::from_fen(POS3).unwrap();
    assert_eq!(perft(&pos3, 6), 11_030_083);
}
