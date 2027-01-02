#!/usr/bin/env bash
# A bid is what the bidder asked (call 542, contract 542G); the figures are in demos/bidasked.md, worked by hand before it was
# built. Every name and price is made up.
# Run from the root:  demos/bidasked.sh   BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
# Point $1: every word after $2 is in the text $2; `hasnt`, none is.
has() { local p="$1" text="$2" w; shift 2; for w in "$@"; do if grep -qF -- "$w" <<<"$text"; then check "$p" yes "says \"$w\""; else check "$p" no "does not say \"$w\": $(tr -s ' \n' ' ' <<<"$text" | cut -c1-400)"; fi; done; }
hasnt() { local p="$1" text="$2" w; shift 2; for w in "$@"; do if grep -qF -- "$w" <<<"$text"; then check "$p" no "says \"$w\": $(grep -F -- "$w" <<<"$text" | head -2 | cut -c1-300)"; else check "$p" yes "does not say \"$w\""; fi; done; }
is() { if [ "$2" = "$3" ]; then check "$1" yes "$4 $2"; else check "$1" no "$4 $2, by hand $3"; fi; }
row() { grep -E "^ +$2 " "$1" | tail -1 | grep -oE '\$[0-9,]+\.[0-9]{2}' | head -1; }
S=(--status Known --source signed)
H="$T/h.json"; "$P" sixteen "$H" >/dev/null
"$P" export subcontractor "$H" "$T/pl.csv" --system Plumbing >/dev/null
"$P" estimate "$H" >"$T/h.est"

# fill OUT FIRST [own=where|scope|quantity|price|amount] [foot=label|cell|cell] [no-alternate]: the two water closets' own rows
# taken off, FIRST on the first row, $57.00 on each other, rows of their own under them, and cells at the foot.
fill() { python3 -I - "$T/pl.csv" "$@" <<'PY'
import csv, sys
src, dst, first, *more = sys.argv[1:]
rows = list(csv.reader(open(src, encoding="utf-8-sig")))
h = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
end = next(i for i in range(h + 1, len(rows)) if not any(rows[i]))
at = {name: rows[h].index(name) for name in ("Where", "Scope", "Quantity", "Unit price", "Amount")}
ours = [r for r in rows[h + 1:end] if not (r[at["Where"]].startswith("water closet") and r[at["Scope"]] == "Set and connected")]
assert len(ours) == 94, len(ours)
for i, r in enumerate(ours): r[at["Amount"]] = first if i == 0 else "57"
foot = rows[end:]
for m in more:
    kind, _, cells = m.partition("=")
    cells = cells.split("|")
    if kind == "own":
        r = [""] * len(rows[h])
        for name, c in zip(("Where", "Scope", "Quantity", "Unit price", "Amount"), cells): r[at[name]] = c
        ours.append(r)
    elif kind == "foot":
        same = next((r for r in foot if r and r[0] == cells[0] and not any(r[1:])), None)
        if same is not None: same[:] = cells
        else: foot.insert(1 + max(i for i, r in enumerate(foot) if r and r[0] in ("Good until", "Alternate", "Alternate 2")), cells)
    else:
        foot = [r for r in foot if not (r and r[0] == "Alternate")]
csv.writer(open(dst, "w", newline="", encoding="utf-8"), lineterminator="\n").writerows(rows[:h + 1] + ours + foot)
PY
}
# The sheet $1 brought into a fresh house: OUT the reply, LIST the bids, SHOW the bid shown.
bid() { cp "$H" "$T/j.json"; OUT="$("$P" import bid "$T/j.json" "$1" --from "Adds Rows" 2>&1)"; LIST="$("$P" bids "$T/j.json" 2>&1)"; SHOW="$("$P" show "$T/j.json" "$(grep -oE 'bid-[0-9]+' <<<"$OUT" | head -1)" 2>&1)"; }

echo "== b1: two rows of their own"
fill "$T/b1.csv" 104.20 "own=|trap primer|1|250|250" "own=|hose bibb|2|180|"; bid "$T/b1.csv"
has b1 "$OUT" "their bid: \$6,015.20: \$5,405.20 on 94 rows of ours and \$610.00 on 2 rows of their own; Assumed" "trap primer: a row of their own, with no Ref: its \$250.00 is on no line of ours, and in their bid"
for said in "$OUT" "$LIST" "$SHOW"; do has b1 "$said" "\$6,015.20" "not like for like" "\$610.00 on 2 rows of their own: trap primer; hose bibb" "their 94 priced rows come to \$5,405.20" "\$8,173.94: \$2,768.74 under"; done
hasnt b1 "$OUT" "not in their bid" "their Total"

echo "== b2: awarded, and declined"
SAID="$("$P" award "$T/j.json" "Adds Rows" "${S[@]}" 2>&1)"; "$P" estimate "$T/j.json" >"$T/a.est"
has b2 "$SAID" "in the price: \$6,015.20 in place of our ~\$8,173.94, 94 lines" "\$610.00 of it is on 2 rows of their own, on no line of ours" "the price was ~\$468,909.98 and is ~\$466,345.39"
has b2 "$(head -6 "$T/a.est")" "awarded, in the price: \$6,015.20; our estimate ~\$8,173.94; \$610.00 of it is on 2 rows of their own, on no line of ours"
is b2 "$(row "$T/a.est" "Job cost")" "\$392,546.63" "job cost"
is b2 "$(row "$T/a.est" "15 Mechanical")" "\$24,873.00" "Division 15"
is b2 "$(row "$T/a.est" PRICE)" "\$466,345.39" "price"
"$P" check "$T/j.json" >/dev/null 2>&1; is b2 "$?" 0 "the job's check ends"
SAID="$("$P" decline "$T/j.json" "Adds Rows" "${S[@]}" 2>&1)"; "$P" estimate "$T/j.json" >"$T/d.est"
has b2 "$SAID" "the price was ~\$466,345.39 and is ~\$468,909.98"
is b2 "$(cksum <"$T/d.est")" "$(cksum <"$T/h.est")" "declined, the estimate"

