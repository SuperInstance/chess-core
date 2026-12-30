//! Fixed-shape tensor view: layout, byte size, plane semantics, digest.

use chess_core::*;

fn pos(fen: &str) -> Position {
    Position::from_fen(fen).unwrap_or_else(|e| panic!("fen {fen}: {e}"))
}

fn plane_sum(t: &TensorView, plane: usize) -> i32 {
    t.plane(plane)
        .expect("valid plane")
        .iter()
        .map(|&v| v as i32)
        .sum()
}

#[test]
fn tensor_constants_and_size() {
    assert_eq!(TENSOR_SQUARES, 64);
    assert_eq!(TENSOR_PLANES, 20);
    assert_eq!(TENSOR_BYTES, 1280);
    assert_eq!(TENSOR_LEN, 1280);
    assert_eq!(core::mem::size_of::<TensorView>(), TENSOR_BYTES);
    assert_eq!(TENSOR_BYTES, core::mem::size_of::<[i8; TENSOR_LEN]>());
    assert_eq!(PLANE_STATE_BASE, 0);
    assert_eq!(PLANE_SIDE, 13);
    assert_eq!(PLANE_CASTLE_WK, 14);
    assert_eq!(PLANE_CASTLE_WQ, 15);
    assert_eq!(PLANE_CASTLE_BK, 16);
    assert_eq!(PLANE_CASTLE_BQ, 17);
    assert_eq!(PLANE_EP, 18);
    assert_eq!(PLANE_CLOCK, 19);
    assert_eq!(CLOCK_MAX, 100);
    // 20 planes x 64 squares of i8 = 1280 bytes.
    assert_eq!(TENSOR_PLANES * TENSOR_SQUARES, 1280);
}

#[test]
fn startpos_tensor_layout() {
    let p = Position::startpos();
    let t = TensorView::from_position(&p);
    // Plane counts match the matrix-sim initial-position state counts.
    let expected = [32, 8, 2, 2, 2, 1, 1, 8, 2, 2, 2, 1, 1];
    let mut total = 0i32;
    for (st, &n) in expected.iter().enumerate() {
        assert_eq!(plane_sum(&t, st), n, "state plane {st}");
        total += n;
    }
    assert_eq!(total, 64);

    // Every square is one-hot across planes 0..=12.
    for (sq, &board_state) in p.board.iter().enumerate() {
        let ones: i32 = (0..13).map(|pl| t.get(pl, sq).unwrap() as i32).sum();
        assert_eq!(ones, 1, "square {sq}");
        let st = board_state as usize;
        assert_eq!(t.get(st, sq), Some(1));
    }

    // Side to move: +1 (White) on every square.
    assert_eq!(plane_sum(&t, PLANE_SIDE), 64);
    assert!(t.plane(PLANE_SIDE).unwrap().iter().all(|&v| v == 1));

    // All four castling rights set -> four planes of 64 ones.
    for pl in [
        PLANE_CASTLE_WK,
        PLANE_CASTLE_WQ,
        PLANE_CASTLE_BK,
        PLANE_CASTLE_BQ,
    ] {
        assert_eq!(plane_sum(&t, pl), 64, "plane {pl}");
        assert!(t.plane(pl).unwrap().iter().all(|&v| v == 1));
    }

    // No en-passant target, halfmove clock 0.
    assert_eq!(plane_sum(&t, PLANE_EP), 0);
    assert_eq!(plane_sum(&t, PLANE_CLOCK), 0);
    assert!(t.plane(PLANE_CLOCK).unwrap().iter().all(|&v| v == 0));

    // Spot-check squares: e1 white king (plane 6), e2 white pawn (plane 1), e8 black king (12).
    assert_eq!(t.get(6, 4), Some(1));
    assert_eq!(t.get(1, 12), Some(1));
    assert_eq!(t.get(12, 60), Some(1));
    assert_eq!(t.get(0, 28), Some(1)); // e4 empty
    assert_eq!(t.get(1, 28), Some(0));

    // Accessors bound-check.
    assert_eq!(t.plane(0).unwrap().len(), 64);
    assert_eq!(t.plane(20), None);
    assert_eq!(t.get(4, 0), Some(1)); // a1 white rook
    assert_eq!(t.get(0, 0), Some(0));
    assert_eq!(t.get(20, 0), None);
    assert_eq!(t.get(0, 64), None);
    assert_eq!(TensorView::default(), TensorView::zero());
}

