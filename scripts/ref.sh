#!/bin/sh
# ref.sh MODE   run the original on every case
. "$(dirname "$0")/common.sh"
build_ref
run_cases "$WORK/refdoom" "$1"
