// chess_core_bench.ino - compile-only M33 (Zephyr) footprint sketch mirroring the
// chess-core Rust crate (see chess_core_kernel.h). setup() exercises the same
// paths the host tests cover: legal move generation, perft(3) = 8902 from the
// starting position, a 16-ply opening line via long tokens, short-token
// formatting, and the 1280-byte tensor view digest. Compile only - this sketch
// is never uploaded or flashed on hardware.

#include <Arduino.h>
#include "chess_core_kernel.h"

// Caller-owned workspace, matching how the Rust core is used without an allocator.
static cc::Position g_pos;
static cc::MoveList g_list;
static cc::TensorView g_tensor;

void setup() {
    Serial.begin(115200);

    // 1. perft(3) from the starting position (expected 8902).
    cc::startpos(&g_pos);
    uint64_t p3 = cc::perft(&g_pos, 3);

    // 2. Play a 16-ply Ruy Lopez line using long tokens and legality checks.
    const char* line[16] = {"e2e4", "e7e5", "g1f3", "b8c6", "f1b5", "a7a6", "b5a4", "g8f6",
                            "e1g1", "f8e7", "f1e1", "b7b5", "a4b3", "d7d6", "c2c3", "e8g8"};
    uint32_t ok = 0;
    for (int i = 0; i < 16; i++) {
        cc::Move mv = cc::MOVE_NULL;
        if (cc::parse_long_token(&g_pos, line[i], &mv) && cc::is_legal(&g_pos, mv)) {
            cc::do_move(&g_pos, mv);
            ok++;
        }
    }

    // 3. Tensor view + FNV-1a 64 digest of the final position.
    cc::fill_tensor(&g_pos, &g_tensor);
    uint64_t tensor_fnv = cc::fnv1a64((const uint8_t*)g_tensor.data, sizeof(g_tensor.data));

    // 4. Short token for g1f3 in the starting position (expected "Nf3").
    cc::startpos(&g_pos);
    int legal_count = cc::generate_legal(&g_pos, &g_list);
    cc::Move nf3 = cc::MOVE_NULL;
    for (int i = 0; i < legal_count; i++) {
        char lbuf[6];
        cc::long_token(g_list.moves[i], lbuf);
        if (lbuf[0] == 'g' && lbuf[1] == '1' && lbuf[2] == 'f' && lbuf[3] == '3') {
            nf3 = g_list.moves[i];
            break;
        }
    }
    char tok[8];
    cc::short_token(&g_pos, nf3, tok);

    Serial.print("perft3=");
    Serial.println((unsigned long)p3);
    Serial.print("line_ok=");
    Serial.println((unsigned long)ok);
    Serial.print("tensor_fnv=");
    Serial.println((unsigned long)tensor_fnv, HEX);
    Serial.print("token=");
    Serial.println(tok);
    Serial.print("legal_moves=");
    Serial.println(legal_count);
    Serial.print("sizeof_position=");
    Serial.println((unsigned long)sizeof(cc::Position));
    Serial.print("sizeof_movelist=");
    Serial.println((unsigned long)sizeof(cc::MoveList));
    Serial.print("sizeof_tensor=");
    Serial.println((unsigned long)sizeof(cc::TensorView));
}

void loop() {}
