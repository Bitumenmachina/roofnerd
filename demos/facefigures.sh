#!/usr/bin/env bash
# A wall's finish is measured on its face (call 464, contract 464F; demos/facefigures.md): cladding on the outside face, board and
# paint on each inside face, the frame on the wall's line. A house of 41 ft 3 by 23 ft 11 outside, a wall alone, a corner, a tee.
# Run from the repository root:  demos/facefigures.sh. The job is made up. Figures are worked by hand in demos/facefigures.md.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up survey")
FAIL=0
check() { if [ "$2" = "$3" ]; then echo "PASS $1: $2"; else echo "FAIL $1: the program says [$2], by hand [$3]"; FAIL=1; fi; }
first() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
walls() { grep -oE 'wall-[0-9]+' <<<"$1" | tr '\n' ' '; }
# The figure of one row of `show`, as it is written.
fig() { "$P" show "$1" "$2" | sed -nE "s/^ *([=~?*] *)*$3 +([0-9.]+) [A-Z]+( \(on its center line\))?\$/\2/p" | head -1; }
# The amount of the estimate's lines with this description, added up, on one job (CSV).
sum() { "$P" export estimate "$1" "$T/e.csv" >/dev/null; python3 -I - "$T/e.csv" "$2" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1], encoding="utf-8-sig")))
head = next(i for i, r in enumerate(rows) if "Line" in r)
h = rows[head]; d, q = h.index("Line"), h.index("Quantity")
print(f"{sum(float(r[q].replace(',', '')) for r in rows[head+1:] if len(r) > q and r[d] == sys.argv[2] and r[q]):.2f}")
PY
}
job() { local J="$1"; "$P" new "$J" "Faces (not a real job)" >/dev/null; L="$(first "$("$P" level "$J" ground --elevation "0 ft" --height "8 ft" "${K[@]}")")"; }

echo "== 1. A house 41 ft 3 by 23 ft 11 outside, 8 ft, walls 5 1/2 in on their center lines =="
J="$T/house.json"; job "$J"
WT="$(first "$("$P" type "$J" wall "wall 5 1/2 in" --thickness "5 1/2 in" "${K[@]}")")"
read -r SOUTH EAST NORTH WEST <<<"$(walls "$("$P" wall "$J" "$L" "$WT" --points "0,0 40.791666667,0 40.791666667,23.458333333 0,23.458333333" --closed --height "8 ft" "${K[@]}")")"
DT="$(first "$("$P" type "$J" door "door 3 ft" --width "3 ft" --height "6 ft 8 in" "${K[@]}")")"
WIN="$(first "$("$P" type "$J" window "window 3x4" --width "3 ft" --height "4 ft" "${K[@]}")")"
BIG="$(first "$("$P" type "$J" window "window 118x56" --width "118 in" --height "56 in" "${K[@]}")")"
open() { "$P" "$1" "$J" "$2" "$3" --offset "$4" ${5:+--sill "$5"} "${K[@]}" >/dev/null; }
open door "$SOUTH" "$DT" "2.5 ft" "0 ft"; open window "$SOUTH" "$WIN" "6 ft" "3 ft"; open window "$SOUTH" "$WIN" "11 ft" "3 ft"; open window "$SOUTH" "$BIG" "29 ft" "2 ft"
for at in 2 8 14; do open window "$EAST" "$WIN" "$at ft" "3 ft"; done
open door "$NORTH" "$DT" "2.5 ft" "0 ft"; for at in 6 11 16 30; do open window "$NORTH" "$WIN" "$at ft" "3 ft"; done
for at in 5; do open window "$WEST" "$WIN" "$at ft" "3 ft"; done
tot() { local n="$1" w s=0; for w in $SOUTH $EAST $NORTH $WEST; do s="$(python3 -I -c "print($s+$(fig "$J" "$w" "$n"))")"; done; python3 -I -c "print(f'{$s:.2f}')"; }
check h1 "$(tot 'outside length')" 130.33
check h2 "$(tot 'outside area')" 1042.67
check h3 "$(tot 'opening area')" 205.89
check h4 "$(tot 'outside net area')" 836.78
check h5 "$(tot 'inside length')" 126.67
check h6 "$(tot 'inside net area')" 807.44
check h7 "$(tot 'net area')" 822.11

HJ="$J"; HL="$L"; HS="$SOUTH $EAST $NORTH $WEST"
echo "== 2. The starter's outside wall on it: what each line takes =="
"$P" import assemblies "$J" starter >/dev/null
"$P" set "$J" "wall 5 1/2 in" priced_as "Exterior wall, 2x6, lap siding" >/dev/null
check s1 "$(sum "$J" 'Lap siding')" 920.46   # 836.78 SF on the outside faces x 1.10: the starter's waste (contract 452B2)
check s2 "$(sum "$J" 'Wall sheathing')" 34.21    # 1,042.67 SF / 32 SF a sheet = 32.58, x 1.05
check s3 "$(sum "$J" 'Weather barrier')" 1.02   # 836.78 SF / 900 SF a roll = 0.93, x 1.10
check s4 "$(sum "$J" 'Batt insulation')" 836.78   # the outside face since call 511, ruling 1; 822.11 on the wall's line before
check s5 "$(sum "$J" 'Gypsum board, inside face')" 27.76           # 807.44 SF x 1.10 / 32
check s6 "$(sum "$J" 'Paint, inside face, two coats')" 4.04        # 807.44 SF / 200 SF a gallon

