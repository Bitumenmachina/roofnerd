#!/usr/bin/env bash
# A bid request goes out and a bid comes back (DECISIONS.md call 440, contract 440S1; the jobs and the figures are in
# demos/bids.md, worked by hand before it was built). Every name and price is made up.
# Run from the root:  demos/bids.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
all() { for want in "${@:2}"; do grep -qF -- "$want" <<<"$1" || { echo no; return; }; done; echo yes; }
short() { tr -s ' \n' ' ' <<<"$1" | cut -c1-"${2:-420}"; }
A=(--status Assumed --source made-up)
# A filled sheet: `fill <in.csv> <out.csv|out.xlsx> what=value ...`; what is Total, Excludes..., or "<where>/<scope>/u" (Unit price) or ".../a" (Amount).
fill() { python3 -I - "$@" <<'PY'
import csv, sys
src, dst, *pairs = sys.argv[1:]
rows = list(csv.reader(open(src)))
head = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
h = rows[head]
for p in pairs:
    k, v = p.split("=", 1)
    done = 0
    for r in rows[head + 1:]:
        if not r or not r[0]:
            continue
        if "/" in k:
            where, scope, col = k.split("/")
            if len(r) == len(h) and (where, scope) in ((r[1], r[2]), ("*", "*")):
                r[h.index({"u": "Unit price", "a": "Amount"}[col])] = v; done += 1
        elif r[0] == k:
            r[1] = v; done += 1
    assert done, "nothing to fill for " + k
if dst.endswith(".xlsx"):
    import openpyxl
    wb = openpyxl.Workbook(); ws = wb.active; ws.title = "Scope"
    for r in rows: ws.append([float(c) if c.replace(".", "", 1).isdigit() else (c or None) for c in r])
    wb.save(dst)
else:
    csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(rows)
PY
}

# ---- the small job
J="$T/small.json"
"$P" new "$J" "Two made-up walls (not a real job)" >/dev/null
"$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${A[@]}" >/dev/null
"$P" type "$J" wall "Six" --thickness "6 in" "${A[@]}" >/dev/null
"$P" wall "$J" level-0002 type-0003 --points "0,0 20,0" --height "9 ft" "${A[@]}" >/dev/null
"$P" wall "$J" level-0002 type-0003 --points "0,30 10,30" --height "9 ft" "${A[@]}" >/dev/null
W1=wall-0004; W2=wall-0005
line() { # wall, words, quantity, division, cost type, price, [rate]
  "$P" line "$J" "$1" "$2" "$3" --division "$4" >/dev/null
  if [ -n "${7:-}" ]; then "$P" set "$J" "$1" order "$7" --line "$2" "${A[@]}" >/dev/null; fi
  "$P" set "$J" "$1" unit_cost "$6" --line "$2" "${A[@]}" >/dev/null
  "$P" cost-type "$J" "$1" "$5" --line "$2" >/dev/null
}
line $W1 "Gypsum board" net_area 9 material '$0.50/SF'
line $W1 "Hang board" net_area 9 labor '$60/hr' "45 SF/hr"
line $W1 "Paint, two coats" net_area 9 subcontract '$1.10/SF'
line $W1 "Receptacles, set" 3 16 subcontract '$85/EA'
line $W2 "Gypsum board" net_area 9 material '$0.50/SF'
line $W2 "Hang board" net_area 9 labor '$60/hr' "45 SF/hr"
line $W2 "Tile border" 12 9 subcontract '$30/EA'
EST="$("$P" estimate "$J" 2>&1)"
check b0 "$(all "$EST" "\$1,308.00   7 lines" "\$1,053.00   6 lines" "\$255.00   1 line")" "the small job: $(short "$(grep -E 'Job cost|9 Finishes|16 Electrical' <<<"$EST")")"
cp "$J" "$T/clean.json"
S="$T/sample.json"; "$P" sixteen "$S" --assembled >/dev/null
EST="$("$P" estimate "$S" 2>&1)"
check b0s "$(all "$EST" "\$358,570.88   830 lines" "\$20,490.95   44 lines")" "the sample: $(short "$(grep -E 'Job cost|3 Concrete' <<<"$EST")")"

