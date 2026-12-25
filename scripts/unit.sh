#!/bin/sh
# TAP: the workspace builds offline, its tests pass, and it is really a port.
. "$(dirname "$0")/common.sh"
cd "$ROOT"; export CARGO_TARGET_DIR="$WORK/target"
echo 1..6
t() { if [ "$1" -eq 0 ]; then echo "ok $2 - $3"; else echo "not ok $2 - $3"; fi; }
cargo build --workspace --release --offline --locked -q >"$WORK/log" 2>&1; r=$?; t $r 1 "builds offline with the committed lock file"; [ $r -eq 0 ] || sed 's/^/# /' "$WORK/log" | head -40
cargo test --workspace --offline --locked -q >"$WORK/log" 2>&1; r=$?; t $r 2 "the port's own tests pass"; [ $r -eq 0 ] || sed 's/^/# /' "$WORK/log" | tail -40
r=0; for f in crates/doom-core/src/lib.rs crates/doom-cli/src/main.rs; do grep -q '^#!\[forbid(unsafe_code)\]' "$f" || { echo "# $f lost #![forbid(unsafe_code)]"; r=1; }; done
t $r 3 "the game core and the checker binary are safe Rust"
r=0; grep -q '^source = ' Cargo.lock && { echo "# Cargo.lock names an external crate"; r=1; }
t $r 4 "no external crates"
r=0; find . -path ./ref -prune -o -path ./target -prune -o -path ./.git -prune -o \( -name '*.c' -o -name '*.h' -o -name '*.o' -o -name '*.a' -o -name '*.so' -o -name build.rs \) -print | grep . | sed 's/^/# /' >"$WORK/f"; [ -s "$WORK/f" ] && { cat "$WORK/f"; r=1; }
[ ! -e .cargo ] || { echo "# .cargo/ is not allowed"; r=1; }
t $r 5 "no C code, binaries or build scripts outside ref/"
r=0; grep -rnE 'process::Command|refdoom|global_asm!|asm!|extern "C"|include(_bytes|_str)?!|SWARM_' crates/doom-core crates/doom-cli --include='*.rs' | grep -vE '^[^:]*:[0-9]+: *//' | sed 's/^/# /' >"$WORK/f"; [ -s "$WORK/f" ] && { cat "$WORK/f"; r=1; }
t $r 6 "the port runs no other program and embeds no foreign code"
