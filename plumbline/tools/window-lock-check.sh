#!/usr/bin/env bash
# The window's lock is nobody's once its holder is gone, and a living holder's is still held (call 356).
#   tools/window-lock-check.sh        from plumbline/; about a minute; on a lock of its own, never the real one
set -u
cd "$(dirname "$0")/.." || exit 1
T=$(mktemp -d); export BUILDOS_LOCK="$T/lock"; bad=0
sleep 300 & alive=$!
trap 'kill $alive 2>/dev/null; rm -rf "$T"' EXIT
say() { if [ "$1" = "$2" ]; then echo "PASS $3"; else echo "FAIL $3 (ended $1, wanted $2)"; bad=1; fi; }
quiet() { timeout 20 tools/quiet.sh true; echo $?; }
( exit 0 ) & gone=$!; wait $gone
echo "$gone" > "$BUILDOS_LOCK";                     say "$(quiet)" 0   "a command goes on past a lock whose holder is gone"
echo "$alive" > "$BUILDOS_LOCK";                    say "$(quiet)" 124 "a command waits on a lock a living call holds"
: > "$BUILDOS_LOCK"; touch -d '-3 minutes' "$BUILDOS_LOCK"; say "$(quiet)" 0   "a command goes on past an old lock that names nobody"
: > "$BUILDOS_LOCK";                                say "$(quiet)" 124 "a command waits on a lock just made that names nobody yet"
# A window run takes a dead holder's lock, holds its own process in it while it runs, and puts it down at its end.
mkdir -p "$T/bin" "$T/from" "$T/out"
printf '#!/bin/sh\nexit 0\n' > "$T/bin/plumbline"; cp "$T/bin/plumbline" "$T/bin/plumbline-app"; chmod +x "$T/bin/plumbline" "$T/bin/plumbline-app"
printf 'p=$(cat "$BUILDOS_LOCK") && kill -0 "$p"\n' > "$T/from/held.sh"
echo "$gone" > "$BUILDOS_LOCK"
PLUMBLINE_BIN="$T/bin" WINDOW_RUN_FROM="$T/from" WINDOW_RUN_OUT="$T/out" timeout 120 tools/window-run.sh held > "$T/run.txt" 2>&1
say $? 0 "a window run takes a lock whose holder is gone, and holds its own process in it"
[ -e "$BUILDOS_LOCK" ]; say $? 1 "the window run puts its lock down at its end"
echo "$alive" > "$BUILDOS_LOCK"
PLUMBLINE_BIN="$T/bin" WINDOW_RUN_FROM="$T/from" WINDOW_RUN_OUT="$T/out" timeout 40 tools/window-run.sh held > "$T/run.txt" 2>&1
say $? 124 "a window run waits on a lock a living call holds"
[ "$(cat "$BUILDOS_LOCK")" = "$alive" ]; say $? 0 "and leaves that lock as it was"
exit $bad
