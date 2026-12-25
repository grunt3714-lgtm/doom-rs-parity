#!/bin/sh
# check.sh KIND[:IWAD] MODE [SEED] [COUNT]   the whole comparison, on your machine
. "$(dirname "$0")/common.sh"
kind=$1; mode=$2; seed=${3:-$$}; count=${4:-10}
build_ref; build_port doom-cli || exit 1
keep=${KEEP:-$WORK/keep}; mkdir -p "$keep/cases" "$keep/ref" "$keep/port"
"$WORK/refdoom" gen "$kind" "$seed" "$count" "$keep/cases" || exit 2
SWARM_CASES=$keep/cases; SWARM_OUT=$keep/ref; run_cases "$WORK/refdoom" "$mode" 2>/dev/null
SWARM_OUT=$keep/port; run_cases "$PORT/doom-rs" "$mode" 2>"$keep/port.err"
bad=0
for c in "$keep"/cases/*; do
    n=${c##*/}
    if cmp -s "$keep/ref/$n.out" "$keep/port/$n.out"; then echo "ok   $n"; else
        bad=$((bad+1)); echo "FAIL $n   $(diff "$keep/ref/$n.out" "$keep/port/$n.out" 2>&1 | grep '^[<>d]' | head -2 | tr '\n' ' ')"; fi
done
[ $bad -eq 0 ] || { sort -u "$keep/port.err" | head -5; echo "$bad of $count differ (seed $seed). KEEP=dir keeps the files; refdoom ... -v dumps details."; exit 1; }
echo "all $count match (seed $seed)"
