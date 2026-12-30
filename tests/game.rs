//! Game record: move history, token play, PGN-ish export, results, limits.

use chess_core::*;

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

#[test]
fn game_record_pgnish_export() {
    let mut g = Game::new();
    assert!(g.is_empty());
    assert_eq!(g.len(), 0);
    assert_eq!(g.status(), Status::Ongoing);
    assert_eq!(g.result(), "*");
    assert_eq!(*g.start_position(), Position::startpos());

    for tok in ["Pe4", "pe5", "Nf3", "nc6"] {
        let mv = g.play_token(tok).unwrap_or_else(|e| panic!("{tok}: {e}"));
        assert!(!g.is_empty());
        assert!(g.moves().contains(&mv));
    }
    assert_eq!(g.len(), 4);
    assert_eq!(
        g.moves(),
        &[
            Move::double_push(12, 28),
            Move::double_push(52, 36),
            Move::quiet(6, 21),
            Move::quiet(57, 42),
        ]
    );
    let expected = "[Event \"chess-core\"]
[Site \"local\"]
[Date \"????.??.??\"]
[Round \"-\"]
[White \"?\"]
[Black \"?\"]
[Result \"*\"]

1. Pe4 pe5 2. Nf3 nc6 *";
    assert_eq!(format!("{g}"), expected);
    assert_eq!(
        g.position().to_string(),
        "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3"
    );
    // position_at replays the stored moves.
    assert_eq!(g.position_at(0).unwrap(), Position::startpos());
    assert_eq!(g.position_at(4).unwrap(), *g.position());
    assert_eq!(
        g.position_at(2).unwrap().to_string(),
        "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2"
    );
    assert_eq!(g.position_at(5), None);
}

#[test]
fn game_from_custom_fen_and_black_to_move_numbering() {
    let mut g =
        Game::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").unwrap();
    let mv = g.play_token("pe5").unwrap();
    assert_eq!(mv, Move::double_push(52, 36));
    let text = format!("{g}");
    assert!(text.contains("[Result \"*\"]"));
    assert!(text.contains("[SetUp \"1\"]"));
    assert!(text.contains("[FEN \"rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1\"]"));
    assert!(text.ends_with("\n\n1... pe5 *"), "{text}");

    // Kiwipete: castling token, then Black to move in move 2.
    let mut k = Game::from_fen(KIWIPETE).unwrap();
    let castle = k.play_token("O-O").unwrap();
    assert_eq!(castle, Move::quiet(4, 6));
    let text = format!("{k}");
    assert!(text.contains(
        "[FEN \"r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1\"]"
    ));
    assert!(text.ends_with("\n\n1. O-O *"), "{text}");
    k.play_token("b4c3").unwrap(); // black pawn b4 captures c3 knight
    let text = format!("{k}");
    // Pawn captures are written with the explicit pawn letter and destination only.
    assert!(text.ends_with("\n\n1. O-O pc3 *"), "{text}");
}

#[test]
fn game_result_checkmate_scholars() {
    let mut g = Game::new();
    for tok in ["Pe4", "pe5", "Bc4", "nc6", "Qh5", "nf6", "Qf7"] {
        g.play_token(tok).unwrap_or_else(|e| panic!("{tok}: {e}"));
    }
    assert_eq!(g.status(), Status::Checkmate);
    assert_eq!(g.result(), "1-0");
    let text = format!("{g}");
    assert!(text.contains("[Result \"1-0\"]"));
    assert!(
        text.ends_with("\n\n1. Pe4 pe5 2. Bc4 nc6 3. Qh5 nf6 4. Qf7 1-0"),
        "{text}"
    );
}

#[test]
fn game_result_checkmate_fools() {
    let mut g = Game::new();
    for tok in ["f2f3", "e7e5", "g2g4", "d8h4"] {
        g.play_token(tok).unwrap_or_else(|e| panic!("{tok}: {e}"));
    }
    assert_eq!(g.status(), Status::Checkmate);
    assert_eq!(g.result(), "0-1");
    let text = format!("{g}");
    assert!(text.contains("[Result \"0-1\"]"));
    assert!(text.ends_with("\n\n1. Pf3 pe5 2. Pg4 qh4 0-1"), "{text}");
}

#[test]
fn game_result_stalemate() {
    let g = Game::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert_eq!(g.status(), Status::Stalemate);
    assert_eq!(g.result(), "1/2-1/2");
    let text = format!("{g}");
    assert!(text.contains("[Result \"1/2-1/2\"]"));
    assert!(text.ends_with("\n\n1/2-1/2"), "{text}");
}

#[test]
fn game_rejects_illegal_moves_and_tokens() {
    let mut g = Game::new();
    assert_eq!(g.play(Move::quiet(12, 28)), Err(GameError::IllegalMove));
    assert_eq!(g.play(Move::quiet(0, 0)), Err(GameError::IllegalMove));
    assert_eq!(
        g.play_token("Pe5"),
        Err(GameError::Token(TokenError::Illegal))
    );
    assert_eq!(
        g.play_token("Zz"),
        Err(GameError::Token(TokenError::Syntax))
    );
    assert_eq!(g.len(), 0);
    // After a legal move the same token is still checked against the new position.
    g.play_token("Pe4").unwrap();
    assert_eq!(
        g.play_token("Pe4"),
        Err(GameError::Token(TokenError::Illegal))
    );
    // FEN error surfaces directly.
    assert_eq!(Game::from_fen("bad"), Err(FenError::MissingField));
    // Default / from_position constructors agree.
    assert_eq!(Game::default(), Game::new());
    assert_eq!(Game::from_position(Position::startpos()), Game::new());
    // Error / Debug formatting is non-empty.
    for e in [
        GameError::IllegalMove,
        GameError::RecordFull,
        GameError::Fen(FenError::BadSide),
        GameError::Token(TokenError::Ambiguous),
    ] {
        assert!(!e.to_string().is_empty());
    }
    assert!(format!("{:?}", Game::new()).starts_with("Game("));
}

#[test]
fn game_record_fills_at_max_plies() {
    // Knight shuffle returns to the starting position every 4 plies.
    let mut g = Game::new();
    let cycle = ["g1f3", "g8f6", "f3g1", "f6g8"];
    for _ in 0..(MAX_PLIES / 4) {
        for tok in cycle {
            let mv = Move::from_token(g.position(), tok).unwrap();
            g.play(mv).unwrap();
        }
    }
    assert_eq!(g.len(), MAX_PLIES);
    assert_eq!(g.moves().len(), MAX_PLIES);
    assert!(!g.is_empty());
    // The board is back to the start, clocks advanced and saturated.
    assert_eq!(g.position().board, Position::startpos().board);
    assert_eq!(g.position().side, WHITE);
    assert_eq!(g.position().castling, CASTLE_ALL);
    assert_eq!(g.position().halfmove, 255); // u8 saturation
    assert_eq!(g.position().fullmove, 1 + MAX_PLIES as u16 / 2);
    assert!(g.position().is_fifty_move_draw());
    assert_eq!(g.result(), "*");
    // One more move is refused because the fixed record is full.
    assert_eq!(g.play(Move::quiet(6, 21)), Err(GameError::RecordFull));
    let mv = Move::from_token(g.position(), "g1f3").unwrap();
    assert_eq!(g.play(mv), Err(GameError::RecordFull));
    assert_eq!(g.play_token("Nf3"), Err(GameError::RecordFull));
}

#[test]
fn game_position_at_and_sizes() {
    let mut g = Game::new();
    g.play_token("Pe4").unwrap();
    g.play_token("d7d5").unwrap();
    assert_eq!(
        g.position_at(1).unwrap().to_string(),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );
    assert_eq!(
        g.position_at(2).unwrap().to_string(),
        "rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2"
    );
    assert_eq!(g.position_at(3), None);
    assert_eq!(core::mem::size_of::<Game>(), 1170);
    assert_eq!(MAX_PLIES, 512);
}
