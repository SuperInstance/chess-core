//! 16-bit move token encoding: short single-letter tokens and long UCI tokens.

use chess_core::*;

const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
const POS3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
const POS4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
const POS5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
const POS6: &str = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";
const CASTLE_RIGHTS: &str = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
const EP_POS: &str = "rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2";
const PROMO_POS: &str = "1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1";
const PROMO_BLACK: &str = "4k3/8/8/8/8/8/p7/4K3 b - - 0 1";
const DIS_KNIGHTS: &str = "4k3/8/8/8/8/5N2/8/1N2K3 w - - 0 1";
const DIS_ROOKS: &str = "4k3/8/8/8/8/R7/8/R3K3 w - - 0 1";
const DIS_NIGHTS3: &str = "4k3/8/8/8/8/1N6/8/1N2KN2 w - - 0 1";
const DIS_BISHOPS: &str = "4k3/8/8/8/8/1b6/8/1b2K3 b - - 0 1";

fn pos(fen: &str) -> Position {
    Position::from_fen(fen).unwrap_or_else(|e| panic!("fen {fen}: {e}"))
}

/// Every legal move in front of `pos` round-trips through both token forms.
fn check_all_roundtrip(p: &Position) {
    for &mv in p.legal_moves().as_slice() {
        let short = mv.short_token(p);
        let s = short.as_str();
        assert!(!s.is_empty(), "{mv:?}");
        assert!(s.len() <= 7, "short token too long: {s}");
        assert_eq!(Move::from_token(p, s), Ok(mv), "short roundtrip {s} in {p}");
        let long = mv.long_token();
        let l = long.as_str();
        assert!(l.len() == 4 || l.len() == 5, "bad long token {l}");
        assert_eq!(Move::from_token(p, l), Ok(mv), "long roundtrip {l} in {p}");
        // Uppercase promotion letters are not part of the long grammar.
    }
}

#[test]
fn short_tokens_basic_examples() {
    let p = Position::startpos();
    assert_eq!(Move::from_token(&p, "e2e4").unwrap().short_token(&p), "Pe4");
    assert_eq!(Move::from_token(&p, "d2d4").unwrap().short_token(&p), "Pd4");
    assert_eq!(Move::from_token(&p, "g1f3").unwrap().short_token(&p), "Nf3");
    assert_eq!(Move::from_token(&p, "b1c3").unwrap().short_token(&p), "Nc3");
    assert_eq!(Move::from_token(&p, "a2a4").unwrap().short_token(&p), "Pa4");
    assert_eq!(Move::from_token(&p, "h2h3").unwrap().short_token(&p), "Ph3");
    assert_eq!(Move::from_token(&p, "g1f3").unwrap().long_token(), "g1f3");
    assert_eq!(Move::from_token(&p, "e2e4").unwrap().long_token(), "e2e4");

    // Black tokens use lowercase piece letters.
    let after_e4 = pos("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1");
    assert_eq!(
        Move::from_token(&after_e4, "e7e5")
            .unwrap()
            .short_token(&after_e4),
        "pe5"
    );
    assert_eq!(
        Move::from_token(&after_e4, "g8f6")
            .unwrap()
            .short_token(&after_e4),
        "nf6"
    );
    assert_eq!(
        Move::from_token(&after_e4, "d7d5")
            .unwrap()
            .short_token(&after_e4),
        "pd5"
    );
    assert_eq!(
        Move::from_token(&after_e4, "pe5").unwrap().long_token(),
        "e7e5"
    );

    // Every startpos short token decodes back to the same move.
    assert_eq!(
        Move::from_token(&p, "Pe4").unwrap(),
        Move::double_push(12, 28)
    );
    assert_eq!(Move::from_token(&p, "Pe3").unwrap(), Move::quiet(12, 20));
    assert_eq!(Move::from_token(&p, "Nf3").unwrap(), Move::quiet(6, 21));
    assert_eq!(Move::from_token(&p, "Nc3").unwrap(), Move::quiet(1, 18));
    assert_eq!(Move::from_token(&p, "Na3").unwrap(), Move::quiet(1, 16));
}

