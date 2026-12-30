#!/usr/bin/env bash
# arduino-cli compile-only check for arduino:zephyr:unoq (static). No upload/flash.
set -u
cd "$(dirname "$0")/.."
FQBN="arduino:zephyr:unoq:link_mode=static"
echo "== hello baseline =="
arduino-cli compile -b "$FQBN" --export-binaries sketches/unoq_hello_baseline 2>&1 | grep -E 'Sketch uses|Global variables'
echo "== chess_core_bench =="
arduino-cli compile -b "$FQBN" --export-binaries sketches/chess_core_bench 2>&1 | grep -E 'Sketch uses|Global variables'
