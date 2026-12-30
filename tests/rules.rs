//! Rules: legal move generation, special moves, check/checkmate/stalemate, FEN.

use chess_core::*;

fn pos(fen: &str) -> Position {
    Position::from_fen(fen).expect("valid FEN")
}

fn has(pos: &Position, token: &str) -> bool {
    Move::from_token(pos, token).is_ok()
}

fn play_tokens(fen: &str, tokens: &[&str]) -> Position {
    let mut p = pos(fen);
    for t in tokens {
        let mv = Move::from_token(&p, t).unwrap_or_else(|e| panic!("token {t}: {e:?}"));
        assert!(p.is_legal(mv), "token {t} not legal");
        p.make_move(mv);
    }
    p
}

#[test]
fn startpos_has_20_legal_moves() {
    let p = Position::startpos();
    let moves = p.legal_moves();
    assert_eq!(moves.len(), 20);
    assert_eq!(p.pseudo_legal_moves().len(), 20);
    assert_eq!(p.status(), Status::Ongoing);
    assert!(!p.in_check());
    for t in [
        "Pa3", "Pa4", "Pb3", "Pb4", "Pc3", "Pc4", "Pd3", "Pd4", "Pe3", "Pe4", "Pf3", "Pf4", "Pg3",
        "Pg4", "Ph3", "Ph4", "Nc3", "Nf3", "Na3", "Nh3",
    ] {
        assert!(has(&p, t), "missing {t}");
    }
    assert!(!has(&p, "Pe5"));
    assert!(!has(&p, "Nf4"));
    // double push has the DOUBLE_PUSH flag and the midpoint ep target
    let e4 = Move::from_token(&p, "e2e4").unwrap();
    assert_eq!(e4.flags(), FLAG_DOUBLE_PUSH);
    assert_eq!(e4.from(), 12);
    assert_eq!(e4.to(), 28);
    let mut after = p;
    after.make_move(e4);
    assert_eq!(after.ep, 20); // e3
    assert_eq!(after.side, BLACK);
    assert_eq!(after.fullmove, 1);
    assert_eq!(after.legal_moves().len(), 20);
}

#[test]
fn hash_legality_matches_legal_list() {
    // For several positions, is_legal agrees with membership in legal_moves.
    let fens = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
        "rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2",
        "4k3/P7/8/8/8/8/8/4K3 w - - 0 1",
    ];
    for fen in fens {
        let p = pos(fen);
        let legal = p.legal_moves();
        for &mv in legal.as_slice() {
            assert!(p.is_legal(mv), "legal move rejected: {mv:?}");
            // Pseudo list must contain every legal move.
            assert!(p.pseudo_legal_moves().contains(mv));
        }
        // Arbitrary sample of all 65536 encodings: any move reported legal must
        // be in the legal list.
        for bits in (0..=u16::MAX).step_by(37) {
            let mv = Move::from_bits(bits);
            if p.is_legal(mv) {
                assert!(legal.contains(mv), "is_legal accepted non-legal {mv:?}");
            }
        }
    }
}

#[test]
fn fools_mate_checkmate() {
    let p = play_tokens(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        &["f2f3", "e7e5", "g2g4", "d8h4"],
    );
    assert!(p.in_check());
    assert_eq!(p.status(), Status::Checkmate);
    assert!(p.is_checkmate());
    assert!(!p.is_stalemate());
    assert_eq!(p.legal_moves().len(), 0);
    assert_eq!(
        p.to_string(),
        "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3"
    );
    // Alternative tokens decode to the same mating move.
    let p0 = play_tokens(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        &["Pf3", "pe5", "Pg4"],
    );
    assert!(has(&p0, "qh4"));
    assert!(has(&p0, "d8h4"));
}

#[test]
fn scholars_mate_checkmate() {
    let p = play_tokens(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        &["Pe4", "pe5", "Bc4", "nc6", "Qh5", "nf6", "Qf7"],
    );
    assert!(p.is_checkmate());
    assert_eq!(p.legal_moves().len(), 0);
    assert_eq!(
        p.to_string(),
        "r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 4"
    );
}

