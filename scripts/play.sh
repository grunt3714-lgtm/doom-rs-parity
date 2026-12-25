#!/bin/sh
# TAP: the playable program drives the same core, and is fast enough.
# doom-play --iwad PATH --demo NAME --tics N --backend null --trace FILE
# plays a demo from the game data at full speed with no window or sound card,
# and writes the same F and A lines as mode `full` to FILE.
. "$(dirname "$0")/common.sh"
echo 1..4
build_ref
build_port doom-play; r=$?; [ $r -eq 0 ] && echo "ok 1 - doom-play builds" || echo "not ok 1 - doom-play builds"
i=2
for w in doom1:demo1 freedoom1:demo2 freedoom2:demo3; do
    iw=${w%:*}; d=${w#*:}
    printf 'iwad %s\nargs -playdemo %s\ntics 1400\n' "$iw" "$d" >"$WORK/c"
    "$WORK/refdoom" full "$WORK/c" "$WORK/ref.out" 2>/dev/null
    # 1400 tics are 40 s of play; the port gets 20 s.
    if [ $r -eq 0 ] && timeout 20 "$PORT/doom-play" --iwad "$WADS/$iw.wad" --demo "$d" --tics 1400 --backend null --trace "$WORK/port.out" 2>"$WORK/err" && cmp -s "$WORK/ref.out" "$WORK/port.out"
    then echo "ok $i - $iw $d matches, at least twice as fast as real time"
    else echo "not ok $i - $iw $d matches, at least twice as fast as real time"; head -3 "$WORK/err" 2>/dev/null | sed 's/^/# /'; fi
    i=$((i+1))
done
