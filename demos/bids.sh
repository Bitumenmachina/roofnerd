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
tabs = []
rows = list(csv.reader(open(src, encoding="utf-8-sig")))  # as a spreadsheet reads it: the mark at the head is no cell
head = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
h = rows[head]
for p in pairs:
    k, v = p.split("=", 1)
    if k == "scope":
        next(r for r in rows if r and r[0].startswith("Scope: "))[0] = "Scope: " + v; continue
    if k == "keep":  # the first so many rows of the request, the rest taken out
        n = next(i for i, r in enumerate(rows) if i > head and not any(r)); del rows[head + 1 + int(v):n]; continue
    if k == "own":  # a row of his own under the request's rows: words|amount
        w, a = v.split("|"); n = next(i for i, r in enumerate(rows) if i > head and not any(r)); rows.insert(n, ["", "", w, "", "", "", "", "", a, "", "", ""]); continue
    if k == "under":  # a row at the foot: word|figure
        rows.append(v.split("|")); continue
    if k == "tab":  # another tab of the workbook: name|words, with "hidden" after to hide it
        tabs.append(v.split("|")); continue
    if k == "count":  # the line that counts what is not in the list, in his words
        next(r for r in rows if r and r[0].endswith("not in this list"))[0] = v; continue
    if k == "left":
        rows = [[v] + r if r is h else [str(i + 1)] + r for i, r in enumerate(rows)]; continue  # each row numbered
    done = 0
    for r in rows[head + 1:]:
        if not r or not r[0]:
            continue
        if "/" in k:  # a line's own words may hold a stroke ("5/8 in"): the first and the last part are the ends
            where, rest = k.split("/", 1); scope, col = rest.rsplit("/", 1)
            if len(r) == len(h) and (where, scope) in ((r[1], r[2]), ("*", "*")):
                r[h.index({"u": "Unit price", "a": "Amount", "q": "Quantity"}.get(col, col))] = v; done += 1
        elif r[0] == k:
            r[1] = v; done += 1
    assert done, "nothing to fill for " + k
