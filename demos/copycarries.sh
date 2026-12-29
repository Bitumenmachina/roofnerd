#!/usr/bin/env bash
# What a copy of the job carries when it is sent (contract 499Y; the figures are worked by hand in demos/copycarries.md):
# the takeoff and the party's own prices, and no costs, markup or other party's prices unless the builder says so.
# Made up from end to end. Run from the repository root:  demos/copycarries.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"     # the name kept for this run, not the one of whoever runs it
cd "$T"
B=(--status Known --source "the builder's book")
fail() { echo "FAIL: $*"; exit 1; }
says() { grep -qF -- "$1" <<<"$2" || { echo "$2"; fail "not said: $1"; }; echo "    $1"; }
never() { ! grep -qF -- "$1" <<<"$2" || { echo "$2"; fail "said, and should not be: $1"; }; }
is() { [ "$2" = "$3" ] || fail "$1: got $2, wanted $3"; printf '    %-46s %s\n' "$1" "$2"; }
cost() { "$P" estimate "$1" | awk '/^  Job cost/ {print $3}'; }
in_it() { local f="$1" w; shift; for w in "$@"; do grep -qF -- "$w" "$f" || fail "$f does not hold: $w"; echo "    in $f: $w"; done; }
not_in_it() { local f="$1" w; shift; for w in "$@"; do ! grep -qF -- "$w" "$f" || fail "$f holds: $w"; echo "    not in $f: $w"; done; }
markup() { # file: overhead and profit, as the saved job holds them
  python3 - "$1" <<'PY'
import json, sys
m = json.load(open(sys.argv[1]))["data"][0]["attributes"]["pl::markup"]
print("; ".join(f'{k} {m[k]["value"]} {m[k]["status"]}, {m[k]["source"]}' for k in ("overhead", "profit")))
PY
}

echo "== The job =="
"$P" new job.json "Copy carries (not a real job)" >/dev/null
"$P" level job.json ground --elevation "0 ft" --height "8 ft" "${B[@]}" >/dev/null
"$P" type job.json wall "wall 6 in" --thickness "6 in" "${B[@]}" >/dev/null
W="$("$P" wall job.json level-0002 type-0003 --points "0,0 10,0" --height "8 ft" "${B[@]}" | grep -o 'wall-[0-9]*' | head -1)"
"$P" material job.json "Board 1/2 in" SF >/dev/null
"$P" material job.json "OSB 7/16 in" SF >/dev/null
"$P" set job.json "Board 1/2 in" price 1.37 "${B[@]}" >/dev/null
"$P" set job.json "OSB 7/16 in" price 0.87 "${B[@]}" >/dev/null
"$P" set job.json "Board 1/2 in" price 1.29 --supplier "Ridgeback Supply" --status Known --source "Ridgeback Supply, by phone" >/dev/null
"$P" set job.json "Board 1/2 in" price 1.43 --supplier "Cedar Yard" --status Known --source "Cedar Yard, by phone" >/dev/null
for L in "Board:9" "Sheathing:6" "Lap siding:7"; do
  "$P" line job.json "$W" "${L%:*}" face_area --cost-type material --division "${L#*:}" >/dev/null
done
"$P" set job.json "$W" made_of "Board 1/2 in" --line "Board" >/dev/null
"$P" set job.json "$W" made_of "OSB 7/16 in" --line "Sheathing" >/dev/null
"$P" set job.json "$W" unit_cost 4.17 --line "Lap siding" "${B[@]}" >/dev/null
"$P" set job.json "$W" waste 10 --line "Lap siding" --status Known --source "the crew" >/dev/null
"$P" line job.json "$W" "Hang board" face_area --division 9 >/dev/null
"$P" set job.json "$W" order "40 SF/hr" --line "Hang board" --status Known --source "the crew" >/dev/null
"$P" cost-type job.json "$W" labor --line "Hang board" >/dev/null
"$P" crew job.json 9 61.50 --status Known --source "the builder's payroll" >/dev/null
"$P" set job.json job-0001 overhead 11 "${B[@]}" >/dev/null
"$P" set job.json job-0001 profit 13 "${B[@]}" >/dev/null
"$P" export subcontractor job.json bid.csv --division 9 >/dev/null
python3 - <<'PY'
import csv
rows = list(csv.reader(open("bid.csv", encoding="utf-8-sig")))
head = next(r for r in rows if "Amount" in r)
for r in rows:
    if r and r[0] == "Total":
        r += [""] * (len(head) - len(r)); r[head.index("Amount")] = "913.25"
csv.writer(open("bay.csv", "w", newline="")).writerows(rows)
PY
"$P" import bid job.json bay.csv --from "Bay Interiors" >/dev/null
is "job cost, by hand" "$(cost job.json)" '$669.16'
says '$839.33' "$("$P" estimate job.json)"
in_it job.json Ridgeback 1.29 1.43 "Bay Interiors" 913.25 1.37 0.87 4.17 61.5
cp job.json asitwas.json

