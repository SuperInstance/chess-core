#!/usr/bin/env bash
# Rust crate footprint on Cortex-M33 (thumbv8m.main-none-eabihf), release opt-level=s.
# Extracts the rlib objects and reports section sizes with the arm-zephyr toolchain.
set -u
cd "$(dirname "$0")/.."
TARGET=thumbv8m.main-none-eabihf
TOOLS=/home/proart/.arduino15/packages/zephyr/tools/arm-zephyr-eabi/1.0.1/bin
export PATH="$TOOLS:$PATH"
WORK=scratch/footprint
mkdir -p "$WORK"
find "$WORK" -maxdepth 1 -name '*.o' -delete

cargo --config 'profile.release.opt-level="s"' build --release --target "$TARGET" 2>&1 | tail -n 3
( cd "$WORK" && ar x "../../target/$TARGET/release/libchess_core.rlib" )

echo
echo "== Berkeley size (all rlib objects) =="
arm-zephyr-eabi-size "$WORK"/*.rcgu.o
echo
echo "== flash (text+rodata+exidx) / RAM (data+bss) =="
arm-zephyr-eabi-size -A "$WORK"/*.rcgu.o | python3 -c '
import sys, collections
sec = collections.Counter()
for line in sys.stdin:
    f = line.split()
    if len(f) >= 2 and f[0].startswith("."):
        try:
            n = int(f[1])
        except ValueError:
            continue
        key = f[0].split(".")[1] if f[0].count(".") > 0 else f[0]
        if f[0].startswith(".text"): key = "text"
        elif f[0].startswith(".rodata"): key = "rodata"
        elif f[0].startswith(".ARM.exidx"): key = "exidx"
        elif f[0].startswith(".data"): key = "data"
        elif f[0].startswith(".bss"): key = "bss"
        elif f[0].startswith(".ARM.attributes"): key = "attributes"
        sec[key] += n
print(dict(sec))
flash = sec["text"] + sec["rodata"] + sec["exidx"]
ram = sec["data"] + sec["bss"]
print("text=", sec["text"], "rodata=", sec["rodata"], "exidx=", sec["exidx"])
print("flash=", flash, "B  RAM=", ram, "B")
'
