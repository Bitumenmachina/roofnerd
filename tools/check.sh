#!/usr/bin/env bash
# The whole check of the command line's side, as the lead runs it before work is accepted.
#   tools/check.sh            the six crates' tests, every command-line demonstration, the gates,
#                             the licences, the port map (when BIMCRAFT names BIMCraft's source),
#                             and the sample whole house's checksum
#   tools/check.sh --window   the window's own tests as well (a long build the first time)
# Run from the root. Each test program is built, run and deleted before the next: the model's
# test programs together are over 6 GB. Every cargo command and every demonstration waits for a
# timed window run to end (tools/quiet.sh), and a window run waits for a demonstration going. It writes target/check/summary.txt and one log for each demonstration, and
# ends with status 0 only if nothing failed.
set -u
cd "$(dirname "$0")/.." || exit 1
HOUSE=ea720735ebadb007   # (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling (contract 488F2a point 4): the 16 lines of the sample's 8 outside walls over the ground name the outside figures; 4ef18e97639121c1 before call 505: the roof's eave height, 19 ft to 18.625, on the roof and its four planes; 945f47204b9a39b0 before call 464: the walls' face figures and the rows that name them, call 483 point 4; 880d9fd3... before call 409) sha256 of `buildos sixteen`, first 16: it moves only with a decision written first
OUT=target/check; rm -rf "$OUT"; mkdir -p "$OUT"
T="${CARGO_TARGET_DIR:-target}"
crates="buildos-world buildos buildos-sheets buildos-ifc buildos-roofing buildos-plans buildos-files buildos-bodies"
[ "${1:-}" = --window ] && crates="$crates buildos-app"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
clean() { find "$T/debug/deps" -maxdepth 1 -type f -executable ! -name '*.so' ! -name 'buildos-*' -size +20M -delete 2>/dev/null; }
bad=0
LOCK="${BUILDOS_LOCK:-/tmp/buildos-window.lock}"; . tools/window-lock.inc; trap 'rm -f "$LOCK.busy"' EXIT
{
  echo "on $(git rev-parse --short HEAD)$(git diff --quiet HEAD -- . || echo ' with changes not committed'), $(date -u +%F' '%H:%M) UTC"
  for c in $crates; do
    d=$(cargo metadata --no-deps --format-version 1 2>/dev/null | python3 -c "import sys,json,os; print([os.path.dirname(p['manifest_path']) for p in json.load(sys.stdin)['packages'] if p['name']=='$c'][0])")
    # A crate's own tests are in its library, its programs, or both. Asked for a library it does not have, cargo stops and runs nothing:
    # the command line's and the window's own tests were never run here until call 499 (the commit's check ran them). Ask for what is there.
    own=$(cargo metadata --no-deps --format-version 1 2>/dev/null | python3 -c "import sys,json; k={x for p in json.load(sys.stdin)['packages'] if p['name']=='$c' for t in p['targets'] for x in t['kind']}; print(' '.join(f for f,w in (('--lib',{'lib','rlib','cdylib','proc-macro'}),('--bins',{'bin'})) if k & w))")
    [ -n "$own" ] || { echo "$c: neither a library nor a program is found in it"; bad=1; continue; }
    # shellcheck disable=SC2086
    { tools/quiet.sh cargo test -p "$c" -j"${JOBS:-2}" $own 2>&1; clean
      for t in "$d"/tests/*.rs; do [ -e "$t" ] || continue
        tools/quiet.sh cargo test -p "$c" -j"${JOBS:-2}" --test "$(basename "$t" .rs)" 2>&1; clean
      done
    } | grep -E '^test result|FAILED|panicked|^error' \
      | awk -v c="$c" '/test result/ {p+=$4; f+=$6; i+=$8; next} {print c": "$0; e=1} END {print c, p+0, "passed", f+0, "failed", i+0, "ignored"; exit (f>0 || e || p==0)}' || bad=1
  done
  tools/quiet.sh cargo build -p buildos -j"${JOBS:-2}" >/dev/null 2>&1 || { echo "the command line does not build"; bad=1; }
  # demos/scan-files.sh takes this example from beside the program it is given and never builds (call 353).
  tools/quiet.sh cargo build -p buildos-plans --example made-up-scan-files -j"${JOBS:-2}" >/dev/null 2>&1 || { echo "the example that writes scan files does not build"; bad=1; }
  export BUILDOS_BIN="$PWD/$T/debug"; case $T in /*) BUILDOS_BIN="$T/debug";; esac
  pass=0; fail=""
  for f in demos/*.sh; do
    n=$(basename "$f" .sh)
    case $n in window|field-job) continue;; esac
    grep -q 'buildos-app\|open_window\|xvfb\|xdotool' "$f" && continue
    # Not beside a timed window demonstration: wait for the lock, say this one is running, and give way if a window run took the lock meanwhile.
    while :; do tools/quiet.sh true; touch "$LOCK.busy"; lock_held "$LOCK" || break; rm -f "$LOCK.busy"; done
    if timeout 900 bash "$f" > "$OUT/$n.log" 2>&1 && ! grep -q 'FAIL' "$OUT/$n.log"; then pass=$((pass+1)); else fail="$fail $n"; fi
    rm -f "$LOCK.busy"
  done
  echo "command-line demonstrations: $pass passed; failed:${fail:- none}"; [ -z "$fail" ] || bad=1
  for g in gate-language.sh gate-egress.sh gate-name.sh "gate-clientdata.sh --all"; do ( bash tools/$g >/dev/null 2>&1 ) && echo "$g: pass" || { echo "$g: FAIL"; bad=1; }; done
  bash tools/licenses.sh >/dev/null 2>&1 && echo "licences: pass" || { echo "licences: FAIL"; bad=1; }
  bash tools/window-lock-check.sh >/dev/null 2>&1 && echo "window lock: pass" || { echo "window lock: FAIL"; bad=1; }
  if [ -n "${BIMCRAFT:-}" ]; then bash tools/portmap.sh >/dev/null 2>&1 && echo "port map: pass" || { echo "port map: FAIL"; bad=1; }; else echo "port map: not run (BIMCRAFT does not name BIMCraft's source)"; fi
  "$BUILDOS_BIN/buildos" sixteen "$OUT/sixteen.json" >/dev/null 2>&1
  h=$(sha256sum "$OUT/sixteen.json" 2>/dev/null | cut -c1-16)
  [ "$h" = "$HOUSE" ] && echo "the sample whole house: $h, as it was" || { echo "the sample whole house: $h, NOT $HOUSE"; bad=1; }
  [ $bad = 0 ] && echo "check: PASS" || echo "check: FAIL"
} 2>&1 | tee "$OUT/summary.txt"
grep -q '^check: PASS' "$OUT/summary.txt"
