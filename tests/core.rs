//! Core layout, types, move bit-field, hash and bitboard basics.

use chess_core::*;

#[test]
fn startpos_layout_is_correct() {
    let p = Position::startpos();
    assert_eq!(
        p.to_string(),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
    );
    assert_eq!(p.side, WHITE);
    assert_eq!(p.castling, CASTLE_ALL);
    assert_eq!(p.ep, NO_SQUARE);
    assert_eq!(p.halfmove, 0);
    assert_eq!(p.fullmove, 1);
    assert_eq!(p.king, [4, 60]);
    assert_eq!(p.king_square(WHITE), 4);
    assert_eq!(p.king_square(BLACK), 60);
    // a1..h1, a2..h2 and the black mirror
    assert_eq!(p.piece_at(0), ROOK);
    assert_eq!(p.piece_at(1), KNIGHT);
    assert_eq!(p.piece_at(2), BISHOP);
    assert_eq!(p.piece_at(3), QUEEN);
    assert_eq!(p.piece_at(4), KING);
    assert_eq!(p.piece_at(5), BISHOP);
    assert_eq!(p.piece_at(6), KNIGHT);
    assert_eq!(p.piece_at(7), ROOK);
    for sq in 8..16 {
        assert_eq!(p.piece_at(sq), PAWN);
    }
    for sq in 16..48 {
        assert_eq!(p.piece_at(sq), EMPTY);
    }
    for sq in 48..56 {
        assert_eq!(p.piece_at(sq), black_piece(PAWN));
    }
    assert_eq!(p.piece_at(56), black_piece(ROOK));
    assert_eq!(p.piece_at(60), black_piece(KING));
    assert_eq!(p.piece_at(63), black_piece(ROOK));
    assert_eq!(p.piece_at(64), EMPTY);
}

#[test]
fn state_helpers_round_trip() {
    for color in [WHITE, BLACK] {
        for kind in 1..=6u8 {
            let st = state_of(color, kind);
            assert_eq!(color_of_state(st), color);
            assert_eq!(kind_of_state(st), kind);
            assert!(is_piece_state(st));
        }
    }
    assert!(!is_piece_state(EMPTY));
    assert_eq!(kind_of_state(EMPTY), 0);
    // Matrix-sim compatible constants
    assert_eq!(white_piece(PAWN), 1);
    assert_eq!(black_piece(PAWN), 7);
    assert_eq!(black_piece(KING), 12);
}

#[test]
fn square_helpers_and_parsing() {
    assert_eq!(square(0, 0), 0);
    assert_eq!(square(4, 3), 28); // e4
    assert_eq!(square(7, 7), 63); // h8
    assert_eq!(file_of(28), 4);
    assert_eq!(rank_of(28), 3);
    assert_eq!(parse_square("a1"), Some(0));
    assert_eq!(parse_square("e4"), Some(28));
    assert_eq!(parse_square("h8"), Some(63));
    assert_eq!(parse_square("i1"), None);
    assert_eq!(parse_square("a9"), None);
    assert_eq!(parse_square("a0"), None);
    assert_eq!(parse_square("a"), None);
    assert_eq!(parse_square("a1x"), None);
    for sq in 0..64u8 {
        let s = [(b'a' + file_of(sq)) as char, (b'1' + rank_of(sq)) as char]
            .iter()
            .collect::<String>();
        assert_eq!(parse_square(&s), Some(sq));
    }
}

#[test]
fn piece_letters_and_chars() {
    let expected = [
        (1u8, 'P'),
        (2, 'N'),
        (3, 'B'),
        (4, 'R'),
        (5, 'Q'),
        (6, 'K'),
        (7, 'p'),
        (8, 'n'),
        (9, 'b'),
        (10, 'r'),
        (11, 'q'),
        (12, 'k'),
    ];
    for (st, ch) in expected {
        assert_eq!(piece_letter(st) as char, ch);
        assert_eq!(state_from_char(ch as u8), Some(st));
    }
    for &bad in b"xX0 " {
        assert_eq!(state_from_char(bad), None);
    }
}

#[test]
fn pinned_struct_sizes() {
    assert_eq!(core::mem::size_of::<Position>(), 72);
    assert_eq!(core::mem::size_of::<Move>(), 2);
    assert_eq!(core::mem::size_of::<MoveList>(), 514);
    assert_eq!(core::mem::size_of::<Token>(), 9);
    assert_eq!(core::mem::size_of::<TensorView>(), 1280);
    assert_eq!(core::mem::size_of::<Game>(), 1170);
}

