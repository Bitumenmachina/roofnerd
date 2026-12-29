#!/usr/bin/env bash
# An allowance on a room stands in for its floor, base, walls and ceiling, and no more (contract 538H; the figures are worked by hand in
# demos/allowancefor.md). Made up from end to end. Run from the repository root:  demos/allowancefor.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"
cd "$T"
K=(--status Known --source "made-up")
BAD=0
fail() { echo "FAIL: $*"; BAD=$((BAD + 1)); }
one() { tr -s ' \n' ' ' <<<"$1"; }
says() { if grep -qF -- "$1" <<<"$(one "$2")"; then echo "    $1"; else fail "not said: $1"; fi; }
never() { if grep -qF -- "$1" <<<"$(one "$2")"; then fail "said, and should not be: $1"; fi; }
page() { "$P" proposal "$1" 2>/dev/null; }
part() { sed -n "/^$2/,/^$3/p" <<<"$1"; }

"$P" sixteen s.json --assembled >/dev/null
KITCHEN=room-0040; LIVING=room-0039

echo "== 1. \$8.00/SF on the kitchen: the cabinets, tops and appliances stay in the price =="
says 'Price $422,152.46' "$(page s.json)"
cp s.json k.json
OUT="$("$P" set k.json $KITCHEN allowance 8 "${K[@]}")"; echo "$OUT"
says 'the job cost was $355,347.19 and is now $354,118.95' "$OUT"
says "4 lines of their own quantity, ~\$28,496.00, are in the price as well" "$OUT"
OUT="$(page k.json)"
says 'Price $420,693.32' "$OUT"; says 'Allowance: Kitchen $1,254.53' "$OUT"
BUYING="$(part "$OUT" "What you are buying" "The work, by part")"
for W in "Kitchen appliances" "Cabinets" "Countertops"; do says "$W" "$BUYING"; done
CHOSEN="$(grep 'Chosen:' <<<"$OUT")"; echo "$CHOSEN"
for W in "Kitchen appliances" "Cabinets" "Countertops"; do never "$W" "$CHOSEN"; done
says 'With overhead and profit, $1,459.14 more than the price, if what is chosen stays' "$OUT"
says '$1,459.14 more than the price for what is over an allowance: see below' "$(sed '/What you are buying/,$d' <<<"$OUT")"
says '~$1,228.24 over the allowance' "$("$P" price k.json)"
"$P" export estimate k.json k.csv >/dev/null
says "Cabinets" "$(cat k.csv)"

echo; echo "== 2. The kitchen carried by its lines =="
"$P" set k.json $KITCHEN carry lines >/dev/null
OUT="$(page k.json)"
says 'Price $422,152.46' "$OUT"
says 'What is chosen is in the price: with overhead and profit, $1,459.14 more than its allowance' "$OUT"
never "see below" "$OUT"

echo; echo "== 3. The living room, whose lines are all of its own size =="
cp s.json l.json
"$P" set l.json $LIVING allowance 30 "${K[@]}" >/dev/null
OUT="$(page l.json)"
says 'Price $432,984.67' "$OUT"
says 'With overhead and profit, $10,832.21 less than the price, if what is chosen stays' "$OUT"
never "not in this price yet" "$OUT"; never "see below" "$OUT"
"$P" set l.json $LIVING allowance 8 "${K[@]}" >/dev/null
OUT="$(page l.json)"
says 'Price $416,918.38 $5,234.08 more than the price for what is over an allowance: see below' "$OUT"
says 'With overhead and profit, $5,234.08 more than the price, if what is chosen stays' "$OUT"

echo; echo "== 4. Why the other parts moved, once =="
says 'Overhead and profit are in the price, not in the allowances: they are shared over the other parts' "$OUT"
[ "$(grep -c 'shared over' <<<"$(one "$OUT")")" = 1 ] || fail "said more than once"

echo; echo "== 5. The page for the homeowner says the same =="
"$P" export page l.json l.html --for owner >/dev/null
for W in 'more than the price for what is over an allowance: see below' 'more than the price, if what is chosen stays'; do says "$W" "$(sed 's/<[^>]*>/ /g' l.html)"; done

[ "$BAD" = 0 ] || { echo; echo "demos/allowancefor.sh: $BAD not as worked by hand"; exit 1; }
echo; echo "demos/allowancefor.sh: all as worked by hand"
