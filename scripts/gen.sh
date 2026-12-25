#!/bin/sh
# gen.sh KIND[:IWAD] COUNT   write random cases to $SWARM_OUT from $SWARM_SEED
. "$(dirname "$0")/common.sh"
build_ref
"$WORK/refdoom" gen "$1" "$SWARM_SEED" "$2" "$SWARM_OUT"
