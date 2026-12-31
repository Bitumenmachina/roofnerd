#!/usr/bin/env bash
# A count says how sure it is (DECISIONS.md call 542, contract 542D): the figures by hand are in demos/countsure.md, written before it
# was built. At the command line, from an empty job and from the sample house; every name and price is made up.
# Run from the root:  demos/countsure.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4: $2" || check "$1" no "$4: $2, by hand $3"; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3 (it says: $(tr '\n' '|' <<<"$2" | cut -c1-260))"; fi; }
# Refused, in one line, and the job as it was: `refused <point> <the arguments>`; what it said is in SAID.
refused() {
  local point="$1" was rc; shift; was="$(sha256sum < "$J")"
  SAID="$("$P" "$@" 2>&1)"; rc=$?
  check "$point" "$([ $rc != 0 ] && [ "$(sha256sum < "$J")" = "$was" ] && [ "$(grep -c . <<<"$SAID")" = 1 ] && echo yes || echo no)" "refused: $SAID"
}
# A takeoff's counts of openings and of what is placed, a line each, without the names.
counts() { grep -E '^    ([?~]?[0-9]+ (pieces? of equipment|fixtures?|furnishings?): |doors )' <<<"$1" | sed -E 's/^ +//; s/: .*//'; }
K=(--status Known --source "made-up plan")
G=(--status Assumed --source "a guess")
J="$T/j.json"
"$P" new "$J" "A made-up cabin" >/dev/null
"$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}" >/dev/null
"$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${K[@]}" >/dev/null
"$P" wall "$J" Main "Outside, 6 in" --points "0,0 20,0" --height "9 ft" "${K[@]}" >/dev/null

echo "== c1. A bare count, not said how sure"
refused c1 line "$J" job "Survey stakes" "4 EA" --cost-type material; EACH="$SAID"
refused c1 line "$J" job "Survey stakes" 4 --cost-type material
is c1 "$SAID" "$EACH" "the words"
has c1 "$SAID" "--status: Known or Assumed?"

echo "== c2. Said to be a guess"
"$P" line "$J" job "Survey stakes" 4 --cost-type material "${G[@]}" >/dev/null 2>&1 && check c2 yes "taken" || check c2 no "refused"
"$P" set "$J" job unit_cost '$100' --line "Survey stakes" "${K[@]}" >/dev/null 2>&1
"$P" export estimate "$J" "$T/e.csv" >/dev/null 2>&1
ROW="$(grep -F "Survey stakes" "$T/e.csv")"
has c2 "$ROW" "Survey stakes,Material,4,EA,100,400.00,Assumed,"
has c2 "$("$P" show "$J")" "measured: Survey stakes: 4 EA (a guess)"
VIF="$("$P" vif "$J" 2>&1)"
has c2 "$VIF" "~\"Survey stakes\" (4 EA)"
has c2 "$VIF" '$400.00'

echo "== c3. A formula"
refused c3 line "$J" "wall 1" Wrap "face_area*1.1" --cost-type material "${G[@]}"
"$P" line "$J" "wall 1" Wrap "face_area*1.1" --cost-type material >/dev/null 2>&1 && check c3 yes "taken with no status" || check c3 no "refused with no status"
"$P" export estimate "$J" "$T/e.csv" >/dev/null 2>&1
has c3 "$(grep -F Wrap "$T/e.csv")" "Wrap,Material,198,SF,"

echo "== c4. The sample from its BIM file, as Assumed"
S="$T/s.json"; "$P" sixteen "$S" >/dev/null; "$P" export ifc "$S" "$T/h.ifc" >/dev/null 2>&1
"$P" new "$T/r.json" "A made-up house" >/dev/null
"$P" import ifc "$T/r.json" "$T/h.ifc" --status Assumed --source "designer model" >/dev/null 2>&1
is c4 "$(counts "$("$P" takeoff "$T/r.json")" | paste -sd'|')" "doors 0, windows 0|doors ~5, windows ~8|~5 pieces of equipment|~13 fixtures|doors ~4, windows ~9|~9 fixtures" "its counts"
"$P" export page "$T/r.json" "$T/r.html" --for architect >/dev/null 2>&1
folds() { python3 -I -c 'import re, sys
page = open(sys.argv[1], encoding="utf-8").read()
said = [re.sub(r"<[^>]+>", " ", m) for m in re.findall(r"<summary>(.*?)</summary>", page, re.S)]
want = ("Doors ", "Windows ", "Pieces of equipment ", "Fixtures ")
print("|".join(" ".join(s.split()) for s in said if s.strip().startswith(want)))' "$1"; }
is c4 "$(folds "$T/r.html")" "Doors 5 Assumed 5|Windows 8 Assumed 8|Pieces of equipment 5 Assumed 5|Fixtures 13 Assumed 13|Windows 9 Assumed 9|Doors 4 Assumed 4|Fixtures 9 Assumed 9" "its page"

echo "== c5. The sample as it is drawn"
TAKEOFF="$("$P" takeoff "$S")"
is c5 "$(counts "$TAKEOFF" | paste -sd'|')" "doors 5, windows 8|~5 pieces of equipment|13 fixtures|doors 4, windows 9|9 fixtures|doors 0, windows 0" "its counts"
"$P" export page "$S" "$T/s.html" --for architect >/dev/null 2>&1
is c5 "$(folds "$T/s.html")" "Doors 5|Windows 8|Pieces of equipment 3 Assumed 5|Fixtures 13|Windows 9|Doors 4|Fixtures 9" "its page"

echo "== c6. The samples' files"
"$P" sixteen "$T/a.json" --assembled >/dev/null
is c6 "$(sha256sum < "$S" | cut -c1-16)" "$(sed -nE 's/^HOUSE=([0-9a-f]{16}).*/\1/p' tools/check.sh)" "the sample"
is c6 "$(sha256sum < "$T/a.json" | cut -c1-16)" "bcaef06fc879dcbf" "the sample, assembled"

echo
if [ "$FAILS" = 0 ]; then echo "countsure: every point passes"; else echo "countsure: $FAILS FAIL"; exit 1; fi
