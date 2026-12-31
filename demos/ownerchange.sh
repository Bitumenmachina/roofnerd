#!/usr/bin/env bash
# The owner's page after a change (contract 542H; the figures are worked by hand in demos/ownerchange.md).
# Made up from end to end. Run from the repository root:  demos/ownerchange.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"
cd "$T"
K=(--status Assumed --source "made-up")
fail() { echo "FAIL: $*"; }
one() { tr -s ' \n' ' ' <<<"$1"; }
says() { if grep -qF -- "$1" <<<"$(one "$2")"; then echo "    $1"; else fail "not said: $1"; fi; }
never() { if grep -qF -- "$1" <<<"$(one "$2")"; then fail "said, and should not be: $1"; fi; }
page() { "$P" proposal "$@" 2>/dev/null; }
head_of() { sed '/What you are buying/,$d' <<<"$1"; }
web() { "$P" export page "$1" page.html --for owner >/dev/null; sed 's/<script.*//; s/<[^>]*>/ /g' page.html; }
KITCHEN=room-0040; LIVING=room-0039
FRONT="front window, first floor, east wall: priced as the 4 ft x 5 ft it was; it is 5 ft x 5 ft now"
WEST="west window, first floor, living room: priced as the 5 ft x 5 ft it was; it is 3 ft x 4 ft now"
GONE='Kitchen: cabinets, countertops and kitchen appliances are no longer in the price: $34,013.34 less'

"$P" sixteen s.json --assembled >/dev/null
cp s.json k.json; "$P" set k.json $KITCHEN allowance 8 "${K[@]}" >/dev/null

window() {
echo "== 1. A window made another size, its unit at the price it had =="
for ROW in "window-0024|Window 5 ft × 5 ft|\$422,113.28|$FRONT" "window-0021|Window 3 ft × 4 ft|\$422,257.35|$WEST"; do
  IFS='|' read -r W TO PRICE SAID <<<"$ROW"
  cp s.json w.json
  says "$SAID" "$("$P" set w.json "$W" type "$TO" "${K[@]}")"
  OUT="$(page w.json)"; says "Price $PRICE" "$OUT"; says "$SAID" "$(head_of "$OUT")"; never "The price covers everything drawn" "$OUT"
  says "$SAID" "$(web w.json)"
  rm -f o.json; "$P" copy s.json o.json --for "Dana Hill" >/dev/null
  "$P" set o.json "$W" type "$TO" "${K[@]}" >/dev/null
  says "$SAID" "$("$P" compare s.json o.json)"
  cp s.json back.json; says "$SAID" "$("$P" take back.json o.json --all)"
  "$P" set w.json "$W" unit_cost 1200 --line "Window unit" "${K[@]}" >/dev/null
  never "what it replaced" "$(page w.json)"
done
}

left() {
echo "== 2. Work that left a room =="
"$P" copy s.json o.json --for "Dana Hill" >/dev/null
cp s.json a.json; says "$GONE" "$("$P" apply a.json $KITCHEN "Bath, tile floor" --source made-up --change)"
"$P" apply o.json $KITCHEN "Bath, tile floor" --source made-up --change >/dev/null
OUT="$("$P" compare s.json o.json)"; says '$388,139.12' "$OUT"; says "$GONE" "$OUT"
cp s.json back.json; says "$GONE" "$("$P" take back.json o.json --all)"
says 'Price $388,139.12' "$(page back.json)"
"$P" copy s.json f.json --for "Dana Hill" >/dev/null
cp s.json a.json; never "no longer in the price" "$("$P" apply a.json $LIVING "Bath, tile floor" --source made-up --change)"
"$P" apply f.json $LIVING "Bath, tile floor" --source made-up --change >/dev/null
never "no longer in the price" "$("$P" compare s.json f.json)"
}

unsent() {
echo "== 3. An allowance on a copy sent without the price =="
"$P" copy k.json plain.json --for "Dana Hill" >/dev/null
for OUT in "$(page plain.json)" "$(web plain.json)"; do says "Kitchen: for its floor, base and ceiling, an allowance; its rate was not sent with this copy" "$OUT"; never "no rate yet" "$OUT"; done
}