if dst.endswith(".xlsx"):
    import openpyxl
    wb = openpyxl.Workbook(); ws = wb.active; ws.title = "Scope"
    for r in rows: ws.append([float(c) if c.replace(".", "", 1).isdigit() else (c or None) for c in r])
    for name, words, *hide in tabs:
        t = wb.create_sheet(name); t["A1"] = words or None; t.sheet_state = "hidden" if hide else "visible"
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
  local n=(); [[ "$3" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); "$P" line "$J" "$1" "$2" "$3" "${n[@]}" --division "$4" >/dev/null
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
# $354,031.94 before call 464: the sample's finishes are on the faces (-72.13; demos/samplejob.md).
# $354,993.83 before call 511's first ruling (+103.39, no division 3 line in it: call 521; demos/samplejob.md, round 11).
check b0s "$(all "$EST" "\$355,347.19   830 lines" "\$16,121.00   44 lines")" "the sample: $(short "$(grep -E 'Job cost|3 Concrete' <<<"$EST")")"

# ---- b1
echo "== b1: the request"
"$P" export subcontractor "$S" "$T/r3.csv" --division 3 >/dev/null
"$P" export subcontractor "$S" "$T/r3.xlsx" --division 3 >/dev/null
"$P" export estimate "$S" "$T/est.csv" >/dev/null
OUT="$(python3 -I - "$T" <<'PY' 2>&1
import csv, sys, openpyxl
t = sys.argv[1]
assert open(f"{t}/r3.csv", "rb").read(3) == b"\xef\xbb\xbf"  # the mark Excel wants (call 468 point 9)
rows = list(csv.reader(open(f"{t}/r3.csv", encoding="utf-8-sig")))
assert rows[0] == ["Sample whole house (not a real job): bid request"], rows[0]
assert rows[1] == ["Scope and quantities. Price each row, or write one Total. None of our prices or hours are in this list. Ref: our line; leave as is."], rows[1]
head = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
h = rows[head]
assert h == ["Ref", "Where", "Scope", "Quantity", "Unit", "How sure", "Note", "Unit price", "Amount", "Work", "Division", "System", "Level", "Size"], h
body = []
for r in rows[head + 1:]:
    if not any(r): break
    body.append(dict(zip(h, r)))
est = [e for e in csv.DictReader(open(f"{t}/est.csv")) if e["Division"] == "3 Concrete"]
assert len(body) == len(est) == 44, (len(body), len(est))
assert [(b["Where"], b["Scope"]) for b in body] == [(e["Element"], e["Line"]) for e in est]
w = next(b for b in body if b["Where"] == "wall 1" and b["Scope"] == "Place the wall concrete")
assert (w["Quantity"], w["Unit"]) == ("3.95", "CY"), w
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
print("44 rows, wall 1's labor 3.95 CY, no price or hour of ours, the six rows under them, 786 left; the workbook the same cells")
PY
)"; RC=$?
check b1 "$([ $RC = 0 ] && echo yes || echo no)" "$(tail -n 1 <<<"$OUT" | cut -c1-420)"
"$P" export subcontractor "$J" "$T/r.csv" --division 9 >/dev/null
"$P" line "$J" $W1 "Skim coat" net_area --division 9 >/dev/null
"$P" export subcontractor "$J" "$T/r-added.csv" --division 9 >/dev/null
refs() { python3 -I -c 'import csv,sys
for r in csv.reader(open(sys.argv[1])):
    if len(r) == 14 and r[0] != "Ref": print(r[0], "|", r[1], "|", r[2])' "$1"; }
KEPT="$(comm -12 <(refs "$T/r.csv" | sort) <(refs "$T/r-added.csv" | sort) | grep -c .)"
check b1r "$([ "$KEPT" = 6 ] && [ "$(refs "$T/r-added.csv" | grep -c .)" = 7 ] && echo yes || echo no)" "a line added to wall 1: $KEPT of 6 Refs as they were, 7 rows; the first is $(refs "$T/r.csv" | sed -n 1p)"
cp "$T/clean.json" "$J"

# ---- b2 to b5
echo "== b2 to b5: bids come back"
BAY=("wall 1/Gypsum board/u=0.60" "wall 1/Hang board/a=300" "wall 1/Paint, two coats/u= \$1.25" "wall 2/Gypsum board/u=0.60" "wall 2/Hang board/a=150" "wall 2/Tile border/u=35")
fill "$T/r.csv" "$T/bay.csv" "${BAY[@]}" "Excludes=scaffolding" "Good until=January 30" "Bid by=Dana Cole"
OUT="$("$P" import bid "$J" "$T/bay.csv" --from "Bay Interiors" 2>&1)"; RC=$?
check b2 "$([ $RC = 0 ] && all "$OUT" "Bay Interiors" "Division 9, Finishes" "\$1,257.00, the sum of 6 rows" "rows priced: 6" "Not priced: 0" "\$1,053.00" "\$204.00 over" "Assumed" "Bay Interiors, typed on our bid request (bay.csv)")" "exit $RC; $(short "$OUT")"
fill "$T/r3.csv" "$T/c.csv" "*/*/a=500" "wall 1/Place the wall concrete/a=" "wall 1/Place the wall concrete/u=4.50"
OUT="$("$P" import bid "$S" "$T/c.csv" --from "Granite Concrete" 2>&1)"; RC=$?
check b2s "$([ $RC = 0 ] && all "$OUT" "\$21,517.78, the sum of 44 rows" "\$16,121.00" "\$5,396.78 over")" "exit $RC; $(short "$OUT")"
fill "$T/r.csv" "$T/north.xlsx" "Total=\$1,000.00"
OUT="$("$P" import bid "$J" "$T/north.xlsx" --from "North Drywall" 2>&1)"; RC=$?
check b3 "$([ $RC = 0 ] && all "$OUT" "\$1,000.00, their Total" "one Total for the whole" "\$53.00 under")" "exit $RC; $(short "$OUT")"
fill "$T/r.csv" "$T/cove.csv" "wall 1/Gypsum board/a=100" "wall 1/Hang board/a=260" "wall 2/Tile border/a=400"
OUT="$("$P" import bid "$J" "$T/cove.csv" --from "Cove Finishes" 2>&1)"; RC=$?
check b4 "$([ $RC = 0 ] && all "$OUT" "\$760.00, the sum of 3 rows" "rows priced: 3" "Not priced: 3 (wall 1: Paint, two coats; wall 2: Gypsum board; wall 2: Hang board)" "not like for like" "\$690.00: \$70.00 over")" "exit $RC; $(short "$OUT")"
fill "$T/r.csv" "$T/dell.csv" "${BAY[@]}" "Total=1,507.00"
OUT="$("$P" import bid "$J" "$T/dell.csv" --from "Dell Finishes" 2>&1)"; RC=$?
check b5 "$([ $RC = 0 ] && all "$OUT" "\$1,507.00, their Total" "\$250.00 of their Total is on no row" "not like for like" "\$1,053.00: \$204.00 over")" "exit $RC; $(short "$OUT")"

# ---- b6
echo "== b6: refused, the job as it was"
WAS="$(sha256sum < "$J")"
refused() { local name="$1" want="$2"; shift 2; OUT="$("$P" import bid "$J" "$@" 2>&1)"; RC=$?
  check "$name" "$([ $RC != 0 ] && [ "$(sha256sum < "$J")" = "$WAS" ] && all "$OUT" "$want")" "exit $RC; $(short "$OUT" 260)"; }
refused b6a "say whose bid it is: --from" "$T/bay.csv"
"$P" export supplier "$J" "$T/yard.csv" >/dev/null
refused b6b "no Ref column" "$T/yard.csv" --from "Ames"
refused b6c "nothing is filled in" "$T/r.csv" --from "Ames"
# "tbd" stopped the sheet before call 499; it leaves the row Not priced now (t6). Words that say no such thing still stop it.
fill "$T/r.csv" "$T/x.csv" "wall 2/Tile border/a=by hand"
refused b6d "\"by hand\" is not a figure" "$T/x.csv" --from "Ames"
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
check b7 "$([ $RC = 0 ] && all "$OUT" "\$1,257.00, the sum of 6 rows" "wall 1: Paint, two coats: the job no longer has this line; \$225.00 of their bid is on it" "wall 2: Tile border: the job has 14 EA; their sheet says 12 EA" "1 line of the job is not on their sheet: wall 1: Skim coat" "\$915.00, 6 lines, 1 not in that figure" "not like for like" "\$915.00: \$117.00 over")" "exit $RC; $(short "$OUT" 900)"

# ---- b8, b9
echo "== b8 and b9: the same name again; two scopes; the list"
fill "$T/r.csv" "$T/bay2.csv" "Total=1200"
OUT="$("$P" import bid "$J" "$T/bay2.csv" --from "bay interiors" 2>&1)"; RC=$?
LIST="$("$P" bids "$J" 2>&1)"
check b8 "$([ $RC = 0 ] && [ "$(all "$OUT" "takes the place of their bid of \$1,257.00")" = yes ] && [ "$(grep -ciF "bay interiors" <<<"$LIST")" = 1 ] && [ "$(grep -cE '^  (Bay Interiors|North Drywall|Cove Finishes|Dell Finishes) ' <<<"$LIST")" = 4 ] && echo yes || echo no)" "exit $RC; $(short "$OUT" 300) || $(short "$LIST" 700)"
"$P" export subcontractor "$J" "$T/r16.csv" --division 16 >/dev/null
fill "$T/r16.csv" "$T/volt.csv" "wall 1/Receptacles, set/u=95" "Excludes=trenching"
OUT="$("$P" import bid "$J" "$T/volt.csv" --from "Volt Electric" 2>&1)"; RC=$?
fill "$T/r16.csv" "$T/ohm.csv" "Total=600"
OUT2="$("$P" import bid "$J" "$T/ohm.csv" --from "Ohm Electric" 2>&1)"
check b9a "$([ $RC = 0 ] && all "$OUT$OUT2" "\$285.00, the sum of 1 row" "\$30.00 over" "\$600.00, their Total" "twice the Estimate or more")" "$(short "$OUT") || $(short "$OUT2")"
LIST="$("$P" bids "$J" 2>&1)"; ONE="$("$P" bids "$J" --division 16 2>&1)"
check b9b "$([ "$(all "$LIST" "Division 9, Finishes" "\$1,053.00" "-\$53.00" "not like for like" "3 rows Not priced" "\$690.00: \$70.00 over" "their Total is \$1,507.00; their rows come to \$1,257.00" "Division 16, Electrical" "\$255.00" "\$255.00: \$30.00 over" "+\$345.00" "excludes: trenching" "Submitted")" = yes ] && [ "$(grep -c Finishes <<<"$ONE")" = 0 ] && [ "$(all "$ONE" "Volt Electric" "Ohm Electric")" = yes ] && echo yes || echo no)" "$(short "$LIST" 1000)"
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
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
check b10 "$([ "$A1" = none ] && [ "$A2" = none ] && [ "$SUM" = ea720735ebadb007 ] && [ $RC = 0 ] && [ $RC2 = 0 ] && ! grep -q 'pl::bid' "$T/plain.json" && grep -q 'pl::bid' "$J" && echo yes || echo no)" "moved: small $A1, sample $A2; the plain house saves as $SUM; check with bids: exit $RC and $RC2, $(short "${C##*/}" 120)"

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
# Contract 501F: the roof's lines are named as a roofer names them, a length and an area are to two places.
assert [(r[2], r[4]) for r in b] == [(e["Line"], e["Unit"]) for e in est]
assert {(r[1], e["Element"]) for r, e in zip(b, est) if r[1] != e["Element"]} == {("roof, south slope", "plane 1"), ("roof, east slope", "plane 2"), ("roof, north slope", "plane 3"), ("roof, west slope", "plane 4")}
assert all(abs(float(r[3]) - float(e["Quantity"])) < 0.00501 for r, e in zip(b, est)), [x for x in zip(b, est)][:2]
assert all(r[7] == r[8] == "" for r in b)
three = [r[2] for r in body(f"{t}/three.csv")]
assert three == ["Paint, two coats", "Receptacles, set", "Tile border"], three
print("the sample's 202 Subcontract lines in the estimate's order; the small job's three")
PY
)"; RC=$?
check b11 "$([ $RC = 0 ] && echo yes || echo no)" "$(tail -n 1 <<<"$OUT" | cut -c1-300)"
# ---- the six mends (call 449, contract 440S1b)
echo "== m1 to m15: what comes back is checked"
M="$T/m.json"
none() { for word in "${@:2}"; do grep -qF -- "$word" <<<"$1" && { echo no; return; }; done; echo yes; }
bid() { # sheet, name: into the small job with no bid; OUT, RC, LIST
  cp "$T/clean.json" "$M"; OUT="$("$P" import bid "$M" "$1" --from "$2" 2>&1)"; RC=$?; LIST="$("$P" bids "$M" 2>&1)"; }
kept_out() { [ $RC != 0 ] && cmp -s "$M" "$T/clean.json" && [ "$(all "$OUT" "$@")" = yes ] && echo yes || echo no; }
both() { [ $RC = 0 ] && [ "$(all "$OUT" "$@")" = yes ] && [ "$(all "$LIST" "$@")" = yes ] && echo yes || echo no; }
ROWS=("${BAY[@]}")
bid "$T/c.csv" "Granite Concrete"
check m1 "$(kept_out "no row of it names a line of this job")" "exit $RC; $(short "$OUT" 260)"
fill "$T/r.csv" "$T/m2.csv" "${ROWS[@]}" "scope=Division 16, Electrical"; bid "$T/m2.csv" "Ames"; A1="$(kept_out "6 of its rows are not in Division 16, Electrical" "wall 1: Gypsum board; wall 1: Hang board; wall 1: Paint, two coats; and 3 more")"; SAID="$(short "$OUT" 300)"
for w in "Division 4, Masonry" "system Nope"; do fill "$T/r.csv" "$T/m2.csv" "${ROWS[@]}" "scope=$w"; bid "$T/m2.csv" "Ames"; [ "$(kept_out "no line in $w")" = yes ] || A1=no; SAID="$SAID || $(short "$OUT" 200)"; done
check m2 "$A1" "$SAID"
"$P" export subcontractor "$T/s0.json" "$T/r9.csv" --division 9 >/dev/null
fill "$T/r9.csv" "$T/m3.csv" "keep=121" "*/*/a=100"; cp "$T/s0.json" "$M"; OUT="$("$P" import bid "$M" "$T/m3.csv" --from "Half Drywall" 2>&1)"; LIST="$("$P" bids "$M" 2>&1)"; "$P" check "$M" >/dev/null 2>&1; RC=$?
check m3 "$([ $RC = 0 ] && all "$OUT$LIST" "\$12,100.00, the sum of 121 rows" "Not priced: 120" "120 rows Not priced" "not like for like")" "$(short "$LIST" 500)"
python3 -I - "$T/r9.csv" "$T/m4.csv" <<'PY'
import csv, sys
a = list(csv.reader(open(sys.argv[1], encoding="utf-8-sig"))); h = next(i for i, r in enumerate(a) if r and r[0] == "Ref")
for r in a[h + 1:h + 11]: r[8] = "150"
csv.writer(open(sys.argv[2], "w", newline=""), lineterminator="\n").writerows(a)
PY
cp "$T/s0.json" "$M"; OUT="$("$P" import bid "$M" "$T/m4.csv" --from "Ten Rows" 2>&1)"; RC=$?; LIST="$("$P" bids "$M" 2>&1)"
check m4 "$([ "$(both "not like for like" "231 rows Not priced" "their 10 priced rows come to \$1,500.00" "\$1,188.77: \$311.23 over")" = yes ] && none "$OUT$LIST" "43,201.60")" "$(short "$LIST" 500)"
fill "$T/r.csv" "$T/m5.csv" "*/*/q=1" "*/*/a=100"; bid "$T/m5.csv" "Ones"
check m5 "$([ "$(both "not like for like" "6 rows not at the job's quantity" "wall 1: Gypsum board: the job has 180 SF; their sheet says 1 SF")" = yes ] && none "$OUT" "request said")" "$(short "$LIST" 700)"
fill "$T/r.csv" "$T/m6.csv" "${ROWS[@]}" "own=Scaffold|300"; bid "$T/m6.csv" "Own Rows"; SHOW="$("$P" show "$M" bid-0006 2>&1)"
check m6 "$([ "$(both "\$1,557.00" "not like for like" "\$300.00 on 1 row of their own" "Scaffold" "\$204.00 over")" = yes ] && all "$SHOW" "Scaffold" "\$300.00")" "$(short "$LIST" 500)"
fill "$T/r.csv" "$T/m7.csv" "${ROWS[@]}" "Total=1257.06"; bid "$T/m7.csv" "Cents"; A1="$([ $RC = 0 ] && [ "$(all "$LIST" "+\$204.06; Submitted")" = yes ] && none "$OUT$LIST" "like for like" "on no row")"; SAID="$(short "$LIST" 200)"
for t in 1257.07 1507; do fill "$T/r.csv" "$T/m7.csv" "${ROWS[@]}" "Total=$t"; bid "$T/m7.csv" "Cents"; [ "$(both "not like for like" "their Total is \$1,${t:1:3}." "their rows come to \$1,257.00")" = yes ] || A1=no; SAID="$SAID || $(short "$LIST" 400)"; done
check m7 "$A1" "$SAID"
fill "$T/r.csv" "$T/m8.csv" "${ROWS[@]}" "wall 1/Paint, two coats/u=incl." "wall 2/Hang board/a=NC" "wall 1/Gypsum board/u=0"; bid "$T/m8.csv" "Free"
check m8 "$([ "$(both "\$774.00" "3 rows at no charge" "\$645.00: \$129.00 over")" = yes ] && all "$OUT" "rows priced: 3; at no charge: 3; Not priced: 0")" "$(short "$OUT" 600)"
fill "$T/r.csv" "$T/m9.csv" "${ROWS[@]}" "wall 1/Paint, two coats/u=NIC" "wall 2/Tile border/u=N/A"; bid "$T/m9.csv" "Left Out"
check m9 "$([ "$(both "\$612.00" "excludes: wall 1: Paint, two coats" "\$495.00: \$117.00 over")" = yes ] && all "$OUT$LIST" "rows priced: 4; Not priced: 2" "2 rows Not priced")" "$(short "$OUT" 600)"
fill "$T/r.csv" "$T/m10.csv" "under=Lump sum|5,000"; bid "$T/m10.csv" "Lump"; A1="$([ $RC = 0 ] && all "$OUT" "\$5,000.00, their Total")"; SAID="$(short "$OUT" 200)"
fill "$T/r.csv" "$T/m10.csv" "under=Lump sum|5,000" "Total=4000"; bid "$T/m10.csv" "Lump"; [ "$(kept_out "\$5,000.00" "\$4,000.00")" = yes ] || A1=no
check m10 "$A1" "$SAID || $(short "$OUT" 260)"
fill "$T/r.csv" "$T/m11.csv" "${ROWS[@]}" "left=No."; bid "$T/m11.csv" "Left"
check m11 "$([ $RC = 0 ] && all "$OUT$LIST" "\$1,257.00, the sum of 6 rows" "+\$204.00; Submitted")" "$(short "$OUT" 400)"
OUT="$("$P" export subcontractor "$T/clean.json" "$T/none.csv" --division 4 2>&1)"; RC=$?
check m12 "$([ $RC != 0 ] && [ ! -e "$T/none.csv" ] && all "$OUT" "no line in Division 4, Masonry")" "exit $RC; $(short "$OUT" 260)"
fill "$T/r.csv" "$T/m13.csv" "${ROWS[@]}"; bid "$T/m13.csv" "Plain Walls"
check m13 "$([ $RC = 0 ] && grep -qxF '  Plain Walls (bid-0006)     ~$1,257.00   +$204.00; Submitted' <<<"$LIST" && none "$(cat "$M")" '"own"' '"excluded"')" "$(short "$LIST" 300)"
fill "$T/r.csv" "$T/lump.csv" "Total=\$1,000.00" "Excludes=None."
cp "$J" "$T/m14.json"; OUT="$("$P" import bid "$T/m14.json" "$T/lump.csv" --from "Whole Sum" 2>&1)"; RC=$?; LIST="$("$P" bids "$T/m14.json" 2>&1)"
check m14 "$([ $RC = 0 ] && [ "$(all "$OUT" "\$1,000.00, their Total" "\$53.00 under")" = yes ] && [ "$(none "$OUT$(grep -A2 'Whole Sum' <<<"$LIST")" "not like for like")" = yes ] && grep -qF -- '-$53.00; Submitted' <<<"$LIST" && echo yes || echo no)" "exit $RC; $(short "$OUT" 300)"
fill "$T/r.csv" "$T/lumpx.csv" "Total=\$1,000.00" "Excludes=tile border"
cp "$J" "$T/m15.json"; OUT="$("$P" import bid "$T/m15.json" "$T/lumpx.csv" --from "Less Tile" 2>&1)"; RC=$?
check m15 "$([ $RC = 0 ] && [ "$(all "$OUT" "\$1,000.00, their Total" "not like for like" "excludes: tile border")" = yes ] && [ "$(none "$OUT" "\$53.00 under")" = yes ] && echo yes || echo no)" "exit $RC; $(short "$OUT" 300)"
# ---- nothing unread in silence (call 451, contract 440S1c)
echo "== n1 to n8: whole is seen at the reading, and what is not read is kept"
fill "$T/r.csv" "$T/n1.csv" "keep=3" "Total=1000"; bid "$T/n1.csv" "Half Sheet"
check n1 "$([ "$(both "not like for like" "3 rows Not priced")" = yes ] && [ "$(all "$OUT" "3 lines of the job are not on their sheet")" = yes ] && none "$OUT$LIST" "\$53.00 under" "-\$53.00")" "$(short "$LIST" 300)"
fill "$T/r.csv" "$T/n2.csv" "Total=1000" "wall 2/Tile border/a=N/A"; bid "$T/n2.csv" "No Tile"
check n2 "$([ "$(both "not like for like" "6 rows Not priced")" = yes ] && none "$OUT$LIST" "53.00 under" "-\$53.00")" "$(short "$LIST" 300)"
fill "$T/r.csv" "$T/n4.csv" "Total=1000" "under=Grand Total|1,200.00"; bid "$T/n4.csv" "Two Totals"
check n4 "$(both "\$1,000.00" "not like for like" "1 thing on their sheet not read: Grand Total 1,200.00")" "$(short "$LIST" 400)"
fill "$T/r.csv" "$T/n5.csv" "${ROWS[@]}" "under=Sales tax|82.50" "under=Deduct, paint by owner|-150.00"; bid "$T/n5.csv" "Taxed"
check n5 "$(both "\$1,257.00" "not like for like" "2 things on their sheet not read: Sales tax 82.50; Deduct, paint by owner -150.00" "\$204.00 over")" "$(short "$LIST" 400)"
fill "$T/r.csv" "$T/n6.csv" "${ROWS[@]}" "under=Exclusions: painting"; bid "$T/n6.csv" "Own Words"; SHOW="$("$P" show "$M" bid-0006 2>&1)"
check n6 "$([ "$(both "not like for like" "1 thing on their sheet not read: Exclusions: painting")" = yes ] && all "$SHOW" "1 thing on their sheet not read: Exclusions: painting")" "$(short "$LIST" 400)"
fill "$T/r.csv" "$T/n7.csv" "Total=0"; bid "$T/n7.csv" "Zero"
check n7 "$(kept_out "nothing is filled in: no row is priced and there is no Total")" "exit $RC; $(short "$OUT" 260)"
fill "$T/r.csv" "$T/n3.csv" "Total=1000"; bid "$T/n3.csv" "Whole Again"
check n3 "$([ $RC = 0 ] && grep -qF -- '-$53.00; Submitted' <<<"$LIST" && [ "$(none "$OUT$LIST" "like for like")" = yes ] && grep -qF '"whole": true' "$M" && echo yes || echo no)" "$(short "$LIST" 300)"
C="$("$P" check "$M" 2>&1)"; RC=$?; AGAIN="$("$P" bids "$M" 2>&1)"
"$P" set "$M" $W2 quantity 14 --line "Tile border" "${A[@]}" >/dev/null; LATER="$("$P" bids "$M" 2>&1)"
check n8 "$([ $RC = 0 ] && grep -qF '"whole": true' "$M" && [ "$AGAIN" = "$LIST" ] && [ "$(all "$C" "job checks out")" = yes ] && all "$LATER" "not like for like" "the job has 14 EA; their sheet says 12 EA")" "exit $RC; $(short "$LATER" 400)"
# ---- his sheet is the request, cell for cell (call 454, contract 440S1d)
echo "== c1 to c9: every other difference is not read, is said, and marks the bid"
marked() { # the things not read, as said by both; and no whole set against the Estimate
  [ "$(both "not like for like" "$1")" = yes ] && [ "$(none "$OUT$LIST" "53.00 under" "-\$53.00")" = yes ] && echo yes || echo no; }
plain() { # the list's own line, and nothing marked or unread
  [ $RC = 0 ] && grep -qF -- "$1; Submitted" <<<"$LIST" && [ "$(none "$OUT$LIST$(cat "$M")" "like for like" "on their sheet not read" '"unread"')" = yes ] && echo yes || echo no; }
fill "$T/r.csv" "$T/c1.csv" "Total=1000" "wall 1/Gypsum board/Where=NOT INCLUDED"; bid "$T/c1.csv" "Where Cell"
check c1 "$(marked "differs from the job now: wall 1, Gypsum board, Where: their sheet NOT INCLUDED, the job wall 1")" "$(short "$LIST" 400)"
fill "$T/r.csv" "$T/c2.csv" "Total=1000" "wall 2/Tile border/How sure=by others"; bid "$T/c2.csv" "Sure Cell"
check c2 "$(marked "differs from the job now: wall 2, Tile border, How sure: their sheet by others, the job Assumed")" "$(short "$LIST" 400)"
fill "$T/r.csv" "$T/c3.csv" "Total=1000" "count=7 other lines, painting excluded, are not in this list"; bid "$T/c3.csv" "Count Line"
check c3 "$(marked "1 thing on their sheet not read: 7 other lines, painting excluded, are not in this list")" "$(short "$LIST" 400)"
fill "$T/r.csv" "$T/c4.csv" "Total=1000" "Bid by=Dana Cole" "under=Bid by|price is labor only"; bid "$T/c4.csv" "Two Names"
check c4 "$([ "$(marked "1 thing on their sheet not read: Bid by: price is labor only")" = yes ] && grep -qF '"by": "Dana Cole"' "$M" && echo yes || echo no)" "$(short "$LIST" 400)"
fill "$T/r.csv" "$T/c5.csv" "Total=1000" "Good until=price subject to material escalation"; bid "$T/c5.csv" "No Date"; A1="$(marked "1 thing on their sheet not read: Good until: price subject to material escalation")"; SAID="$(short "$LIST" 400)"
fill "$T/r.csv" "$T/c5.csv" "Total=1000" "Good until=January 30"; bid "$T/c5.csv" "A Date"
check c5 "$([ $A1 = yes ] && [ "$(plain "-\$53.00")" = yes ] && all "$LIST" "      good until: January 30")" "$SAID || $(short "$LIST" 300)"
fill "$T/r.csv" "$T/c6.csv" "Total=1000" "Includes=labor only"; bid "$T/c6.csv" "Labor Words"
check c6 "$([ "$(plain "-\$53.00")" = yes ] && grep -qF '"whole": true' "$M" && all "$LIST" "      includes: labor only")" "$(short "$LIST" 300)"
A1=yes; SAID=""
for how in "" "|hidden"; do fill "$T/r.csv" "$T/c7.xlsx" "Total=1000" "tab=Exclusions|Excludes painting$how"; bid "$T/c7.xlsx" "Two Tabs"; [ "$(marked "excludes: tab Exclusions: Excludes painting")" = yes ] || A1=no; SAID="$SAID$(short "$LIST" 300) || "; done
SAYS="page footers and a tab's name are not read"
[ "$(grep -cF "$SAYS" <<<"$OUT")" = 1 ] || A1=no
fill "$T/r.csv" "$T/c7.xlsx" "Total=1000" "tab=Sheet2|"; bid "$T/c7.xlsx" "Bare Tab"
check c7 "$([ $A1 = yes ] && [ "$(plain "-\$53.00")" = yes ] && all "$OUT" "$SAYS")" "$SAID$(short "$OUT" 600)"
fill "$T/r.csv" "$T/c8.csv" "${ROWS[@]}" "own=Scaffold|300" "Total=1500" "Excludes=trim" "under=Sales tax|82.50"; A1=yes; SAID=""
for s in "cove 3 rows Not priced" "m5 6 rows not at the job's quantity" "c8 their Total is"; do
  bid "$T/${s%% *}.csv" "Shown"; SHOW="$("$P" show "$M" bid-0006 2>&1)"; WHY="$(grep -E '^      ' <<<"$LIST" | sed 's/^ *//')"; N="$(grep -c . <<<"$WHY")"; MISS=0
  while IFS= read -r l; do grep -qF -- "$l" <<<"$SHOW" || MISS=$((MISS + 1)); done <<<"$WHY"
  { [ $RC = 0 ] && [ "$N" -ge 2 ] && [ $MISS = 0 ] && [ "$(all "$WHY" "${s#* }" "the Estimate for those same rows")" = yes ] && [ "$(all "$SHOW" "not like for like")" = yes ]; } || A1=no
  SAID="$SAID${s%% *}: $MISS of $N reasons not in show; "; done
check c8 "$A1" "$SAID"
"$P" export subcontractor "$T/clean.json" "$T/r.xlsx" --division 9 >/dev/null
python3 -I - "$T" <<'PY'
import openpyxl, sys
t = sys.argv[1]
price = {("wall 1", "Gypsum board"): (8, .6), ("wall 1", "Hang board"): (9, 300), ("wall 1", "Paint, two coats"): (8, 1.25), ("wall 2", "Gypsum board"): (8, .6), ("wall 2", "Hang board"): (9, 150), ("wall 2", "Tile border"): (8, 35)}
for name in ("rows", "total"):
    wb = openpyxl.load_workbook(f"{t}/r.xlsx"); ws = wb.active; n = 0
    for r in ws.iter_rows():
        at = price.get((r[1].value, r[2].value)) if name == "rows" and len(r) > 2 else None
        if at: ws.cell(r[0].row, at[0], at[1]); n += 1
        if name == "total" and r[0].value == "Total": ws.cell(r[0].row, 2, 1000); n += 1
    assert n == (6 if name == "rows" else 1), n
    wb.save(f"{t}/c9-{name}.xlsx")
PY
fill "$T/r.csv" "$T/c9-rows.csv" "${BAY[@]}"; fill "$T/r.csv" "$T/c9-total.csv" "Total=1000"; A1=yes; SAID=""
for f in c9-rows.csv c9-rows.xlsx c9-total.csv c9-total.xlsx; do bid "$T/$f" "Straight Back"
  case $f in *rows*) want="+\$204.00";; *) want="-\$53.00"; grep -qF '"whole": true' "$M" || A1=no;; esac
  [ "$(plain "$want")" = yes ] || A1=no; SAID="$SAID$f: $(sed -n 3p <<<"$LIST" | tr -s ' ') | "; done
check c9 "$A1" "$SAID"
# ---- every row of ours that has a figure (call 462 A9)
echo "== p1 and p2: a line at an allowance is compared, and a row with nothing of ours is said"
J="$T/clean.json"; rm "$J"; "$P" new "$J" "Two walls at an allowance (not a real job)" >/dev/null
"$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${A[@]}" >/dev/null; "$P" type "$J" wall "Six" --thickness "6 in" "${A[@]}" >/dev/null
for at in "0,0 20,0" "0,30 10,30"; do "$P" wall "$J" level-0002 type-0003 --points "$at" --height "9 ft" "${A[@]}" >/dev/null; done
"$P" set "$J" $W1 allowance 24 "${A[@]}" >/dev/null
line $W1 "Board" net_area 9 subcontract '$3.00/SF'; line $W2 "Board" net_area 9 subcontract '$3.00/SF'
"$P" line "$J" $W1 "Paint" net_area --division 9 >/dev/null; "$P" cost-type "$J" $W1 subcontract --line "Paint" >/dev/null
"$P" export subcontractor "$J" "$T/p.csv" --division 9 >/dev/null
NOTHING="1 row has nothing of ours to compare with: wall 1: Paint"
fill "$T/p.csv" "$T/p1.csv" "wall 1/Board/a=500" "wall 1/Paint/a=900" "wall 2/Board/a=260"; bid "$T/p1.csv" "Bay Interiors"
check p1 "$([ "$(both "\$1,660.00" "\$810.00" "3 lines, 1 not in that figure" "not like for like" "$NOTHING" "\$760.00, the Estimate for those same rows ~\$810.00: \$50.00 under")" = yes ] && none "$OUT$LIST" "twice the Estimate" "850.00" "1,390.00")" "$(short "$OUT" 700)"
fill "$T/p.csv" "$T/p2.csv" "Total=1660"; bid "$T/p2.csv" "Bay Interiors"
check p2 "$([ "$(both "\$810.00" "not like for like" "$NOTHING")" = yes ] && none "$OUT$LIST" "twice the Estimate" "850.00")" "$(short "$OUT" 700)"
# ---- what is still through, by kind (call 468, contract 440S1e): the judge's job and his sheets
echo "== j: the judge's small job"
K="$T/judge.json"
"$P" new "$K" "Two made-up walls (not a real job)" >/dev/null
"$P" level "$K" Main --elevation "0 ft" --height "9 ft" "${A[@]}" >/dev/null
"$P" type "$K" wall "Six" --thickness "6 in" "${A[@]}" >/dev/null
"$P" wall "$K" level-0002 type-0003 --points "0,0 24,0" --height "9 ft" "${A[@]}" >/dev/null
"$P" wall "$K" level-0002 type-0003 --points "0,30 13,30" --height "9 ft" "${A[@]}" >/dev/null
J="$K"
line $W1 "Gypsum board 5/8 in" net_area 9 material '$0.62/SF'
line $W1 "Hang and tape" net_area 9 labor '$64/hr' "40 SF/hr"
line $W1 "Paint, two coats" net_area 9 subcontract '$1.15/SF'
line $W2 "Gypsum board 5/8 in" net_area 9 material '$0.62/SF'
line $W2 "Tile border" 14 9 subcontract '$31/EA'
line $W1 "Receptacles" 5 16 subcontract '$92/EA'
check j0 "$(all "$("$P" estimate "$K" 2>&1)" "\$1,694.46   6 lines" "\$1,234.46   5 lines" "\$460.00   1 line")" "$(short "$("$P" estimate "$K" 2>&1 | grep -E 'Job cost|9 Finishes|16 Electrical')")"
"$P" export subcontractor "$K" "$T/k.csv" --division 9 >/dev/null
"$P" export subcontractor "$K" "$T/k.xlsx" --division 9 >/dev/null
B5="Gypsum board 5/8 in"; PT="Paint, two coats"
PRICED=("wall 1/$B5/u=0.70" "wall 1/Hang and tape/u=1.75" "wall 1/$PT/u=1.20" "wall 2/$B5/u=0.70" "wall 2/Tile border/u=33")
LUMP=("Total=1100" "Bid by=Dana Birch")
# A sheet made from the program's own workbook with openpyxl, the way the judge made his: `mk out.xlsx op...`.
cat > "$T/mk.py" <<'PY'
import sys, zipfile, shutil, openpyxl
from openpyxl.styles import Font
from openpyxl.comments import Comment
base, out, *ops = sys.argv[1:]
wb = openpyxl.load_workbook(base); ws = wb.active; box = None
head = next(r for r in ws.iter_rows() if r[0].value == "Ref")
h = [c.value for c in head]
def row(where, scope):
    return next(r for r in ws.iter_rows() if len(r) > 2 and r[1].value == where and r[2].value == scope)
def under(word):
    return next(r for r in ws.iter_rows() if r[0].value == word)
for op in ops:
    k, v = op.split("=", 1)
    if k == "total": under("Total")[1].value = float(v)
    elif k in ("by", "includes", "excludes", "until", "date"):
        under({"by": "Bid by", "includes": "Includes", "excludes": "Excludes", "until": "Good until", "date": "Date"}[k])[1].value = v
    elif k == "priced":
        for (w, s, p) in (("wall 1", "Gypsum board 5/8 in", .7), ("wall 1", "Hang and tape", 1.75), ("wall 1", "Paint, two coats", 1.2), ("wall 2", "Gypsum board 5/8 in", .7), ("wall 2", "Tile border", 33)):
            row(w, s)[h.index("Unit price")].value = p
    elif k == "amounts":  # every row's Amount a formula
        for r in ws.iter_rows():
            if str(r[0].value or "").startswith("No. "):  # a Ref: `No. 4: ...` since contract 501F
                n = r[0].row; r[8].value = f"=ROUND(D{n}*H{n},2)"
    elif k == "money":
        for r in ws.iter_rows():
            for c in r[7:9]: c.number_format = '"$"#,##0.00'
    elif k == "day":
        import datetime; under("Date")[1].value = datetime.date(2027, 1, 4); under("Date")[1].number_format = "yyyy-mm-dd"
    elif k in ("strike", "hide"):
        w, s = v.split("|"); r = row(w, s)
        if k == "strike":
            for c in r[:12]: c.font = Font(strikethrough=True)
        else: ws.row_dimensions[r[0].row].hidden = True
    elif k == "fmt": under("Total")[1].number_format = v
    elif k == "comment": row("wall 1", "Paint, two coats")[2].comment = Comment(v, "he")
    elif k == "textbox": box = v
    elif k == "cover":
        n, w = v.split("|"); t = wb.create_sheet(n, 0); t["A1"] = w; wb.active = 0
    elif k == "picturetab":
        from PIL import Image as P
        from openpyxl.drawing.image import Image
        P.new("RGB", (60, 20), "white").save(out + ".png"); wb.create_sheet(v).add_image(Image(out + ".png"), "A1")
    elif k == "commenttab": wb.create_sheet(v.split("|")[0])["A1"].comment = Comment(v.split("|")[1], "he")
    elif k == "charttab":
        from openpyxl.chart import BarChart, Reference
        c = BarChart(); c.add_data(Reference(ws, min_col=4, min_row=head[0].row + 1, max_row=head[0].row + 3)); wb.create_chartsheet(v).add_chart(c)
    else: raise SystemExit("no op " + k)
wb.save(out)
if box is not None:  # openpyxl writes no text box: the drawing part is put in by hand, as Excel writes it
    z = zipfile.ZipFile(out); parts = {n: z.read(n) for n in z.namelist()}; z.close()
    sheet = "xl/worksheets/sheet1.xml"; rels = "xl/worksheets/_rels/sheet1.xml.rels"
    assert rels not in parts and b"<drawing" not in parts[sheet]
    R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
    parts[rels] = f'<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{R}/drawing" Target="../drawings/drawing1.xml"/></Relationships>'.encode()
    x = parts[sheet].decode()
    x = x.replace("</worksheet>", f'<drawing xmlns:r="{R}" r:id="rId1"/></worksheet>'); parts[sheet] = x.encode()
    parts["xl/drawings/drawing1.xml"] = f'<?xml version="1.0"?><xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><xdr:twoCellAnchor><xdr:from><xdr:col>1</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>11</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>7</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>16</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to><xdr:sp macro="" textlink=""><xdr:nvSpPr><xdr:cNvPr id="2" name="TextBox 1"/><xdr:cNvSpPr txBox="1"/></xdr:nvSpPr><xdr:spPr><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></xdr:spPr><xdr:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{box}</a:t></a:r></a:p></xdr:txBody></xdr:sp><xdr:clientData/></xdr:twoCellAnchor></xdr:wsDr>'.encode()
    ct = parts["[Content_Types].xml"].decode()
    parts["[Content_Types].xml"] = ct.replace("</Types>", '<Override PartName="/xl/drawings/drawing1.xml" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/></Types>').encode()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for n, b in parts.items(): z.writestr(n, b)
PY
mk() { python3 -I "$T/mk.py" "$T/k.xlsx" "$T/$1" "${@:2}"; }
jbid() { cp "$K" "$M"; OUT="$("$P" import bid "$M" "$1" --from "$2" 2>&1)"; RC=$?; LIST="$("$P" bids "$M" 2>&1)"; }
idof() { grep -oE '\(bid-[0-9]+\)' <<<"$LIST" | head -1 | tr -d '()'; }
shown() { "$P" show "$M" "$(idof)" 2>&1; }
whole() { [ $RC = 0 ] && grep -qF -- "$1; Submitted" <<<"$LIST" && [ "$(none "$OUT$LIST" "like for like")" = yes ] && echo yes || echo no; }
lo() { rm -rf "$T/lo"; mkdir -p "$T/lo"; soffice --headless "-env:UserInstallation=file://$T/lo/u" --convert-to "$2" --outdir "$T/lo" "$1" >/dev/null 2>&1; }

# Wall 1 measured as found, every value its row rests on (call 469 point 1: a row is as sure as the worse of its
# quantity and its thing): its type, line and height, its level's elevation, its type's thickness.
sure_wall1() { local f="$1" at; for at in "$W1|type" "$W1|wall line" "$W1|height" "level-0002|elevation" "type-0003|wall thickness"; do
  "$P" measure "$f" "${at%|*}" "${at#*|}" same --source "R. Oak on site" >/dev/null 2>&1 || check sure_wall1 no "${at#*|} not measured"; done; }
echo "== a1: the job changes after the bid is in"
A1=yes; SAID=""
fill "$T/k.csv" "$T/kp.csv" "${PRICED[@]}"; fill "$T/k.csv" "$T/kl.csv" "${LUMP[@]}"
for f in kp kl; do for how in demolish existing temporary; do
  cp "$K" "$M"; "$P" mark "$M" $W1 $how --keep --status Known --source "R. Oak on site" >/dev/null 2>&1; "$P" import bid "$M" "$T/$f.csv" --from "Birch Finishes" >/dev/null 2>&1; BEFORE="$("$P" bids "$M" 2>&1)"
  cp "$K" "$M"; "$P" import bid "$M" "$T/$f.csv" --from "Birch Finishes" >/dev/null 2>&1; "$P" mark "$M" $W1 $how --keep --status Known --source "R. Oak on site" >/dev/null 2>&1; AFTER="$("$P" bids "$M" 2>&1)"
  W="$(case $how in demolish) echo demolish;; existing) echo existing;; *) echo temporary;; esac)"
  { grep -qF "not like for like" <<<"$AFTER" && grep -qF "differs from the job now: " <<<"$AFTER" && grep -qiF "Work: their sheet new work, the job" <<<"$AFTER" && [ "$BEFORE" = "$AFTER" ]; } || A1=no
  SAID="$SAID $f/$how: $(short "$AFTER" 120) |"
done; done
check a1 "$A1" "$SAID"
fill "$T/k.csv" "$T/kl.csv" "${LUMP[@]}"; jbid "$T/kl.csv" "Birch Finishes"; "$P" set "$M" $W1 quantity "250 SF" --line "$PT" --status Known --source "R. Oak on site" >/dev/null 2>&1; sure_wall1 "$M"; LIST="$("$P" bids "$M" 2>&1)"
# How sure was said to differ too before contract 482E: it is the program's own mark.
check a1q "$([ "$(all "$LIST" "not like for like" "the job has 250 SF; their sheet says 216 SF")" = yes ] && [ "$(none "$LIST" "Not priced" "How sure:")" = yes ] && echo yes || echo no)" "$(short "$LIST" 500)"

# One job and one sheet, one answer: the change made before the sheet comes in, and after it.
rename() { python3 -I -c 'import sys; p=sys.argv[1]; s=open(p).read().replace("Two made-up walls (not a real job)","Two other walls (made up)",1); open(p,"w").write(s)' "$1"; }
change() { case $1 in
  added) "$P" line "$M" $W1 "Skim coat" net_area --division 9;;
  removed) "$P" remove-line "$M" $W1 "$PT";;
  quantity) "$P" set "$M" $W2 quantity 16 --line "Tile border" --status Known --source "R. Oak";;
  renamed) rename "$M";; esac >/dev/null 2>&1; }