#[test]
fn castling_tokens() {
    let p = pos(CASTLE_RIGHTS);
    let k = Move::from_token(&p, "O-O").unwrap();
    let q = Move::from_token(&p, "O-O-O").unwrap();
    assert_eq!(k, Move::quiet(4, 6));
    assert_eq!(q, Move::quiet(4, 2));
    assert_eq!(k.short_token(&p), "O-O");
    assert_eq!(q.short_token(&p), "O-O-O");
    assert_eq!(k.long_token(), "e1g1");
    assert_eq!(q.long_token(), "e1c1");
    assert_eq!(Move::from_token(&p, "e1g1").unwrap(), k);
    assert_eq!(Move::from_token(&p, "e1c1").unwrap(), q);
    assert_eq!(Move::from_token(&p, "Kg1").unwrap(), k);
    assert_eq!(Move::from_token(&p, "Kc1").unwrap(), q);
    assert_eq!(Move::from_token(&p, "e1g1").unwrap().short_token(&p), "O-O");

    let pb = pos("r3k2r/8/8/8/8/8/8/1R2K3 b kq - 0 1");
    let bk = Move::from_token(&pb, "O-O").unwrap();
    let bq = Move::from_token(&pb, "O-O-O").unwrap();
    assert_eq!(bk.short_token(&pb), "O-O");
    assert_eq!(bq.short_token(&pb), "O-O-O");
    assert_eq!(bk.long_token(), "e8g8");
    assert_eq!(bq.long_token(), "e8c8");
    assert_eq!(Move::from_token(&pb, "kg8").unwrap(), bk);
    assert_eq!(Move::from_token(&pb, "kc8").unwrap(), bq);
    assert_eq!(Move::from_token(&pb, "e8g8").unwrap(), bk);
    assert_eq!(Move::from_token(&pb, "e8c8").unwrap(), bq);
}

#[test]
fn promotion_tokens() {
    let p = pos(PROMO_POS);
    let cases = [
        ("a7a8q", "Pa8=Q", "a7a8q", 48, 56, PROMO_Q),
        ("a7a8r", "Pa8=R", "a7a8r", 48, 56, PROMO_R),
        ("a7a8b", "Pa8=B", "a7a8b", 48, 56, PROMO_B),
        ("a7a8n", "Pa8=N", "a7a8n", 48, 56, PROMO_N),
        ("a7b8q", "Pb8=Q", "a7b8q", 48, 57, PROMO_Q),
        ("a7b8r", "Pb8=R", "a7b8r", 48, 57, PROMO_R),
        ("a7b8b", "Pb8=B", "a7b8b", 48, 57, PROMO_B),
        ("a7b8n", "Pb8=N", "a7b8n", 48, 57, PROMO_N),
        ("Pa8=Q", "Pa8=Q", "a7a8q", 48, 56, PROMO_Q),
        ("Pb8=N", "Pb8=N", "a7b8n", 48, 57, PROMO_N),
    ];
    for (input, short, long, from, to, promo) in cases {
        let mv = Move::from_token(&p, input).unwrap_or_else(|e| panic!("{input}: {e:?}"));
        assert_eq!(mv, Move::promotion(from, to, promo), "{input}");
        assert_eq!(mv.short_token(&p), short, "{input}");
        assert_eq!(mv.long_token(), long, "{input}");
        assert_eq!(Move::from_token(&p, short).unwrap(), mv, "{short}");
        assert_eq!(Move::from_token(&p, long).unwrap(), mv, "{long}");
    }

    // Black promotion: lowercase in both forms.
    let bp = pos(PROMO_BLACK);
    for (input, short, long, promo) in [
        ("pa1=q", "pa1=q", "a2a1q", PROMO_Q),
        ("pa1=r", "pa1=r", "a2a1r", PROMO_R),
        ("pa1=b", "pa1=b", "a2a1b", PROMO_B),
        ("pa1=n", "pa1=n", "a2a1n", PROMO_N),
    ] {
        let mv = Move::from_token(&bp, input).unwrap();
        assert_eq!(mv, Move::promotion(8, 0, promo));
        assert_eq!(mv.short_token(&bp), short);
        assert_eq!(mv.long_token(), long);
        assert_eq!(Move::from_token(&bp, short).unwrap(), mv);
        assert_eq!(Move::from_token(&bp, long).unwrap(), mv);
    }
}

#[test]
fn disambiguation_by_file() {
    let p = pos(DIS_KNIGHTS);
    let b1d2 = Move::from_token(&p, "b1d2").unwrap();
    let f3d2 = Move::from_token(&p, "f3d2").unwrap();
    assert_eq!(b1d2.short_token(&p), "Nbd2");
    assert_eq!(f3d2.short_token(&p), "Nfd2");
    assert_eq!(Move::from_token(&p, "Nbd2").unwrap(), b1d2);
    assert_eq!(Move::from_token(&p, "Nfd2").unwrap(), f3d2);
    assert_eq!(Move::from_token(&p, "Nd2"), Err(TokenError::Ambiguous));
    // Full origin-square disambiguation also decodes.
    assert_eq!(Move::from_token(&p, "Nb1d2").unwrap(), b1d2);
    assert_eq!(Move::from_token(&p, "Nf3d2").unwrap(), f3d2);
}

