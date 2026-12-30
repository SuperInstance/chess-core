# chess-core — RESULTS

All numbers below were measured on the host with this crate's own test
suite. The validation logs referenced as `logs/…` are kept in the source
repository and are not part of the published crate. Nothing was uploaded,
flashed, or executed on hardware.
**Labels:** `[proved]` definitional/exhaustive test · `[measured]` logged on this
host · `[design]` proposal not measured on hardware · `[inferred]` reasoned from
evidence · `[unverified]` not checked here · `[speculation]` guess.

---

## 0. TL;DR

1. **[measured] All four acceptance commands pass.** `cargo test` and
   `cargo test --release`: **68 passed, 0 failed** in both profiles (release
   additionally runs deeper perft; 7.17 s perft binary in `logs/test-release.log`).
   `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --check` clean.
2. **[measured] Perft matches published reference counts** at every tested depth
   for the six standard positions: startpos d1..d6 (119,060,324), Kiwipete d1..d5
   (193,690,690), pos3 d1..d6 (11,030,083), pos4..6 d1..d4. Table in §3.
3. **[proved] Encodings.** 16-bit Move fields/round-trip over all 65,536 bit
   patterns; short + long tokens round-trip for every legal move in 14 reference
   positions and every ply of a 16-ply opening line; disambiguation,
   castling, en passant and promotion forms pinned by tests.
4. **[proved] Layouts pinned at compile time / in tests:** Position 72 B, Move
   2 B, Token 9 B, MoveList 514 B, TensorView 1280 B, Game 1170 B; no 128-bit
   integers in `src/`; `#![no_std]` + `#![forbid(unsafe_code)]`; zero deps.
5. **[measured] MCU compile-only.** Rust rlib (thumbv8m.main-none-eabihf,
   opt-level=s): **13,407 B flash / 0 B static RAM** (full crate, unlinked).
   arduino-cli `arduino:zephyr:unoq:link_mode=static`: hello baseline 28,644 /
   8,024 B; C++ mirror bench **33,068 / 10,072 B** → **+4,424 B flash /
   +2,048 B RAM**. No hardware run: [unverified].

---

## 1. Environment [measured]

- Host: WSL2 Ubuntu 26.04.1 LTS x86_64; rustc/cargo 1.99.1; clippy 0.1.99;
  rustfmt 1.10.0.
- Installed targets include `thumbv8m.main-none-eabihf` (Cortex-M33).
- arduino-cli 1.6.1, core `arduino:zephyr 1.1.0`, FQBN
  `arduino:zephyr:unoq` (link_mode=static), toolchain
  `zephyr:arm-zephyr-eabi 1.0.1` (`arm-zephyr-eabi-size` used by footprint.sh).

## 2. Validation [measured]

Logs written by `bash scripts/validate.sh` (debug) and captured runs:

| command | result | log |
|---|---|---|
| `cargo fmt --check` | clean (exit 0) | `logs/fmt-check.log` |
| `cargo clippy --all-targets -- -D warnings` | clean (exit 0) | `logs/clippy.log` |
| `cargo test` (debug, opt-level 2) | **68 passed, 0 failed** | `logs/test-debug.log` |
| `cargo test --release` (opt-level 3) | **68 passed, 0 failed**, perft binary 7.17 s | `logs/test-release.log` |
| `grep -rnE '(i128|u128|__int128)' src/` | 0 matches (clean) | `logs/no-wide.log` |

Test-file breakdown (same count in both profiles):

| file | tests | covers |
|---|---:|---|
| `tests/core.rs` | 9 | board/startpos layout, state/square/piece helpers, struct sizes, 16-bit Move layout (all 65,536 patterns), FNV-1a vectors, state bitboards |
| `tests/rules.rs` | 19 | 20 startpos moves, is_legal vs legal list, fools/scholars mate, check-not-mate, stalemate, castling (rights, blocked, through check), ep (incl. pinned ep illegal), promotion (all pieces, capture/quiet, black), 50-move flag, pins, FEN round-trip/errors/castling order |
| `tests/tokens.rs` | 12 | short/long basic examples, castling tokens, promotion tokens, file/rank/both disambiguation, black-bishop collision fallback, token traits, grammar errors, all-legal-moves round-trips over 14 FENs + 16-ply opening line |
| `tests/tensor.rs` | 7 | constants/size, startpos plane counts, side/ep/castling/clock tracking, clock clamp, pinned digests, bitboard agreement |
| `tests/game.rs` | 8 | PGN-ish export, custom FEN + black-to-move numbering, checkmate/stalemate results, illegal move/token errors, 512-ply record fill + RecordFull, position_at, size |
| `tests/perft.rs` | 8 | six reference families + depth-0 + deep release-only test |
| `tests/hygiene.rs` | 5 | no 128-bit in src, no unsafe/no_std/no alloc, zero-dependency Cargo.toml/Cargo.lock, deliverables present, compile-only sketch hygiene |