A1=yes; SAID=""
for f in kp kl; do for how in added removed quantity renamed; do
  cp "$K" "$M"; change $how; "$P" import bid "$M" "$T/$f.csv" --from "Birch Finishes" >/dev/null 2>&1; BEFORE="$("$P" bids "$M" 2>&1)"
  cp "$K" "$M"; "$P" import bid "$M" "$T/$f.csv" --from "Birch Finishes" >/dev/null 2>&1; change $how; AFTER="$("$P" bids "$M" 2>&1)"
  { grep -qF "not like for like" <<<"$AFTER" && [ "$BEFORE" = "$AFTER" ]; } || { A1=no; SAID="$SAID $f/$how: before $(short "$BEFORE" 300) after $(short "$AFTER" 300) |"; }
done; done
check a1o "$A1" "$SAID"

echo "== a2, a3: what is not a cell of the request's tab"
box() { mk "$1" total=1100 "by=Dana Birch" "textbox=Our price EXCLUDES painting and tile"; }
box a2.xlsx; jbid "$T/a2.xlsx" "Birch Finishes"; A1="$(both "not like for like" "a text box on tab Scope: Our price EXCLUDES painting and tile")"; SAID="$(short "$LIST" 300)"
lo "$T/a2.xlsx" xlsx; jbid "$T/lo/a2.xlsx" "Birch Finishes"; [ "$(both "not like for like" "Our price EXCLUDES painting and tile")" = yes ] || A1=no
check a2 "$A1" "$SAID || resaved: $(short "$LIST" 300)"
mk a3p.xlsx total=1100 "picturetab=Proposal letter"; jbid "$T/a3p.xlsx" "Birch Finishes"; A1="$(both "not like for like" "a picture on tab Proposal letter")"; SAID="$(short "$LIST" 200)"
mk a3c.xlsx total=1100 "commenttab=Exclusions|excludes painting"; jbid "$T/a3c.xlsx" "Birch Finishes"; [ "$(both "not like for like" "a comment on tab Exclusions: excludes painting")" = yes ] || A1=no; SAID="$SAID || $(short "$LIST" 200)"
mk a3s.xlsx total=1100 "charttab=Excludes painting"; jbid "$T/a3s.xlsx" "Birch Finishes"; [ "$(both "not like for like" "a chart on tab Excludes painting")" = yes ] || A1=no; SAID="$SAID || $(short "$LIST" 200)"
mk a3m.xlsx total=1100 "comment=labor only"; jbid "$T/a3m.xlsx" "Birch Finishes"; [ "$(both "not like for like" "a comment on tab Scope: labor only")" = yes ] || A1=no; SAID="$SAID || $(short "$LIST" 200)"
check a3 "$A1" "$SAID"