#[test]
fn tensor_tracks_moves_side_ep_castling_clock() {
    // 1. e4: White pawn e2 -> e4, ep target e3, Black to move.
    let mut p = Position::startpos();
    let e4 = Move::from_token(&p, "e2e4").unwrap();
    p.make_move(e4);
    let t = TensorView::from_position(&p);
    assert_eq!(t.get(1, 28), Some(1)); // white pawn e4
    assert_eq!(t.get(0, 12), Some(1)); // e2 empty
    assert_eq!(t.get(1, 12), Some(0));
    assert_eq!(plane_sum(&t, PLANE_SIDE), -64);
    assert!(t.plane(PLANE_SIDE).unwrap().iter().all(|&v| v == -1));
    // ep plane: exactly one hot square, e3 = 20.
    assert_eq!(plane_sum(&t, PLANE_EP), 1);
    assert_eq!(t.get(PLANE_EP, 20), Some(1));
    assert_eq!(t.get(PLANE_EP, 44), Some(0));
    // castling rights unchanged
    for pl in [
        PLANE_CASTLE_WK,
        PLANE_CASTLE_WQ,
        PLANE_CASTLE_BK,
        PLANE_CASTLE_BQ,
    ] {
        assert_eq!(plane_sum(&t, pl), 64);
    }
    // clock plane 0
    assert_eq!(plane_sum(&t, PLANE_CLOCK), 0);

    // 1... e5: ep target e6 = 44, White to move, castling still full.
    p.make_move(Move::from_token(&p, "e7e5").unwrap());
    let t = TensorView::from_position(&p);
    assert_eq!(plane_sum(&t, PLANE_SIDE), 64);
    assert_eq!(plane_sum(&t, PLANE_EP), 1);
    assert_eq!(t.get(PLANE_EP, 44), Some(1));
    assert_eq!(t.get(PLANE_EP, 20), Some(0));

    // 2. Nf3: quiet knight move -> ep cleared, clock = 1.
    p.make_move(Move::from_token(&p, "g1f3").unwrap());
    let t = TensorView::from_position(&p);
    assert_eq!(plane_sum(&t, PLANE_SIDE), -64);
    assert_eq!(plane_sum(&t, PLANE_EP), 0);
    assert_eq!(plane_sum(&t, PLANE_CLOCK), 64);
    assert!(t.plane(PLANE_CLOCK).unwrap().iter().all(|&v| v == 1));
    assert_eq!(t.get(2, 21), Some(1)); // white knight f3
    assert_eq!(t.get(0, 6), Some(1)); // g1 empty
}

