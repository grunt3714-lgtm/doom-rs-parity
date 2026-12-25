#!/bin/sh
# Build refdoom (the reference) into $1. Needs only sh and gcc; about 10 s.
set -eu
here=$(cd "$(dirname "$0")" && pwd); outbin=$1; c=$here/../chocolate-doom
obj=$(mktemp -d "${TMPDIR:-/tmp}/refobj.XXXXXX"); trap 'rm -rf "$obj"' EXIT
# -ffp-contract=off and SSE2: the low-pass filter's floats round the same way
# on every x86-64 machine. -fwrapv: DOOM relies on wrapping integers.
CFLAGS="-O2 -w -fwrapv -fno-strict-aliasing -ffp-contract=off -fcommon -std=gnu99 ${EXTRA_CFLAGS:-} -I$here -I$here/SDL -I$c/src -I$c/src/doom -I$c/opl"
skip=" i_video.c i_input.c i_joystick.c i_timer.c i_main.c "
i=0
for f in "$c"/src/*.c "$c"/src/doom/*.c "$c"/opl/*.c "$here"/*.c; do
    case "$skip" in *" ${f##*/} "*) continue;; esac
    i=$((i+1))
    gcc $CFLAGS -c "$f" -o "$obj/$i.o" &
    [ $((i % 8)) -ne 0 ] || wait
done
wait
gcc ${EXTRA_CFLAGS:-} -o "$outbin" "$obj"/*.o -Wl,--wrap=M_TempFile,--wrap=Z_Malloc,--wrap=Z_Free,--wrap=Z_ChangeTag2,--wrap=Z_ChangeUser -lm