four() {
echo "== 4. The allowance, what is chosen, the difference; then the price =="
AT_COST='llowance $1,254.53; chosen $2,482.77; $1,228.24 over'
PRICE='ith overhead and profit, $1,459.14 more than the price, if what is chosen stays'
for OUT in "$(page k.json)" "$(web k.json)"; do says "$AT_COST" "$OUT"; says "$PRICE" "$OUT"; done
says '$1,459.14 more than the price for what is over an allowance: see below' "$(head_of "$(page k.json)")"
OUT="$("$P" set k.json $KITCHEN carry lines)"
says "$AT_COST" "$OUT"; says 'ith overhead and profit, $1,459.14 more than its allowance' "$OUT"
says "$AT_COST" "$(page k.json)"
OUT="$("$P" set k.json $KITCHEN carry allowance)"; says "$AT_COST" "$OUT"; says "$PRICE" "$OUT"
}

changed() {
echo "== 5. The choice shown is the one priced =="
"$P" copy k.json c.json --for "Dana Hill" --with price >/dev/null
OUT="$(page c.json)"; says "Chosen: Hardwood flooring" "$OUT"
says 'Allowance $1,254.53; the cost of what is chosen was not sent with this copy' "$OUT"; never '$2,482.77' "$OUT"
# The two lines whose price is another yard's, never sent, are taken off: the rest is the builder's own.
for L in "Base and trim" "Ceiling drywall"; do "$P" remove-line k.json $KITCHEN "$L" >/dev/null; done
"$P" copy k.json d.json --for "Dana Hill" --with costs >/dev/null
OUT="$(page d.json)"; says 'Allowance $1,254.53; chosen $2,261.95; $1,007.42 over' "$OUT"; says '$1,196.81 more than the price' "$OUT"
"$P" set c.json window-0021 type "Window 3 ft × 4 ft" "${K[@]}" >/dev/null
"$P" apply c.json $KITCHEN "Bath, tile floor" --source made-up --change >/dev/null
OUT="$(page c.json)"
says "Changed since: now Tile flooring, Thinset mortar, Grout; not in this price" "$OUT"; says "As priced: Hardwood flooring" "$OUT"
never "Chosen:" "$OUT"

echo; echo "== 6. What changed, by name =="
says "things changed since: not in this price: " "$(head_of "$OUT")"
says "west window, first floor, living room" "$(head_of "$OUT")"; says "kitchen" "$(head_of "$OUT")"
for W in 22 24 32 55 56; do "$P" set c.json "window-00$W" type "Window 3 ft × 4 ft" "${K[@]}" >/dev/null; done
LINE="$(one "$(page c.json)" | grep -oE '[0-9]+ things changed since: not in this price: .* and [0-9]+ more')"; echo "    $LINE"
N="${LINE%% *}"; MORE="$(grep -oE '[0-9]+ more$' <<<"$LINE")"
[ "$((N - 5)) more" = "$MORE" ] || fail "$N changed, five named, and $MORE"
}

apart() {
echo "== 7. Four west windows, each named apart =="
"$P" copy s.json o.json --for "Dana Hill" >/dev/null
for W in 21 30 55 60; do "$P" set o.json "window-00$W" type "Window 4 ft × 4 ft" "${K[@]}" >/dev/null; done
OUT="$("$P" compare s.json o.json)"
for W in "first floor, living room (window-0021)" "first floor, kitchen (window-0030)" "second floor, south bedrooms (window-0055)" "second floor, bedroom 3 (window-0060)"; do says "west window, $W" "$OUT"; done
}

# Each part has a folder and a copy of the house of its own, and they run beside each other.
PARTS=(window left unsent four changed apart)
for PART in "${PARTS[@]}"; do
  mkdir "$PART"; cp s.json k.json "$PART"
  (cd "$PART"; set -e; "$PART"; echo done >ended) >"$PART.txt" 2>&1 &
done
wait
BAD=0
for PART in "${PARTS[@]}"; do
  cat "$PART.txt"; echo
  BAD=$((BAD + $(grep -c '^FAIL: ' "$PART.txt" || true)))
  [ -f "$PART/ended" ] || { echo "FAIL: $PART did not come to its end"; BAD=$((BAD + 1)); }
done

[ "$BAD" = 0 ] || { echo "demos/ownerchange.sh: $BAD not as worked by hand"; exit 1; }
echo "demos/ownerchange.sh: all as worked by hand"