# ---- b1
echo "== b1: the request"
"$P" export subcontractor "$S" "$T/r3.csv" --division 3 >/dev/null
"$P" export subcontractor "$S" "$T/r3.xlsx" --division 3 >/dev/null
"$P" export estimate "$S" "$T/est.csv" >/dev/null
OUT="$(python3 -I - "$T" <<'PY' 2>&1
import csv, sys, openpyxl
t = sys.argv[1]
rows = list(csv.reader(open(f"{t}/r3.csv")))
assert rows[0] == ["Sample whole house (not a real job): bid request"], rows[0]
assert rows[1] == ["Scope and quantities. Price each row, or write one Total. None of our prices or hours are in this list."], rows[1]
head = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
h = rows[head]
assert h == ["Ref", "Where", "Scope", "Quantity", "Unit", "How sure", "Note", "Unit price", "Amount", "Work", "Division", "System"], h
body = []
for r in rows[head + 1:]:
    if not any(r): break
    body.append(dict(zip(h, r)))
est = [e for e in csv.DictReader(open(f"{t}/est.csv")) if e["Division"] == "3 Concrete"]
assert len(body) == len(est) == 44, (len(body), len(est))
assert [(b["Where"], b["Scope"]) for b in body] == [(e["Element"], e["Line"]) for e in est]
w = next(b for b in body if b["Where"] == "wall 1" and b["Scope"] == "Form and place the wall")
assert (w["Quantity"], w["Unit"]) == ("320", "SF"), w
assert all(b["Unit"] != "hr" and "hr" not in b["Note"].split() for b in body)
assert all(b["Unit price"] == b["Amount"] == "" for b in body)
ours = {e["Unit cost"] for e in est}
for b, e in zip(body, est):
    assert b["Quantity"] != e["Unit cost"], (b, e)
    assert not ours & {v for k, v in b.items() if k != "Quantity"}, b