echo "== a4, a5: how a cell is shown"
mk a4.xlsx total=1100 "strike=wall 1|$PT"; jbid "$T/a4.xlsx" "Birch Finishes"; A1="$(both "not like for like" "struck through or hidden, not counted: wall 1: $PT (struck through)")"; SAID="$(short "$LIST" 300)"
for how in strike hide; do mk a4.xlsx priced=1 "$how=wall 1|$PT"; jbid "$T/a4.xlsx" "Birch Finishes"
  [ "$(both "\$1,073.10, the sum of 4 rows" "1 row Not priced" "not counted: wall 1: $PT")" = yes ] || [ "$([ "$(all "$OUT" "\$1,073.10, the sum of 4 rows")" = yes ] && all "$LIST" "\$1,073.10" "1 row Not priced" "not counted: wall 1: $PT")" = yes ] || A1=no; SAID="$SAID || $how: $(short "$LIST" 300)"; done
check a4 "$A1" "$SAID"
A1=yes; SAID=""
for f in '0.00" labor only"' '"$"#,##0" + tax"' '"CA$"#,##0' '[$€-407] #,##0.00'; do
  mk a5.xlsx total=1100 "fmt=$f"; jbid "$T/a5.xlsx" "Birch Finishes"
  { [ $RC != 0 ] && cmp -s "$M" "$K" && grep -qF "their Total" <<<"$OUT" && grep -qF "in the workbook" <<<"$OUT"; } || A1=no; SAID="$SAID$f: exit $RC $(short "$OUT" 130) | "; done
for f in '"$"#,##0.00' '[$$-409]#,##0.00' '#,##0.00 "USD"' '_("$"* #,##0.00_);_("$"* \(#,##0.00\);_("$"* "-"??_);_(@_)'; do
  mk a5g.xlsx total=1100 "fmt=$f"; jbid "$T/a5g.xlsx" "Birch Finishes"; [ "$(whole "-\$134.46")" = yes ] || { A1=no; SAID="$SAID honest $f: $(short "$OUT" 130) | "; }; done
check a5 "$A1" "$SAID"

echo "== k1 to k4: words where a name goes, rows at a cent, half and twice, everything named"
fill "$T/k.csv" "$T/b1.csv" "Total=890" "Includes=work as shown" "Bid by=Lee Dogwood. Labor only, board and paint by GC"; jbid "$T/b1.csv" "Dogwood Interiors"
A1="$([ $RC = 0 ] && all "$LIST" "not like for like" "Bid by holds more than a name: Lee Dogwood. Labor only, board and paint by GC" "includes: work as shown")"
for w in "Lee Dogwood, labor" "Lee, by others" "Lee; tax extra" "Lee, excludes tile"; do fill "$T/k.csv" "$T/b1b.csv" "Total=890" "Bid by=$w"; jbid "$T/b1b.csv" "Dogwood"; grep -qF "Bid by holds more than a name" <<<"$LIST" || { A1=no; SAID="not marked: $w"; }; done
for w in "Dana Birch" "Olney Taxiarch, Birch LLC" "R. Oak" "Dana Lee Ann May Oak Elm"; do fill "$T/k.csv" "$T/b1c.csv" "Total=890" "Bid by=$w"; jbid "$T/b1c.csv" "Dogwood"; [ "$(whole "-\$344.46")" = yes ] || { A1=no; SAID="marked: $w: $(short "$LIST" 200)"; }; done
check k1 "$A1" "$SAID"
fill "$T/k.csv" "$T/b2.csv" "wall 1/$B5/a=150" "wall 1/Hang and tape/a=350" "wall 1/$PT/a=0.01" "wall 2/$B5/a=80" "wall 2/Tile border/a=0.01"; jbid "$T/b2.csv" "Cent Co"
A1="$([ $RC = 0 ] && all "$LIST" "\$580.02" "next to nothing: wall 1: $PT, \$0.01 against ~\$248.40" "wall 2: Tile border, \$0.01 against ~\$434.00" "half the Estimate or less")"; SAID="$(short "$LIST" 500)"
fill "$T/k.csv" "$T/b2u.csv" "wall 1/$B5/a=150" "wall 1/Hang and tape/a=350" "wall 1/$PT/u=0.00001" "wall 2/$B5/a=80" "wall 2/Tile border/a=434"; jbid "$T/b2u.csv" "Cent Co"
[ "$(all "$LIST" "next to nothing: wall 1: $PT, \$0.00 against ~\$248.40")" = yes ] || A1=no
check k2 "$A1" "$SAID || $(short "$LIST" 300)"
fill "$T/k.csv" "$T/b3.csv" "Total=600"; jbid "$T/b3.csv" "Low"; SHOW="$(shown)"; A1="$([ $RC = 0 ] && [ "$(all "$LIST" "-\$634.46" "half the Estimate or less: check what it covers")" = yes ] && all "$SHOW" "half the Estimate or less")"
fill "$T/k.csv" "$T/b3.csv" "Total=2500"; jbid "$T/b3.csv" "High"; [ "$(all "$LIST" "twice the Estimate or more")" = yes ] && [ "$(all "$(shown)" "twice the Estimate or more")" = yes ] || A1=no
SAID=""; fill "$T/k.csv" "$T/b3.csv" "Total=1.100"; jbid "$T/b3.csv" "Euro"; { [ $RC != 0 ] && cmp -s "$M" "$K" && grep -qF 'their Total, "1.100" has three decimals' <<<"$OUT"; } || A1=no; SAID="$(short "$OUT" 200)"
fill "$T/k.csv" "$T/b3.csv" "wall 2/Tile border/a=\$1.100"; jbid "$T/b3.csv" "Euro"; { [ $RC != 0 ] && grep -qF "three decimals" <<<"$OUT"; } || A1=no
fill "$T/k.csv" "$T/b3.csv" "Total=0.02"; jbid "$T/b3.csv" "Tiny"; grep -qF "half the Estimate or less" <<<"$LIST" || A1=no
check k3 "$A1" "$SAID"
fill "$T/k.csv" "$T/b4.csv" "${LUMP[@]}" "wall 1/$B5/How sure=ok" "wall 1/Hang and tape/How sure=ok" "wall 1/$PT/How sure=ok" "wall 2/$B5/How sure=ok" "wall 2/Tile border/How sure=ok" "wall 2/Tile border/Note=see letter" "count=Our price is for labor only and excludes paint"
jbid "$T/b4.csv" "Seven"; SHOW="$(shown)"
check k4 "$([ "$(all "$SHOW" "Note: their sheet see letter" "Our price is for labor only and excludes paint" "wall 2, Tile border, How sure: their sheet ok, the job Assumed")" = yes ] && ! grep -qE "and [0-9]+ more" <<<"$SHOW" && echo yes || echo no)" "$(short "$SHOW" 900)"

