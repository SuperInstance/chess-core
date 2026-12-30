// chess_core_kernel.h - compact C++ mirror of the chess-core Rust crate for the
// arduino:zephyr:unoq compile-only footprint check. It mirrors the mailbox
// Position, 16-bit Move encoding, legal move generation (castling, en passant,
// promotion, pins), perft, short/long tokens and the 20 x 64 i8 tensor view.
// No hardware access, no dynamic allocation, no wide integers.
#ifndef CHESS_CORE_KERNEL_H
#define CHESS_CORE_KERNEL_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

namespace cc {

enum {
    C_WHITE = 0,
    C_BLACK = 1,
    C_EMPTY = 0,
    C_PAWN = 1,
    C_KNIGHT = 2,
    C_BISHOP = 3,
    C_ROOK = 4,
    C_QUEEN = 5,
    C_KING = 6,
    C_NUM_SQUARES = 64,
    C_NO_SQUARE = 64,
    C_CASTLE_WK = 1,
    C_CASTLE_WQ = 2,
    C_CASTLE_BK = 4,
    C_CASTLE_BQ = 8,
    C_FLAG_QUIET = 0,
    C_FLAG_CAPTURE = 1,
    C_FLAG_DOUBLE_PUSH = 2,
    C_FLAG_PROMOTION = 3,
    C_PROMO_N = 0,
    C_PROMO_B = 1,
    C_PROMO_R = 2,
    C_PROMO_Q = 3
};

static inline uint8_t state_of(uint8_t c, uint8_t k) {
    return c == C_WHITE ? k : (uint8_t)(6u + k);
}
static inline uint8_t color_of_state(uint8_t s) {
    return s > 6 ? (uint8_t)C_BLACK : (uint8_t)C_WHITE;
}
static inline uint8_t kind_of_state(uint8_t s) {
    return s > 6 ? (uint8_t)(s - 6u) : s;
}
static inline uint8_t sq_index(uint8_t f, uint8_t r) {
    return (uint8_t)(r * 8u + f);
}
static inline uint8_t file_of(uint8_t s) { return (uint8_t)(s & 7u); }
static inline uint8_t rank_of(uint8_t s) { return (uint8_t)(s >> 3); }
static inline uint8_t sat_inc8(uint8_t v) {
    return v == 255u ? 255u : (uint8_t)(v + 1u);
}

// 72-byte position, same field order as the Rust Position (#[repr(C)]).
struct Position {
    uint8_t board[C_NUM_SQUARES];
    uint8_t side;
    uint8_t castling;
    uint8_t ep;
    uint8_t king[2];
    uint8_t halfmove;
    uint16_t fullmove;
};

typedef uint16_t Move;
static const Move MOVE_NULL = 0;

// 16-bit move: from(6) | to(6) | promo(2) | flags(2).
static inline Move make_move(uint8_t from, uint8_t to, uint8_t promo, uint8_t flags) {
    return (Move)(((uint16_t)(from & 63u)) | ((uint16_t)(to & 63u) << 6) |
                  ((uint16_t)(promo & 3u) << 12) | ((uint16_t)(flags & 3u) << 14));
}
static inline uint8_t mv_from(Move m) { return (uint8_t)(m & 63u); }
static inline uint8_t mv_to(Move m) { return (uint8_t)((m >> 6) & 63u); }
static inline uint8_t mv_promo(Move m) { return (uint8_t)((m >> 12) & 3u); }
static inline uint8_t mv_flags(Move m) { return (uint8_t)((m >> 14) & 3u); }

struct MoveList {
    Move moves[256];
    uint16_t len;
};

static const int8_t C_KNIGHT_D[8][2] = {{1, 2},  {2, 1},  {2, -1}, {1, -2},
                                      {-1, -2}, {-2, -1}, {-2, 1}, {-1, 2}};
static const int8_t C_KING_D[8][2] = {{0, 1},   {1, 1},  {1, 0},  {1, -1},
                                    {0, -1},  {-1, -1}, {-1, 0}, {-1, 1}};
static const int8_t C_ROOK_D[4][2] = {{0, 1}, {1, 0}, {0, -1}, {-1, 0}};
static const int8_t C_BISHOP_D[4][2] = {{1, 1}, {1, -1}, {-1, 1}, {-1, -1}};
static const int8_t C_QUEEN_D[8][2] = {{0, 1},   {1, 1},  {1, 0},  {1, -1},
                                     {0, -1},  {-1, -1}, {-1, 0}, {-1, 1}};

static inline uint8_t promo_kind(uint8_t code) {
    static const uint8_t kinds[4] = {C_KNIGHT, C_BISHOP, C_ROOK, C_QUEEN};
    return kinds[code & 3u];
}

static void startpos(Position* p) {
    memset(p, 0, sizeof(*p));
    p->board[0] = C_ROOK;
    p->board[1] = C_KNIGHT;
    p->board[2] = C_BISHOP;
    p->board[3] = C_QUEEN;
    p->board[4] = C_KING;
    p->board[5] = C_BISHOP;
    p->board[6] = C_KNIGHT;
    p->board[7] = C_ROOK;
    for (int i = 0; i < 8; i++) {
        p->board[8 + i] = C_PAWN;
        p->board[48 + i] = state_of(C_BLACK, C_PAWN);
    }
    p->board[56] = state_of(C_BLACK, C_ROOK);
    p->board[57] = state_of(C_BLACK, C_KNIGHT);
    p->board[58] = state_of(C_BLACK, C_BISHOP);
    p->board[59] = state_of(C_BLACK, C_QUEEN);
    p->board[60] = state_of(C_BLACK, C_KING);
    p->board[61] = state_of(C_BLACK, C_BISHOP);
    p->board[62] = state_of(C_BLACK, C_KNIGHT);
    p->board[63] = state_of(C_BLACK, C_ROOK);
    p->side = C_WHITE;
    p->castling = (uint8_t)(C_CASTLE_WK | C_CASTLE_WQ | C_CASTLE_BK | C_CASTLE_BQ);
    p->ep = C_NO_SQUARE;
    p->king[0] = 4;
    p->king[1] = 60;
    p->halfmove = 0;
    p->fullmove = 1;
}

static void clear_rook_right(Position* p, uint8_t sq) {
    if (sq == 0) p->castling &= (uint8_t)~C_CASTLE_WQ;
    else if (sq == 7) p->castling &= (uint8_t)~C_CASTLE_WK;
    else if (sq == 56) p->castling &= (uint8_t)~C_CASTLE_BQ;
    else if (sq == 63) p->castling &= (uint8_t)~C_CASTLE_BK;
}

static void do_move(Position* p, Move mv) {
    uint8_t from = mv_from(mv);
    uint8_t to = mv_to(mv);
    uint8_t us = p->side;
    uint8_t them = (uint8_t)(us ^ 1u);
    uint8_t piece = p->board[from];
    uint8_t flag = mv_flags(mv);
    uint8_t captured = p->board[to];

    // En passant: pawn capture into an empty square removes the pawn behind it.
    bool ep_capture = flag == C_FLAG_CAPTURE && piece == state_of(us, C_PAWN) &&
                      file_of(from) != file_of(to) && captured == C_EMPTY;
    if (ep_capture) {
        uint8_t cap_sq = sq_index(file_of(to), rank_of(from));
        captured = p->board[cap_sq];
        p->board[cap_sq] = C_EMPTY;
    }

    // Castling: king moves two files along its home rank; rook jumps over it.
    uint8_t home_rank = us == C_WHITE ? 0 : 7;
    bool castle = flag == C_FLAG_QUIET && piece == state_of(us, C_KING) &&
                  from == sq_index(4, home_rank) && rank_of(to) == home_rank &&
                  (file_of(to) == 6 || file_of(to) == 2);
    if (castle) {
        uint8_t rook_from_file = file_of(to) == 6 ? 7 : 0;
        uint8_t rook_to_file = file_of(to) == 6 ? 5 : 3;
        uint8_t rf = sq_index(rook_from_file, home_rank);
        uint8_t rt = sq_index(rook_to_file, home_rank);
        p->board[rt] = p->board[rf];
        p->board[rf] = C_EMPTY;
    }

    p->board[from] = C_EMPTY;
    p->board[to] = flag == C_FLAG_PROMOTION ? state_of(us, promo_kind(mv_promo(mv))) : piece;
    if (piece == state_of(us, C_KING)) p->king[us] = to;

    if (piece == state_of(us, C_PAWN) || captured != C_EMPTY) p->halfmove = 0;
    else p->halfmove = sat_inc8(p->halfmove);

    if (piece == state_of(us, C_KING)) {
        p->castling &= us == C_WHITE ? (uint8_t)~(C_CASTLE_WK | C_CASTLE_WQ)
                                   : (uint8_t)~(C_CASTLE_BK | C_CASTLE_BQ);
    }
    if (piece == state_of(us, C_ROOK)) clear_rook_right(p, from);
    if (captured == state_of(them, C_ROOK)) clear_rook_right(p, to);

    p->ep = flag == C_FLAG_DOUBLE_PUSH ? (uint8_t)((from + to) / 2u) : (uint8_t)C_NO_SQUARE;
    p->side = them;
    if (us == C_BLACK) p->fullmove = p->fullmove == 65535u ? 65535u : (uint16_t)(p->fullmove + 1u);
}

static bool is_attacked(const Position* p, uint8_t sq, uint8_t by) {
    if (sq >= C_NUM_SQUARES) return false;
    int f = file_of(sq);
    int r = rank_of(sq);
    int s = sq;
    if (by == C_WHITE) {
        if (r > 0) {
            if (f > 0 && p->board[s - 9] == state_of(C_WHITE, C_PAWN)) return true;
            if (f < 7 && p->board[s - 7] == state_of(C_WHITE, C_PAWN)) return true;
        }
    } else if (r < 7) {
        if (f > 0 && p->board[s + 7] == state_of(C_BLACK, C_PAWN)) return true;
        if (f < 7 && p->board[s + 9] == state_of(C_BLACK, C_PAWN)) return true;
    }
    uint8_t knight = state_of(by, C_KNIGHT);
    for (int i = 0; i < 8; i++) {
        int nf = f + C_KNIGHT_D[i][0], nr = r + C_KNIGHT_D[i][1];
        if (nf >= 0 && nf < 8 && nr >= 0 && nr < 8 && p->board[nr * 8 + nf] == knight) return true;
    }
    uint8_t king = state_of(by, C_KING);
    for (int i = 0; i < 8; i++) {
        int nf = f + C_KING_D[i][0], nr = r + C_KING_D[i][1];
        if (nf >= 0 && nf < 8 && nr >= 0 && nr < 8 && p->board[nr * 8 + nf] == king) return true;
    }
    uint8_t rook = state_of(by, C_ROOK), queen = state_of(by, C_QUEEN), bishop = state_of(by, C_BISHOP);
    for (int i = 0; i < 4; i++) {
        int nf = f + C_ROOK_D[i][0], nr = r + C_ROOK_D[i][1];
        while (nf >= 0 && nf < 8 && nr >= 0 && nr < 8) {
            uint8_t q = p->board[nr * 8 + nf];
            if (q != C_EMPTY) {
                if (q == rook || q == queen) return true;
                break;
            }
            nf += C_ROOK_D[i][0];
            nr += C_ROOK_D[i][1];
        }
    }
    for (int i = 0; i < 4; i++) {
        int nf = f + C_BISHOP_D[i][0], nr = r + C_BISHOP_D[i][1];
        while (nf >= 0 && nf < 8 && nr >= 0 && nr < 8) {
            uint8_t q = p->board[nr * 8 + nf];
            if (q != C_EMPTY) {
                if (q == bishop || q == queen) return true;
                break;
            }
            nf += C_BISHOP_D[i][0];
            nr += C_BISHOP_D[i][1];
        }
    }
    return false;
}

static inline void list_push(MoveList* l, Move m) {
    if (l->len < 256u) l->moves[l->len++] = m;
}

static void push_target(const Position* p, MoveList* l, uint8_t them, uint8_t from, uint8_t to) {
    uint8_t target = p->board[to];
    if (target == C_EMPTY) list_push(l, make_move(from, to, 0, C_FLAG_QUIET));
    else if (color_of_state(target) == them) list_push(l, make_move(from, to, 0, C_FLAG_CAPTURE));
}

static void gen_slides(const Position* p, MoveList* l, uint8_t them, uint8_t from, int fi, int ri,
                       const int8_t dirs[][2], int ndirs) {
    for (int d = 0; d < ndirs; d++) {
        int nf = fi + dirs[d][0], nr = ri + dirs[d][1];
        while (nf >= 0 && nf < 8 && nr >= 0 && nr < 8) {
            uint8_t to = (uint8_t)(nr * 8 + nf);
            uint8_t target = p->board[to];
            if (target == C_EMPTY) {
                list_push(l, make_move(from, to, 0, C_FLAG_QUIET));
            } else {
                if (color_of_state(target) == them) list_push(l, make_move(from, to, 0, C_FLAG_CAPTURE));
                break;
            }
            nf += dirs[d][0];
            nr += dirs[d][1];
        }
    }
}

static void gen_pawn(const Position* p, MoveList* l, uint8_t us, uint8_t them, uint8_t from, int f, int r) {
    int step = us == C_WHITE ? 1 : -1;
    int promo_rank = us == C_WHITE ? 7 : 0;
    int start_rank = us == C_WHITE ? 1 : 6;
    if (r == promo_rank) return;
    int one_rank = r + step;
    if (one_rank < 0 || one_rank > 7) return;
    uint8_t one = (uint8_t)(one_rank * 8 + f);
    if (p->board[one] == C_EMPTY) {
        if (one_rank == promo_rank) {
            for (uint8_t promo = 0; promo < 4u; promo++)
                list_push(l, make_move(from, one, promo, C_FLAG_PROMOTION));
        } else {
            list_push(l, make_move(from, one, 0, C_FLAG_QUIET));
            if (r == start_rank) {
                uint8_t two = (uint8_t)((r + 2 * step) * 8 + f);
                if (p->board[two] == C_EMPTY) list_push(l, make_move(from, two, 0, C_FLAG_DOUBLE_PUSH));
            }
        }
    }
    for (int k = 0; k < 2; k++) {
        int cf = f + (k == 0 ? -1 : 1);
        if (cf < 0 || cf > 7) continue;
        uint8_t to = (uint8_t)(one_rank * 8 + cf);
        uint8_t target = p->board[to];
        bool is_promo = one_rank == promo_rank;
        if (target != C_EMPTY) {
            if (color_of_state(target) == them) {
                if (is_promo) {
                    for (uint8_t promo = 0; promo < 4u; promo++)
                        list_push(l, make_move(from, to, promo, C_FLAG_PROMOTION));
                } else {
                    list_push(l, make_move(from, to, 0, C_FLAG_CAPTURE));
                }
            }
        } else if (p->ep == to) {
            uint8_t cap_sq = sq_index((uint8_t)cf, (uint8_t)r);
            if (p->board[cap_sq] == state_of(them, C_PAWN))
                list_push(l, make_move(from, to, 0, C_FLAG_CAPTURE));
        }
    }
}

static void gen_castling(const Position* p, MoveList* l, uint8_t us, uint8_t from) {
    if (us == C_WHITE) {
        if (from != 4) return;
        if ((p->castling & C_CASTLE_WK) && p->board[5] == C_EMPTY && p->board[6] == C_EMPTY &&
            p->board[7] == state_of(C_WHITE, C_ROOK))
            list_push(l, make_move(4, 6, 0, C_FLAG_QUIET));
        if ((p->castling & C_CASTLE_WQ) && p->board[3] == C_EMPTY && p->board[2] == C_EMPTY &&
            p->board[1] == C_EMPTY && p->board[0] == state_of(C_WHITE, C_ROOK))
            list_push(l, make_move(4, 2, 0, C_FLAG_QUIET));
    } else {
        if (from != 60) return;
        if ((p->castling & C_CASTLE_BK) && p->board[61] == C_EMPTY && p->board[62] == C_EMPTY &&
            p->board[63] == state_of(C_BLACK, C_ROOK))
            list_push(l, make_move(60, 62, 0, C_FLAG_QUIET));
        if ((p->castling & C_CASTLE_BQ) && p->board[59] == C_EMPTY && p->board[58] == C_EMPTY &&
            p->board[57] == C_EMPTY && p->board[56] == state_of(C_BLACK, C_ROOK))
            list_push(l, make_move(60, 58, 0, C_FLAG_QUIET));
    }
}

static void generate_pseudo(const Position* p, MoveList* l) {
    l->len = 0;
    uint8_t us = p->side, them = (uint8_t)(us ^ 1u);
    for (uint8_t from = 0; from < 64u; from++) {
        uint8_t piece = p->board[from];
        if (piece == C_EMPTY || color_of_state(piece) != us) continue;
        uint8_t kind = kind_of_state(piece);
        int f = file_of(from), r = rank_of(from);
        if (kind == C_PAWN) {
            gen_pawn(p, l, us, them, from, f, r);
        } else if (kind == C_KNIGHT) {
            for (int i = 0; i < 8; i++) {
                int nf = f + C_KNIGHT_D[i][0], nr = r + C_KNIGHT_D[i][1];
                if (nf >= 0 && nf < 8 && nr >= 0 && nr < 8)
                    push_target(p, l, them, from, (uint8_t)(nr * 8 + nf));
            }
        } else if (kind == C_BISHOP) {
            gen_slides(p, l, them, from, f, r, C_BISHOP_D, 4);
        } else if (kind == C_ROOK) {
            gen_slides(p, l, them, from, f, r, C_ROOK_D, 4);
        } else if (kind == C_QUEEN) {
            gen_slides(p, l, them, from, f, r, C_QUEEN_D, 8);
        } else if (kind == C_KING) {
            for (int i = 0; i < 8; i++) {
                int nf = f + C_KING_D[i][0], nr = r + C_KING_D[i][1];
                if (nf >= 0 && nf < 8 && nr >= 0 && nr < 8)
                    push_target(p, l, them, from, (uint8_t)(nr * 8 + nf));
            }
            gen_castling(p, l, us, from);
        }
    }
}

static bool is_castling_move(const Position* p, Move mv) {
    uint8_t from = mv_from(mv), to = mv_to(mv);
    if (from >= 64 || to >= 64) return false;
    uint8_t home_rank = p->side == C_WHITE ? 0 : 7;
    return p->board[from] == state_of(p->side, C_KING) && from == sq_index(4, home_rank) &&
           rank_of(to) == home_rank && (file_of(to) == 6 || file_of(to) == 2) &&
           mv_flags(mv) == C_FLAG_QUIET;
}

static bool king_safe_after_pseudo(const Position* p, Move mv) {
    uint8_t us = p->side, from = mv_from(mv), to = mv_to(mv);
    if (from >= 64 || to >= 64) return false;
    uint8_t piece = p->board[from];
    uint8_t king_sq = p->king[us];
    if (king_sq >= 64) return false;
    uint8_t king_piece = state_of(us, C_KING);
    uint8_t new_king = piece == king_piece ? to : king_sq;
    if (is_castling_move(p, mv)) {
        if (is_attacked(p, from, (uint8_t)(us ^ 1u))) return false;
        uint8_t transit_file = file_of(to) == 6 ? 5 : 3;
        if (is_attacked(p, sq_index(transit_file, rank_of(from)), (uint8_t)(us ^ 1u))) return false;
    }
    Position next = *p;
    do_move(&next, mv);
    return !is_attacked(&next, new_king, (uint8_t)(us ^ 1u));
}

static int generate_legal(const Position* p, MoveList* l) {
    generate_pseudo(p, l);
    int total = l->len, n = 0;
    for (int i = 0; i < total; i++) {
        Move mv = l->moves[i];
        if (king_safe_after_pseudo(p, mv)) l->moves[n++] = mv;
    }
    l->len = (uint16_t)n;
    return n;
}

static bool is_legal(const Position* p, Move mv) {
    uint8_t from = mv_from(mv), to = mv_to(mv);
    if (from >= 64 || to >= 64) return false;
    MoveList list;
    generate_pseudo(p, &list);
    bool found = false;
    for (int i = 0; i < list.len; i++) {
        if (list.moves[i] == mv) {
            found = true;
            break;
        }
    }
    return found && king_safe_after_pseudo(p, mv);
}

static uint64_t perft(const Position* p, int depth) {
    if (depth == 0) return 1;
    MoveList list;
    int n = generate_legal(p, &list);
    if (depth == 1) return (uint64_t)n;
    uint64_t nodes = 0;
    for (int i = 0; i < n; i++) {
        Position next = *p;
        do_move(&next, list.moves[i]);
        nodes += perft(&next, depth - 1);
    }
    return nodes;
}

// ---- tensor view: 20 planes x 64 i8 = 1280 bytes ----
struct TensorView {
    int8_t data[1280];
};

static void fill_tensor(const Position* p, TensorView* t) {
    memset(t, 0, sizeof(*t));
    for (int sq = 0; sq < 64; sq++) t->data[p->board[sq] * 64 + sq] = 1;
    int8_t side = p->side == C_WHITE ? 1 : -1;
    for (int sq = 0; sq < 64; sq++) t->data[13 * 64 + sq] = side;
    for (int k = 0; k < 4; k++) {
        int8_t v = (p->castling & (1 << k)) ? 1 : 0;
        for (int sq = 0; sq < 64; sq++) t->data[(14 + k) * 64 + sq] = v;
    }
    if (p->ep < 64) t->data[18 * 64 + p->ep] = 1;
    int8_t clk = p->halfmove > 100 ? 100 : (int8_t)p->halfmove;
    for (int sq = 0; sq < 64; sq++) t->data[19 * 64 + sq] = clk;
}

static uint64_t fnv1a64(const uint8_t* data, size_t n) {
    uint64_t h = 0xcbf29ce484222325ull;
    for (size_t i = 0; i < n; i++) {
        h ^= (uint64_t)data[i];
        h *= 0x100000001b3ull;
    }
    return h;
}

// ---- token helpers ----
static bool parse_square(const char* s, uint8_t* out) {
    if (s[0] < 'a' || s[0] > 'h' || s[1] < '1' || s[1] > '8') return false;
    *out = sq_index((uint8_t)(s[0] - 'a'), (uint8_t)(s[1] - '1'));
    return true;
}

static void long_token(Move mv, char out[6]) {
    static const char pl[4] = {'n', 'b', 'r', 'q'};
    int n = 0;
    out[n++] = (char)('a' + file_of(mv_from(mv)));
    out[n++] = (char)('1' + rank_of(mv_from(mv)));
    out[n++] = (char)('a' + file_of(mv_to(mv)));
    out[n++] = (char)('1' + rank_of(mv_to(mv)));
    if (mv_flags(mv) == C_FLAG_PROMOTION) out[n++] = pl[mv_promo(mv) & 3u];
    out[n] = 0;
}

static bool parse_long_token(const Position* p, const char* s, Move* out) {
    uint8_t from, to;
    if (!parse_square(s, &from) || !parse_square(s + 2, &to)) return false;
    size_t len = strlen(s);
    int promo = -1;
    if (len == 5) {
        const char* hit = strchr("nbrq", s[4]);
        if (!hit) return false;
        promo = (int)(hit - "nbrq");
    } else if (len != 4) {
        return false;
    }
    MoveList list;
    int n = generate_legal(p, &list);
    for (int i = 0; i < n; i++) {
        Move m = list.moves[i];
        if (mv_from(m) != from || mv_to(m) != to) continue;
        int mp = mv_flags(m) == C_FLAG_PROMOTION ? (int)mv_promo(m) : -1;
        if (mp == promo) {
            *out = m;
            return true;
        }
    }
    return false;
}

static const char PIECE_LETTER[13] = {'?', 'P', 'N', 'B', 'R', 'Q', 'K',
                                      'p', 'n', 'b', 'r', 'q', 'k'};

static bool looks_like_long(const char* b) {
    size_t len = strlen(b);
    if (len != 4 && len != 5) return false;
    uint8_t f, t;
    if (!parse_square(b, &f) || !parse_square(b + 2, &t)) return false;
    if (len == 5 && !strchr("nbrq", b[4])) return false;
    return true;
}

static void push_sq(char* buf, int* n, uint8_t sq) {
    buf[(*n)++] = (char)('a' + file_of(sq));
    buf[(*n)++] = (char)('1' + rank_of(sq));
}

static void short_token(const Position* p, Move mv, char out[8]) {
    static const char p_up[4] = {'N', 'B', 'R', 'Q'};
    static const char p_lo[4] = {'n', 'b', 'r', 'q'};
    uint8_t from = mv_from(mv), to = mv_to(mv), us = p->side;
    uint8_t piece = p->board[from], kind = kind_of_state(piece);
    int n = 0;
    uint8_t home_rank = us == C_WHITE ? 0 : 7;
    if (piece == state_of(us, C_KING) && from == sq_index(4, home_rank) && rank_of(to) == home_rank) {
        if (file_of(to) == 6) {
            strcpy(out, "O-O");
            return;
        }
        if (file_of(to) == 2) {
            strcpy(out, "O-O-O");
            return;
        }
    }
    out[n++] = PIECE_LETTER[piece];
    bool is_promo = mv_flags(mv) == C_FLAG_PROMOTION;
    MoveList list;
    int cnt = generate_legal(p, &list);
    uint8_t cands[8];
    int nc = 0;
    for (int i = 0; i < cnt && nc < 8; i++) {
        Move m = list.moves[i];
        if (kind_of_state(p->board[mv_from(m)]) != kind || mv_to(m) != to) continue;
        bool mp = mv_flags(m) == C_FLAG_PROMOTION;
        if (mp != is_promo) continue;
        if (is_promo && mv_promo(m) != mv_promo(mv)) continue;
        cands[nc++] = mv_from(m);
    }
    if (nc > 1) {
        bool files_unique = true, ranks_unique = true;
        for (int i = 0; i < nc; i++) {
            for (int j = i + 1; j < nc; j++) {
                if (file_of(cands[i]) == file_of(cands[j])) files_unique = false;
                if (rank_of(cands[i]) == rank_of(cands[j])) ranks_unique = false;
            }
        }
        if (files_unique) {
            out[n++] = (char)('a' + file_of(from));
        } else if (ranks_unique) {
            out[n++] = (char)('1' + rank_of(from));
            char probe[8];
            memcpy(probe, out, (size_t)n);
            int pn = n;
            push_sq(probe, &pn, to);
            probe[pn] = 0;
            if (!is_promo && looks_like_long(probe)) {
                n = 1;
                out[n++] = (char)('a' + file_of(from));
                out[n++] = (char)('1' + rank_of(from));
            }
        } else {
            out[n++] = (char)('a' + file_of(from));
            out[n++] = (char)('1' + rank_of(from));
        }
    }
    push_sq(out, &n, to);
    if (is_promo) {
        out[n++] = '=';
        out[n++] = us == C_WHITE ? p_up[mv_promo(mv) & 3u] : p_lo[mv_promo(mv) & 3u];
    }
    out[n] = 0;
}

}  // namespace cc

#endif  // CHESS_CORE_KERNEL_H
