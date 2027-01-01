#!/usr/bin/env bash
# Every dollar the estimate marks in doubt by its thing is on a row of the list to verify (call 550), and a door's hand carries what is
# ordered by it (call 564); the figures are worked by hand in demos/listwhole.md. The house is made up. Every check is made and the count of those that failed is at the end.
# Run from the repository root:  demos/listwhole.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
cd "$T"
BAD=0
fail() { echo "  FAIL: $*"; BAD=$((BAD + 1)); }
says() { if grep -qF -- "$1" <<<"$2"; then echo "    $1"; else fail "not said: $1"; fi; }
is() { if [ "$2" = "$3" ]; then printf '    %-58s %s\n' "$1" "$2"; else fail "$1: got $2, by hand $3"; fi; }

"$P" sixteen h.json >/dev/null
EST="$("$P" estimate h.json)"; LIST="$("$P" vif h.json)"

echo "== The estimate marks every duct's and the cable's line in doubt =="
# Each priced line of the two kinds, and how many of them carry the mark; their sum, to the cent.
is "lines of ductwork and cable" "$(grep -cE '^  (Ductwork, installed|Cable, pulled) ' <<<"$EST")" 39
is "of them marked ~" "$(grep -E '^  (Ductwork, installed|Cable, pulled) ' <<<"$EST" | grep -c '~\$')" 39
is "their sum" "$(grep -E '^  (Ductwork, installed|Cable, pulled) ' <<<"$EST" | grep -oE '~\$[0-9,.]+$' | tr -d '~$,' | awk '{s += $1} END {printf "%.2f", s}')" 4186.90

echo "== A duct's own page marks its money as the estimate does (call 553) =="
ONE="$("$P" show h.json duct-0102)"
says "= ~ extension: Ductwork, installed 306 \$" "$ONE"
says "= ~ comes to, detail 306 \$" "$ONE"
says "=   true length      17 LF" "$ONE"
is "ductwork extensions marked ~ on the whole job's page" "$("$P" show h.json | grep -c '= ~ extension: Ductwork, installed')" 23

echo "== Each of their types' rows says its dollars =="
says "VIF list (verify in field): 90 items, ~\$29,586.20 cost impact on 108 line items, each counted once." "$LIST"
says 'Duct 6 in round, assumed [type-0105] (type): ~$1,501.20, 13 lines' "$LIST"
says 'Duct 12 in × 8 in, assumed [type-0116] (type): ~$1,043.10, 3 lines' "$LIST"
says 'Duct 16 in × 8 in, assumed [type-0097] (type): ~$511.20, 3 lines' "$LIST"
says 'Duct 20 in × 10 in, assumed [type-0137] (type): ~$399.55, 3 lines' "$LIST"
says 'Cable 0.4 in round, assumed [type-0261] (type): ~$389.85, 16 lines' "$LIST"
says 'Duct 14 in × 8 in, assumed [type-0103] (type): ~$342.00, 1 line' "$LIST"
is "types' rows that say no cost impact" "$(grep -c '(type): no cost impact' <<<"$LIST" || true)" 0

echo "== A size measured takes its lines off the list =="
# The 14 in by 8 in duct is one line, $342.00: its type found as drawn, the row is gone and the list is that much less.
"$P" measure h.json type-0103 width same --source "RK with the tape" >/dev/null
says "clash confirmed, now a finding" "$("$P" measure h.json type-0103 depth same --source "RK with the tape")"
# Two rows leave: the type's, and the duct's clash with a partition, which is a finding now that everything it rests on is Known.
says "VIF list (verify in field): 88 items, ~\$29,244.20 cost impact on 107 line items, each counted once." "$("$P" vif h.json)"
is "the price has not moved" "$("$P" estimate h.json | awk '/^  PRICE/ {print $2}')" '~$468,909.98'

echo "== A door's hand carries its unit and hardware, and nothing else (call 564) =="
says '  front door [door-0019] (door), on first floor: $2,585.00, 2 lines' "$LIST"
is "inside doors at \$825.00 on 2 lines" "$(grep -cE '\(door\), on (first|second) floor: \$825\.00, 2 lines' <<<"$LIST" || true)" 8
ROW="$("$P" vif h.json --row door-0019)"
says 'front door [door-0019]: Entry door, mahogany, six panel, prehung  $2,400.00' "$ROW"
says 'front door [door-0019]: Door hardware' "$ROW"
is "its casing on the row" "$(grep -c 'Casing' <<<"$ROW" || true)" 0
# The house priced from assemblies: the front door's row was $4,518.64 on 9 lines, four of them its wall's.
"$P" sixteen a.json --assembled >/dev/null; ALIST="$("$P" vif a.json)"
says "VIF list (verify in field): 99 items, ~\$22,864.89 cost impact on 77 line items, each counted once." "$ALIST"
says '  front door [door-0019] (door), on first floor: ~$2,295.00, 2 lines' "$ALIST"
is "inside doors at \$455.00 on 2 lines" "$(grep -cE '\(door\), on (first|second) floor: ~\$455\.00, 2 lines' <<<"$ALIST" || true)" 8
is "rows of a door's hand that carry a wall's line" "$(for d in door-0019 door-0034 door-0038; do "$P" vif a.json --row $d; done | grep -c 'wall-' || true)" 0
# Its hand said, the row leaves with its two lines; the wall's stud count is as unsure as it was.
"$P" set a.json door-0019 hinge first --status Known --source "a made-up reading" >/dev/null
"$P" set a.json door-0019 swing left --status Known --source "a made-up reading" >/dev/null
says "VIF list (verify in field): 98 items, ~\$20,569.89 cost impact on 75 line items, each counted once." "$("$P" vif a.json)"
says "= ~ studs            51 EA" "$("$P" show a.json wall-0010)"