echo "== h1 to h10: the honest bid is not scolded"
fill "$T/k.csv" "$T/h1.csv" "${PRICED[@]}"; fill "$T/k.csv" "$T/h1l.csv" "${LUMP[@]}"; A1=yes; SAID=""
for f in "h1:+\$97.84" "h1l:-\$134.46"; do
  cp "$K" "$M"; "$P" line "$M" $W2 "Plates" 3 --status Known --source "made-up count" --division 16 >/dev/null; "$P" import bid "$M" "$T/${f%%:*}.csv" --from "Birch Finishes" >/dev/null 2>&1; RC=$?; LIST="$("$P" bids "$M" 2>&1)"; OUT=""
  [ "$(whole "${f#*:}")" = yes ] || A1=no
  cp "$K" "$M"; "$P" import bid "$M" "$T/${f%%:*}.csv" --from "Birch Finishes" >/dev/null 2>&1; "$P" line "$M" $W2 "Plates" 3 --status Known --source "made-up count" --division 16 >/dev/null; [ "$("$P" bids "$M" 2>&1)" = "$LIST" ] || A1=no
  SAID="$SAID$(short "$LIST" 200) | "; done
check h1 "$A1" "$SAID"
jbid "$T/h1.csv" "Birch Finishes"; "$P" set "$M" $W1 quantity "216 SF" --line "$PT" --status Known --source "R. Oak on site" >/dev/null 2>&1; sure_wall1 "$M"; LIST="$("$P" bids "$M" 2>&1)"
# Contract 482E as ruled: how sure a row is and what is to verify on it are the program's words, not his scope. Wall 1 measured, the bid
# stands like for like, +$97.84 (it read not like for like for How sure, on wall 1's three rows, before), and no row is less sure.
check h2 "$([ "$(whole "+\$97.84")" = yes ] && [ "$(none "$LIST" "not like for like" "differs" "not read" "less sure")" = yes ] && echo yes || echo no)" "$(short "$LIST" 400)"
A1=yes; SAID=""
for w in "30 days" "60 days" "30 days from date" "end of January" "1/30/2027 5:00 PM"; do fill "$T/k.csv" "$T/h3.csv" "${LUMP[@]}" "Good until=$w"; jbid "$T/h3.csv" "Birch"; [ "$(whole "-\$134.46")" = yes ] && grep -qF "good until: $w" <<<"$LIST" || { A1=no; SAID="$SAID$w: $(short "$LIST" 200) | "; }; done
for w in "none" "none noted" "n/a" "N/A"; do fill "$T/k.csv" "$T/h3.csv" "${LUMP[@]}" "Excludes=$w"; jbid "$T/h3.csv" "Birch"; [ "$(whole "-\$134.46")" = yes ] || { A1=no; SAID="$SAID excludes $w: $(short "$LIST" 200) | "; }; done
fill "$T/k.csv" "$T/h3.csv" "${LUMP[@]}" "Excludes=tile"; jbid "$T/h3.csv" "Birch"; [ "$(none "$OUT$LIST" "Not priced" "no priced row")" = yes ] && grep -qF "one Total for the whole" <<<"$OUT$LIST" || { A1=no; SAID="$SAID lump: $(short "$OUT" 300)"; }
check h3 "$A1" "$SAID"
H="$T/semi.json"; python3 -I -c 'import sys,json; s=open(sys.argv[1]).read().replace("Two made-up walls (not a real job)","Garage; and studio (made up)"); open(sys.argv[2],"w").write(s)' "$K" "$H"
"$P" export subcontractor "$H" "$T/h4.csv" --division 9 >/dev/null; fill "$T/h4.csv" "$T/h4f.csv" "Total=1100"; cp "$H" "$M"; OUT="$("$P" import bid "$M" "$T/h4f.csv" --from "Semi" 2>&1)"; RC=$?; LIST="$("$P" bids "$M" 2>&1)"
check h4 "$(whole "-\$134.46")" "exit $RC; $(short "$OUT" 260)"
P5="$T/pena.json"; python3 -I -c 'import sys; s=open(sys.argv[1],encoding="utf-8").read().replace("Two made-up walls (not a real job)","Pe\u00f1a cottage \u2013 caf\u00e9 wing (made up)"); open(sys.argv[2],"w",encoding="utf-8").write(s)' "$K" "$P5"
"$P" export subcontractor "$P5" "$T/h5.csv" --division 9 >/dev/null
MARK="$(head -c 3 "$T/h5.csv" | od -An -tx1 | tr -d ' ')"
python3 -I -c 'import sys; s=open(sys.argv[1],encoding="utf-8-sig").read().replace("\nTotal,\n","\nTotal,1100\n"); open(sys.argv[2],"w",encoding="cp1252").write(s)' "$T/h5.csv" "$T/h5w.csv"
cp "$P5" "$M"; OUT="$("$P" import bid "$M" "$T/h5w.csv" --from "Windows" 2>&1)"; RC=$?; LIST="$("$P" bids "$M" 2>&1)"
check h5 "$([ "$MARK" = efbbbf ] && [ "$(whole "-\$134.46")" = yes ] && echo yes || echo no)" "the request begins $MARK; exit $RC; $(short "$OUT" 260)"
A1=yes; SAID=""
python3 -I - "$T/kl.csv" "$T/h6a.csv" "$T/h6b.csv" <<'PY'
import sys
s = open(sys.argv[1], encoding="utf-8-sig").read()
open(sys.argv[2], "w").write("Birch Finishes\n12 Made Up Rd\n" + s)
open(sys.argv[3], "w").write("Ref:,our job 22\n" + s)
PY
jbid "$T/h6a.csv" "Head"; [ "$(both "not like for like" "Birch Finishes; 12 Made Up Rd")" = yes ] || { A1=no; SAID="$SAID$(short "$OUT" 200) | "; }
jbid "$T/h6b.csv" "Head"; [ $RC = 0 ] && grep -qF "our job 22" <<<"$LIST" || { A1=no; SAID="$SAID$(short "$OUT" 200) | "; }
mk h6c.xlsx total=1100 "cover=Cover|Our proposal, see next tab"; jbid "$T/h6c.xlsx" "Cover Co"; [ "$(both "\$1,100.00" "tab Cover: Our proposal, see next tab")" = yes ] || { A1=no; SAID="$SAID$(short "$OUT" 200)"; }
check h6 "$A1" "$SAID"
fill "$T/k.csv" "$T/h8.csv" "wall 1/$B5/u=.70 per SF" "wall 1/Hang and tape/u=1.75" "wall 1/Hang and tape/a=378" "wall 1/$PT/u=0.70/SF" "wall 2/$B5/u=0.70" "wall 2/$B5/a=82" "wall 2/Tile border/u=33" "wall 1/$B5/Unit=sq ft"
python3 -I -c 'import sys; s=open(sys.argv[1]).read().replace("Unit price","Unit Price ($)").replace(",Amount,",",Amount ($),"); open(sys.argv[2],"w").write(s)' "$T/h8.csv" "$T/h8b.csv"
jbid "$T/h8b.csv" "Usual"
# 151.20 + 378.00 + 151.20 (paint at 0.70) + 82 (81.90 to the dollar) + 462.00 = 1,224.40
check h8 "$([ "$(both "\$1,224.40" "wall 2: $B5: their Amount \$82.00 is \$81.90 to the dollar")" = yes ] && [ "$(none "$OUT$LIST" "like for like" "not read")" = yes ] && echo yes || echo no)" "exit $RC; $(short "$OUT" 600)"
jbid "$T/kl.csv" "Birch"
check h9 "$([ $RC = 0 ] && grep -qF "one Total for the whole" <<<"$OUT" && [ "$(none "$OUT" "Not priced" "rows priced: 0")" = yes ] && echo yes || echo no)" "$(short "$OUT" 400)"
lo "$T/h6c.xlsx" ods; lo "$T/k.xlsx" ods; cp "$K" "$M"; OUT="$("$P" import bid "$M" "$T/lo/k.ods" --from "Ods" 2>&1)"; RC=$?
check h10 "$([ $RC != 0 ] && cmp -s "$M" "$K" && all "$OUT" "LibreOffice" "save it as XLSX or CSV")" "exit $RC; $(short "$OUT" 260)"

echo "== old: a bid saved before is read as it was"
jbid "$T/kp.csv" "Birch Finishes"
python3 -I - "$M" "$T/old.json" <<'PY'
import json, sys
j = json.load(open(sys.argv[1]))
def strip(x):
    if isinstance(x, dict):
        if "pl::bid" in x:
            b = x["pl::bid"]; b.pop("words", None); b.pop("lump", None)
            for r in b.get("rows", []): r.pop("said", None); r.pop("out", None)
        for v in x.values(): strip(v)
    elif isinstance(x, list):
        for v in x: strip(v)
strip(j); open(sys.argv[2], "w").write(json.dumps(j, indent=2) + "\n")
PY
OLD="$("$P" bids "$T/old.json" 2>&1)"
check old "$([ "$(all "$OLD" "+\$97.84; Submitted" "compared once, when read")" = yes ] && [ "$(none "$("$P" bids "$M" 2>&1)" "compared once")" = yes ] && echo yes || echo no)" "$(short "$OLD" 300)"

# ---- the honest path, as the judge's parts 4 and 7 had it: none of these may turn
echo "== g: what held, held"
A1=yes; SAID=""
hold() { jbid "$1" "Birch Finishes"; [ "$(whole "$2")" = yes ] || { A1=no; SAID="$SAID ${1##*/}: $(short "$LIST" 200) |"; }; }
mk g1.xlsx priced=1; mk g2.xlsx priced=1 amounts=1 money=1 day=1
hold "$T/kp.csv" "+\$97.84"; hold "$T/g1.xlsx" "+\$97.84"; lo "$T/g2.xlsx" xlsx; hold "$T/lo/g2.xlsx" "+\$97.84"
lo "$T/g1.xlsx" 'csv:Text - txt - csv (StarCalc):44,34,76'; hold "$T/lo/g1.csv" "+\$97.84"
lo "$T/g1.xlsx" 'csv:Text - txt - csv (StarCalc):44,34,ANSI'; hold "$T/lo/g1.csv" "+\$97.84"
check g4 "$A1" "$SAID"
python3 -I - "$T" <<'PY'
import csv, io, sys
t = sys.argv[1]
rows = list(csv.reader(open(f"{t}/kp.csv", encoding="utf-8-sig")))
h = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
end = next(i for i in range(h + 1, len(rows)) if not any(rows[i]))
def out(name, rs, d=",", nl="\n", mark=""):
    if d != ",": rs = [r + [""] * (12 - len(r)) for r in rs]  # as a spreadsheet saves it: every row to the sheet's width
    b = io.StringIO(); csv.writer(b, delimiter=d, lineterminator=nl).writerows(rs); open(f"{t}/{name}", "w", newline="", encoding="utf-8").write(mark + b.getvalue())
pad = lambda r: r + [""] * (12 - len(r))
def is_ref(c): return c.startswith("No. ")  # a Ref: `No. 4: ...` since contract 501F
body = [pad(r) for r in rows[h:end]]
def table(f): return rows[:h] + f(body) + rows[end:]
out("m01.csv", rows, nl="\r\n", mark="\ufeff")
out("m02.csv", rows, d=";"); out("m03.csv", rows, d="\t")
out("m04.csv", table(lambda b: [[r[7], r[8]] + r[:7] + r[9:] for r in b]))
out("m05.csv", [[""] + r if r else r for r in rows])
out("m06.csv", table(lambda b: [r[:2] + [""] + r[2:] for r in b]))
out("m07.csv", [(["#"] if r[:1] == ["Ref"] else [str(i + 1)] if r[:1] and is_ref(r[0]) else [""]) + r if r else r for i, r in enumerate(rows)])
out("m08.csv", table(lambda b: b[:1] + b[:0:-1]))
out("m09.csv", table(lambda b: [x for r in b for x in (r, [])][:-1]))
out("m10.csv", rows[:h] + [[c.upper() if not is_ref(c) else c for c in r] for r in rows[h:]])
out("m11.csv", [["Total", "", "", "", "", "", "", "", "1,332.30"] if r[:1] == ["Total"] else r for r in rows])
out("m12.csv", [["Total", "$1,332.30"] if r[:1] == ["Total"] else r for r in rows])
out("m13.csv", table(lambda b: [b[0]] + [r[:7] + [r[7] + "/" + r[4] if r[7] else ""] + r[8:] for r in b[1:]]))
out("m14.csv", table(lambda b: [b[0]] + [[c.replace(" ", "\u00a0") if i == 2 else c for i, c in enumerate(r)] for r in b[1:]]))
PY
mk m15.xlsx priced=1; python3 -I -c 'import sys,openpyxl; wb=openpyxl.load_workbook(sys.argv[1]); wb.create_sheet("Sheet2"); ws=wb.worksheets[0]; [ws.merge_cells(start_row=n,start_column=1,end_row=n,end_column=6) for n in (1,2,3)]; wb.save(sys.argv[2])' "$T/m15.xlsx" "$T/m16.xlsx"
A1=yes; SAID=""
for f in m01 m02 m03 m04 m05 m06 m07 m08 m09 m10 m11 m12 m13 m14; do hold "$T/$f.csv" "+\$97.84"; done; hold "$T/m16.xlsx" "+\$97.84"
check g7 "$A1" "$SAID"
# Marked, and stopped with the row named.
A1=yes; SAID=""
marks() { jbid "$1" "Birch Finishes"; { [ $RC = 0 ] && grep -qF "not like for like" <<<"$LIST"; } || { A1=no; SAID="$SAID $2: exit $RC $(short "$LIST" 150) |"; }; }
fill "$T/kp.csv" "$T/n.csv" "keep=4"; marks "$T/n.csv" "a row gone"
fill "$T/kp.csv" "$T/n.csv" "wall 2/Tile border/q=12" "wall 2/Tile border/u=33"; marks "$T/n.csv" quantity
fill "$T/kp.csv" "$T/n.csv" "wall 2/Tile border/Unit=LF"; marks "$T/n.csv" unit
fill "$T/kp.csv" "$T/n.csv" "wall 2/Tile border/Where=wall 9"; marks "$T/n.csv" where
fill "$T/kp.csv" "$T/n.csv" "scope=Division 9, Finishes - drywall only"; marks "$T/n.csv" scope
fill "$T/kp.csv" "$T/n.csv" "wall 2/Tile border/u=incl."; marks "$T/n.csv" incl
mk n.xlsx priced=1; python3 -I -c 'import sys,openpyxl; wb=openpyxl.load_workbook(sys.argv[1]); ws=wb.active; n=next(c.row for c in ws["B"] if c.value=="wall 1"); ws.merge_cells(start_row=n,start_column=8,end_row=n+2,end_column=8); wb.save(sys.argv[2])' "$T/n.xlsx" "$T/n2.xlsx"; marks "$T/n2.xlsx" merged; grep -qF "2 rows Not priced" <<<"$LIST" || A1=no
check g7m "$A1" "$SAID"
A1=yes; SAID=""
stop() { fill "$T/k.csv" "$T/s.csv" "$@"; jbid "$T/s.csv" "S"; { [ $RC != 0 ] && cmp -s "$M" "$K" && grep -qE "row [0-9]+" <<<"$OUT"; } || { A1=no; SAID="$SAID $*: $(short "$OUT" 120) |"; }; }
for w in "(1100)" "-1100" "1.100,00" "1.1k" "TBD" "USD 1100" "1100/LS" "labor only"; do stop "Total=$w"; done
# "(33)", "TBD" and "33/SY" stopped the sheet before call 499; they are read now (t6).
for w in "-33" "labor only" "0.70-0.80"; do stop "wall 1/$B5/u=$w"; done
mk s.xlsx total=1100 'fmt=0%'; jbid "$T/s.xlsx" "S"; { [ $RC != 0 ] && cmp -s "$M" "$K"; } || { A1=no; SAID="$SAID percent |"; }
mk s.xlsx priced=1 amounts=1; jbid "$T/s.xlsx" "S"; { [ $RC != 0 ] && grep -qF "no figure saved" <<<"$OUT"; } || { A1=no; SAID="$SAID formulas: $(short "$OUT" 120) |"; }
check g7s "$A1" "$SAID"
# Part 4: the five side by side.
cp "$K" "$M"
five() { "$P" import bid "$M" "$1" --from "$2" >/dev/null 2>&1; }
five "$T/kp.csv" "Birch Finishes"
fill "$T/k.csv" "$T/cl.csv" "wall 1/$B5/u=0.65" "wall 1/Hang and tape/u=1.70" "wall 1/$PT/u=1.15" "wall 2/$B5/u=0.65" "wall 2/Tile border/u=32"; five "$T/cl.csv" "Clover Drywall"
five "$T/b1.csv" "Dogwood Interiors"
fill "$T/k.csv" "$T/elm.csv" "wall 1/$B5/u=0.70" "wall 1/Hang and tape/u=1.75" "wall 2/$B5/u=0.70"; five "$T/elm.csv" "Elm Board Co"
fill "$T/k.csv" "$T/fern.csv" "Total=900" "Excludes=painting; tile"; five "$T/fern.csv" "Fern Finishes"
LIST="$("$P" bids "$M" 2>&1)"
check g4t "$([ "$(all "$LIST" "+\$97.84; Submitted" "+\$45.59; Submitted" "2 rows Not priced" "their 3 priced rows come to \$611.10, the Estimate for those same rows ~\$552.06: \$59.04 over" "excludes: painting; tile")" = yes ] && [ "$(grep -c 'not like for like' <<<"$LIST")" = 3 ] && echo yes || echo no)" "$(short "$LIST" 900)"

# ---- a real sub's sheet is read, or he is told what to write (call 481, contract 440S1f)
echo "== r: a real sub's sheet"
rf() { fill "$T/k.csv" "$T/r481.csv" "$@"; jbid "$T/r481.csv" "Birch Finishes"; }
P4=("wall 1/$B5/u=0.70" "wall 1/Hang and tape/u=1.75" "wall 2/$B5/u=0.70" "wall 2/Tile border/u=33")   # all but the paint
P3=("wall 1/Hang and tape/u=1.75" "wall 1/$PT/u=1.20" "wall 2/$B5/u=0.70")                             # all but board 1 and tile
marked_as() { [ $RC = 0 ] && [ "$(all "$LIST" "not like for like" "$@")" = yes ] && echo yes || echo no; }
has() { grep -qF -- "$2" <<<"$1"; }
cp "$T/k.xlsx" "$T/r1.xlsx"
python3 -I - "$T/r1.xlsx" <<'PY'
import sys, openpyxl
wb = openpyxl.load_workbook(sys.argv[1]); ws = wb.active
next(r for r in ws.iter_rows() if r[0].value == "Total")[1].value = 1100
t = wb.create_sheet("Exclusions")
for w in ("EXCLUSIONS", "Painting and primer", "Tile border", "Permit fees"): t.append([w])
wb.save(sys.argv[1])
PY
jbid "$T/r1.xlsx" "Birch Finishes"; SHOW="$(shown)"
check r1 "$([ "$(marked_as "excludes: " "tab Exclusions: Painting and primer" "tab Exclusions: Tile border" "tab Exclusions: Permit fees")" = yes ] && [ "$(all "$SHOW" "Painting and primer" "Tile border" "Permit fees")" = yes ] && echo yes || echo no)" "$(short "$LIST" 400)"

A1=yes; SAID=""
for w in "Lee Dogwood, no paint" "Lee Dogwood - w/o paint" "Lee Dogwood, less tile" "Lee, board not ours"; do rf "Total=890" "Bid by=$w"; [ "$(marked_as "Bid by holds more than a name: $w")" = yes ] || { A1=no; SAID="$SAID $w: $(short "$LIST" 120) |"; }; done
for w in "Dana Birch LLC" "Birch Drywall Co, Inc" "Dana Birch & Sons"; do rf "Total=890" "Bid by=$w"; [ "$(whole "-\$344.46")" = yes ] || { A1=no; SAID="$SAID marked $w: $(short "$LIST" 120) |"; }; done
check r2 "$A1" "$SAID"

rf "${P4[@]}" "wall 1/$PT/u=9.00" "wall 1/$PT/Unit=SY"; SHOW="$(shown)"
A1="$([ $RC = 0 ] && [ "$(all "$SHOW" "\$1,289.10" "their \$9.00 per SY is \$1.00 per SF" "= \$216.00")" = yes ] && has "$LIST" "+\$54.64; Submitted" && echo yes || echo no)"; SAID="$(short "$SHOW" 300)"
rf "wall 1/$B5/u=100" "wall 1/$B5/Unit=SQ" "wall 1/Hang and tape/u=1.75" "wall 1/$PT/u=1.20" "wall 2/$B5/u=0.70" "wall 2/Tile border/u=33"; SHOW="$(shown)"
[ "$(all "$SHOW" "their \$100.00 per SQ is \$1.00 per SF" "\$1,397.10")" = yes ] || { A1=no; SAID="$SAID || SQ $(short "$SHOW" 300)"; }
rf "${P4[@]}" "wall 1/$PT/u=10.80" "wall 1/$PT/Unit=LF"; SHOW="$(shown)"
{ [ "$(marked_as "priced per another unit" "per LF" "\$1,073.10")" = yes ] && [ "$(none "$LIST$SHOW" "\$3,405.90" "\$2,332.80")" = yes ]; } || { A1=no; SAID="$SAID || LF $(short "$LIST" 300)"; }
rf "${P4[@]}" "wall 1/$PT/a=250" "wall 1/$PT/Unit=LF"; [ "$(marked_as "\$1,323.10")" = yes ] || { A1=no; SAID="$SAID || LF amount $(short "$LIST" 300)"; }
check r3 "$A1" "$SAID"

mk r4.xlsx priced=1
python3 -I - "$T/r4.xlsx" <<'PY'
import sys, openpyxl
wb = openpyxl.load_workbook(sys.argv[1]); ws = wb.active
t = wb.copy_worksheet(ws); t.title = "Revised"
h = [c.value for c in next(r for r in t.iter_rows() if r[0].value == "Ref")]
for (w, s, p) in (("wall 1", "Gypsum board 5/8 in", .5), ("wall 1", "Hang and tape", 1.5), ("wall 1", "Paint, two coats", 1.0), ("wall 2", "Gypsum board 5/8 in", .5), ("wall 2", "Tile border", 30)):
    next(r for r in t.iter_rows() if len(r) > 2 and r[1].value == w and r[2].value == s)[h.index("Unit price")].value = p
wb.save(sys.argv[1])
PY
jbid "$T/r4.xlsx" "Birch Finishes"
A1="$(marked_as "\$1,332.30" "tab Revised" "\$1,126.50" "--tab")"; SAID="$(short "$OUT" 300)"; has "$OUT" "read from tab \"Scope\"" || A1=no
for t in "Revised|\$1,126.50|-\$107.96" "Scope|\$1,332.30|+\$97.84"; do IFS='|' read -r tab fig diff <<<"$t"; cp "$K" "$M"; OUT="$("$P" import bid "$M" "$T/r4.xlsx" --from "Birch Finishes" --tab "$tab" 2>&1)"; RC=$?; LIST="$("$P" bids "$M" 2>&1)"
  { [ "$(whole "$diff")" = yes ] && has "$LIST" "$fig" && has "$OUT" "read from tab \"$tab\""; } || { A1=no; SAID="$SAID || $tab: $(short "$OUT$LIST" 300)"; }; done
check r4 "$A1" "$SAID"

# Each form, one at a time.
A1=yes; SAID=""
# On the paint, under a priced row: they stood on the first row, with nothing above it, before call 499.
for c in "u=w/ above" "q=w/ above" "a=w/ above" "u=incl w/ above" "u=w/ hang"; do rf "${P4[@]}" "wall 1/$PT/$c"; { [ "$(marked_as "1 row at no charge")" = yes ] && has "$(shown)" "in the row above"; } || { A1=no; SAID="$SAID $c: $(short "$OUT" 150) |"; }; done
check r5a "$A1" "$SAID"
A1=yes; SAID=""
for w in "by GC" "by others" "NIC" "N/A" "by owner"; do rf "${P3[@]}" "wall 1/$B5/u=0.70" "wall 2/Tile border/u=$w"; { [ "$(marked_as "excludes: wall 2: Tile border")" = yes ] && has "$(shown)" "\$870.30"; } || { A1=no; SAID="$SAID $w: $(short "$OUT$LIST" 150) |"; }; done
check r5b "$A1" "$SAID"
A1=yes; SAID=""
for w in "1.20 SF" "\$1.20 SF" "1.20 sq. ft." "1.20 psf" "@ 1.20"; do rf "${P4[@]}" "wall 1/$PT/u=$w"; [ "$(whole "+\$97.84")" = yes ] || { A1=no; SAID="$SAID $w: $(short "$OUT" 150) |"; }; done
for w in "33 each" "\$33 each" "33 ea."; do rf "${P3[@]}" "wall 1/$B5/u=0.70" "wall 2/Tile border/u=$w"; [ "$(whole "+\$97.84")" = yes ] || { A1=no; SAID="$SAID $w: $(short "$OUT" 150) |"; }; done
check r5c "$A1" "$SAID"
A1=yes; SAID=""
for w in "plus tax" "labor only"; do fill "$T/k.csv" "$T/r481.csv" "Total=1100"
  python3 -I -c 'import sys; p,w=sys.argv[1:]; s=open(p).read(); assert "Total,1100" in s; open(p,"w").write(s.replace("Total,1100","Total,1100,"+w,1))' "$T/r481.csv" "$w"
  jbid "$T/r481.csv" "Birch Finishes"; { [ "$(marked_as "Total: $w")" = yes ] && has "$(shown)" "\$1,100.00"; } || { A1=no; SAID="$SAID $w: $(short "$OUT" 150) |"; }; done
rf "${P3[@]}" "wall 1/$B5/u=by hand"; { [ $RC != 0 ] && has "$OUT" "write the number alone"; } || { A1=no; SAID="$SAID refusal: $(short "$OUT" 200)"; }
check r5d "$A1" "$SAID"

rf "${P4[@]}" "wall 1/$PT/u=1.20" "own=Alternate 1: delete tile border, deduct|-434"; SHOW="$(shown)"
A1="$([ $RC = 0 ] && has "$LIST" "+\$97.84; Submitted" && [ "$(none "$LIST" "not like for like")" = yes ] && [ "$(all "$SHOW" "\$1,332.30" "alternate, not in their bid: Alternate 1: delete tile border, deduct, -\$434.00")" = yes ] && echo yes || echo no)"; SAID="$(short "$OUT$SHOW" 300)"
rf "${P4[@]}" "wall 1/$PT/u=1.20" "own=Discount|-50"; { [ "$(marked_as "deduct of \$50.00" "Discount")" = yes ] && has "$(shown)" "\$1,282.30"; } || { A1=no; SAID="$SAID || discount: $(short "$OUT$LIST" 300)"; }
check r6 "$A1" "$SAID"

A1=yes; SAID=""
for w in "Total Price" "Grand Total" "Bid Total"; do rf "under=$w|1100"; { [ $RC = 0 ] && has "$(shown)" "\$1,100.00"; } || { A1=no; SAID="$SAID $w: $(short "$OUT" 150) |"; }; done
fill "$T/k.csv" "$T/r7.csv" "${P4[@]}" "wall 1/$PT/u=1.20"
python3 -I - "$T" <<'PY'
import sys
t = sys.argv[1]
s = open(f"{t}/r7.csv", encoding="utf-8-sig").read()
assert ",Quantity," in s and "Two made-up walls (not a real job)" in s
open(f"{t}/r7q.csv", "w", encoding="utf-8").write(s.replace(",Quantity,", ",Qty,", 1))
mac = s.replace("Two made-up walls (not a real job)", "Pe\u00f1a cottage \u2013 caf\u00e9 wing (made up)")
open(f"{t}/r7m.csv", "wb").write(mac.replace("\n", "\r").encode("mac_roman"))
PY
jbid "$T/r7q.csv" "Birch Finishes"; [ "$(whole "+\$97.84")" = yes ] || { A1=no; SAID="$SAID Qty: $(short "$OUT$LIST" 200) |"; }
cp "$K" "$T/r7.json"; python3 -I -c 'import sys; p=sys.argv[1]; s=open(p, encoding="utf-8").read().replace("Two made-up walls (not a real job)","Pe\u00f1a cottage \u2013 caf\u00e9 wing (made up)",1); open(p,"w",encoding="utf-8").write(s)' "$T/r7.json"
cp "$T/r7.json" "$M"; OUT="$("$P" import bid "$M" "$T/r7m.csv" --from "Birch Finishes" 2>&1)"; RC=$?; LIST="$("$P" bids "$M" 2>&1)"; [ "$(whole "+\$97.84")" = yes ] || { A1=no; SAID="$SAID Mac: $(short "$OUT$LIST" 300)"; }
check r7 "$A1" "$SAID"

# ---- the follow-up: what a sheet shows, and what a name may carry (contract 440S1g)
echo "== s: what the sheet shows"
A1=yes; SAID=""
# Call 499: call 481 point 2 stands as written, so these two mark now; they were whole, and said.
for w in "Dana Birch, Birch Finishes" "Dana Birch, estimator" "Lee, except tile" "Lee, NIC tile" "Lee, add 100 for paint" "Lee, deduct tile" "Lee, without board" "Lee, materials extra" "Lee, by others: paint" "Lee Dogwood 2 rows open"; do rf "Total=890" "Bid by=$w"; [ "$(marked_as "Bid by holds more than a name: $w")" = yes ] || { A1=no; SAID="$SAID unmarked $w |"; }; done
rf "Total=890" "Bid by=Lee Dogwood of Dogwood Interiors"; [ "$(whole "-\$344.46")" = yes ] || { A1=no; SAID="$SAID of"; }
check s1 "$A1" "$SAID"
A1=yes; SAID=""
for w in "LS 400" "400 LS" "400/LS" "LS \$400"; do rf "${P3[@]}" "wall 1/$B5/u=0.70" "wall 2/Tile border/u=$w"; { [ "$(whole "+\$35.84")" = yes ] && has "$(shown)" "\$1,270.30" && has "$LIST" "$w is their Amount for the row"; } || { A1=no; SAID="$SAID $w: $(short "$LIST" 300) |"; }; done
rf "${P3[@]}" "wall 1/$B5/u=0.70" "wall 2/Tile border/u=LS 400" "wall 2/Tile border/a=462"; { [ $RC != 0 ] && has "$OUT" "keep one"; } || { A1=no; SAID="$SAID clash: $(short "$OUT" 200)"; }
check s2 "$A1" "$SAID"
A1=yes; SAID=""
for w in "Our price" "Lump Sum Bid"; do rf "under=$w|1100"; { [ $RC = 0 ] && has "$(shown)" "\$1,100.00"; } || { A1=no; SAID="$SAID $w: $(short "$OUT" 150) |"; }; done
check s3 "$A1" "$SAID"
rf "Total=1000" "under=Grand Total|1,200.00"
check s4 "$([ "$(marked_as "their Total says \$1,000.00 and their Grand Total \$1,200.00: taken at \$1,000.00")" = yes ] && echo yes || echo no)" "$(short "$LIST" 400)"
python3 -I - "$T" <<'PY'
import sys
t = sys.argv[1]
s = open(f"{t}/r7.csv", encoding="utf-8-sig").read()
open(f"{t}/s5.csv", "wb").write(s.replace("Two made-up walls (not a real job)", "Pe\u00f1a cottage \u2013 caf\u00e9 wing (made up)").encode("mac_roman"))
PY
cp "$T/r7.json" "$M"; OUT="$("$P" import bid "$M" "$T/s5.csv" --from "Birch Finishes" 2>&1)"; RC=$?; LIST="$("$P" bids "$M" 2>&1)"
A1="$([ "$(whole "+\$97.84")" = yes ] && has "$OUT" "read as Macintosh text" && echo yes || echo no)"; SAID="$(short "$OUT$LIST" 400)"
# A Windows file with a long dash closed up against its words is still Windows text.
python3 -I - "$T" <<'PY'
import sys
t = sys.argv[1]
s = open(f"{t}/r7.csv", encoding="utf-8-sig").read()
open(f"{t}/s5w.csv", "wb").write(s.replace("Two made-up walls (not a real job)", "Two walls\u2014made up, not a real job").encode("cp1252"))
PY
cp "$T/r7.json" "$M"; OUT="$("$P" import bid "$M" "$T/s5w.csv" --from "Birch Finishes" 2>&1)"; RC=$?
has "$OUT" "Macintosh" && { A1=no; SAID="Windows read as Mac: $(short "$OUT" 300)"; }
check s5 "$A1" "$SAID"
# A workbook made from the honest one: `xl out.xlsx <python on ws>`.
xl() { python3 -I -c '
import sys, openpyxl
from openpyxl.styles import Font, PatternFill
from openpyxl.cell.rich_text import CellRichText, TextBlock
from openpyxl.cell.text import InlineFont
wb = openpyxl.load_workbook(sys.argv[1]); ws = wb.active
def cell(where, scope, col): return next(r for r in ws.iter_rows() if len(r) > 2 and r[1].value == where and r[2].value == scope)[col]
def under(word): return next(r for r in ws.iter_rows() if r[0].value == word)[1]
struck = lambda a, b: CellRichText(TextBlock(InlineFont(strike=True), a), b)
exec(sys.argv[3]); wb.save(sys.argv[2])' "$T/g1.xlsx" "$T/$1" "$2"; }
xl s6.xlsx 'ws.column_dimensions["H"].hidden = True'; jbid "$T/s6.xlsx" "Birch Finishes"
check s6 "$([ "$(marked_as "the Unit price column is hidden in the workbook" "\$1,332.30")" = yes ] && echo yes || echo no)" "$(short "$OUT$LIST" 400)"
A1=yes; SAID=""
xl s7.xlsx 'cell("wall 2", "Tile border", 7).font = Font(color="FFFFFF")'; jbid "$T/s7.xlsx" "Birch Finishes"
[ "$(marked_as "in white text" "\$870.30")" = yes ] || { A1=no; SAID="$(short "$OUT$LIST" 300)"; }
xl s7b.xlsx 'c = cell("wall 2", "Tile border", 7); c.font = Font(color="FFFFFF"); c.fill = PatternFill("solid", fgColor="1F3864")'; jbid "$T/s7b.xlsx" "Birch Finishes"
[ "$(whole "+\$97.84")" = yes ] || { A1=no; SAID="$SAID || dark: $(short "$OUT$LIST" 300)"; }
check s7 "$A1" "$SAID"
A1=yes; SAID=""
xl s8.xlsx 'cell("wall 1", "Paint, two coats", 7).value = struck("1.50 ", "1.20")'; jbid "$T/s8.xlsx" "Birch Finishes"
{ [ $RC != 0 ] && has "$OUT" "partly struck through"; } || { A1=no; SAID="$(short "$OUT" 300)"; }
xl s8b.xlsx 'under("Includes").value = CellRichText("board and tape ", TextBlock(InlineFont(strike=True), "and paint"))'; jbid "$T/s8b.xlsx" "Birch Finishes"
[ "$(marked_as "struck through: and paint")" = yes ] || { A1=no; SAID="$SAID || words: $(short "$OUT$LIST" 300)"; }
check s8 "$A1" "$SAID"

# ---- the sixth judgment (call 499, contract 499B)
echo "== t: the sixth judgment's nine"
ALL5=("${P4[@]}" "wall 1/$PT/u=1.20")
# Each row of his on the sheet: `row_at <in> <out> <place> <cells|by|bars>`: before the row whose Where and Scope are given, or "end".
row_at() { python3 -I - "$@" <<'PY'
import csv, sys
src, dst, where, cells = sys.argv[1:]
rows = list(csv.reader(open(src, encoding="utf-8-sig"))); h = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
n = next(i for i in range(h + 1, len(rows)) if not any(rows[i])) if where == "end" else next(i for i, r in enumerate(rows) if i > h and len(r) > 2 and r[1] + "/" + r[2] == where)
rows.insert(n, cells.split("|")); csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(rows)
PY
}
A1=yes; SAID=""
no() { A1=no; SAID="$SAID $1: $(short "$OUT$LIST" 260) |"; }
rf "${P3[@]}" "wall 2/Tile border/u=33" "wall 1/$B5/u=w/ above"; { [ "$(marked_as "\$1,181.10" "1 row Not priced" "they wrote \"w/ above\": nothing priced above it")" = yes ] && [ "$(none "$OUT$LIST" "at no charge")" = yes ]; } || no first
rf "wall 1/$B5/u=0.70" "wall 1/Hang and tape/u=1.75" "wall 1/$PT/u=NIC" "wall 2/$B5/u=w/ above" "wall 2/Tile border/u=33"; { [ "$(marked_as "\$991.20" "2 rows Not priced")" = yes ] && [ "$(none "$OUT$LIST" "at no charge")" = yes ]; } || no "under NIC"
rf "*/*/u=w/ above"; { [ "$(marked_as "no total" "5 rows Not priced")" = yes ] && has "$OUT" "their bid: no figure"; } || no "every row"
check t1 "$A1" "$SAID"

A1=yes; SAID=""
fill "$T/k.csv" "$T/t2.csv" "${ALL5[@]}"
for c in "|||||||Subtotal|1332.30" "||||||||1332.30" "||Subtotal||||||1,332.30" "||Sub-total division 9||||||1332.30"; do row_at "$T/t2.csv" "$T/t2a.csv" end "$c"; jbid "$T/t2a.csv" "Birch Finishes"; [ "$(whole "+\$97.84")" = yes ] || no "$c"; done
# 151.20 + 378.00 + 259.20 = 788.40; 81.90 + 462.00 = 543.90.
row_at "$T/t2.csv" "$T/t2a.csv" end "||Subtotal wall 2||||||543.90"; row_at "$T/t2a.csv" "$T/t2b.csv" "wall 2/$B5" "||Subtotal wall 1||||||788.40"; jbid "$T/t2b.csv" "Birch Finishes"; [ "$(whole "+\$97.84")" = yes ] || no "a wall"
row_at "$T/t2.csv" "$T/t2a.csv" end "||Subtotal||||||1300"; jbid "$T/t2a.csv" "Birch Finishes"; { [ "$(whole "+\$97.84")" = yes ] && [ "$(grep -cF "Subtotal: their sheet says \$1,300.00, and the rows above it come to \$1,332.30" <<<"$LIST")" = 1 ]; } || no "not the sum"
# As a spreadsheet does it: Amounts of quantity times price and a sum under them, worked out by LibreOffice.
mk t2x.xlsx priced=1 amounts=1
python3 -I - "$T/t2x.xlsx" <<'PY'
import sys, openpyxl
wb = openpyxl.load_workbook(sys.argv[1]); ws = wb.active
n = next(c.row for c in ws["A"] if c.value == "Total") - 1; ws.cell(n, 8, "Subtotal"); ws.cell(n, 9, f"=SUM(I5:I{n - 1})"); wb.save(sys.argv[1])
PY
lo "$T/t2x.xlsx" xlsx; jbid "$T/lo/t2x.xlsx" "Birch Finishes"; [ "$(whole "+\$97.84")" = yes ] || no "the workbook"
check t2 "$A1" "$SAID"

A1=yes; SAID=""
"$P" export subcontractor "$T/s0.json" "$T/d7.csv" --division 7 >/dev/null
python3 -I - "$T" <<'PY'
import csv, sys
t = sys.argv[1]; rows = list(csv.reader(open(f"{t}/d7.csv", encoding="utf-8-sig"))); h = next(i for i, r in enumerate(rows) if r and r[0] == "Ref"); out = []
for i, r in enumerate(rows):
    if i > h and len(r) == 14:
        r[7] = "1.00"
        if r[1:3] == ["south wall", "Lap siding"] and r[12] == "second floor": continue
    out.append(r)
assert len(out) == len(rows) - 1
csv.writer(open(f"{t}/d7a.csv", "w", newline=""), lineterminator="\n").writerows(out)
PY
cp "$T/s0.json" "$M"; OUT="$("$P" import bid "$M" "$T/d7a.csv" --from "Birch Finishes" 2>&1)"; LIST=""
all "$OUT" "Not priced: 1 (south wall, second floor: Lap siding)" "not on their sheet: south wall, second floor: Lap siding" | grep -qx yes || no level
TWICE="$(grep -oE 'next to nothing: .*, \$' <<<"$OUT" | sort | uniq -d | grep -vc ' floor: ')"
{ [ "$TWICE" = 0 ] && [ "$(grep -c 'next to nothing: ' <<<"$OUT")" -gt 10 ]; } || { A1=no; SAID="$SAID $TWICE names twice"; }
check t3 "$A1" "$SAID"

A1=yes; SAID=""
for c in "LS|260|\$260.00" "RL|120|\$120.00"; do IFS='|' read -r u pr sh <<<"$c"; rf "wall 1/$PT/Unit=$u" "wall 1/$PT/u=$pr"; { [ "$(marked_as "1 row priced per another unit: wall 1: $PT: their $sh per $u, and the job has SF")" = yes ] && [ "$(none "$OUT" "nothing is filled in")" = yes ]; } || no "$u"; done
fill "$T/k.csv" "$T/t4.csv" "${ALL5[@]}"
head_as() { python3 -I -c 'import sys; s=open(sys.argv[1]).read(); assert sys.argv[3] in s; open(sys.argv[2],"w").write(s.replace(sys.argv[3], sys.argv[4], 1))' "$T/t4.csv" "$T/t4h.csv" "$1" "$2"; jbid "$T/t4h.csv" "Birch Finishes"; }
for w in Price Rate "Unit cost"; do head_as ",Unit price," ",$w,"; { [ "$(whole "+\$97.84")" = yes ] && has "$OUT" "their heading \"$w\" read as Unit price"; } || no "$w"; done
head_as ",Unit price," ",Birch,"; { [ $RC != 0 ] && has "$OUT" "their figures stand under \"Birch\"" && [ "$(none "$OUT" "nothing is filled in")" = yes ]; } || no "Birch"
# 200 for 151.20: 200 + 378 + 259.20 + 81.90 + 462 = 1,381.10.
fill "$T/k.csv" "$T/t4.csv" "${ALL5[@]}" "wall 1/$B5/a=200" "wall 1/Hang and tape/a=378" "wall 1/$PT/a=259.20" "wall 2/$B5/a=81.90" "wall 2/Tile border/a=462"
for w in Total Extended Price; do head_as ",Amount," ",$w,"; { [ "$(marked_as "\$1,381.10" "216 SF at \$0.70 is \$151.20, and they wrote \$200.00")" = yes ] && [ "$(none "$OUT$LIST" "\$1,332.30")" = yes ]; } || no "$w"; done
check t4 "$A1" "$SAID"

A1=yes; SAID=""
rf "${P4[@]}" "wall 1/$PT/u=10.80" "wall 1/$PT/Unit=SY"; { has "$LIST" "their \$10.80 per SY is \$1.20 per SF" && has "$OUT" "is \$1.20 per SF"; } || no SY
rf "${P4[@]}" "wall 1/$PT/u=1337.77" "wall 1/$PT/Unit=SQ"; { has "$LIST" "their \$1,337.77 per SQ is \$13.3777 per SF" && ! grep -qE '\$[0-9,]+\.[0-9]{5,}' <<<"$OUT$LIST$(shown)"; } || no SQ
check t5 "$A1" "$SAID"

A1=yes; SAID=""
rf "${P4[@]}" "wall 1/$PT/u=1200" "wall 1/$PT/Unit=SQ"; WANT="$LIST"; has "$WANT" "their \$1,200.00 per SQ is \$12.00 per SF" || no SQ
for w in "1200/SQ" "\$1,200/sq" "1200 per square" "1200 a square"; do rf "${P4[@]}" "wall 1/$PT/u=$w"; [ "$LIST" = "$WANT" ] || no "$w"; done
rf "${P4[@]}" "wall 1/$PT/u=10.80" "wall 1/$PT/Unit=SY"; WANT="$LIST"
for w in "10.80/SY" "10.80 SY"; do rf "${P4[@]}" "wall 1/$PT/u=$w"; [ "$LIST" = "$WANT" ] || no "$w"; done
for w in "1.20 USD" "US\$1.20"; do rf "${P4[@]}" "wall 1/$PT/u=$w"; [ "$(whole "+\$97.84")" = yes ] || no "$w"; done
rf "${P4[@]}" "wall 1/$PT/u=(1.20)"; [ "$(marked_as "\$813.90" "deduct of \$259.20" "wall 1: $PT" "1 row Not priced")" = yes ] || no "(1.20)"
for w in "see note" TBD "furnished by owner" OFCI "by others" excl excluded; do rf "${P4[@]}" "wall 1/$PT/u=$w"; [ "$(marked_as "\$1,073.10" "1 row Not priced" "they wrote \"$w\": ")" = yes ] || no "$w"; done
check t6 "$A1" "$SAID"

A1=yes; SAID=""
for w in "Lee Dogwood, paint omitted" "Lee Dogwood, we skip paint" "Lee Dogwood, paint by painter" "Lee Dogwood, walls but never ceilings"; do rf "Total=890" "Bid by=$w"; [ "$(marked_as "Bid by holds more than a name: $w")" = yes ] || no "$w"; done
for w in "Dana Birch" "Birch Finishes, Inc." "Birch Finishes LLC" "Birch Finishes Co." "Birch Finishes Corp" "Birch Finishes, Ltd." "Birch and Sons"; do rf "Total=890" "Bid by=$w"; [ "$(whole "-\$344.46")" = yes ] || no "$w"; done
check t7 "$A1" "$SAID"

A1=yes; SAID=""
for w in "Total Bid Price" "Total (materials and labor)" "Quote" "Our bid" "Contract price"; do rf "under=$w|1100"; [ "$(whole "-\$134.46")" = yes ] || no "$w"; done
rf "${ALL5[@]}" "wall 1/$PT/Unit="; { [ "$(marked_as "1 row not in the job's unit: wall 1: $PT: the job has SF; their sheet has none")" = yes ] && [ "$(none "$OUT$LIST" "not at the job's quantity")" = yes ]; } || no "no unit"
rf "${ALL5[@]}" "Total=1332"; { [ "$(marked_as "their Total is \$1,332.00; their rows come to \$1,332.30")" = yes ] && [ "$(grep -c "their rows come to" <<<"$OUT")" = 1 ]; } || no 1332
rf "${ALL5[@]}" "wall 1/$PT/q=216 SF"; [ "$(whole "+\$97.84")" = yes ] || no "216 SF"
rf "*/*/u=0.01"; [ "$(grep -c "next to nothing: " <<<"$LIST")" = 5 ] || no "next to nothing"
python3 -I - "$T" <<'PY'
import csv, sys
t = sys.argv[1]; rows = list(csv.reader(open(f"{t}/t2.csv", encoding="utf-8-sig"))); h = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
w = lambda n, rs: csv.writer(open(f"{t}/{n}", "w", newline="", encoding="utf-8"), lineterminator="\n").writerows(rs)
w("t8h.csv", rows[h:])
w("t8r.csv", rows[:h + 1] + [[r[0][4:].replace(": ", " \u201c", 1) + "\u201d"] + r[1:] if r and r[0].startswith("No. ") else r for r in rows[h + 1:]])
PY
jbid "$T/t8r.csv" "Birch Finishes"; [ "$(whole "+\$97.84")" = yes ] || no "curled"
jbid "$T/t8h.csv" "Birch Finishes"; { [ $RC = 0 ] && has "$OUT" "\$1,332.30" && has "$OUT" "the sheet does not say its scope: taken as Division 9, Finishes, by its rows"; } || no "no title"
check t8 "$A1" "$SAID"

A1=yes; SAID=""
jbid "$T/t2.csv" "Birch Finishes"; B="$(idof)"; "$P" estimate "$M" > "$T/t9.txt"
OUT="$("$P" set "$M" "$B" status Accepted "${A[@]}" 2>&1)"; { [ "$(all "$OUT" "a bid is awarded or declined")" = yes ] && [ "$(none "$OUT" "field" "element" "eave_height")" = yes ]; } || no "set"
OUT="$("$P" award "$M" "$B" --status Known --source "signed letter (made up)" --beside 2>&1)"; LIST="$("$P" bids "$M" 2>&1)"
{ has "$OUT" "Birch Finishes, on Division 9, Finishes: Awarded (signed letter (made up))" && has "$LIST" "+\$97.84; Awarded (signed letter (made up))" && has "$(shown)" "Awarded (signed letter (made up))" && "$P" estimate "$M" > "$T/t9b.txt" && [ "$(grep -c "awarded, not in the price: " "$T/t9b.txt")" = 1 ] && cmp -s "$T/t9.txt" <(grep -v "awarded, not in the price: " "$T/t9b.txt") && "$P" check "$M" >/dev/null 2>&1; } || no award
OUT="$("$P" decline "$M" "$B" --status Assumed --source "by phone" 2>&1)"; LIST="$("$P" bids "$M" 2>&1)"; { has "$LIST" "+\$97.84; ~Declined (by phone)" && has "$OUT" "it was Awarded (signed letter (made up))"; } || no decline
check t9 "$A1" "$SAID"

echo "== u1 to u7: the request itself (contract 501F)"
A1=yes; SAID=""
for y in "Cold water:40:400:0" "Hot water:26:260:6" "Sanitary:29:290:7"; do IFS=: read -r name n sum named <<<"$y"; f="$T/u-${name% *}.csv"
  "$P" export subcontractor "$S" "$f" --system "$name" >/dev/null; fill "$f" "$T/u-back.csv" "*/*/a=10"
  cp "$S" "$T/u.json"; OUT="$("$P" import bid "$T/u.json" "$T/u-back.csv" --from "Cedar Plumbing" 2>&1)"
  { has "$OUT" "their bid: \$$sum.00, the sum of $n rows" && [ "$(none "$OUT" "not like for like")" = yes ]; } || no "$name: $(short "$OUT" 300)"
  GOT="$(python3 -I - "$f" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1], encoding="utf-8-sig"))); i = next((i for i, r in enumerate(rows) if r and r[0] == "Priced on the request for Cold water, not here:"), None)
under = []
for r in rows[i + 1:] if i is not None else []:
    if not any(r): break
    assert len(r) == 1, r
    under.append(r[0])
print(len(under), sum(len(r) > 12 and r[1] == "kitchen sink" for r in rows))
PY
)"; [ "$GOT" = "$named $([ "$named" = 0 ] && echo 1 || echo 0)" ] || no "$name names $GOT"; done
check u1 "$A1" "Cold water \$400.00 on 40 rows, Hot water \$260.00 on 26 and 6 named, Sanitary \$290.00 on 29 and 7 named; the sink is priced once $SAID"

for d in 3 6 7 9 15 16; do "$P" export subcontractor "$S" "$T/u$d.csv" --division $d >/dev/null; done
OUT="$(python3 -I - "$T" <<'PY' 2>&1
import csv, re, sys
t = sys.argv[1]; est = {}
for e in csv.DictReader(open(f"{t}/est.csv", encoding="utf-8-sig")): est.setdefault(e["Division"], []).append(e)
said, n, refs = 0, 0, []
WHOLE = {"EA", "piece", "sheet", "roll", "gal", "box", "bag", "bundle", "tube", "pail"}
for d in (3, 6, 7, 9, 15, 16):
    rows = list(csv.reader(open(f"{t}/u{d}.csv", encoding="utf-8-sig"))); h = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
    assert rows[1][0].endswith("Ref: our line; leave as is."), rows[1]
    body = []
    for r in rows[h + 1:]:
        if not any(r): break
        body.append(dict(zip(rows[h], r)))
    for b in body:
        n += 1; note = b["Note"]; said += note.split("; ")[-1] == "verify on site"; refs.append(b["Ref"])
        assert not re.search(r"passes through|still to verify|Measure|its quantity|in the way|Check ", note), b
        q = float(b["Quantity"]); assert q == int(q) if b["Unit"] in WHOLE else abs(q * 100 - round(q * 100)) < 1e-6, b
    lines = next(v for k, v in est.items() if k.startswith(f"{d} "))
    for b, e in zip(body, [e for e in lines if e["Quantity"] not in ("0", "")]):
        assert b["Scope"] == e["Line"], (b, e)
        if b["Unit"] == e["Unit"]:
            q, w = float(b["Quantity"]), float(e["Quantity"]); assert -1e-4 <= q - w < 1 if b["Unit"] in WHOLE else abs(q - w) < 0.00501, (b, e)
    if d == 3: assert next(b for b in body if b["Where"] == "wall 1" and b["Scope"] == "Place the wall concrete")["Quantity"] == "3.95"
    if d == 7:
        roof = [b for b in body if "pitch" in b["Size"]]; names = sorted({b["Where"].split(", ")[-1] for b in roof})
        assert names == sorted([f"{w} {k}" for k, ws in (("slope", "north east south west"), ("eave", "north east south west"), ("hip", "northeast southeast southwest northwest")) for w in ws.split()] + ["ridge"]), names
        assert {(b["Level"], b["Size"]) for b in roof} == {("over second floor", "6:12 pitch")}, {(b["Level"], b["Size"]) for b in roof}
        assert next(b for b in roof if b["Scope"] == "Underlayment" and "south slope" in b["Where"])["Quantity"] == "1"
    if d == 16: assert all(" in AFF" in b["Note"] for b in body if b["Where"].startswith("receptacle")), [b["Note"] for b in body if b["Where"].startswith("receptacle")]
assert said > 100 and all(re.match(r"No\. \d+: \S", r) and r.isascii() and '"' not in r.replace('""', "") or '"' in r.split(": ", 1)[1] for r in refs), refs[:3]
print(f"{n} rows in six divisions: {said} to verify on site and no note of ours, each quantity by its line; the roof's 13 lines by slope, eave, hip and ridge at 6:12 over second floor")
PY
)"; RC=$?; check u2 "$([ $RC = 0 ] && echo yes || echo no)" "$(tail -n 1 <<<"$OUT" | cut -c1-420)"

U="$T/u7.json"; "$P" new "$U" "Peña cottage – 2½ story (made up)" >/dev/null
"$P" level "$U" Main --elevation "0 ft" --height "9 ft" "${A[@]}" >/dev/null; "$P" type "$U" wall "Six" --thickness "6 in" "${A[@]}" >/dev/null
"$P" wall "$U" level-0002 type-0003 --points "0,0 24,0" --height "9 ft" "${A[@]}" >/dev/null; "$P" wall "$U" level-0002 type-0003 --points "0,30 13,30" --height "9 ft" "${A[@]}" >/dev/null
for l in "4|Backer board ½ in × 3 ft|net_area" "4|Gypsum board|net_area" "5|Gypsum board|net_area" "4|Corner bead|0"; do IFS='|' read -r w what q <<<"$l"; n=(); [ "$q" != 0 ] || n=(--status Known --source "made-up count"); "$P" line "$U" "wall-000$w" "$what" "$q" "${n[@]}" --division 9 >/dev/null; done
"$P" export subcontractor "$U" "$T/u7.csv" --division 9 >/dev/null
check u6 "$(all "$(cat "$T/u7.csv")" "There is no Corner bead on wall 1, so it has no row to price.")" "$(grep "Corner bead" "$T/u7.csv")"
python3 -I - "$T" <<'PY'
import csv, sys
t = sys.argv[1]; rows = list(csv.reader(open(f"{t}/u7.csv", encoding="utf-8-sig"))); h = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
print(rows[h + 1][0])
def out(name, ref, prices, enc=None):
    rs = [list(r) for r in rows]
    for i, p in enumerate(prices):
        r = rs[h + 1 + i]; r[0] = ref(r[0].split(": ")[0][4:], r[2], r[0]); r[7] = p
    with open(f"{t}/{name}", "w", newline="", encoding=enc or "utf-8", errors="replace") as f: csv.writer(f, lineterminator="\r" if enc else "\n").writerows(rs)
ONE = ["1.00"] * 3
out("u4-low.csv", lambda n, l, r: r.lower(), ONE); out("u4-wide.csv", lambda n, l, r: "  " + r.replace(" ", "  ") + " ", ONE)
out("u4-before.csv", lambda n, l, r: f'{n} "{l}"', ONE); out("u4-curled.csv", lambda n, l, r: f"{n} “{l}”", ONE)
out("u4-doubled.csv", lambda n, l, r: f'{n} ""{l}""', ONE); out("u4-gone.csv", lambda n, l, r: f"{n} {l}", ONE)
MAC = ["2.00", "0.70", "0.70"]
out("u7-now.csv", lambda n, l, r: r, MAC, "mac_roman"); out("u7-before.csv", lambda n, l, r: f'{n} "{l}"', MAC, "mac_roman")
PY
A1=yes; SAID=""
for f in low wide before curled doubled gone; do OUT="$("$P" import bid "$U" "$T/u4-$f.csv" --from Birch 2>&1)"; { has "$OUT" "their bid: \$549.00" && has "$OUT" "Not priced: 0" && [ "$(none "$OUT" "in transit" "not like for like: differs")" = yes ]; } || no "$f: $(short "$OUT" 300)"; done
check u4 "$A1" "six ways a Ref comes back, \$549.00 each time $SAID"
A1=yes; SAID=""
for f in now before; do OUT="$("$P" import bid "$U" "$T/u7-$f.csv" --from Birch 2>&1)"; { has "$OUT" "their bid: \$665.10" && has "$OUT" "Not priced: 0" && has "$OUT" "1 row's name was changed in transit, and is read as ours: wall 1: Backer board ½ in × 3 ft" && [ "$(none "$OUT" "no longer" "board ?")" = yes ]; } || no "$f: $(short "$OUT" 400)"; done
check u7 "$A1" "saved by a Macintosh: \$665.10, and the name changed in transit said $SAID"

echo
if [ $FAILS = 0 ]; then echo "PASS: a bid request went out with none of our prices or hours, bids came back by the row and by one Total, each stands beside the Estimate, and no figure of the estimate moved"; else echo "bids: $FAILS points FAIL"; exit 1; fi