Note: debug `perft_deep_release_only` returns immediately; release runs it.

## 3. Perft verification [measured]

`perft(pos, depth)` = leaf nodes over legal moves, bulk count at depth 1.
Reference counts are the widely published values for the six standard Chess
Programming Wiki perft positions. `D` = also asserted in debug `cargo test`;
`R` = asserted in `cargo test --release`. Every row matched.

| position | FEN | depth | expected | observed | match | profile |
|---|---|---:|---:|---:|---|---|
| startpos | `rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1` | 1 | 20 | 20 | yes | D, R |
| startpos | same | 2 | 400 | 400 | yes | D, R |
| startpos | same | 3 | 8,902 | 8,902 | yes | D, R |
| startpos | same | 4 | 197,281 | 197,281 | yes | D, R |
| startpos | same | 5 | 4,865,609 | 4,865,609 | yes | R |
| startpos | same | 6 | 119,060,324 | 119,060,324 | yes | R (deep) |
| Kiwipete | `r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1` | 1 | 48 | 48 | yes | D, R |
| Kiwipete | same | 2 | 2,039 | 2,039 | yes | D, R |
| Kiwipete | same | 3 | 97,862 | 97,862 | yes | D, R |
| Kiwipete | same | 4 | 4,085,603 | 4,085,603 | yes | R |
| Kiwipete | same | 5 | 193,690,690 | 193,690,690 | yes | R (deep) |
| pos3 | `8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1` | 1 | 14 | 14 | yes | D, R |
| pos3 | same | 2 | 191 | 191 | yes | D, R |
| pos3 | same | 3 | 2,812 | 2,812 | yes | D, R |
| pos3 | same | 4 | 43,238 | 43,238 | yes | D, R |
| pos3 | same | 5 | 674,624 | 674,624 | yes | R |
| pos3 | same | 6 | 11,030,083 | 11,030,083 | yes | R (deep) |
| pos4 | `r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1` | 1 | 6 | 6 | yes | D, R |
| pos4 | same | 2 | 264 | 264 | yes | D, R |
| pos4 | same | 3 | 9,467 | 9,467 | yes | D, R |
| pos4 | same | 4 | 422,333 | 422,333 | yes | R |
| pos5 | `rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8` | 1 | 44 | 44 | yes | D, R |
| pos5 | same | 2 | 1,486 | 1,486 | yes | D, R |
| pos5 | same | 3 | 62,379 | 62,379 | yes | D, R |
| pos5 | same | 4 | 2,103,487 | 2,103,487 | yes | R |
| pos6 | `r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10` | 1 | 46 | 46 | yes | D, R |
| pos6 | same | 2 | 2,079 | 2,079 | yes | D, R |
| pos6 | same | 3 | 89,890 | 89,890 | yes | D, R |
| pos6 | same | 4 | 3,894,594 | 3,894,594 | yes | R |

- 29 of 29 rows matched (6 families; 14 additionally in debug).
- Release perft suite total wall time **7.17 s** for all rows including deep
  (`logs/test-release.log`; 8.55 s with `--nocapture` in an earlier run);
  debug perft suite **0.01 s** for depths up to startpos d4 / Kiwipete d3.
- No deeper depths were attempted (e.g. Kiwipete d6, startpos d7).

## 4. Encoding verification [proved]

- **16-bit Move**: bit fields from=0..=5, to=6..=11, promo=12..=13,
  flags=14..=15; `Move::new(63,63,3,3).bits() == 0xFFFF`; every value 0..=65535
  decodes to its fields and packs back identically (test `core::move_bitfield_layout`).
  Flags: QUIET=0, CAPTURE=1, DOUBLE_PUSH=2, PROMOTION=3; promo codes N=0,B=1,R=2,Q=3.
- **Token round-trip**: for every legal move in 14 reference positions (startpos,
  Kiwipete, pos3..6, castling-rights, ep, quiet/capture promotion, both colours,
  disambiguation positions) and at all 17 positions of the opening line
  `e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 g8f6 e1g1 f8e7 f1e1 b7b5 a4b3 d7d6 c2c3 e8g8`,
  `short_token` → `from_token` == original Move and `long_token` → `from_token`
  == original Move. Short tokens are 1..=7 ASCII bytes; long tokens 4 or 5.
