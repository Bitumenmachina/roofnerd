#!/usr/bin/env bash
# Every dollar the estimate marks in doubt by its thing is on a row of the list to verify (call 550; the figures are worked by hand in
# demos/listwhole.md). The house is made up. Every check is made and the count of those that failed is at the end.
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
says "VIF list (verify in field): 90 items, ~\$30,546.20 cost impact on 116 line items, each counted once." "$LIST"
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
says "VIF list (verify in field): 88 items, ~\$30,204.20 cost impact on 115 line items, each counted once." "$("$P" vif h.json)"
is "the price has not moved" "$("$P" estimate h.json | awk '/^  PRICE/ {print $2}')" '~$468,909.98'

echo
if [ "$BAD" = 0 ]; then echo "listwhole: every check holds"; else echo "listwhole: $BAD checks failed"; exit 1; fi