#[test]
fn check_but_not_checkmate() {
    let p = pos("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1");
    assert!(p.in_check());
    assert_eq!(p.status(), Status::Check);
    assert!(!p.is_checkmate());
    assert!(!p.is_stalemate());
    assert!(has(&p, "Ke2"));
    let mut escaped = p;
    escaped.make_move(Move::from_token(&p, "e1e2").unwrap());
    assert!(!escaped.in_check());
    assert_eq!(escaped.to_string(), "4k3/8/8/8/8/8/4K3/8 b - - 0 1");
}

#[test]
fn stalemate_detected() {
    let p = pos("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
    assert!(!p.in_check());
    assert!(p.is_stalemate());
    assert_eq!(p.status(), Status::Stalemate);
    assert!(!p.is_checkmate());
    assert_eq!(p.legal_moves().len(), 0);
    assert_eq!(p.pseudo_legal_moves().len(), 3); // Kg8, Kg7, Kh7 are pseudo-legal but attacked
}

#[test]
fn castling_both_sides_and_rook_moves() {
    let p = pos("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    let k = Move::from_token(&p, "O-O").unwrap();
    let q = Move::from_token(&p, "O-O-O").unwrap();
    assert!(p.is_castling(k));
    assert!(p.is_castling(q));
    assert_eq!(k, Move::quiet(4, 6));
    assert_eq!(q, Move::quiet(4, 2));
    assert!(!p.is_capture(k));
    assert!(!p.is_capture(q));

    let mut a = p;
    a.make_move(k);
    assert_eq!(a.board[6], KING);
    assert_eq!(a.board[5], ROOK);
    assert_eq!(a.board[4], EMPTY);
    assert_eq!(a.board[7], EMPTY);
    assert_eq!(a.castling & (CASTLE_WK | CASTLE_WQ), 0);
    assert_eq!(a.castling & (CASTLE_BK | CASTLE_BQ), CASTLE_BK | CASTLE_BQ);
    assert_eq!(a.king[0], 6);
    assert_eq!(a.halfmove, 1);
    assert_eq!(a.to_string(), "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1");

    // After white O-O the white rook on f1 attacks f8, so Black may not castle
    // kingside, but Black queenside castling is still legal.
    assert!(!has(&a, "O-O"));
    let bq = Move::from_token(&a, "O-O-O").unwrap();
    assert_eq!(bq, Move::quiet(60, 58));
    let mut aq = a;
    aq.make_move(bq);
    assert_eq!(aq.board[58], black_piece(KING));
    assert_eq!(aq.board[59], black_piece(ROOK));
    assert_eq!(aq.board[56], EMPTY);
    assert_eq!(aq.to_string(), "2kr3r/8/8/8/8/8/8/R4RK1 w - - 2 2");

    // Black kingside castling in a position where White does not attack f8.
    let pb = pos("r3k2r/8/8/8/8/8/8/1R2K3 b kq - 0 1");
    let boo = Move::from_token(&pb, "O-O").unwrap();
    assert_eq!(boo, Move::quiet(60, 62));
    let mut b2 = pb;
    b2.make_move(boo);
    assert_eq!(b2.board[62], black_piece(KING));
    assert_eq!(b2.board[61], black_piece(ROOK));
    assert_eq!(b2.board[63], EMPTY);
    assert_eq!(b2.to_string(), "r4rk1/8/8/8/8/8/8/1R2K3 w - - 1 2");

    // White queenside castle moves rook a1 -> d1 and king e1 -> c1.
    let mut c = p;
    c.make_move(q);
    assert_eq!(c.board[2], KING);
    assert_eq!(c.board[3], ROOK);
    assert_eq!(c.board[0], EMPTY);
    assert_eq!(c.board[1], EMPTY);
    assert_eq!(c.to_string(), "r3k2r/8/8/8/8/8/8/2KR3R b kq - 1 1");

    // Castling is also decodable via king+destination tokens.
    assert_eq!(Move::from_token(&p, "Kg1").unwrap(), k);
    assert_eq!(Move::from_token(&p, "Kc1").unwrap(), q);
    // Black queenside castle via long token e8c8, and its O-O-O token.
    let pb = pos("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1");
    assert_eq!(Move::from_token(&pb, "kg8").unwrap(), Move::quiet(60, 62));
    let bq = Move::from_token(&pb, "O-O-O").unwrap();
    assert_eq!(bq, Move::quiet(60, 58));
    assert_eq!(Move::from_token(&pb, "e8c8").unwrap(), bq);
    assert_eq!(bq.short_token(&pb), "O-O-O");
    let mut db = pb;
    db.make_move(bq);
    assert_eq!(db.board[58], black_piece(KING));
    assert_eq!(db.board[59], black_piece(ROOK));
    assert_eq!(db.board[56], EMPTY);
    assert_eq!(db.to_string(), "2kr3r/8/8/8/8/8/8/R3K2R w KQ - 1 2");
}

#[test]
fn castling_blocked_by_pieces_or_rights() {
    // A knight on b1 blocks the queenside path; kingside is still available.
    let p = pos("r3k2r/8/8/8/8/8/8/RN2K2R w KQkq - 0 1");
    assert!(has(&p, "O-O"));
    assert!(!has(&p, "O-O-O"));
    assert!(!p.legal_moves().contains(Move::quiet(4, 2)));

    // No rook on h1 -> no kingside castle even with the right bit set.
    let p = pos("r3k2r/8/8/8/8/8/8/R3K3 w KQkq - 0 1");
    assert!(!has(&p, "O-O"));
    assert!(has(&p, "O-O-O"));

    // A black rook on a1 does not satisfy the white rook requirement.
    let p = pos("r3k2r/8/8/8/8/8/8/r3K2R w KQkq - 0 1");
    assert!(!has(&p, "O-O-O"));

    // No castling rights at all.
    let p = pos("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1");
    assert!(!has(&p, "O-O"));
    assert!(!has(&p, "O-O-O"));

    // Occupied transit square also blocks (bishop on f1).
    let p = pos("r3k2r/8/8/8/8/8/8/R3KB1R w KQkq - 0 1");
    assert!(!has(&p, "O-O"));

    // Black castling blocked symmetrically by a piece on b8.
    let p = pos("rn2k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1");
    assert!(has(&p, "O-O"));
    assert!(!has(&p, "O-O-O"));
}

#[test]
fn castling_through_check_is_illegal() {
    // Black rook g2 attacks g1 (destination) but not e1/f1.
    let p = pos("r5k1/8/8/8/8/8/6r1/R3K2R w KQ - 0 1");
    assert!(!p.in_check());
    assert!(!has(&p, "O-O"));
    assert!(has(&p, "O-O-O"));

    // Black rook f8 attacks f1 (transit square).
    let p = pos("k4r2/8/8/8/8/8/8/4K2R w K - 0 1");
    assert!(!p.in_check());
    assert!(!has(&p, "O-O"));

    // White king e1 is in check from rook e8: no castling.
    let p = pos("4r1k1/8/8/8/8/8/8/4K2R w K - 0 1");
    assert!(p.in_check());
    assert!(!has(&p, "O-O"));

    // Queenside: rook d8 attacks d1 (transit).
    let p = pos("3r2k1/8/8/8/8/8/8/R3K3 w Q - 0 1");
    assert!(!p.in_check());
    assert!(!has(&p, "O-O-O"));

    // Queenside: b1 being attacked does NOT prevent castling.
    let p = pos("1r4k1/8/8/8/8/8/8/R3K3 w Q - 0 1");
    assert!(!p.in_check());
    assert!(has(&p, "O-O-O"));
}

#[test]
fn castling_rights_tracked_through_moves() {
    // White rook a1 -> a3 clears WQ only; it does not come back on return.
    let mut p = pos("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    p.make_move(Move::from_token(&p, "a1a3").unwrap());
    assert_eq!(p.castling, CASTLE_WK | CASTLE_BK | CASTLE_BQ);
    p.make_move(Move::from_token(&p, "a8a7").unwrap());
    assert_eq!(p.castling, CASTLE_WK | CASTLE_BK);
    p.make_move(Move::from_token(&p, "a3a1").unwrap());
    assert_eq!(p.castling, CASTLE_WK | CASTLE_BK);

    // White king moves and returns: white rights gone.
    let mut p = pos("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    p.make_move(Move::from_token(&p, "e1e2").unwrap());
    assert_eq!(p.castling, CASTLE_BK | CASTLE_BQ);

    // Capturing a home rook removes the opponent's right and resets halfmove.
    let mut p = pos("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    let mv = Move::from_token(&p, "a1a8").unwrap();
    assert!(p.is_capture(mv));
    assert_eq!(mv.flags(), FLAG_CAPTURE);
    p.make_move(mv);
    assert_eq!(p.castling, CASTLE_WK | CASTLE_BK);
    assert_eq!(p.halfmove, 0);
    assert_eq!(p.board[56], ROOK);
    assert_eq!(p.board[0], EMPTY);
}

#[test]
fn en_passant_basic() {
    let p = pos("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2");
    let mv = Move::from_token(&p, "e5d6").unwrap();
    assert_eq!(mv.flags(), FLAG_CAPTURE);
    assert_eq!(mv, Move::capture(36, 43));
    assert!(p.is_en_passant(mv));
    assert!(p.is_capture(mv));
    assert!(p.is_legal(mv));
    assert_eq!(mv.short_token(&p), "Pd6");
    assert_eq!(mv.long_token(), "e5d6");
    assert_eq!(Move::from_token(&p, "Pd6").unwrap(), mv);

    let mut q = p;
    q.make_move(mv);
    assert_eq!(q.board[43], PAWN); // d6 white pawn
    assert_eq!(q.board[36], EMPTY); // e5 vacated
    assert_eq!(q.board[35], EMPTY); // d5 black pawn removed
    assert_eq!(q.ep, NO_SQUARE);
    assert_eq!(q.halfmove, 0);
    assert_eq!(q.side, BLACK);
    assert_eq!(
        q.to_string(),
        "rnbqkbnr/ppp1pppp/3P4/8/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2"
    );

    // Double pushes create and expire the en-passant target.
    let mut r = Position::startpos();
    r.make_move(Move::from_token(&r, "e2e4").unwrap());
    assert_eq!(r.ep, 20); // e3
    r.make_move(Move::from_token(&r, "e7e5").unwrap());
    assert_eq!(r.ep, 44); // e6
    assert_eq!(r.halfmove, 0);
    r.make_move(Move::from_token(&r, "Nf3").unwrap());
    assert_eq!(r.ep, NO_SQUARE);
}

#[test]
fn en_passant_pinned_is_filtered() {
    // White pawn e5 is pinned on the e-file by the rook e8; capturing d6 en
    // passant would open the e-file and expose the king e1.
    let p = pos("k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 1");
    let ep = Move::capture(36, 43);
    assert!(p.pseudo_legal_moves().contains(ep));
    assert!(!p.legal_moves().contains(ep));
    assert!(!p.is_legal(ep));
    assert!(Move::from_token(&p, "e5d6").is_err());

    // Control: without the rook the same en-passant capture is legal.
    let p2 = pos("k7/8/8/3pP3/8/8/8/4K3 w - d6 0 1");
    assert!(p2.legal_moves().contains(ep));
    assert!(p2.is_legal(ep));
}

#[test]
fn promotion_all_pieces_quiet_and_capture() {
    let p = pos("1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1");
    let moves = p.legal_moves();
    // a7 pawn: 4 quiet promotions on a8 + 4 capture promotions on b8 = 8 moves.
    let mut promos = 0usize;
    for &mv in moves.as_slice() {
        if mv.from() == 48 {
            assert!(mv.is_promotion());
            promos += 1;
        }
    }
    assert_eq!(promos, 8);

    let q = Move::from_token(&p, "a7a8q").unwrap();
    assert_eq!(q, Move::promotion(48, 56, PROMO_Q));
    assert_eq!(q.flags(), FLAG_PROMOTION);
    assert_eq!(q.promo(), PROMO_Q);
    assert_eq!(q.promo_kind(), QUEEN);
    assert_eq!(q.from(), 48);
    assert_eq!(q.to(), 56);
    assert!(!p.is_capture(q));
    let mut after = p;
    after.make_move(q);
    assert_eq!(after.board[56], QUEEN);
    assert_eq!(after.board[48], EMPTY);
    assert_eq!(after.halfmove, 0);
    // b8 still holds the black knight, so it appears between Qa8 and Ke8.
    assert_eq!(after.to_string(), "Qn2k3/8/8/8/8/8/8/4K3 b - - 0 1");

    let cq = Move::from_token(&p, "a7b8q").unwrap();
    assert!(cq.is_promotion());
    assert!(p.is_capture(cq));
    let mut after = p;
    after.make_move(cq);
    assert_eq!(after.board[57], QUEEN);
    assert_eq!(after.board[56], EMPTY);
    assert_eq!(after.halfmove, 0);
    assert_eq!(after.to_string(), "1Q2k3/8/8/8/8/8/8/4K3 b - - 0 1");

    for (tok, kind, ch, dest) in [
        ("a7a8n", KNIGHT, 'N', 56u8),
        ("a7a8b", BISHOP, 'B', 56),
        ("a7a8r", ROOK, 'R', 56),
        ("a7a8q", QUEEN, 'Q', 56),
        ("a7b8n", KNIGHT, 'N', 57),
        ("a7b8b", BISHOP, 'B', 57),
        ("a7b8r", ROOK, 'R', 57),
        ("a7b8q", QUEEN, 'Q', 57),
    ] {
        let m = Move::from_token(&p, tok).unwrap();
        assert_eq!(m.promo_kind(), kind, "{tok}");
        let mut b = p;
        b.make_move(m);
        assert_eq!(b.board[dest as usize], state_of(WHITE, kind), "{tok}");
        assert_eq!(piece_letter(b.board[dest as usize]) as char, ch);
    }

    // Black promotion uses lowercase short token letters.
    let bp = pos("4k3/8/8/8/8/8/p7/4K3 b - - 0 1");
    let bm = Move::from_token(&bp, "pa1=q").unwrap();
    assert_eq!(bm, Move::promotion(8, 0, PROMO_Q));
    assert_eq!(bm.short_token(&bp), "pa1=q");
    assert_eq!(bm.long_token(), "a2a1q");
    let mut bafter = bp;
    bafter.make_move(bm);
    assert_eq!(bafter.board[0], black_piece(QUEEN));
    assert_eq!(bafter.halfmove, 0);
    assert_eq!(bafter.fullmove, 2);
    assert_eq!(bafter.to_string(), "4k3/8/8/8/8/8/8/q3K3 w - - 0 2");
    assert!(bafter.in_check());
}

#[test]
fn fifty_move_flag_simplified() {
    let p = pos("4k3/8/8/8/8/8/8/4K3 w - - 99 50");
    assert!(!p.is_fifty_move_draw());
    let mut q = p;
    q.make_move(Move::from_token(&p, "e1e2").unwrap());
    assert_eq!(q.halfmove, 100);
    assert!(q.is_fifty_move_draw());

    // Pawn move resets.
    let p = pos("4k3/8/8/8/8/8/4P3/4K3 w - - 99 50");
    let mut q = p;
    q.make_move(Move::from_token(&p, "e2e4").unwrap());
    assert_eq!(q.halfmove, 0);
    assert!(!q.is_fifty_move_draw());

    // The u8 counter saturates at 255.
    let s = pos("4k3/8/8/8/8/8/8/4K3 w - - 255 50");
    assert_eq!(s.halfmove, 255);
    assert!(s.is_fifty_move_draw());
}

#[test]
fn pinned_pieces_do_not_generate_moves() {
    // Knight e2 pinned on the e-file by rook e8.
    let p = pos("4r2k/8/8/8/8/8/4N3/4K3 w - - 0 1");
    let pseudo = p.pseudo_legal_moves();
    let legal = p.legal_moves();
    let knight_move = Move::quiet(12, 18); // e2-c3
    assert!(pseudo.contains(knight_move));
    assert!(!legal.contains(knight_move));
    assert!(!p.is_legal(knight_move));
    for &m in legal.as_slice() {
        assert_ne!(m.from(), 12, "pinned knight must not move");
    }
}

#[test]
fn fen_round_trips_for_reference_positions() {
    let fens = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
        "rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2",
        "4k3/8/8/8/8/8/8/4K3 b - - 12 34",
    ];
    for fen in fens {
        let p = pos(fen);
        assert_eq!(p.to_string(), fen, "emit mismatch for {fen}");
        let p2: Position = fen.parse().expect("FromStr");
        assert_eq!(p, p2);
        assert_eq!(Position::from_fen(&p.to_string()).unwrap(), p);
    }
}

#[test]
fn fen_errors_are_reported() {
    assert_eq!(Position::from_fen("").unwrap_err(), FenError::MissingField);
    assert_eq!(
        Position::from_fen("8/8/8/8/8/8/8/8 w KQ - 0 1 extra").unwrap_err(),
        FenError::ExtraField
    );
    assert_eq!(
        Position::from_fen("8/8/8/8/8/8/8/8 w KQ - 0").unwrap_err(),
        FenError::MissingField
    );
    // Kings required: exactly one per colour.
    assert_eq!(
        Position::from_fen("8/8/8/8/8/8/8/8 w - - 0 1").unwrap_err(),
        FenError::BadKingCount
    );
    assert_eq!(
        Position::from_fen("4k3/8/8/8/8/8/8/4K2K w - - 0 1").unwrap_err(),
        FenError::BadKingCount
    );
    assert_eq!(
        Position::from_fen("4k3/8/8/8/8/8/8/8 w - - 0 1").unwrap_err(),
        FenError::BadKingCount
    );
    // Placement.
    for bad in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP w KQkq - 0 1",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNRR w KQkq - 0 1",
        "rnbqkbnr/pppppppp/9/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNX w KQkq - 0 1",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR/8 w KQkq - 0 1",
    ] {
        assert_eq!(
            Position::from_fen(bad).unwrap_err(),
            FenError::BadPlacement,
            "{bad}"
        );
    }
    // Side / castling / ep / numbers.
    assert_eq!(
        Position::from_fen("4k3/8/8/8/8/8/8/4K3 x - - 0 1").unwrap_err(),
        FenError::BadSide
    );
    assert_eq!(
        Position::from_fen("4k3/8/8/8/8/8/8/4K3 w KQx - 0 1").unwrap_err(),
        FenError::BadCastling
    );
    assert_eq!(
        Position::from_fen("4k3/8/8/8/8/8/8/4K3 w - e9 0 1").unwrap_err(),
        FenError::BadEpSquare
    );
    assert_eq!(
        Position::from_fen("4k3/8/8/8/8/8/8/4K3 w - - x 1").unwrap_err(),
        FenError::BadNumber
    );
    assert_eq!(
        Position::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 256 1").unwrap_err(),
        FenError::BadNumber
    );
    assert_eq!(
        Position::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 0").unwrap_err(),
        FenError::BadNumber
    );
    assert_eq!(
        Position::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 65536").unwrap_err(),
        FenError::BadNumber
    );
    assert!(!FenError::BadPlacement.to_string().is_empty());
}

#[test]
fn fen_castling_order_is_canonical() {
    let p = pos("r3k2r/8/8/8/8/8/8/R3K2R w qkQK - 0 1");
    assert_eq!(p.castling, CASTLE_ALL);
    assert_eq!(p.to_string(), "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    let p = pos("r3k2r/8/8/8/8/8/8/R3K2R w Qk - 0 1");
    assert_eq!(p.castling, CASTLE_WQ | CASTLE_BK);
    assert_eq!(p.to_string(), "r3k2r/8/8/8/8/8/8/R3K2R w Qk - 0 1");
}

#[test]
fn illegal_move_basics() {
    let start = Position::startpos();
    assert!(!start.is_legal(Move::quiet(0, 0)));
    assert!(!start.is_legal(Move::quiet(0, 8))); // rook blocked by own pawn
    assert!(!start.is_legal(Move::quiet(63, 28)));
    assert!(!start.is_legal(Move::quiet(12, 28))); // missing DOUBLE_PUSH flag
    assert!(start.is_legal(Move::double_push(12, 28)));
    assert!(!start.is_legal(Move::capture(12, 28)));
    assert!(!start.is_legal(Move::quiet(12, 30)));
    assert!(!start.is_legal(Move::quiet(48, 40))); // opponent piece

    // Empty placeholder position has no moves and is not in check.
    let e = Position::empty();
    assert_eq!(e.status(), Status::Stalemate);
    assert!(!e.in_check());
    assert_eq!(e.legal_moves().len(), 0);
    assert_eq!(e.pseudo_legal_moves().len(), 0);
}
