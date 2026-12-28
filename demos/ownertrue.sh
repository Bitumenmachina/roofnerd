#!/usr/bin/env bash
# The owner's page says what is so (contract 538I; the figures are worked by hand in demos/ownertrue.md).
# Made up from end to end. Run from the repository root:  demos/ownertrue.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"
cd "$T"
K=(--status Assumed --source "made-up")
BAD=0
fail() { echo "FAIL: $*"; BAD=$((BAD + 1)); }
one() { tr -s ' \n' ' ' <<<"$1"; }
says() { if grep -qF -- "$1" <<<"$(one "$2")"; then echo "    $1"; else fail "not said: $1"; fi; }
never() { if grep -qF -- "$1" <<<"$(one "$2")"; then fail "said, and should not be: $1"; fi; }
page() { "$P" proposal "$@" 2>/dev/null; }
web() { "$P" export page "$1" page.html --for owner >/dev/null; sed 's/<script.*//' page.html; }
wider() { "$P" type "$1" window "Window 6 ft x 5 ft" --width "6 ft" --height "5 ft" "${K[@]}" >/dev/null; "$P" set "$1" window-0024 type "Window 6 ft x 5 ft" "${K[@]}"; }
COVERS="The price covers everything drawn"
OLD="1 thing is at the price of what it replaced: front window"
NOT_SENT="The price was not sent with this copy"

"$P" sixteen s.json --assembled >/dev/null

echo "== 1. At the price of what it replaced =="
cp s.json six.json
says "$OLD" "$(wider six.json)"
OUT="$(page six.json)"; says 'Price $422,057.87' "$OUT"; says "$OLD" "$OUT"; never "$COVERS" "$OUT"
says "$OLD" "$(web six.json)"
says "$OLD" "$("$P" estimate six.json)"
"$P" copy s.json o.json --for "Dana Hill" >/dev/null
wider o.json >/dev/null
OUT="$("$P" compare s.json o.json)"; says 'with all taken' "$OUT"; says '$422,057.87' "$OUT"; says "$OLD" "$OUT"
cp s.json back.json
says "$OLD" "$("$P" take back.json o.json --all)"
"$P" set back.json window-0024 type "Window 4 ft × 5 ft" "${K[@]}" >/dev/null
OUT="$(page back.json)"; says 'Price $422,152.46' "$OUT"; never "what it replaced" "$OUT"

echo; echo "== 2. What the price covers =="
says "$COVERS" "$(page s.json)"
says "The price does not cover: 1 thing at the price of what it replaced; see above" "$(page six.json)"
"$P" copy s.json p.json --for "Dana Hill" --with price >/dev/null
says "$COVERS" "$(page p.json)"
"$P" move p.json wall-0011 --by "2,0" "${K[@]}" >/dev/null
OUT="$(page p.json)"; says 'changed since it was sent; see above' "$OUT"; never "$COVERS" "$OUT"

echo; echo "== 3. A type the job has =="
for TYPED in "Window 5 ft × 5 ft" "Window 5 ft x 5 ft" type-0020; do
  cp s.json five.json
  if OUT="$("$P" set five.json window-0024 type "$TYPED" "${K[@]}" 2>&1)"; then says "window-0024 is now a Window 5 ft × 5 ft" "$OUT"; else fail "$TYPED: $OUT"; fi
  if OUT="$("$P" set five.json window-0024 type "$TYPED" "${K[@]}" 2>&1)"; then fail "taken twice: $OUT"; else says "is already" "$OUT"; fi
done

echo; echo "== 4. A copy sent without the price =="
"$P" copy s.json plain.json --for "Dana Hill" >/dev/null
for OUT in "$(page plain.json)" "$(web plain.json)"; do says "$NOT_SENT" "$OUT"; never "no price yet" "$OUT"; never "items of work" "$OUT"; done
OUT="$("$P" estimate plain.json)"; says "$NOT_SENT" "$OUT"; never "generic" "$OUT"; if grep -qE '^ +ours( |$)' <<<"$OUT"; then fail "said, and should not be: a column headed ours"; fi; never "kept by the builder" "$OUT"
[ "$(grep -c "$NOT_SENT" <<<"$OUT")" = 1 ] || fail "estimate does not say it once"

echo; echo "== 5. What has no price =="
cp s.json brick.json
for W in 10 11 12 13; do "$P" apply brick.json "wall-00$W" "Exterior wall, 2x6, brick veneer" --source made-up --change >/dev/null; done
OUT="$(page brick.json)"
for W in 'Price $400,311.90' "Brick veneer on 4 walls has no price yet" "Brick ties and flashing on 4 walls have no price yet" "The price will go up when they have one" "The price does not cover: 8 items of work; see above"; do says "$W" "$OUT"; done
never "$COVERS" "$OUT"

echo; echo "== 6. A day that is past =="
says "Price was good until January 1, 2020" "$(page s.json --good-until 2020-01-01)"
says "that day is past" "$("$P" export owner s.json p.pdf --good-until 2020-01-01)"

[ "$BAD" = 0 ] || { echo; echo "demos/ownertrue.sh: $BAD not as worked by hand"; exit 1; }
echo; echo "demos/ownertrue.sh: all as worked by hand"