echo "== 3. A wall alone, 20 ft long, 6 in thick, 9 ft: each face its own length =="
J="$T/alone.json"; job "$J"
WT="$(first "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
A="$(first "$("$P" wall "$J" "$L" "$WT" --points "0,0 20,0" --height "9 ft" "${K[@]}")")"
check a1 "$(fig "$J" "$A" 'outside length') $(fig "$J" "$A" 'inside length')" "20 20"
check a2 "$(fig "$J" "$A" 'outside area') $(fig "$J" "$A" 'inside area') $(fig "$J" "$A" 'both faces net area')" "180 180 360"
# It encloses nothing: which side is out of doors is Assumed, and said (call 483 point 4), though the wall is Known.
check a3 "$("$P" show "$J" "$A" | grep -cE '^ *= ~ outside length ')" "1"

# A stem on one side of a wall that encloses nothing. With no face typed the outside is the left, walking as drawn (the stem's side).
J="$T/drawn.json"; job "$J"
WT="$(first "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
A="$(first "$("$P" wall "$J" "$L" "$WT" --points "0,0 20,0" --height "9 ft" "${K[@]}")")"
"$P" wall "$J" "$L" "$WT" --points "10,0 10,5" --height "9 ft" "${K[@]}" >/dev/null
# Nothing out of doors takes from it (contract 488F, piece 2a point 9; 19.5 before): it is 20 ft between its own ends.
check d1 "$(fig "$J" "$A" 'outside length') $(fig "$J" "$A" 'inside length')" "20 20"
# Typed by its outside face, the wall laid to the left of the points: the outside is the right, the side away from the stem.
J="$T/typed.json"; job "$J"
WT="$(first "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
A="$(first "$("$P" wall "$J" "$L" "$WT" --points "0,0 20,0" --face outside --side left --height "9 ft" "${K[@]}")")"
"$P" wall "$J" "$L" "$WT" --points "10,0.25 10,5" --height "9 ft" "${K[@]}" >/dev/null
check d2 "$(fig "$J" "$A" 'outside length') $(fig "$J" "$A" 'inside length')" "20 19.5"

echo "== 4. A corner: 20 ft east, then 10 ft south, 6 in, 9 ft: the outside face runs to the outside corner =="
J="$T/corner.json"; job "$J"
WT="$(first "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
read -r C1 C2 <<<"$(walls "$("$P" wall "$J" "$L" "$WT" --points "0,0 20,0 20,-10" --height "9 ft" "${K[@]}")")"
check c1 "$(fig "$J" "$C1" 'outside length') $(fig "$J" "$C1" 'inside length')" "20.25 19.75"
check c2 "$(fig "$J" "$C2" 'outside length') $(fig "$J" "$C2" 'inside length')" "10.25 9.75"
check c3 "$(fig "$J" "$C1" 'outside area') $(fig "$J" "$C2" 'inside area')" "182.25 87.75"

echo "== 5. A tee: a 4 1/2 in partition at 20 ft across the house, with a 2 ft 6 door =="
J="$HJ"; L="$HL"; read -r SOUTH EAST NORTH WEST <<<"$HS"
PT="$(first "$("$P" type "$J" wall "partition 4 1/2 in" --thickness "4 1/2 in" "${K[@]}")")"
PART="$(first "$("$P" wall "$J" "$L" "$PT" --points "20,0 20,23.458333333" --height "8 ft" "${K[@]}")")"
DI="$(first "$("$P" type "$J" door "door 2 ft 6" --width "2 ft 6 in" --height "6 ft 8 in" "${K[@]}")")"
"$P" door "$J" "$PART" "$DI" --offset "4 ft" --sill "0 ft" "${K[@]}" >/dev/null
check t1 "$(fig "$J" "$PART" 'outside length') $(fig "$J" "$PART" 'inside length')" "0 46"
check t2 "$(fig "$J" "$PART" 'inside area') $(fig "$J" "$PART" 'both faces net area')" "368 334.6667"
check t3 "$(fig "$J" "$SOUTH" 'inside length') $(fig "$J" "$SOUTH" 'outside length')" "39.9583 41.25"
check t4 "$(tot 'inside length')" 125.92
check t5 "$(tot 'inside net area')" 801.44
check t6 "$(tot 'outside net area')" 836.78

echo "== 6. The partition priced as the starter's: both faces =="
"$P" set "$J" "partition 4 1/2 in" priced_as "Interior partition, 2x4" >/dev/null
check p1 "$(sum "$J" 'Gypsum board, both sides')" 11.50   # 334.67 SF x 1.10 / 32
check p2 "$(sum "$J" 'Interior paint, both sides')" 1.67            # 334.67 SF / 200

[ "$FAIL" = 0 ] && echo "PASS facefigures" || { echo "FAIL facefigures"; exit 1; }
