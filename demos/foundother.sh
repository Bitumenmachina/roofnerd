#!/usr/bin/env bash
# The field says it is another thing: the old price is said until someone prices it (contract 542E; the figures are worked by hand in
# demos/foundother.md). Made up from end to end. Run from the repository root:  demos/foundother.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
HOUSE="$(sed -n 's/^HOUSE=\([0-9a-f]*\).*/\1/p' tools/check.sh)"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"
cd "$T"
BAD=0
fail() { echo "FAIL: $*"; BAD=$((BAD + 1)); }
one() { tr -s ' \n' ' ' <<<"$1"; }
says() { if grep -qF -- "$1" <<<"$(one "$2")"; then echo "    $1"; else fail "not said: $1"; fi; }
never() { if grep -qF -- "$1" <<<"$(one "$2")"; then fail "said, and should not be: $1"; fi; }
# The field's sheet with As found written on the air handler's rows: what it is, and its size.
filled() {
  python3 -I - "$1" "$2" "$3" "$4" <<'PY'
import csv, sys
blank, out, what, size = sys.argv[1:]
rows = list(csv.reader(open(blank, newline="", encoding="utf-8-sig")))
found, by, on, ref = (rows[0].index(h) for h in ("As found", "Measured by", "On", "Reference"))
wrote = 0
for r in rows[1:]:
    said = {"95 what it is": what, "95 size": size}.get(r[ref] if len(r) > ref else "", "")
    if said:
        r[found], r[by], r[on] = said, "J. Moss", "2026-12-28"
        wrote += 1
assert wrote == sum(bool(x) for x in (what, size)), "the sheet has no row for the air handler"
csv.writer(open(out, "w", newline="", encoding="utf-8")).writerows(rows)
PY
}
book() { "$P" export estimate "$1" book.xlsx >/dev/null; python3 -I -c 'import zipfile,sys; z=zipfile.ZipFile("book.xlsx"); print(" ".join(z.read(n).decode("utf-8","replace") for n in z.namelist() if n.endswith(".xml")))'; }
sheet() { "$P" export estimate "$1" est.csv >/dev/null; cat est.csv; }
UNIT="Air handler"
STILL="still priced as $UNIT, vertical: 1 line, \$4,300.00; price it as found"
ASK="riced as $UNIT, vertical; found $UNIT, horizontal: price it"
ALL='90 items, ~$30,546.20 cost impact on 116 line items'
LESS='89 items, ~$26,246.20 cost impact on 115 line items'
settled() { # the file, its price
  says "$LESS" "$("$P" vif "$1")"; never "$ASK" "$("$P" vif "$1")"; never "[equipment-0095]" "$("$P" vif "$1")"
  OUT="$("$P" estimate "$1")"; says "$2" "$OUT"; never "$ASK" "$OUT"; never "$ASK" "$(sheet "$1")"
}

"$P" sixteen s.json >/dev/null
says "$ALL" "$("$P" vif s.json)"
"$P" export field-sheet s.json blank.csv >/dev/null

echo "== 1. The field's sheet: another unit =="
filled blank.csv found.csv "$UNIT, horizontal" same
cp s.json job.json
OUT="$("$P" import field-sheet job.json found.csv)"; says "air handler is $UNIT, horizontal, found on site" "$OUT"; says "it is called $UNIT, horizontal now" "$OUT"; never "what it is is" "$OUT"; says "$STILL" "$OUT"; says 'the price is $468,909.98, as it was' "$OUT"
OUT="$("$P" vif job.json)"; says "$ALL" "$OUT"; says 'Air handler, horizontal [equipment-0095] (equipment), on first floor: ~$4,300.00, 1 line' "$OUT"; says "$ASK" "$OUT"
[ "$(grep -cF "$ASK" <<<"$OUT")" = 1 ] || fail "the list has more than one row for it"
OUT="$("$P" estimate job.json)"; says "$ASK" "$OUT"; says 'PRICE ~$468,909.98' "$OUT"
says "$ASK" "$(sheet job.json)"
says "$ASK" "$(book job.json)"
says "$ASK" "$("$P" export field-sheet job.json again.csv)"

echo; echo "== 2. The line is priced: \$4,650.00 =="
cp job.json new.json
"$P" set new.json equipment-0095 unit_cost '$4,650' --status Known --source "a made-up quote for the horizontal unit" >/dev/null
settled new.json 'PRICE ~$469,325.78'

echo; echo "== 3. The same figure, said to stand =="
cp job.json same.json
"$P" set same.json equipment-0095 unit_cost '$4,300' --status Known --source "the made-up yard: the same for either unit" >/dev/null
settled same.json 'PRICE ~$468,909.98'

echo; echo "== 4. Measured by hand, and found to be the first after all =="
cp s.json typed.json
OUT="$("$P" measure typed.json equipment-0095 "what it is" "$UNIT, horizontal" --source "J. Moss, on site")"; says "$STILL" "$OUT"
says "$ASK" "$("$P" vif typed.json)"
OUT="$("$P" measure typed.json equipment-0095 "what it is" "$UNIT, vertical" --source "J. Moss, looked again")"; never "still priced as" "$OUT"
never "$ASK" "$("$P" vif typed.json)"

echo; echo "== 5. On a copy, and the copy taken =="
"$P" copy s.json copy.json --for "Reed Air (HVAC)" >/dev/null
"$P" measure copy.json equipment-0095 "what it is" "$UNIT, horizontal" --source "Reed Air, on site" >/dev/null
cp s.json back.json
OUT="$("$P" take back.json copy.json --all)"; says "$STILL" "$OUT"
says "$ASK" "$("$P" vif back.json)"; says "$ASK" "$("$P" estimate back.json)"