#[test]
fn tensor_castling_right_planes() {
    let mut p = pos("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    let t0 = TensorView::from_position(&p);
    for pl in [
        PLANE_CASTLE_WK,
        PLANE_CASTLE_WQ,
        PLANE_CASTLE_BK,
        PLANE_CASTLE_BQ,
    ] {
        assert_eq!(plane_sum(&t0, pl), 64);
    }
    p.make_move(Move::from_token(&p, "a1a3").unwrap()); // clears WQ
    let t1 = TensorView::from_position(&p);
    assert_eq!(plane_sum(&t1, PLANE_CASTLE_WK), 64);
    assert_eq!(plane_sum(&t1, PLANE_CASTLE_WQ), 0);
    assert_eq!(plane_sum(&t1, PLANE_CASTLE_BK), 64);
    assert_eq!(plane_sum(&t1, PLANE_CASTLE_BQ), 64);
    p.make_move(Move::from_token(&p, "h8h7").unwrap()); // clears BK
    let t2 = TensorView::from_position(&p);
    assert_eq!(plane_sum(&t2, PLANE_CASTLE_WK), 64);
    assert_eq!(plane_sum(&t2, PLANE_CASTLE_WQ), 0);
    assert_eq!(plane_sum(&t2, PLANE_CASTLE_BK), 0);
    assert_eq!(plane_sum(&t2, PLANE_CASTLE_BQ), 64);
}

#[test]
fn tensor_ep_plane_and_clock_clamp() {
    let p = pos("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2");
    let t = TensorView::from_position(&p);
    assert_eq!(plane_sum(&t, PLANE_EP), 1);
    assert_eq!(t.get(PLANE_EP, 43), Some(1)); // d6 = 43
    for sq in 0..64usize {
        if sq != 43 {
            assert_eq!(t.get(PLANE_EP, sq), Some(0));
        }
    }

    let p = pos("4k3/8/8/8/8/8/8/4K3 w - - 100 50");
    let t = TensorView::from_position(&p);
    assert_eq!(plane_sum(&t, PLANE_CLOCK), 100 * 64);
    assert!(t.plane(PLANE_CLOCK).unwrap().iter().all(|&v| v == 100));
    let p = pos("4k3/8/8/8/8/8/8/4K3 w - - 255 50");
    let t = TensorView::from_position(&p);
    assert_eq!(plane_sum(&t, PLANE_CLOCK), 100 * 64); // clamped to CLOCK_MAX
    let p = pos("4k3/8/8/8/8/8/8/4K3 b - - 57 3");
    let t = TensorView::from_position(&p);
    assert_eq!(plane_sum(&t, PLANE_CLOCK), 57 * 64);
    assert_eq!(plane_sum(&t, PLANE_SIDE), -64);
}

#[test]
fn tensor_digest_is_deterministic_and_pinned() {
    let start = Position::startpos();
    let t_start = TensorView::from_position(&start);
    let d_start = t_start.digest();
    assert_eq!(d_start, t_start.digest());
    assert_eq!(d_start, TensorView::from_position(&start).digest());
    assert_eq!(d_start, 0xcb18_7026_3ac3_d995);

    let mut p = start;
    p.make_move(Move::from_token(&p, "e2e4").unwrap());
    p.make_move(Move::from_token(&p, "e7e5").unwrap());
    p.make_move(Move::from_token(&p, "g1f3").unwrap());
    p.make_move(Move::from_token(&p, "b8c6").unwrap());
    p.make_move(Move::from_token(&p, "f1b5").unwrap());
    p.make_move(Move::from_token(&p, "a7a6").unwrap());
    let t_line = TensorView::from_position(&p);
    assert_eq!(t_line.digest(), 0x68a1_e876_9abf_ba61);
    assert_ne!(d_start, t_line.digest());

    // Encoding a tensor into a fresh view is byte-identical.
    let mut copy = TensorView::zero();
    copy.data.copy_from_slice(&t_line.data);
    assert_eq!(copy, t_line);
    assert_eq!(copy.digest(), t_line.digest());

    let dbg = format!("{:?}", t_line);
    assert!(dbg.starts_with("TensorView(1280 bytes, digest="), "{dbg}");
}

#[test]
fn state_bitboards_agree_with_tensor() {
    let p = pos("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    let t = TensorView::from_position(&p);
    let bb = p.state_bitboards();
    assert_eq!(bb.len(), 13);
    assert_eq!(core::mem::size_of::<[u64; 13]>(), 104);
    for (st, &word) in bb.iter().enumerate() {
        for sq in 0..64usize {
            let bit = ((word >> sq) & 1) as i8;
            assert_eq!(bit, t.get(st, sq).unwrap(), "state {st} sq {sq}");
        }
    }
}