- **Pinned examples** (observed):
  - startpos: `Pe4`↔e2e4, `Pd4`↔d2d4, `Nf3`↔g1f3, `Nc3`↔b1c3, `Pa4`↔a2a4,
    `Ph3`↔h2h3; flags for e2e4 = DOUBLE_PUSH.
  - after 1.e4: `pe5`↔e7e5, `nf6`↔g8f6, `pd5`↔d7d5.
  - castling: e1g1→`O-O`/`e1g1`; e1c1→`O-O-O`/`e1c1`; e8g8→`O-O`/`e8g8`;
    e8c8→`O-O-O`/`e8c8`; also decodes `Kg1`, `Kc1`, `kg8`, `kc8`.
  - promotion: a7a8q→`Pa8=Q`; a7a8n→`Pa8=N`; a7b8q→`Pb8=Q`; a7b8r→`Pb8=R`;
    black a2a1q→`pa1=q`; long forms `a7a8q`, `a2a1q`, etc.
  - disambiguation: two knights b1/f3→d2: `Nbd2`, `Nfd2`; rooks a1/a3→a2:
    `R1a2`, `R3a2`; three knights b1/f1/b3→d2: `Nb1d2`, `Nf1d2`, `Nb3d2`;
    black bishops b1/b3→c2: `bb1c2`, `bb3c2` (fallback avoids `b1c2`, which is
    the long token for the same b1 move).
  - errors: `Nd2` with two knights→`Ambiguous`; `nf3`/`pe4` with White to
    move→`Illegal`; `Nf4`, `e2e5`, `O-O` (no rights)→`Illegal`; `Pa8`,
    `a7a8` (missing promo)→`Illegal`; `Pa8=q`, `a7a8Q`, `Nf3=`, `Zf3`,
    `Nabf3`, `e2e4 `→`Syntax`.

## 5. Tensors [proved / measured]

- Layout: 20 planes x 64 i8, plane-major, square = rank*8+file (a1=0..h8=63):
  0=empty, 1..=6 White P..K, 7..=12 Black P..K one-hot; 13 side (+1 White /
  -1 Black); 14..=17 castling WK/WQ/BK/BQ (1/0); 18 ep target (one hot square);
  19 halfmove clock clamped to 0..=100. Size **1,280 bytes**.
- Startpos plane sums (planes 0..=12): `[32, 8, 2, 2, 2, 1, 1, 8, 2, 2, 2, 1, 1]`;
  side plane sum 64 (+1); castling planes each sum 64; ep and clock planes 0.
- After 1.e4: side plane sum -64; ep plane 1 at e3=20; castling unchanged; clock 0.
- After 1.e4 e5: ep plane 1 at e6=44; side +64. After 2.Nf3: ep plane 0; clock
  plane all 1; knight f3 plane 2 =1, g1 empty plane 0 =1.
- Castling rights: a1a3 clears only WQ; h8h7 clears BK as well.
- Clock clamp: FEN halfmove 100 → plane 19 = 100; halfmove 255 → plane 19 = 100;
  halfmove 57 → plane 19 = 57.
- Pinned FNV-1a 64 digests over the 1280 bytes: startpos
  `0xcb1870263ac3d995`; after 1.e4 e5 2.Nf3 Nc6 3.Bb5 a6 `0x68a1e8769abfba61`.
- Bit-packed companion: 13 x u64 = 104 B; agrees with all 13x64 dense entries on
  Kiwipete. Startpos words: empty `0x0000_FFFF_FFFF_0000`, White pawns
  `0x0000_0000_0000_FF00`, White knights `0x42`, Black pawns
  `0x00FF_0000_0000_0000`.

## 6. FEN and game record (observed)

- Round-trip exact (parse → emit == input, and parse(emit(p)) == p) for startpos,
  Kiwipete, pos3..6, ep FEN, clock FEN, castling-rights FENs; castling input
  `qkQK` emits canonical `KQkq`.
- Mate FENs pinned: fools mate
  `rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3`;
  scholar's mate
  `r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 4`.
- En passant after 1.e4 d5 2.exd6 (ep position):
  `rnbqkbnr/ppp1pppp/3P4/8/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2`.
- Game record (4 plies played by token `Pe4 pe5 Nf3 nc6`) emits exactly:
  `[Event "chess-core"]` … `[Result "*"]`, blank line, `1. Pe4 pe5 2. Nf3 nc6 *`.
  Custom FEN adds `[SetUp "1"]` and `[FEN "..."]`; black-to-move start emits
  `1... pe5 *`. Checkmate results: scholars `4. Qf7 1-0`, fools
  `2. Pg4 qh4 0-1`; stalemate start `1/2-1/2`.