echo "== b3: a Total beside a row of their own"
fill "$T/b3.csv" 204.20 "own=hose bibb||1||250" "foot=Total|6000"; bid "$T/b3.csv"
has b3 "$OUT" "their bid: \$6,000.00, their Total" "\$244.80 of their Total is on no row" "their Total is \$6,000.00; their rows come to \$5,755.20" "row 99: hose bibb: a row of their own"
hasnt b3 "$OUT$LIST$SHOW" "\$494.80" ": :"
SAID="$("$P" award "$T/j.json" "Adds Rows" "${S[@]}" 2>&1)"
has b3 "$SAID" "in the price: \$6,000.00 in place of our ~\$8,173.94" "\$250.00 of it is on 1 row of their own, on no line of ours"

echo "== b4: a deduct of their own"
fill "$T/b4.csv" 104.20 "own=|Discount|||-50"; bid "$T/b4.csv"
has b4 "$OUT" "their bid: \$5,355.20: \$5,405.20 on 94 rows of ours, less \$50.00 on 1 row of their own" "deduct of \$50.00 on 1 row of their own: Discount"

echo "== b5: the foot of the request"
is b5 "$(sed -n '/^Total,/,/^""/p' "$T/pl.csv" | tr '\n' '|')" 'Total,|Includes,|Excludes,|Bid by,|Date,|Good until,|Alternate,|""|' "the foot is"
fill "$T/b5.csv" 104.20; bid "$T/b5.csv"; NOW="$OUT$LIST"
fill "$T/b5o.csv" 104.20 no-alternate; cp "$T/b5o.csv" "$T/old.csv"; mv "$T/old.csv" "$T/b5.csv"; bid "$T/b5.csv"
hasnt b5 "$NOW" lternate; is b5 "$(cksum <<<"$OUT$LIST")" "$(cksum <<<"$NOW")" "a request sent before reads"

echo "== b9: no row of their own"
has b9 "$NOW" "their bid: \$5,405.20, the sum of 94 rows; Assumed"

echo "== b6: alternates at the foot"
fill "$T/b6.csv" 104.20 "foot=Alternate|tankless water heater, add 1200" "foot=Alternate 2|gas line to the range|850" "foot=Deduct alternate|PEX for copper|400"; bid "$T/b6.csv"
has b6 "$OUT" "their bid: \$5,405.20, the sum of 94 rows"
for said in "$OUT" "$LIST" "$SHOW"; do has b6 "$said" "alternate, not in their bid: Alternate: tankless water heater, add 1200, \$1,200.00" "alternate, not in their bid: Alternate 2: gas line to the range, \$850.00" "alternate, not in their bid: Deduct alternate: PEX for copper, -\$400.00"; done
hasnt b6 "$OUT$LIST$SHOW" "not read" "of their own"
"$P" award "$T/j.json" "Adds Rows" "${S[@]}" >"$T/said" 2>&1; has b6 "$(cat "$T/said")" "in the price: \$5,405.20 in place of"

echo "== b7: an alternate in the Where column"
fill "$T/b7.csv" 104.20 "own=Alternate: tankless water heater, add||||1200"; bid "$T/b7.csv"
has b7 "$OUT" "their bid: \$5,405.20, the sum of 94 rows" "alternate, not in their bid: Alternate: tankless water heater, add, \$1,200.00"
hasnt b7 "$OUT$LIST$SHOW" ": ," "not read" "of their own"

echo "== b8: a figure that could be two is not guessed"
for w in "tankless water heater, add 1200 or 1400" "tankless water heaters, add 2"; do
  fill "$T/b8.csv" 104.20 "foot=Alternate|$w"; bid "$T/b8.csv"
  has b8 "$OUT" "1 thing on their sheet not read: Alternate $w"; hasnt b8 "$OUT" "not in their bid"
done

echo "== b10: a change's cost, now and with it taken"
cp "$H" "$T/w.json"; "$P" remove "$T/w.json" "cold to water closet 1" >/dev/null
OUT="$("$P" compare "$H" "$T/w.json" 2>&1)"
has b10 "$OUT" "removed   cold to water closet 1" "              job cost \$394,705.37 now, \$394,699.67 with this taken"
hasnt b10 "$OUT" "cost with it" "without"
cp "$H" "$T/o.json"; "$P" set "$T/o.json" job-0001 overhead "12%" "${S[@]}" >"$T/said" 2>&1 || cat "$T/said"
OUT="$("$P" compare "$H" "$T/o.json" 2>&1)"
has b10 "$OUT" "              price \$468,909.98 now, \$477,435.61 with this taken"; hasnt b10 "$OUT" "price with it"

echo
if [ "$FAILS" = 0 ]; then echo "PASS: a bid is what the bidder asked"; else echo "$FAILS FAILED"; exit 1; fi