#[test]
fn move_bitfield_layout() {
    // from = bits 0..=5, to = 6..=11, promo = 12..=13, flags = 14..=15
    let mv = Move::quiet(12, 28);
    assert_eq!(mv.bits(), 12 | (28 << 6));
    assert_eq!(mv.bits(), 0x070C);
    assert_eq!(mv.flags(), FLAG_QUIET);
    assert_eq!(mv.promo(), 0);

    let cap = Move::capture(36, 43);
    assert_eq!(cap.flags(), FLAG_CAPTURE);
    assert_eq!(cap.bits(), 36 | (43 << 6) | (1 << 14));

    let dbl = Move::double_push(12, 28);
    assert_eq!(dbl.flags(), FLAG_DOUBLE_PUSH);
    assert_eq!(dbl.bits(), 12 | (28 << 6) | (2 << 14));

    for promo in 0..4u8 {
        let pr = Move::promotion(48, 56, promo);
        assert_eq!(pr.flags(), FLAG_PROMOTION);
        assert_eq!(pr.promo(), promo);
        assert_eq!(pr.from(), 48);
        assert_eq!(pr.to(), 56);
        assert!(pr.is_promotion());
    }
    assert_eq!(Move::promotion(48, 56, PROMO_Q).promo_kind(), QUEEN);
    assert_eq!(Move::promotion(48, 56, PROMO_R).promo_kind(), ROOK);
    assert_eq!(Move::promotion(48, 56, PROMO_B).promo_kind(), BISHOP);
    assert_eq!(Move::promotion(48, 56, PROMO_N).promo_kind(), KNIGHT);

    // All 16 bits reachable / no overlapping fields.
    let full = Move::new(63, 63, 3, 3);
    assert_eq!(full.bits(), 0xFFFF);
    assert_eq!(full.from(), 63);
    assert_eq!(full.to(), 63);
    assert_eq!(full.promo(), 3);
    assert_eq!(full.flags(), 3);

    // Round-trip of every field combination (sampled exhaustively over extremes).
    for from in (0..64u8).step_by(7) {
        for to in (0..64u8).step_by(9) {
            let m = Move::new(from, to, (from + to) & 3, ((from ^ to) >> 1) & 3);
            assert_eq!(m.from(), from);
            assert_eq!(m.to(), to);
            assert_eq!(m.promo(), (from + to) & 3);
            assert_eq!(m.flags(), ((from ^ to) >> 1) & 3);
        }
    }

    // Every one of the 65536 bit patterns decodes into its own fields and packs back.
    for bits in 0..=u16::MAX {
        let m = Move::from_bits(bits);
        assert_eq!(m.from(), ((bits & 0x3F) as u8));
        assert_eq!(m.to(), (((bits >> 6) & 0x3F) as u8));
        assert_eq!(m.promo(), (((bits >> 12) & 0x3) as u8));
        assert_eq!(m.flags(), (((bits >> 14) & 0x3) as u8));
        assert_eq!(Move::new(m.from(), m.to(), m.promo(), m.flags()), m);
    }
    assert_eq!(promo_code(KNIGHT), Some(PROMO_N));
    assert_eq!(promo_code(QUEEN), Some(PROMO_Q));
    assert_eq!(promo_code(KING), None);
    assert_eq!(promo_code(PAWN), None);
}

#[test]
fn fnv1a64_reference_vectors() {
    assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
    let split = fnv1a64_update(fnv1a64_update(FNV_OFFSET_BASIS, b"foo"), b"bar");
    assert_eq!(split, fnv1a64(b"foobar"));
    assert_eq!(FNV_PRIME, 1099511628211);
}

#[test]
fn state_bitboards_startpos() {
    let p = Position::startpos();
    let bb = p.state_bitboards();
    let total: u32 = bb.iter().map(|w| w.count_ones()).sum();
    assert_eq!(total, 64);
    // Every square belongs to exactly one state word.
    for sq in 0..64u32 {
        let hits = bb.iter().filter(|w| (*w >> sq) & 1 == 1).count();
        assert_eq!(hits, 1, "square {sq}");
    }
    assert_eq!(bb[EMPTY as usize], 0x0000_FFFF_FFFF_0000u64);
    assert_eq!(bb[PAWN as usize], 0x0000_0000_0000_FF00u64);
    assert_eq!(bb[KNIGHT as usize], 0x0000_0000_0000_0042u64);
    assert_eq!(bb[BISHOP as usize], 0x0000_0000_0000_0024u64);
    assert_eq!(bb[ROOK as usize], 0x0000_0000_0000_0081u64);
    assert_eq!(bb[QUEEN as usize], 0x0000_0000_0000_0008u64);
    assert_eq!(bb[KING as usize], 0x0000_0000_0000_0010u64);
    assert_eq!(bb[black_piece(PAWN) as usize], 0x00FF_0000_0000_0000u64);
    assert_eq!(bb[black_piece(KNIGHT) as usize], 0x4200_0000_0000_0000u64);
    assert_eq!(bb[black_piece(KING) as usize], 0x1000_0000_0000_0000u64);
}

#[test]
fn empty_and_default_positions() {
    let e = Position::empty();
    assert_eq!(e.side, WHITE);
    assert_eq!(e.castling, 0);
    assert_eq!(e.ep, NO_SQUARE);
    assert_eq!(e.king, [NO_SQUARE, NO_SQUARE]);
    assert_eq!(Position::default(), e);
    assert_eq!(e.to_string(), "8/8/8/8/8/8/8/8 w - - 0 1");
    assert!(e.is_white_to_move());
    assert!(Position::startpos().is_white_to_move());
}