echo "== The recap says its Assumed and its Unknown dollars apart (call 565) =="
is "subcontract lines marked ~" "$(grep -F '[Subcontract]' <<<"$EST" | grep -cE '~\$[0-9,]+\.[0-9]{2}$' || true)" 81
is "subcontract lines marked ?" "$(grep -F '[Subcontract]' <<<"$EST" | grep -cE '\?\$[0-9,]+\.[0-9]{2}$' || true)" 5
is "the five come to" "$(grep -F '[Subcontract]' <<<"$EST" | grep -oE '\?\$[0-9,]+\.[0-9]{2}$' | tr -d '?$,' | awk '{s+=$1} END {printf "%.2f", s}')" 165.30
says '  Subcontract           ~$142,907.22   190 lines' "$EST"
says '                          $19,868.90   of it Assumed' "$EST"
says '                             $165.30   of it Unknown' "$EST"
is "totals that call Unknown dollars Assumed" "$(grep -c '20,034.20' <<<"$EST" || true)" 0
# The foot of the list written out, in the head's words.
"$P" sixteen f.json >/dev/null; "$P" export field-sheet f.json f.csv >/dev/null
says 'Rows share line items: do not add them up. Each counted once, ~$29,586.20 cost impact on 108 line items.' "$(cat f.csv)"

echo "== Each row says where, as the clash list says a place (call 566) =="
W="$("$P" vif f.json)"
# The line that says where, of the row whose first line has these words.
under() { awk -v row="$1" 'index($0, row) == 1 { on = 1; next } on && /^      (at|on): / { print; exit } on && /^  [^ ]/ { exit }' <<<"$W"; }
is "air handler" "$(under '  air handler [equipment-0095]')" "      at: first floor, utility, 4' 10\" E, 2' 9\" N of the SW corner"
is "water heater" "$(under '  water heater [equipment-0152] (equipment)')" "      at: first floor, utility, 2' 5\" E, 4' 2\" N of the SW corner"
is "heat pump" "$(under '  heat pump [equipment-0096]')" "      at: first floor, outside, by office, 18' 10\" E, 8' 10\" N of the SW corner"
is "the door of the partition at 14" "$(under '  door [door-0038] (door)')" "      at: first floor, in the wall of kitchen, 13' 9\" E, 9' 1\" N of the SW corner"
is "front door" "$(under '  front door [door-0019]')" "      at: first floor, in the wall of living room, 19' 9\" E, 0' 3\" S of the SW corner"
is "a type's row names its things" "$(under '  Duct 20 in × 10 in, assumed [type-0137]')" "      on: first floor: return riser (2 pieces); first-floor return"
# Every row: its first line, then the line that says where.
is "rows (90 on the list, 3 hard clashes all Known)" "$(grep -cE '^  [^ ].*\[[a-z]+-[0-9]+\]' <<<"$W")" 93
is "rows with a place under them" "$(grep -cE '^      (at|on): ' <<<"$W")" 93
# A clash's row is where `clashes` says the clash is, letter for letter.
C="$("$P" clashes f.json)"
N=0; while IFS= read -r at; do grep -qF -- "; ${at#      at: }" <<<"$C" && N=$((N+1)); done < <(grep -A1 -E '^  .* and .* (overlap|in the door)' <<<"$W" | grep -E '^      at: ')
is "clash rows said as the clash list says them" "$N" "$(grep -cE '^  .* and .* (overlap|in the door)' <<<"$W")"
# The field's sheet: the Location of every row.
python3 - f.csv <<'PY' || fail "the field sheet's Location"
import csv, sys
rows = list(csv.reader(open(sys.argv[1])))
head = next(i for i, r in enumerate(rows) if r and r[0] == "Location")
body = [r for r in rows[head + 1:] if len(r) > 1 and r[1]]
bare = [r[1] for r in body if r[0] in ("", "first floor", "second floor")]
print(f"    the field sheet: {len(body)} rows, {len(bare)} with no place")
one = [r[0] for r in body if r[1] == "air handler"]
assert not bare and len(body) == 123, (len(body), bare[:3])
assert one and all(x == "first floor, utility, 4' 10\" E, 2' 9\" N of the SW corner" for x in one), one
PY

echo
if [ "$BAD" = 0 ]; then echo "listwhole: every check holds"; else echo "listwhole: $BAD checks failed"; exit 1; fi