#[test]
fn disambiguation_by_rank() {
    let p = pos(DIS_ROOKS);
    let a1a2 = Move::from_token(&p, "a1a2").unwrap();
    let a3a2 = Move::from_token(&p, "a3a2").unwrap();
    assert_eq!(a1a2.short_token(&p), "R1a2");
    assert_eq!(a3a2.short_token(&p), "R3a2");
    assert_eq!(Move::from_token(&p, "R1a2").unwrap(), a1a2);
    assert_eq!(Move::from_token(&p, "R3a2").unwrap(), a3a2);
    assert_eq!(Move::from_token(&p, "Ra2"), Err(TokenError::Ambiguous));
}

#[test]
fn disambiguation_needs_file_and_rank() {
    let p = pos(DIS_NIGHTS3);
    let b1d2 = Move::from_token(&p, "b1d2").unwrap();
    let f1d2 = Move::from_token(&p, "f1d2").unwrap();
    let b3d2 = Move::from_token(&p, "b3d2").unwrap();
    assert_eq!(b1d2.short_token(&p), "Nb1d2");
    assert_eq!(f1d2.short_token(&p), "Nf1d2");
    assert_eq!(b3d2.short_token(&p), "Nb3d2");
    assert_eq!(Move::from_token(&p, "Nb1d2").unwrap(), b1d2);
    assert_eq!(Move::from_token(&p, "Nf1d2").unwrap(), f1d2);
    assert_eq!(Move::from_token(&p, "Nb3d2").unwrap(), b3d2);
    assert_eq!(Move::from_token(&p, "Nd2"), Err(TokenError::Ambiguous));
    // File-only or rank-only tokens are ambiguous here.
    assert_eq!(Move::from_token(&p, "Nbd2"), Err(TokenError::Ambiguous));
    assert_eq!(Move::from_token(&p, "N1d2"), Err(TokenError::Ambiguous));
}

#[test]
fn black_bishop_rank_disambiguation_avoids_long_syntax() {
    let p = pos(DIS_BISHOPS);
    let b1c2 = Move::from_token(&p, "b1c2").unwrap();
    let b3c2 = Move::from_token(&p, "b3c2").unwrap();
    // Naive rank disambiguation ("b1c2"/"b3c2") would look like long tokens;
    // the encoder falls back to full origin-square disambiguation.
    assert_eq!(b1c2.short_token(&p), "bb1c2");
    assert_eq!(b3c2.short_token(&p), "bb3c2");
    assert_eq!(Move::from_token(&p, "bb1c2").unwrap(), b1c2);
    assert_eq!(Move::from_token(&p, "bb3c2").unwrap(), b3c2);
    // "b1c2" is parsed as the long token b1->c2, which is the same move.
    assert_eq!(b1c2.long_token(), "b1c2");
    assert_eq!(Move::from_token(&p, "b1c2").unwrap(), b1c2);
    // A non-colliding bishop move keeps the minimal piece+destination token.
    let b1d3 = Move::from_token(&p, "b1d3").unwrap();
    assert_eq!(b1d3, Move::quiet(1, 19));
    assert_eq!(b1d3.short_token(&p), "bd3");
    assert_eq!(Move::from_token(&p, "bd3").unwrap(), b1d3);
}

#[test]
fn token_type_traits() {
    let p = Position::startpos();
    let tok = Move::from_token(&p, "g1f3").unwrap().short_token(&p);
    assert_eq!(tok, "Nf3");
    assert_eq!(tok.as_str(), "Nf3");
    assert_eq!(tok.as_bytes(), b"Nf3");
    assert_eq!(tok.to_string(), "Nf3");
    assert_eq!(format!("{tok}"), "Nf3");
    assert_eq!(format!("{tok:?}"), "\"Nf3\"");
    assert_eq!(Token::default(), "");
    assert_eq!(Token::from_ascii("e2e4").to_string(), "e2e4");
    assert!(tok == "Nf3");
    assert!(tok != "Nf4");
    assert_eq!(tok, Move::from_token(&p, "Nf3").unwrap().short_token(&p));
    // TokenError Display is non-empty.
    assert!(!TokenError::Syntax.to_string().is_empty());
    assert!(!TokenError::Illegal.to_string().is_empty());
    assert!(!TokenError::Ambiguous.to_string().is_empty());
}

