#!/usr/bin/env bash
# A reading is not changed by the next reading (call 551; contract 543M ruling 1).
# Run from the repository root:  demos/tworeadings.sh
# The job and every figure are made up and live in a temporary folder. The figures are worked by hand in demos/tworeadings.md.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
says() { if grep -qF -- "$2" "$1"; then printf '    %s\n' "$2"; else echo "FAIL: it does not say: $2"; sed 's/^/      | /' "$1" | head -12; FAILS=$((FAILS + 1)); fi; }
lacks() { if grep -qF -- "$2" "$1"; then echo "FAIL: it says: $2"; FAILS=$((FAILS + 1)); else printf '    (not said: %s)\n' "$2"; fi; }
A=(--status Assumed --source "made-up plan")
TAPE=(--source "JM with a tape" --on 2026-12-20)
roof() { "$P" new "$1" "Two readings (not a real job)" >/dev/null; "$P" level "$1" ground --elevation "0 ft" --height "9 ft" "${A[@]}" >/dev/null
  "$P" roof "$1" "Main roof" --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "8 ft" --overhang "1 ft" "${A[@]}" | grep -oE 'roof-[0-9]+' | head -1; }

echo "== 1. The eaves taped, then the overhang: the eaves stay as taped =="
J="$T/job.json"; R="$(roof "$J")"
"$P" takeoff "$J" > "$T/t0.txt"; says "$T/t0.txt" "523.24 SF"
"$P" measure "$J" "$R" "eave height" "8 ft 2 in" "${TAPE[@]}" > "$T/eave.txt"; says "$T/eave.txt" "eave height is 8' 2\", measured (it was 8 ft, Assumed: made-up plan)"
"$P" measure "$J" "$R" "overhang" "1 ft 4 in" "${TAPE[@]}" > "$T/over.txt"
says "$T/over.txt" "overhang is 1' 4\", measured (it was 1 ft, Assumed: made-up plan)"
says "$T/over.txt" "The eave line moved 4 in out; eave height stays 8 ft 2 in as measured: the roof is 2 in higher at the walls"
lacks "$T/over.txt" "was 8 ft 2 in"
"$P" show "$J" "$R" > "$T/show.txt"
says "$T/show.txt" "eave height      8' 2\"  (JM with a tape, measured 2026-12-20)"
says "$T/show.txt" "overhang         1' 4\"  (JM with a tape, measured 2026-12-20)"
lacks "$T/show.txt" "moved with the overhang"
"$P" takeoff "$J" > "$T/t1.txt"; says "$T/t1.txt" "556.53 SF"

echo "== 2. The overhang taped in again: the eaves still as taped, the roof lower at the walls =="
"$P" measure "$J" "$R" "overhang" "1 ft" "${TAPE[@]}" > "$T/back.txt"
says "$T/back.txt" "The eave line moved 4 in in; eave height stays 8 ft 2 in as measured: the roof is 2 in lower at the walls"
"$P" takeoff "$J" > "$T/t2.txt"; says "$T/t2.txt" "523.24 SF"

echo "== 3. A roof whose eaves nobody taped is carried as call 511 has it =="
U="$T/other.json"; R="$(roof "$U")"
"$P" measure "$U" "$R" "overhang" "1 ft 4 in" "${TAPE[@]}" > "$T/carry.txt"
says "$T/carry.txt" "The eave line moved 4 in out; eave height 7 ft 10 in, was 8 ft"
"$P" takeoff "$U" > "$T/t3.txt"; says "$T/t3.txt" "556.53 SF"

if [ "$FAILS" -gt 0 ]; then echo "tworeadings: $FAILS FAIL"; exit 1; fi
echo "tworeadings: every check holds"
