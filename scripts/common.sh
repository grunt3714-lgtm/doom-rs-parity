# Sourced by the check scripts. Everything is built outside the repo, so a
# read-only checkout works.
set -u
ROOT=$(cd "$(dirname "$0")/.." && pwd)
export WADS="$ROOT/wads"
export TMPDIR="${TMPDIR:-/tmp}"
WORK=$(mktemp -d "$TMPDIR/doomrs.XXXXXX") || exit 2
trap 'rm -rf "$WORK"' EXIT
JOBS=$(nproc 2>/dev/null || echo 2); [ "$JOBS" -le 4 ] || JOBS=4

build_ref() { sh "$ROOT/ref/headless/build.sh" "$WORK/refdoom" || { echo "cannot build the reference" >&2; exit 2; }; }
build_port() {
    (cd "$ROOT" && CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$WORK/target}" cargo build --release --offline --locked -q -p "$1") || return 1
    PORT="${CARGO_TARGET_DIR:-$WORK/target}/release"
}
# run_cases PROGRAM MODE: every case in $SWARM_CASES to $SWARM_OUT/<name>.out
run_cases() {
    ls "$SWARM_CASES" | xargs -P "$JOBS" -I{} timeout 150 "$1" "$2" "$SWARM_CASES/{}" "$SWARM_OUT/{}.out"
}