#[test]
fn token_grammar_errors() {
    let p = Position::startpos();
    // Syntax errors.
    for bad in [
        "", " ", "N", "Nf", "Nf9", "Nf0", "Nx f3", "Zf3", "Nf3x", "Nf3=", "Nf3=Qx", "e2e9", "e2e",
        "e2e4x", "e2e4Q", "O-O-O-O", "o-o", "Nf3=", "N=Q", "e2e4 ",
    ] {
        assert_eq!(
            Move::from_token(&p, bad),
            Err(TokenError::Syntax),
            "expected syntax error for {bad:?}"
        );
    }
    // Wrong colour piece letter -> Illegal.
    assert_eq!(Move::from_token(&p, "nf3"), Err(TokenError::Illegal));
    assert_eq!(Move::from_token(&p, "pe4"), Err(TokenError::Illegal));
    // Legal-list misses -> Illegal.
    assert_eq!(Move::from_token(&p, "e2e5"), Err(TokenError::Illegal));
    assert_eq!(Move::from_token(&p, "Nf4"), Err(TokenError::Illegal));
    assert_eq!(Move::from_token(&p, "O-O"), Err(TokenError::Illegal));
    assert_eq!(Move::from_token(&p, "e1g1"), Err(TokenError::Illegal));

    // Promotion tokens require '=' and the correct case; long tokens require the promo char.
    let pr = pos(PROMO_POS);
    assert_eq!(Move::from_token(&pr, "Pa8"), Err(TokenError::Illegal));
    assert_eq!(Move::from_token(&pr, "a7a8"), Err(TokenError::Illegal));
    assert_eq!(Move::from_token(&pr, "Pa8=q"), Err(TokenError::Syntax));
    assert_eq!(Move::from_token(&pr, "a7a8Q"), Err(TokenError::Syntax));
    assert_eq!(Move::from_token(&pr, "Pa8=K"), Err(TokenError::Syntax));

    let bp = pos(PROMO_BLACK);
    assert_eq!(Move::from_token(&bp, "pa1=Q"), Err(TokenError::Syntax));
    assert_eq!(Move::from_token(&bp, "a2a1Q"), Err(TokenError::Syntax));
    assert_eq!(Move::from_token(&bp, "pa1"), Err(TokenError::Illegal));

    // Disambiguation that does not match any origin -> Illegal.
    assert_eq!(Move::from_token(&p, "Naf3"), Err(TokenError::Illegal));
    assert_eq!(Move::from_token(&p, "N2f3"), Err(TokenError::Illegal));
    assert_eq!(Move::from_token(&p, "Nb2f3"), Err(TokenError::Illegal));
    // Over-specified but unambiguous tokens are accepted (filters only).
    assert_eq!(Move::from_token(&p, "N1f3").unwrap(), Move::quiet(6, 21));
    assert_eq!(Move::from_token(&p, "Ng1f3").unwrap(), Move::quiet(6, 21));
    // Malformed disambiguation.
    assert_eq!(Move::from_token(&p, "N9f3"), Err(TokenError::Syntax));
    assert_eq!(Move::from_token(&p, "Nabf3"), Err(TokenError::Syntax));
}

#[test]
fn round_trip_all_legal_moves_reference_positions() {
    let fens = [
        STARTPOS,
        KIWIPETE,
        POS3,
        POS4,
        POS5,
        POS6,
        CASTLE_RIGHTS,
        EP_POS,
        PROMO_POS,
        PROMO_BLACK,
        DIS_KNIGHTS,
        DIS_ROOKS,
        DIS_NIGHTS3,
        DIS_BISHOPS,
    ];
    for fen in fens {
        check_all_roundtrip(&pos(fen));
    }
}

#[test]
fn round_trip_all_legal_moves_opening_line() {
    let mut p = Position::startpos();
    let line = [
        "e2e4", "e7e5", "g1f3", "b8c6", "f1b5", "a7a6", "b5a4", "g8f6", "e1g1", "f8e7", "f1e1",
        "b7b5", "a4b3", "d7d6", "c2c3", "e8g8",
    ];
    for tok in line {
        check_all_roundtrip(&p);
        let mv = Move::from_token(&p, tok).unwrap_or_else(|e| panic!("{tok} at {p}: {e:?}"));
        p.make_move(mv);
    }
    check_all_roundtrip(&p);
    assert_eq!(
        p.to_string(),
        "r1bq1rk1/2p1bppp/p1np1n2/1p2p3/4P3/1BP2N2/PP1P1PPP/RNBQR1K1 w - - 1 9"
    );
}

#[test]
fn promotion_round_trip_all_four_pieces_both_colours() {
    for fen in [PROMO_POS, PROMO_BLACK, POS4, POS5] {
        check_all_roundtrip(&pos(fen));
    }
}