assert "$" not in open(f"{t}/r3.csv").read()
assert len({b["Ref"] for b in body}) == 44
tail = rows[head + 1 + 44 + 1:][:6]
assert tail == [[w, ""] for w in ("Total", "Includes", "Excludes", "Bid by", "Date", "Good until")], tail
assert any(r and r[0] == "786 other lines, in other divisions, are not in this list" for r in rows), rows[-2:]
wb = openpyxl.load_workbook(f"{t}/r3.xlsx"); ws = wb.active
book = [["" if c is None else (f"{c:g}" if isinstance(c, float) and len(f"{c:g}") >= len(str(c)) else str(c)) for c in r] for r in ws.iter_rows(values_only=True)]
trim = lambda r: r[:max((i + 1 for i, c in enumerate(r) if c), default=0)]
assert [trim(r) for r in book] == [trim(r) for r in rows], [x for x in zip(book, rows) if trim(x[0]) != trim(x[1])][:2]
assert not ws.protection.sheet and not any(isinstance(c, str) and c.startswith("=") for r in ws.iter_rows(values_only=True) for c in r)
print("44 rows, wall 1's labor 320 SF, no price or hour of ours, the six rows under them, 786 left; the workbook the same cells")
PY
)"; RC=$?
check b1 "$([ $RC = 0 ] && echo yes || echo no)" "$(tail -n 1 <<<"$OUT" | cut -c1-420)"
"$P" export subcontractor "$J" "$T/r.csv" --division 9 >/dev/null
"$P" line "$J" $W1 "Skim coat" net_area --division 9 >/dev/null
"$P" export subcontractor "$J" "$T/r-added.csv" --division 9 >/dev/null
refs() { python3 -I -c 'import csv,sys
for r in csv.reader(open(sys.argv[1])):
    if len(r) == 12 and r[0] != "Ref": print(r[0], "|", r[1], "|", r[2])' "$1"; }
KEPT="$(comm -12 <(refs "$T/r.csv" | sort) <(refs "$T/r-added.csv" | sort) | grep -c .)"
check b1r "$([ "$KEPT" = 6 ] && [ "$(refs "$T/r-added.csv" | grep -c .)" = 7 ] && echo yes || echo no)" "a line added to wall 1: $KEPT of 6 Refs as they were, 7 rows; the first is $(refs "$T/r.csv" | sed -n 1p)"
cp "$T/clean.json" "$J"

# ---- b2 to b5
echo "== b2 to b5: bids come back"
BAY=("wall 1/Gypsum board/u=0.60" "wall 1/Hang board/a=300" "wall 1/Paint, two coats/u= \$1.25" "wall 2/Gypsum board/u=0.60" "wall 2/Hang board/a=150" "wall 2/Tile border/u=35")
fill "$T/r.csv" "$T/bay.csv" "${BAY[@]}" "Excludes=scaffolding" "Good until=January 30" "Bid by=Dana Cole"
OUT="$("$P" import bid "$J" "$T/bay.csv" --from "Bay Interiors" 2>&1)"; RC=$?
check b2 "$([ $RC = 0 ] && all "$OUT" "Bay Interiors" "Division 9, Finishes" "\$1,257.00, the sum of 6 rows" "rows priced: 6" "Not priced: 0" "\$1,053.00" "\$204.00 over" "Assumed" "Bay Interiors, typed on our bid request (bay.csv)")" "exit $RC; $(short "$OUT")"
fill "$T/r3.csv" "$T/c.csv" "*/*/a=500" "wall 1/Form and place the wall/a=" "wall 1/Form and place the wall/u=4.50"
OUT="$("$P" import bid "$S" "$T/c.csv" --from "Granite Concrete" 2>&1)"; RC=$?
check b2s "$([ $RC = 0 ] && all "$OUT" "\$22,940.00, the sum of 44 rows" "\$20,490.95" "\$2,449.05 over")" "exit $RC; $(short "$OUT")"
fill "$T/r.csv" "$T/north.xlsx" "Total=\$1,000.00"
OUT="$("$P" import bid "$J" "$T/north.xlsx" --from "North Drywall" 2>&1)"; RC=$?
check b3 "$([ $RC = 0 ] && all "$OUT" "\$1,000.00, his Total" "rows priced: 0" "Not priced: 6" "\$53.00 under")" "exit $RC; $(short "$OUT")"
fill "$T/r.csv" "$T/cove.csv" "wall 1/Gypsum board/a=100" "wall 1/Hang board/a=260" "wall 2/Tile border/a=400"
OUT="$("$P" import bid "$J" "$T/cove.csv" --from "Cove Finishes" 2>&1)"; RC=$?
check b4 "$([ $RC = 0 ] && all "$OUT" "\$760.00, the sum of 3 rows" "rows priced: 3" "Not priced: 3 (wall 1: Paint, two coats; wall 2: Gypsum board; wall 2: Hang board)" "\$293.00 under")" "exit $RC; $(short "$OUT")"
fill "$T/r.csv" "$T/dell.csv" "${BAY[@]}" "Total=1,507.00"
OUT="$("$P" import bid "$J" "$T/dell.csv" --from "Dell Finishes" 2>&1)"; RC=$?
check b5 "$([ $RC = 0 ] && all "$OUT" "\$1,507.00, his Total" "\$250.00 of his Total is on no row" "\$454.00 over")" "exit $RC; $(short "$OUT")"

# ---- b6
echo "== b6: refused, the job as it was"
WAS="$(sha256sum < "$J")"
refused() { local name="$1" want="$2"; shift 2; OUT="$("$P" import bid "$J" "$@" 2>&1)"; RC=$?
  check "$name" "$([ $RC != 0 ] && [ "$(sha256sum < "$J")" = "$WAS" ] && all "$OUT" "$want")" "exit $RC; $(short "$OUT" 260)"; }
refused b6a "say whose bid it is: --from" "$T/bay.csv"
"$P" export supplier "$J" "$T/yard.csv" >/dev/null
refused b6b "no Ref column" "$T/yard.csv" --from "Ames"
refused b6c "nothing is filled in" "$T/r.csv" --from "Ames"
fill "$T/r.csv" "$T/x.csv" "wall 2/Tile border/a=tbd"
refused b6d "\"tbd\" is not a figure" "$T/x.csv" --from "Ames"
fill "$T/r.csv" "$T/x.csv" "wall 2/Tile border/u=-5"
refused b6e "\"-5\" is under zero" "$T/x.csv" --from "Ames"
fill "$T/r.csv" "$T/x.csv" "wall 2/Tile border/u=35" "wall 2/Tile border/a=400"
refused b6f "12 EA at \$35.00 is \$420.00, and the Amount says \$400.00" "$T/x.csv" --from "Ames"

# ---- b7
echo "== b7: the job edited in between"
E="$T/edited.json"; cp "$T/clean.json" "$E"
"$P" remove-line "$E" $W1 "Paint, two coats" >/dev/null
"$P" set "$E" $W2 quantity 14 --line "Tile border" "${A[@]}" >/dev/null
"$P" line "$E" $W1 "Skim coat" net_area --division 9 >/dev/null
"$P" cost-type "$E" $W1 material --line "Skim coat" >/dev/null
OUT="$("$P" import bid "$E" "$T/bay.csv" --from "Bay Interiors" 2>&1)"; RC=$?
check b7 "$([ $RC = 0 ] && all "$OUT" "\$1,257.00, the sum of 6 rows" "wall 1: Paint, two coats: the job no longer has this line; \$225.00 of his bid is on it" "wall 2: Tile border: the job now has 14 EA; the request said 12" "1 line of the job is not on his sheet: wall 1: Skim coat" "\$915.00, 6 lines, 1 not in that figure" "\$342.00 over")" "exit $RC; $(short "$OUT" 900)"

# ---- b8, b9
echo "== b8 and b9: the same name again; two scopes; the list"
fill "$T/r.csv" "$T/bay2.csv" "Total=1200"
OUT="$("$P" import bid "$J" "$T/bay2.csv" --from "bay interiors" 2>&1)"; RC=$?
LIST="$("$P" bids "$J" 2>&1)"
check b8 "$([ $RC = 0 ] && [ "$(all "$OUT" "takes the place of his bid of \$1,257.00")" = yes ] && [ "$(grep -ciF "bay interiors" <<<"$LIST")" = 1 ] && [ "$(grep -cE '^  (Bay Interiors|North Drywall|Cove Finishes|Dell Finishes) ' <<<"$LIST")" = 4 ] && echo yes || echo no)" "exit $RC; $(short "$OUT" 300) || $(short "$LIST" 700)"
"$P" export subcontractor "$J" "$T/r16.csv" --division 16 >/dev/null
fill "$T/r16.csv" "$T/volt.csv" "wall 1/Receptacles, set/u=95" "Excludes=trenching"
OUT="$("$P" import bid "$J" "$T/volt.csv" --from "Volt Electric" 2>&1)"; RC=$?
fill "$T/r16.csv" "$T/ohm.csv" "Total=600"
OUT2="$("$P" import bid "$J" "$T/ohm.csv" --from "Ohm Electric" 2>&1)"
check b9a "$([ $RC = 0 ] && all "$OUT$OUT2" "\$285.00, the sum of 1 row" "\$30.00 over" "\$600.00, his Total" "twice the Estimate or more")" "$(short "$OUT") || $(short "$OUT2")"
LIST="$("$P" bids "$J" 2>&1)"; ONE="$("$P" bids "$J" --division 16 2>&1)"
check b9b "$([ "$(all "$LIST" "Division 9, Finishes" "\$1,053.00" "+\$147.00" "-\$53.00" "-\$293.00" "3 rows Not priced" "+\$454.00" "Division 16, Electrical" "\$255.00" "+\$30.00" "+\$345.00" "excludes: trenching" "Submitted")" = yes ] && [ "$(grep -c Finishes <<<"$ONE")" = 0 ] && [ "$(all "$ONE" "Volt Electric" "Ohm Electric")" = yes ] && echo yes || echo no)" "$(short "$LIST" 1000)"
B="$(grep -oE '\(bid-[0-9]+\)' <<<"$(grep -F "Cove Finishes" <<<"$LIST")" | tr -d '()')"
SHOW="$("$P" show "$J" "$B" 2>&1)"
check b9c "$(all "$SHOW" "Cove Finishes" "Division 9, Finishes" "Submitted" "\$760.00" "wall 1: Gypsum board" "\$100.00" "wall 2: Tile border" "\$400.00" "Not priced" "cove.csv")" "show $B: $(short "$SHOW" 700)"
check b9d "$(all "$("$P" bids "$T/clean.json" 2>&1)" "no bids on this job")" "a job with none: $("$P" bids "$T/clean.json" 2>&1 | sed -n 1p)"

# ---- b10
echo "== b10: nothing else moved"
same() { # with, without
  local bad=""
  for v in estimate vif; do cmp -s <("$P" $v "$1") <("$P" $v "$2") || bad="$bad $v"; done
  for w in estimate supplier pm; do "$P" export $w "$1" "$T/w1.csv" >/dev/null; "$P" export $w "$2" "$T/w2.csv" >/dev/null; cmp -s "$T/w1.csv" "$T/w2.csv" || bad="$bad export-$w"; done
  echo "${bad:-none}"; }
"$P" sixteen "$T/s0.json" --assembled >/dev/null
A1="$(same "$J" "$T/clean.json")"; A2="$(same "$S" "$T/s0.json")"
"$P" sixteen "$T/plain.json" >/dev/null; SUM="$(sha256sum < "$T/plain.json" | cut -c1-16)"
C="$("$P" check "$J" 2>&1)"; RC=$?; "$P" check "$S" >/dev/null 2>&1; RC2=$?
check b10 "$([ "$A1" = none ] && [ "$A2" = none ] && [ "$SUM" = 880d9fd3c364b5f7 ] && [ $RC = 0 ] && [ $RC2 = 0 ] && ! grep -q 'pl::bid' "$T/plain.json" && grep -q 'pl::bid' "$J" && echo yes || echo no)" "moved: small $A1, sample $A2; the plain house saves as $SUM; check with bids: exit $RC and $RC2, $(short "${C##*/}" 120)"

# ---- b11
echo "== b11: not cut"
"$P" export subcontractor "$S" "$T/all.csv" >/dev/null; "$P" export subcontractor "$T/clean.json" "$T/three.csv" >/dev/null
OUT="$(python3 -I - "$T" <<'PY' 2>&1
import csv, sys
t = sys.argv[1]
def body(f):
    rows = list(csv.reader(open(f))); i = next(i for i, r in enumerate(rows) if r and r[0] == "Ref"); out = []
    for r in rows[i + 1:]:
        if not any(r): break
        out.append(r)
    return out
est = [e for e in csv.DictReader(open(f"{t}/est.csv")) if e["Cost type"] == "Subcontract"]
b = body(f"{t}/all.csv")
assert len(b) == len(est) == 202, (len(b), len(est))
assert [r[1:5] for r in b] == [[e["Element"], e["Line"], e["Quantity"], e["Unit"]] for e in est]
assert all(r[7] == r[8] == "" for r in b)
three = [r[2] for r in body(f"{t}/three.csv")]
assert three == ["Paint, two coats", "Receptacles, set", "Tile border"], three
print("the sample's 202 Subcontract lines in the estimate's order; the small job's three")
PY
)"; RC=$?
check b11 "$([ $RC = 0 ] && echo yes || echo no)" "$(tail -n 1 <<<"$OUT" | cut -c1-300)"
echo
if [ $FAILS = 0 ]; then echo "PASS: a bid request went out with none of our prices or hours, bids came back by the row and by one Total, each stands beside the Estimate, and no figure of the estimate moved"; else echo "bids: $FAILS points FAIL"; exit 1; fi