- Record capacity: 512 plies of knight shuffling fills the record; the 513th
  play returns `GameError::RecordFull`; halfmove saturates at 255, fullmove
  becomes 257, board returns to startpos, is_fifty_move_draw() true.

## 7. MCU compile-only numbers [measured]

No upload/flash/adb was attempted.

**Rust crate for Cortex-M33** (`scripts/footprint.sh`, target
`thumbv8m.main-none-eabihf`, `profile.release.opt-level="s"`, rlib → `ar x` →
`arm-zephyr-eabi-size`; two CGU objects summed):

| region | bytes |
|---|---:|
| .text | 11,512 |
| .rodata | 1,215 |
| .ARM.exidx | 680 |
| **flash (read-only total)** | **13,407** |
| .data + .bss | 0 |
| **static RAM** | **0** |

This is the full crate unlinked (all public functions incl. Debug/Display, FEN,
Game record, token, tensor, perft; no linker GC/LTO). It is 0.6% of the 2 MB
board flash. Caller-provided memory: Position 72 B, MoveList 514 B, TensorView
1,280 B, Game 1,170 B; recursion in perft adds a MoveList per level. No static
RAM is allocated by the library itself.

**C++ mirror sketch** (`sketches/chess_core_bench/`, `scripts/mcu_compile.sh`,
`arduino-cli compile -b arduino:zephyr:unoq:link_mode=static`):

| binary | flash | RAM (global variables) |
|---|---:|---:|
| hello baseline | 28,644 B (3%) | 8,024 B (3%) |
| chess_core_bench | **33,068 B (4%)** | **10,072 B (3%)** |
| **delta (workload)** | **+4,424 B** | **+2,048 B** |

- Budget target from DESIGN.md: +<= 4 KiB flash / +<= 2 KiB RAM [design].
  RAM delta **+2,048 B** is exactly at the 2 KiB target. Flash delta
  **+4,424 B** is **328 B over** the 4 KiB target for this full mirror
  (rules + perft + tokens + tensor + 16-ply line). A minimal move-validation-only
  sketch was not measured.
- The static workspace in the sketch is deliberately caller-owned
  (Position + MoveList + TensorView ≈ 1,866 B); the linker reports a round
  +2,048 B global-variables delta.
- The C++ mirror is separate code; the Rust rlib is not linked into Zephyr
  (no bare-metal panic shim attempted). The mirror omits FEN and Game record.
- Logs: `logs/footprint.log`, `logs/mcu_compile.log`.

## 8. Determinism

- No clock, RNG, or hash-map iteration order anywhere; all tests deterministic.
- Tensor and state-bitboard digests pinned above; `Game` record replayed by
  stored moves; FEN round-trip exact.
- Two consecutive full runs of the validation suite produced identical test
  results and identical footprint/compile numbers.

## 9. Reproduction

```bash
cd chess-core
bash scripts/validate.sh                       # fmt, clippy, test debug+release, no-wide grep
cargo test --release --test perft -- --nocapture   # perft table
bash scripts/footprint.sh                      # Cortex-M33 rlib section sizes
bash scripts/mcu_compile.sh                    # arduino-cli unoq static compile (hello + bench)
```

## 10. Honest boundaries / unverified

- **[unverified]** No execution on the STM32U585 or UNO Q MPU; compile-only.
  Runtime bit-identity of the C++ mirror vs the Rust crate is not checked here
  (the mirror has not even been run on the host).
- **[unverified]** No linked Rust-on-MCU binary; rlib section sizes are
  per-object without linker GC/LTO and include unused-but-public API.
- **[design]** Budget target (+<=4 KiB flash/+<=2 KiB RAM) is a design target;
  the measured full-mirror flash delta exceeds it by 328 B and RAM is at the
  limit.
- **[unverified]** Physical memory headroom beyond the reported sections
  (stack depth under perft recursion, Zephyr heap, MPU<->MCU RPC path).
- **[design]** 50-move rule is a halfmove>=100 flag; threefold repetition,
  insufficient material, and automatic draw adjudication are not implemented.
- **[design]** FEN validation is structural; unreachable positions are accepted.
- **[measured]** FNV-1a 64 is non-cryptographic; PLATO room commitments need
  SHA-256 (not in this crate).
- **[unverified]** No performance/latency claim on host or MCU.
