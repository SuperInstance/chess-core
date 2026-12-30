# chess-core

A zero-dependency, #![no_std], #![forbid(unsafe_code)] Rust chess rules core for
both the host and the UNO Q STM32U585 MCU side of chess-plato. No heap, no
unsafe, no wide integers (32/64-bit integers only), no randomness, no clock, no
network. Everything is deterministic: same position/move in, same bytes out.

- **Board**: 64-square mailbox (one byte per square) + state; Position is 72 B.
- **Rules**: full legal move generation (castling, en passant, promotion, pins),
  is_legal filter, check / checkmate / stalemate, simplified 50-move flag.
- **Move encoding**: 16-bit Move = from(6) | to(6) | promo(2) | flags(2).
- **Text tokens**: single-letter speech tokens (Nf3, Pa4, O-O, Pe8=Q, Nbd2) and
  UCI-style long tokens (e2e4, e7e8q).
- **Tensor view**: fixed [i8; 1280] (20 planes x 8x8) feature view, plus a
  bit-packed 13 x u64 (104 B) occupancy companion.
- **FEN / record**: FEN parse + emit, deterministic PGN-ish Game record.
- **Perft**: reference-count verification (see RESULTS.md).

> **Nothing here ran on UNO Q hardware.** Host tests and a compile-only MCU
> check only; no upload/flash. See [What this does NOT prove](#what-this-does-not-prove).

## Quickstart (acceptance)

```sh
cargo add chess-core            # add it to your project
cargo test                       # 68 tests, debug (opt-level 2)
cargo test --release             # 68 tests, release (includes deeper perft)
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The MCU measurement helpers ship with the crate:

```sh
bash scripts/validate.sh     # runs the four commands + the no-128-bit grep
bash scripts/footprint.sh    # Rust rlib sections for thumbv8m.main-none-eabihf
bash scripts/mcu_compile.sh  # arduino-cli compile-only for arduino:zephyr:unoq
```

Perft table with observed counts:
`cargo test --release --test perft -- --nocapture`.

## Board representation — 64-square mailbox [design]

**Choice: mailbox, not bitboards.** Each square is one byte holding one of 13
state codes. Reasons:

1. **Small state.** Position is 72 bytes total (64 board + side + castling +
   en-passant + 2 cached king squares + halfmove u8 + fullmove u16), pinned at
   compile time by `const assert!`. A bitboard set (12 u64 + state, plus attack
   or magic tables for sliding pieces) costs more SRAM and far more flash.
2. **Small code.** Attack detection and move generation scan rays/steps over the
   mailbox; no lookup tables, no magic numbers, no unsafe. That keeps the core
   auditable and MCU-friendly (the full unlinked rlib is 13,407 B flash, 0 B
   static RAM — see RESULTS.md).
3. **Tensor alignment.** The tensor view is a per-square one-hot over the same
   13 state codes, so mailbox → tensor is a direct index write.
4. **Same vocabulary as `chess-plato/matrix-sim`**: 0 = empty, 1..=6 = White
   P,N,B,R,Q,K, 7..=12 = Black P,N,B,R,Q,K; square = rank*8 + file with a1 = 0,
   h8 = 63. No dependency on matrix-sim; the encoding is shared by convention.

Position fields (`#[repr(C)]`, 72 B) [proved by size assertions/tests]:

| field | type | meaning |
|---|---|---|
| board | [u8; 64] | 13 state codes, a1=0 .. h8=63 |
| side | u8 | 0 = White, 1 = Black |
| castling | u8 | bit 0 WK, bit 1 WQ, bit 2 BK, bit 3 BQ |
| ep | u8 | en-passant target square, or 64 (NO_SQUARE) |
| king | [u8; 2] | cached king squares (White, Black), or 64 |
| halfmove | u8 | plies since last pawn move/capture, **saturating at 255** |
| fullmove | u16 | fullmove number, starts at 1, increments after Black |

Halfmove is u8 so the whole struct fits 72 B; 50-move draw triggers at >= 100,
and the counter saturates at 255. FEN parse rejects halfmove > 255 and
fullmove 0, so parse/emit round-trips exactly.

`make_move` resolves special moves from flags + board: a QUIET king moving two
files on its home rank is castling (rook h→f or a→d); a CAPTURE by a pawn into
an empty square is en passant (remove the pawn behind the destination); a
PROMOTION flag places the promoted piece (capture-promotion has an occupied
destination). Castling rights clear when the king moves, when a rook leaves its
home corner, or when a home-corner rook is captured. `ep` is set only by a
double push and cleared by every other move.

## 16-bit move encoding [proved]

`Move` is `#[repr(transparent)] struct Move(u16)`. Bit 0 is least significant:

| bits | field | width | meaning |
|---|---|---|---|
| 0..=5 | from | 6 | origin square (0..=63) |
| 6..=11 | to | 6 | destination square (0..=63) |
| 12..=13 | promo | 2 | 0 = N, 1 = B, 2 = R, 3 = Q (only when flags = PROMOTION) |
| 14..=15 | flags | 2 | 0 = QUIET, 1 = CAPTURE, 2 = DOUBLE_PUSH, 3 = PROMOTION |

Flags:

| value | name | canonical use |
|---|---|---|
| 0 | QUIET | non-capture, non-promotion; includes castling; non-promo promotion field is 0 |
| 1 | CAPTURE | normal capture, or pawn diagonal capture into an empty ep square |
| 2 | DOUBLE_PUSH | pawn two-square advance (sets ep target to the midpoint) |
| 3 | PROMOTION | promotion; promo field selects N/B/R/Q; destination occupancy distinguishes quiet vs capture |

Because castling and en passant are inferred from the board, all four flag
values and all four promotion choices fit in 16 bits exactly. Every one of the
65,536 bit patterns round-trips through `new`/`bits` and the field accessors
(test `core::move_bitfield_layout`). The move generator always emits the
canonical flags: e.g. e2e4 is encoded as DOUBLE_PUSH, and `is_legal` rejects
e2e4 encoded as QUIET.

## Single-letter move tokens [proved]

### Short token (speech / broadcast)

Grammar: `<piece letter><disambiguation?><destination><=promo?>`, or `O-O` /
`O-O-O` for castling.

- Piece letter case = colour: White `K Q R B N P`; Black `k q r b n p`. Pawns
  carry an explicit `P`/`p` (so "Pawn to a4" is `Pa4`).
- Destination: `a1`..`h8`.
- Promotion suffix: `=Q`, `=R`, `=B`, `=N` (White) or `=q`, `=r`, `=b`,
  `=n` (Black), e.g. `Pe8=Q`, `pa1=q`.
- Disambiguation is emitted only when more than one legal move of the same
  piece kind, same destination and same promotion choice exists:
  1. origin file if all candidate files are distinct (`Nbd2`, `Nfd2`);
  2. else origin rank if all candidate ranks are distinct (`R1a2`, `R3a2`);
  3. else both file and rank (`Nb1d2`, `Nf1d2`, `Nb3d2`).
- Castling encodes as `O-O` / `O-O-O`; the decoder also accepts the piece form
  (`Kg1`, `Kc1`, `kg8`, `kc8`) because castling is a legal king move.
- Token storage is inline and fixed: `Token` is 9 B (8-byte buffer + length);
  the longest short token is 7 bytes (`Nb1d2=Q`).

Examples observed in tests:

| position | move | short token | long token |
|---|---|---|---|
| startpos | e2e4 (double push) | `Pe4` | `e2e4` |
| startpos | a2a4 | `Pa4` | `a2a4` |
| startpos | g1f3 | `Nf3` | `g1f3` |
| after 1.e4 | e7e5 | `pe5` | `e7e5` |
| after 1.e4 | g8f6 | `nf6` | `g8f6` |
| `r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1` | e1g1 | `O-O` | `e1g1` |
| same | e1c1 | `O-O-O` | `e1c1` |
| `1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1` | a7a8q | `Pa8=Q` | `a7a8q` |
| same | a7b8n | `Pb8=N` | `a7b8n` |
| knights b1, f3 -> d2 | b1d2 / f3d2 | `Nbd2` / `Nfd2` | `b1d2` / `f3d2` |
| rooks a1, a3 -> a2 | a1a2 / a3a2 | `R1a2` / `R3a2` | `a1a2` / `a3a2` |
| knights b1, f1, b3 -> d2 | b1d2 | `Nb1d2` | `b1d2` |

### Long token (UCI-style)

`<from square><to square>[promo letter]`, always lowercase: `e2e4`, `g1f3`,
`e1g1`, `e7e8q`. Promotion moves require the promo letter (n/b/r/q); castling
is the king's two-square move.

### Parsing precedence and ambiguity

- A token matching `[a-h][1-8][a-h][1-8][nbrq]?` is **always** parsed as a long
  token. The short encoder never emits that shape: a Black bishop that would
  need rank disambiguation (e.g. `b1c2`) falls back to full origin-square
  disambiguation (`bb1c2`). This removes the only grammar overlap.
- `Move::from_token(pos, token)` always checks the legal moves of `pos` and
  returns `Err(TokenError::Syntax)`, `Err(TokenError::Illegal)` or
  `Err(TokenError::Ambiguous)`. A bare `Nd2` when two knights can reach d2 is
  `Ambiguous`; the encoder always emits the disambiguated form.
- Round-trip: for every legal move in 14 reference positions and at every ply of
  a 16-ply opening line, `short_token` and `long_token` both decode back to the
  exact 16-bit move including flags (tests/tokens.rs).

## Tensor / feature view [proved]

`TensorView` is `[i8; 1280]` (1,280 bytes), plane-major:
`data[plane * 64 + square]`, square = rank*8 + file (a1 = 0 .. h8 = 63). One-hot
piece-state planes keep the single-letter vocabulary: a piece letter + square
is just an index into a plane and a square.

| plane | content | values |
|---|---|---|
| 0 | empty indicator | 0 / 1 |
| 1..=6 | White P, N, B, R, Q, K | 0 / 1 |
| 7..=12 | Black P, N, B, R, Q, K | 0 / 1 |
| 13 | side to move (all 64 squares) | +1 White, -1 Black |
| 14 | White kingside castling right (all squares) | 1 / 0 |
| 15 | White queenside castling right (all squares) | 1 / 0 |
| 16 | Black kingside castling right (all squares) | 1 / 0 |
| 17 | Black queenside castling right (all squares) | 1 / 0 |
| 18 | en-passant target | 1 at target square, 0 elsewhere |
| 19 | halfmove clock, min(halfmove, 100) (all squares) | 0..=100 |

- Size: 20 planes x 64 squares x 1 byte = **1,280 B** [proved by
  `size_of::<TensorView>() == TENSOR_BYTES`].
- Start position plane sums: `[32, 8, 2, 2, 2, 1, 1, 8, 2, 2, 2, 1, 1]` for
  planes 0..=12 (identical to matrix-sim's state counts); every square is
  one-hot across planes 0..=12.
- FNV-1a 64 digests pinned in tests: start position
  `0xcb1870263ac3d995`; after 1.e4 e5 2.Nf3 Nc6 3.Bb5 a6
  `0x68a1e8769abfba61`.
- Bit-packed companion: `Position::state_bitboards()` returns `[u64; 13]`
  (104 B), bit s of word k set when square s holds state k; tested to agree
  with the dense tensor over all 13x64 entries.

A tiny model can consume the 1280-byte view directly (e.g. a Q8/ternary MLP over
it) or index the one-hot planes by the moving piece letter and square from the
token. No model is included in this crate.

## FEN and game record

- `Position::from_fen(&str) -> Result<Position, FenError>` and `Display`
  (plus `FromStr`). Six fields; castling emitted canonically `KQkq`. Validation:
  placement structure, side, castling letters, ep syntax, halfmove 0..=255,
  fullmove 1..=65535, exactly one king per colour. Not rejected: pawns on back
  ranks or castling bits inconsistent with rook placement (clamped/ignored by
  move generation). Ep square is accepted as any square; ep moves only
  materialise when a pawn capture to that square exists.
- `Game` (1,170 bytes) holds the start Position, current Position, up to
  `MAX_PLIES = 512` moves (u16 each) and a length. `play` checks `is_legal`;
  `play_token` parses short/long tokens; `position_at(ply)` replays.
  `Display` emits a PGN-ish record: seven-tag header (+ `[SetUp "1"]` /
  `[FEN "..."]` for custom starts), blank line, numbered movetext with short
  tokens (explicit pawn letter, e.g. `Pe4`), then the result terminator
  (`1-0`, `0-1`, `1/2-1/2` from checkmate/stalemate, else `*`). Example:

```text
[Event "chess-core"]
[Site "local"]
[Date "????.??.??"]
[Round "-"]
[White "?"]
[Black "?"]
[Result "*"]

1. Pe4 pe5 2. Nf3 nc6 *
```

## Perft

`perft(pos, depth)` counts leaf nodes over legal moves with bulk counting at
depth 1 (depth 0 = 1). Verified against the published reference counts for the
six standard positions (startpos, Kiwipete, positions 3..6) at the depths listed
in RESULTS.md — all matched, e.g. startpos d6 = 119,060,324, Kiwipete d5 =
193,690,690, position 3 d6 = 11,030,083 in release.

Check / checkmate / stalemate: `Status` is `Ongoing`, `Check`, `Checkmate` or
`Stalemate`; `in_check`, `is_checkmate`, `is_stalemate` wrap it. The 50-move
rule is a simplified flag (`halfmove >= 100`). Threefold repetition and
insufficient material are **not** implemented.

## Module map

| file | role |
|---|---|
| `src/types.rs` | state codes, colours, squares, castling bits, move deltas |
| `src/moves.rs` | 16-bit Move, flags/promo, MoveList (514 B) |
| `src/position.rs` | Position (72 B), make_move, is_attacked |
| `src/movegen.rs` | pseudo/legal generation, is_legal, Status, 50-move flag |
| `src/fen.rs` | FEN parse/emit, FenError |
| `src/token.rs` | Token (9 B), short/long token encode/decode, TokenError |
| `src/tensor.rs` | TensorView (1280 B), state_bitboards (104 B), digest |
| `src/game.rs` | Game record (1170 B), PGN-ish Display, GameError |
| `src/perft.rs` | perft |
| `src/hash.rs` | FNV-1a 64 |

## MCU compile-only (no upload)

| measurement | flash | static RAM | label |
|---|---:|---:|---|
| Rust rlib, `thumbv8m.main-none-eabihf`, opt-level=s (all objects, no link/GC) | 13,407 B | 0 B | [measured] |
| `arduino:zephyr:unoq:link_mode=static` hello baseline | 28,644 B | 8,024 B | [measured] |
| `chess_core_bench` C++ mirror sketch (full rules/perft/tokens/tensor) | 33,068 B | 10,072 B | [measured] |
| **delta over hello baseline** | **+4,424 B** | **+2,048 B** | [measured] |

The DESIGN budget target was +<= 4 KiB flash / +<= 2 KiB RAM ("to be measured").
The RAM delta is exactly at the 2 KiB target; the flash delta of this full
feature mirror is 328 B over 4 KiB. The C++ mirror (sketches/chess_core_bench/)
is separate code written for the arduino-cli measurement; the Rust crate itself
compiles as an rlib for Cortex-M33 but is not linked into the Zephyr binary (no
bare-metal panic handler shim was attempted, same as the sibling ternary-engine
crate). A minimal move-validation-only build was not measured. Board: STM32U585,
2 MB flash / 786 kB SRAM. Nothing was uploaded or flashed.

## What this does NOT prove

- **No hardware execution.** No code ran on the UNO Q (MCU or MPU). The Rust
  crate compiles for Cortex-M33 and the C++ mirror compiles for Zephyr, but
  runtime behaviour on silicon (stack depth, timing, bit-identity of the C++
  mirror) is [unverified].
- **No linked Rust-on-MCU binary.** The rlib footprint is unlinked per-object
  sizes without linker garbage collection; the arduino-cli number comes from a
  separate C++ mirror sketch, not from the Rust crate.
- **The C++ mirror is a subset**: rules, perft, long/short tokens, tensor view;
  no FEN parser, no Game record. The Rust rlib footprint covers the whole crate.
- **Perft is checked only to the depths in RESULTS.md** (deepest: startpos d6,
  Kiwipete d5, position 3 d6, positions 4..6 d4). Higher depths were not run.
- **No repetition detection / insufficient-material draw / automatic draw
  adjudication**; only a halfmove>=100 flag. No Chess960.
- **FEN validation is structural, not retrograde-legal.** Impossible positions
  (pawns on back ranks, castling rights without rooks) are accepted and clamped
  by move generation.
- **Tokens are not standard SAN.** They use an explicit pawn letter and no
  capture/check markers; disambiguation follows the rules above. There is no
  PGN import parser.
- **No chess strength, evaluation or model.** No policy head, no training, no
  game-play strength claim. FNV-1a 64 is non-cryptographic (not a commitment
  hash for the PLATO room; that needs SHA-256 elsewhere).
- **No performance claim.** Host perft timing is incidental; no MCU timing was
  measured.

## Evidence labels

`[proved]` checked by unit tests/compile-time assertions here · `[measured]`
observed numeric reading here (see RESULTS.md) · `[design]` intended
choice not measured on hardware · `[inferred]` reasoned from evidence ·
`[unverified]` not checked here · `[speculation]` guess.
