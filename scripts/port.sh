#!/bin/sh
# port.sh MODE   run the Rust port on every case. A case the port fails on gets
# no output file and so does not match.
. "$(dirname "$0")/common.sh"
build_port doom-cli || exit 1
run_cases "$PORT/doom-rs" "$1"
exit 0
