#!/usr/bin/env bash
# A price typed on a line prices its material, where the material has none (DECISIONS.md call 392; the job, the steps and
# the figures are in demos/typed.md, written before it was built). The two made-up walls of demos/madeof.sh, drawn from an
# empty job at the command line.
# Run from the root:  demos/typed.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# BUILDOS_OLD=<a folder holding the program as it was before call 392> makes the job of t7's second half with that one.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. On the program as it was, t1
# fails (wall 2 has no price, and the line "no longer follows").
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
pass() { echo "PASS $1: $2"; }
fail() { echo "FAIL $1: $2"; FAILS=$((FAILS + 1)); }
check() { if [ "$2" = yes ]; then pass "$1" "$3"; else fail "$1" "$3"; fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
# The first line of a text, cut short (never `head` under pipefail: call 382).
one() { local x="${1%%$'\n'*}"; echo "${x:0:170}"; }
A=(--status Assumed --source made-up)
# One cost line of one thing as the estimate sheet has it, and the lines under it up to the next line: `block <estimate> <path> <line>`.
block() { awk -v t="($2)" -v l="  $3 " '/^[^ ]/ {on=index($0, t) > 0; if (got) exit; next} on && got && /^  [^ ]/ {exit} on && index($0, l) == 1 {got=1} got {print}' <<<"$1"; }
# What that line comes to (its dollars), or "none".
amount_of() { local a; a="$(block "$@" | sed -n 1p | grep -oE '\$[0-9,]+\.[0-9]{2}' | tail -n 1)"; echo "${a:-none}"; }
# The estimator's row of one material in the price list.
row_of() { grep -A1 -E "^$2  \[Material\]" <<<"$1" | sed -n 2p | tr -s ' '; }
nostamp() { grep -v '"timestamp":' "$1"; }
G="Gypsum board, inside face"

# The two walls, drawn: `draw <program> <job>`.
draw() {
  local X="$1" J="$2"
  "$X" new "$J" "Two made-up walls (not a real job)" >/dev/null
  "$X" import assemblies "$J" starter >/dev/null
  LEVEL="$(first "$("$X" level "$J" "Main" --elevation "0 ft" --height "9 ft" "${A[@]}")")"
  LAPT="$(first "$("$X" type "$J" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"
  BRICKT="$(first "$("$X" type "$J" wall "Brick, 6 in" --thickness "6 in" "${A[@]}")")"
  "$X" set "$J" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding" >/dev/null
  "$X" set "$J" "Brick, 6 in" priced_as "Exterior wall, 2x6, brick veneer" >/dev/null
  W1="$(first "$("$X" wall "$J" "$LEVEL" "$LAPT" --points "0,0 20,0" --height "9 ft" "${A[@]}")")"
  W2="$(first "$("$X" wall "$J" "$LEVEL" "$BRICKT" --points "0,30 20,30" --height "9 ft" "${A[@]}")")"
}

J="$T/walls.json"
draw "$P" "$J"
echo "drawn: walls $W1 (lap siding) and $W2 (brick veneer)"

# ---- t0. As it was: nothing priced ----
echo "== t0"
EST="$("$P" estimate "$J" 2>&1)"; LIST="$("$P" price "$J" list 2>&1)"
check t0 "$([ "$(amount_of "$EST" "$W1" "Wall sheathing")" = none ] && [ "$(amount_of "$EST" "$W2" "Wall sheathing")" = none ] && [ "$(has "$(row_of "$LIST" "Wall sheathing")" "no price")" = yes ] && echo yes || echo no)" "wall 1's sheathing $(amount_of "$EST" "$W1" "Wall sheathing"), wall 2's $(amount_of "$EST" "$W2" "Wall sheathing"); price list: $(row_of "$LIST" "Wall sheathing")"

# ---- t1. A price typed on the line prices the material ----
echo "== t1"
OUT="$("$P" set "$J" "$W1" unit_cost '$18.40' --line "Wall sheathing" "${A[@]}" 2>&1)"; RC=$?
T1OUT="$OUT"
cp "$J" "$T/t1.json"
EST="$("$P" estimate "$J" 2>&1)"; LIST="$("$P" price "$J" list 2>&1)"
S1="$(amount_of "$EST" "$W1" "Wall sheathing")"; S2="$(amount_of "$EST" "$W2" "Wall sheathing")"
ROW="$(row_of "$LIST" "Wall sheathing")"
check t1a "$([ $RC = 0 ] && [ "$(has "$OUT" "the estimator's price for Wall sheathing prices 2 lines on 2 things")" = yes ] && [ "$(has "$OUT" "no longer follows")" = no ] && echo yes || echo no)" "\$18.40 typed on wall 1's sheathing: exit $RC; $(grep -F 'prices' <<<"$OUT" | cut -c1-120)$( [ "$(has "$OUT" "no longer follows")" = yes ] && echo "; it says the line no longer follows")"
check t1b "$([ "$S1" = '$108.68' ] && [ "$S2" = '$108.68' ] && echo yes || echo no)" "wall 1 $S1, wall 2 (nobody touched it) $S2 (by hand 180 x 1.05 / 32 = 5.90625 x \$18.40 = \$108.68 each)"
check t1c "$([ "$(has "$ROW" '$18.40/sheet')" = yes ] && [ "$(has "$ROW" "made-up")" = yes ] && [ "$(has "$(block "$EST" "$W1" "Wall sheathing")" 'made of "Wall sheathing"')" = yes ] && echo yes || echo no)" "price list: $ROW; wall 1's line: $(block "$EST" "$W1" "Wall sheathing" | sed -n 2p | tr -s ' ')"

# ---- t2. Typed again, it is the line's own (call 385 stands) ----
echo "== t2"
OUT="$("$P" set "$J" "$W1" unit_cost '$20' --line "Wall sheathing" "${A[@]}" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"; LIST="$("$P" price "$J" list 2>&1)"
check t2 "$([ $RC = 0 ] && [ "$(amount_of "$EST" "$W1" "Wall sheathing")" = '$118.13' ] && [ "$(amount_of "$EST" "$W2" "Wall sheathing")" = '$108.68' ] && [ "$(has "$(row_of "$LIST" "Wall sheathing")" '$18.40/sheet')" = yes ] && [ "$(has "$OUT" 'it no longer follows "Wall sheathing" in the price list')" = yes ] && echo yes || echo no)" "\$20 on the same line: exit $RC; wall 1 $(amount_of "$EST" "$W1" "Wall sheathing") (by hand 5.90625 x \$20 = \$118.125, \$118.13), wall 2 $(amount_of "$EST" "$W2" "Wall sheathing"); price list: $(row_of "$LIST" "Wall sheathing"); $(grep -F 'no longer follows' <<<"$OUT" | tr -s ' ' | cut -c1-120)"

# ---- t3. Tied back ----
echo "== t3"
OUT="$("$P" set "$J" "$W1" made_of "Wall sheathing" --line "Wall sheathing" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"
check t3 "$([ $RC = 0 ] && [ "$(amount_of "$EST" "$W1" "Wall sheathing")" = '$108.68' ] && echo yes || echo no)" "made of \"Wall sheathing\" again: exit $RC; wall 1 $(amount_of "$EST" "$W1" "Wall sheathing") (by hand \$108.68)"

# ---- t4. A $0 is never the material's ----
echo "== t4"
OUT="$("$P" set "$J" "$W1" unit_cost '$0' --line "$G" "${A[@]}" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"; LIST="$("$P" price "$J" list 2>&1)"
check t4 "$([ $RC = 0 ] && [ "$(amount_of "$EST" "$W1" "$G")" = '$0.00' ] && [ "$(has "$OUT" '$0.00')" = yes ] && [ "$(has "$OUT" 'no longer follows "Gypsum board"')" = yes ] && [ "$(amount_of "$EST" "$W2" "$G")" = none ] && [ "$(has "$(row_of "$LIST" "Gypsum board")" "no price")" = yes ] && echo yes || echo no)" "\$0 on wall 1's gypsum board: exit $RC; wall 1 $(amount_of "$EST" "$W1" "$G"), wall 2 $(amount_of "$EST" "$W2" "$G"); price list: $(row_of "$LIST" "Gypsum board"); $(grep -F '$0.00' <<<"$OUT" | sed -n 1p | tr -s ' ' | cut -c1-100)"

# ---- t5. The unit is the material's ----
echo "== t5"
cp "$J" "$T/t5-before.json"
OUT="$("$P" set "$J" "$W2" unit_cost '$0.46/SF' --line "$G" "${A[@]}" 2>&1)"; RC=$?
check t5a "$([ $RC != 0 ] && [ "$(has "$OUT" "Gypsum board: it is bought by the sheet and priced by the SF")" = yes ] && cmp -s "$J" "$T/t5-before.json" && echo yes || echo no)" "\$0.46/SF on wall 2's gypsum board: exit $RC, the job $(cmp -s "$J" "$T/t5-before.json" && echo "as it was, byte for byte" || echo "CHANGED"); $(one "$OUT")"
OUT="$("$P" set "$J" "$W2" unit_cost '$14.75/sheet' --line "$G" "${A[@]}" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"
check t5b "$([ $RC = 0 ] && [ "$(has "$OUT" "the estimator's price for Gypsum board prices 1 line on 1 thing")" = yes ] && [ "$(amount_of "$EST" "$W2" "$G")" = '$91.27' ] && [ "$(amount_of "$EST" "$W1" "$G")" = '$0.00' ] && echo yes || echo no)" "\$14.75/sheet on wall 2's gypsum board: exit $RC; wall 2 $(amount_of "$EST" "$W2" "$G") (by hand 180 x 1.10 / 32 = 6.1875 x \$14.75 = \$91.27), wall 1 $(amount_of "$EST" "$W1" "$G") (its own from t4); $(grep -F 'prices' <<<"$OUT" | cut -c1-100)"

# ---- t6. No price, typed as unknown ----
echo "== t6"
OUT="$("$P" set "$J" "$W2" unit_cost unknown --line "Wall sheathing" --status Unknown --source made-up 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"; LIST="$("$P" price "$J" list 2>&1)"
# As ruled by call 393 (T1): the line is cut, has no price, and is said to have none of its own.
check t6 "$([ $RC = 0 ] && [ "$(amount_of "$EST" "$W2" "Wall sheathing")" = none ] && [ "$(has "$(block "$EST" "$W2" "Wall sheathing")" 'made of')" = no ] && [ "$(has "$(row_of "$LIST" "Wall sheathing")" '$18.40/sheet')" = yes ] && [ "$(amount_of "$EST" "$W1" "Wall sheathing")" = '$108.68' ] && [ "$(has "$OUT" 'the line no longer follows "Wall sheathing" in the price list; it has no price of its own')" = yes ] && [ "$(has "$OUT" 'has its own price')" = no ] && echo yes || echo no)" "unknown on wall 2's sheathing: exit $RC; wall 2 $(amount_of "$EST" "$W2" "Wall sheathing"), wall 1 $(amount_of "$EST" "$W1" "Wall sheathing"); price list: $(row_of "$LIST" "Wall sheathing"); $(grep -F 'no longer follows' <<<"$OUT" | tr -s ' ' | cut -c1-120)"

# ---- t7. Saved and opened ----
echo "== t7"
cp "$T/t1.json" "$T/t7.json"
OUT="$("$P" check "$T/t7.json" 2>&1)"
check t7a "$([ "$(has "$OUT" "saving it back writes the same file")" = yes ] && echo yes || echo no)" "the job after t1, opened and saved again: $(grep -F 'saving it back' <<<"$OUT" | tr -s ' ' | cut -c1-120)"
if [ -n "${BUILDOS_OLD:-}" ]; then
  O="$BUILDOS_OLD/plumbline"; J7="$T/before.json"
  draw "$O" "$J7"
  "$O" set "$J7" "$W1" unit_cost '$18.40' --line "Wall sheathing" "${A[@]}" >/dev/null 2>&1
  "$O" estimate "$J7" > "$T/e-old.txt" 2>&1
  "$P" estimate "$J7" > "$T/e-new.txt" 2>&1
  CHECK="$("$P" check "$J7" 2>&1)"
  check t7b "$(cmp -s "$T/e-old.txt" "$T/e-new.txt" && [ "$(amount_of "$(cat "$T/e-new.txt")" "$W2" "Wall sheathing")" = none ] && [ "$(has "$CHECK" "saving it back writes the same file")" = yes ] && echo yes || echo no)" "a job the program as it was made (wall 1's sheathing its own at \$18.40), read by this one: $(diff "$T/e-old.txt" "$T/e-new.txt" | grep -c '^[<>]') lines of the estimate differ; wall 2 $(amount_of "$(cat "$T/e-new.txt")" "$W2" "Wall sheathing"); check: $(grep -F 'saving it back' <<<"$CHECK" | tr -s ' ' | cut -c1-80)"
else
  echo "SKIP t7b: a job made by the program as it was (BUILDOS_OLD not given)"
fi

# ---- t9. Unknown where there is nothing to clear (call 393, T7) ----
echo "== t9"
J9="$T/t9.json"
draw "$P" "$J9"
cp "$J9" "$T/t9-before.json"
OUT="$("$P" set "$J9" "$W1" unit_cost unknown --line "Wall sheathing" --status Unknown --source "waiting on a quote" 2>&1)"; RC=$?
SAME="$(cmp -s "$J9" "$T/t9-before.json" && echo yes || echo no)"
BYNAME="$("$P" set "$J9" "Wall sheathing" price unknown --status Unknown --source "waiting on a quote" 2>&1)"
EST="$("$P" estimate "$J9" 2>&1)"
check t9 "$([ $RC = 0 ] && [ "$SAME" = yes ] && [ "$OUT" = "$BYNAME" ] && [ "$(has "$(block "$EST" "$W1" "Wall sheathing")" 'made of "Wall sheathing"')" = yes ] && echo yes || echo no)" "unknown on wall 1's sheathing, nothing priced: exit $RC; the job byte for byte: $SAME; the words those of the price by name: $([ "$OUT" = "$BYNAME" ] && echo yes || echo no); $(one "$OUT")"

# ---- t10. The material's own figure (call 393, T8) ----
echo "== t10"
J10="$T/t10.json"
cp "$T/t1.json" "$J10"
for U in '$18.40' '$18.40/sheet'; do
  cp "$J10" "$T/t10-before.json"
  OUT="$("$P" set "$J10" "$W2" unit_cost "$U" --line "Wall sheathing" "${A[@]}" 2>&1)"; RC=$?
  EST="$("$P" estimate "$J10" 2>&1)"
  check "t10-$U" "$([ $RC = 0 ] && cmp -s "$J10" "$T/t10-before.json" && [ "$OUT" = 'nothing changed: the line follows "Wall sheathing" at $18.40/sheet' ] && [ "$(has "$(block "$EST" "$W2" "Wall sheathing")" 'made of "Wall sheathing"')" = yes ] && echo yes || echo no)" "$U on wall 2's sheathing after t1: exit $RC, the job $(cmp -s "$J10" "$T/t10-before.json" && echo "byte for byte" || echo CHANGED); $(one "$OUT")"
done
"$P" set "$J10" "Wall sheathing" price '$19.00/sheet' "${A[@]}" >/dev/null 2>&1
EST="$("$P" estimate "$J10" 2>&1)"
check t10c "$([ "$(amount_of "$EST" "$W1" "Wall sheathing")" = '$112.22' ] && [ "$(amount_of "$EST" "$W2" "Wall sheathing")" = '$112.22' ] && echo yes || echo no)" "the material at \$19.00/sheet: wall 1 $(amount_of "$EST" "$W1" "Wall sheathing"), wall 2 $(amount_of "$EST" "$W2" "Wall sheathing") (by hand 5.90625 x \$19.00 = \$112.21875, \$112.22 each)"

# ---- t11. Which lines (call 393, T3) ----
echo "== t11"
check t11 "$([ "$(has "$T1OUT" 'also priced: "Wall sheathing" on wall 2')" = yes ] && echo yes || echo no)" "t1's reply: $(grep -F 'also priced' <<<"$T1OUT" | cut -c1-120)"

# ---- t12. No number in a refusal (call 393, T5) ----
echo "== t12"
J12="$T/t12.json"
draw "$P" "$J12"
cp "$J12" "$T/t12-before.json"
OUT="$("$P" set "$J12" "$W1" unit_cost '$18.40' --line "Wall sheathing" --status Assumed --source "" 2>&1)"; RC=$?
check t12 "$([ $RC != 0 ] && cmp -s "$J12" "$T/t12-before.json" && [ "$(has "$OUT" "Wall sheathing")" = yes ] && [ "$(has "$OUT" "material-")" = no ] && echo yes || echo no)" "\$18.40 with no where-from: exit $RC, the job $(cmp -s "$J12" "$T/t12-before.json" && echo "as it was" || echo CHANGED); $(one "$OUT")"

# ---- t8. Nothing else moved ----
echo "== t8"
"$P" sixteen "$T/h.json" >/dev/null 2>&1
SUM="$(sha256sum "$T/h.json" | cut -c1-16)"
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
check t8 "$([ "$SUM" = 4ef18e97639121c1 ] && echo yes || echo no)" "the sample whole house (sha256 begins) $SUM, was 4ef18e97639121c1"

echo
if [ $FAILS = 0 ]; then echo "typed: every point passes"; else echo "typed: $FAILS points fail"; exit 1; fi