echo; echo "== 1. The copy for Cedar Yard =="
OUT="$("$P" copy job.json yard.json --for "Cedar Yard")"; echo "$OUT"
says "a copy for Cedar Yard" "$OUT"
says "1 thing and 4 lines" "$OUT"
says "1 price of Cedar Yard's" "$OUT"
says "no costs, no markup, no other party's prices" "$OUT"
[ "$(wc -l <<<"$OUT")" -le 4 ] || fail "more than four lines"
cmp -s job.json asitwas.json || fail "making a copy changed the job"
says "no hours" "$OUT"
in_it yard.json 1.43 "Lap siding" "Hang board" "SF/hr" face_area
never "2.00 hr" "$("$P" estimate yard.json)"
not_in_it yard.json Ridgeback 1.29 "Bay Interiors" 913.25 1.37 0.87 4.17 61.5 "the builder's payroll"
is "overhead and profit" "$(markup yard.json)" "overhead None Unknown, kept by the builder; profit None Unknown, kept by the builder"
"$P" check yard.json >/dev/null || fail "the copy does not open as a job"
OUT="$("$P" estimate yard.json)"
says "The price was not sent with this copy" "$OUT"; never "kept by the builder" "$OUT"
says "88.00 SF" "$OUT"
OUT="$("$P" compare job.json yard.json)"
says "things: 0 added, 0 removed, 0 changed, 0 both changed" "$OUT"
says "lines: 0 added, 0 removed, 0 changed, 0 both changed" "$OUT"
says "nothing to take" "$("$P" take job.json yard.json --all)"
cmp -s job.json asitwas.json || fail "an untouched copy changed the job"
echo "    the job's bytes are as they were"

echo; echo "== 2. Cedar Yard changes one quantity and prices one line =="
"$P" set yard.json "$W" quantity "face_area * 2" --line "Sheathing" --status Known --source "both sides" >/dev/null
"$P" set yard.json "$W" unit_cost 1.55 --line "Board" --status Known --source "our list" >/dev/null
OUT="$("$P" compare job.json yard.json)"; echo "$OUT"
says "line Sheathing, quantity" "$OUT"
says 'job cost $669.16 now, $738.76 with this taken' "$OUT"
says "priced    Board 1/2 in" "$OUT"
says "Cedar Yard's price: \$1.43/SF; in the copy \$1.55/SF" "$OUT"
says "by Cedar Yard: our list" "$OUT"
says "things: 0 added, 0 removed, 0 changed, 0 both changed, 1 priced" "$OUT"
says "lines: 0 added, 0 removed, 1 changed, 0 both changed" "$OUT"
OUT="$("$P" take job.json yard.json --all)"; echo "$OUT"
says 'the job cost was $669.16 and is now $738.76' "$OUT"
is "job cost by the estimate, by hand" "$(cost job.json)" '$738.76'
says '$926.62' "$("$P" estimate job.json)"
in_it job.json 1.55 1.29 1.37 0.87 4.17 61.5 "Bay Interiors" 913.25
is "overhead and profit" "$(markup job.json)" "overhead 11.0 Known, the builder's book; profit 13.0 Known, the builder's book"
not_in_it job.json "kept by the builder"
OUT="$("$P" compare job.json yard.json)"
never "priced  " "$OUT"
echo "-- a price on a line that has the builder's own waits for the builder's word"
"$P" set yard.json "$W" unit_cost 3.95 --line "Lap siding" --status Known --source "our list" >/dev/null
OUT="$("$P" take job.json yard.json --all)"; echo "$OUT"
says "the job's own price stands" "$OUT"
says "--use-copy \"$W: Lap siding, unit cost\"" "$OUT"
is "job cost, not moved" "$(cost job.json)" '$738.76'
"$P" take job.json yard.json --use-copy "$W: Lap siding, unit cost" >/dev/null
is "job cost at Cedar Yard's siding" "$(cost job.json)" '$719.40'
"$P" check job.json >/dev/null || fail "check"

echo; echo "== 3. When the builder sends more =="
cp asitwas.json job.json
OUT="$("$P" copy job.json costs.json --for "Cedar Yard" --with costs)"; echo "$OUT"
says "unit costs and labor rates, hours, overhead, profit and the price, \$839.33" "$OUT"
says "it has no other party's prices" "$OUT"
in_it costs.json 1.43 1.37 0.87 4.17 61.5
not_in_it costs.json Ridgeback 1.29 "Bay Interiors" 913.25
is "overhead and profit" "$(markup costs.json)" "overhead 11.0 Known, the builder's book; profit 13.0 Known, the builder's book"
is "the copy's job cost" "$(cost costs.json)" '$669.16'
says '$839.33' "$("$P" estimate costs.json)"
OUT="$("$P" copy job.json price.json --for "Cedar Yard" --with price)"; echo "$OUT"
says "the price, \$839.33, and each part's price" "$OUT"
says "no hours, no costs, no markup, no other party's prices" "$OUT"
in_it price.json 1.43 839.33
not_in_it price.json Ridgeback 1.29 "Bay Interiors" 913.25 1.37 0.87 4.17 61.5 "the builder's payroll"
is "overhead and profit" "$(markup price.json)" "overhead None Unknown, kept by the builder; profit None Unknown, kept by the builder"
says '$839.33' "$("$P" estimate price.json)"
for F in costs price; do
  says "nothing to take" "$("$P" take job.json "$F.json" --all)"
  cmp -s job.json asitwas.json || fail "an untouched copy changed the job"
done
if OUT="$("$P" copy job.json no.json --for "Cedar Yard" --with quotes 2>&1)"; then fail "--with quotes was taken"; fi
says "--with" "$OUT"
[ ! -e no.json ] || fail "a refused copy was written"

echo; echo "demos/copycarries.sh: all as worked by hand"