echo; echo "== 6. A size found, as before =="
filled blank.csv size.csv "" "2 ft x 2 ft 6 in x 5 ft 2 in"
cp s.json size.json
OUT="$("$P" import field-sheet size.json size.csv)"; says "1 value was measured" "$OUT"; never "still priced as" "$OUT"
OUT="$("$P" vif size.json)"; says "$ALL" "$OUT"; never "$ASK" "$OUT"

echo; echo "== 7. A furnace where a heat pump was drawn =="
HP="riced as Heat pump, outdoor unit; found Gas furnace, 80k BTU: price it"
cp s.json gas.json
OUT="$("$P" measure gas.json equipment-0096 "what it is" "Gas furnace, 80k BTU" --source "J. Moss, on site")"
says "still priced as Heat pump, outdoor unit: 1 line, \$7,800.00; price it as found" "$OUT"; says "it is called Gas furnace, 80k BTU now" "$OUT"
OUT="$("$P" vif gas.json)"; says "$ALL" "$OUT"; says 'Gas furnace, 80k BTU [equipment-0096] (equipment), on first floor: ~$7,800.00, 1 line' "$OUT"; says "$HP" "$OUT"
OUT="$("$P" estimate gas.json)"; says '~$7,800.00/EA ~$7,800.00' "$OUT"; says "$HP" "$OUT"
for who in owner pm architect; do
  "$P" export page gas.json "$who.html" --for "$who" >/dev/null
  says "Gas furnace, 80k BTU" "$(cat "$who.html")"; never "; heat pump;" "$(cat "$who.html")"
done

echo; echo "== 8. Not there, and not known: typed and on the sheet =="
row96() { python3 -I - "$1" "$2" <<'PY'
import csv, sys
rows = list(csv.reader(open("blank.csv", newline="", encoding="utf-8-sig")))
found, by, ref = (rows[0].index(h) for h in ("As found", "Measured by", "Reference"))
hit = [r for r in rows[1:] if r[ref] == "96 what it is"]
assert len(hit) == 1
hit[0][found], hit[0][by] = sys.argv[1], "J. Moss"
csv.writer(open(sys.argv[2], "w", newline="", encoding="utf-8")).writerows(rows)
PY
}
for word in "not there" "none" "not installed" "removed"; do
  NOTED="noted \"$word\"; it stays Heat pump, outdoor unit, Assumed, still to verify"
  cp s.json out.json; OUT="$("$P" measure out.json equipment-0096 "what it is" "$word" --source "J. Moss")"
  says "$NOTED" "$OUT"; says "to take it out of the job: remove equipment-0096" "$OUT"
  row96 "$word" row.csv; cp s.json sheet.json; OUT="$("$P" import field-sheet sheet.json row.csv)"
  says "$NOTED" "$OUT"; says "to take it out of the job: remove equipment-0096" "$OUT"
  for f in out.json sheet.json; do OUT="$("$P" vif $f)"; says "$ALL" "$OUT"; says "On what it is, the field says \"$word\"" "$OUT"; done
done
for word in "unknown" "?" "n/a"; do
  WHY="\"$word\": it does not say what it is, and nothing is changed"
  cp s.json out.json; if OUT="$("$P" measure out.json equipment-0096 "what it is" "$word" --source "J. Moss" 2>&1)"; then fail "taken: $word"; fi; says "$WHY" "$OUT"
  row96 "$word" row.csv; cp s.json sheet.json; if OUT="$("$P" import field-sheet sheet.json row.csv 2>&1)"; then fail "taken: $word"; fi; says "$WHY" "$OUT"
  cmp -s s.json out.json && cmp -s s.json sheet.json || fail "the job changed: $word"
done
"$P" sixteen whole.json --assembled >/dev/null
cp whole.json gone.json; OUT="$("$P" measure gone.json fixture-0153 "what it is" "not there" --source eye)"
says 'noted "not there"; it stays Lavatory, Assumed, still to verify' "$OUT"; says "remove fixture-0153" "$OUT"
says 'lavatory 1 [fixture-0153] (fixture), on first floor: ~$640.00, 1 line' "$("$P" vif gone.json)"

echo; echo "== 9. A window type measured 6 ft wide =="
WIDE="riced as Window 5 ft × 5 ft; now Window 6 ft × 5 ft: price it"
cp whole.json wide.json; "$P" measure wide.json type-0020 width "6'" --source tape >/dev/null
OUT="$("$P" vif wide.json)"; says '103 items, ~$31,005.81 cost impact on 106 line items' "$OUT"
[ "$(grep -cF "$WIDE" <<<"$OUT")" = 4 ] && echo "    four windows, each asked its price" || fail "not four windows asked"
cp wide.json one.json; "$P" set one.json window-0021 unit_cost '$1,240' --line "Window unit" --status Known --source "a made-up quote at 6 ft" >/dev/null
OUT="$("$P" vif one.json)"; says '102 items, ~$29,925.81 cost impact on 105 line items' "$OUT"; [ "$(grep -cF "$WIDE" <<<"$OUT")" = 3 ] || fail "not three windows left"
"$P" measure wide.json type-0020 width "5'" --source "tape, again" >/dev/null; says '99 items, ~$26,765.63 cost impact on 102 line items' "$("$P" vif wide.json)"

echo; echo "== 10. The samples as they were =="
[ "$(sha256sum s.json | cut -c1-16)" = "$HOUSE" ] && echo "    sixteen $HOUSE" || fail "sixteen moved"
[ "$(sha256sum whole.json | cut -c1-16)" = "844ba3d2e602e747" ] && echo "    sixteen --assembled 844ba3d2e602e747" || fail "sixteen --assembled moved"

echo
if [ "$BAD" -gt 0 ]; then echo "$BAD of the checks above failed"; exit 1; fi
echo "found to be another thing: priced as what it was until someone prices it"
