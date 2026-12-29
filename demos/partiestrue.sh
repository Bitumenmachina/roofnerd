#!/usr/bin/env bash
# What each party is sent is true, and is theirs (contract 533E; the figures are worked by hand in demos/partiestrue.md).
# Made up from end to end. Run from the repository root:  demos/partiestrue.sh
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
is() { if [ "$2" = "$3" ]; then printf '    %-46s %s\n' "$1" "$2"; else fail "$1: got $2, wanted $3"; fi; }
parts() { sed -n '/^The work, by part/,/^$/p' <<<"$1"; }
page() { "$P" proposal "$1" 2>/dev/null; }

"$P" sixteen h.json >/dev/null
"$P" sixteen a.json --assembled >/dev/null
"$P" builder a.json "Example Homes" >/dev/null

echo "== 1. One price =="
OURS="$(page a.json)"; says '$422,152.46' "$OURS"
OUT="$("$P" copy a.json p.json --for "Pat Owner" --with price)"; echo "$OUT"
says "the price, \$422,152.46, and each part's price" "$OUT"
THEIRS="$(page p.json)"
says 'Price $422,152.46 As sent by Example Homes, ' "$THEIRS"
is "the parts are the builder's" "$(parts "$THEIRS" | cksum)" "$(parts "$OURS" | cksum)"
says 'as sent by Example Homes' "$("$P" estimate p.json)"
never '$389,334.51' "$("$P" estimate p.json)"
"$P" export estimate p.json p.xlsx >/dev/null
is "the workbook's Price" "$(unzip -p p.xlsx xl/worksheets/sheet2.xml | grep -o '<v>422152[^<]*</v>' | head -1)" '<v>422152.46</v>'
is "costs, rates and markup in it" "$(python3 - <<'PY'
import json
d = json.load(open("p.json"))["data"]
lines = [l for x in d for l in x["attributes"].get("pl::cost", {}).get("lines", [])]
m = next(x["attributes"]["pl::markup"] for x in d if "pl::markup" in x["attributes"])
print(sum(l["unit_cost"]["value"] is not None for l in lines if "unit_cost" in l) + sum(v["value"] is not None for v in m.values()))
PY
)" 0
"$P" copy a.json c.json --for "Pat Owner" --with costs | tail -2
says '$422,152.46' "$(page c.json)"
"$P" copy h.json q.json --for "Pat Owner" --with price >/dev/null
"$P" set q.json window-0028 type "Window 5 ft × 5 ft" "${K[@]}" >/dev/null
OUT="$(page q.json)"
says '$468,909.98' "$OUT"; says "1 thing changed since: not in this price" "$OUT"
says 'price $468,909.98 now, $468,757.09 with all taken' "$("$P" compare h.json q.json)"

echo; echo "== 2. The builder's hours =="
OUT="$("$P" copy a.json s.json --for "Drip Plumbing")"; echo "$OUT"
says "no hours, no costs, no markup, no other party's prices" "$OUT"
"$P" export estimate s.json s.csv >/dev/null
is "hours and rates in the sub's copy" "$(python3 - <<'PY'
import csv
rows = list(csv.reader(open("s.csv", encoding="utf-8-sig")))
print(sum(len(r) > 4 and r[4] == "hr" and r[3] != "" for r in rows) + sum("SF/hr" in c for r in rows for c in r))
PY
)" 0
says "nothing to take" "$("$P" take a.json s.json --all)"
if OUT="$("$P" copy a.json t.json --for "Drip Plumbing" --with hours 2>&1)"; then
  "$P" export estimate t.json t.csv >/dev/null
  says "40 SF/hr" "$(grep -m1 "SF/hr" t.csv)"
else
  fail "$OUT"
fi

echo; echo "== 3. What it is made of now =="
cp a.json tile.json
"$P" set tile.json room-0039 made_of "Tile flooring" --line "Hardwood flooring" >/dev/null
OUT="$(page tile.json)"
says "Tile flooring living room 615 SF" "$OUT"; says '$421,078.94' "$OUT"

echo; echo "== 4. Over an allowance =="
cp h.json over.json
"$P" set over.json room-0039 allowance 8 "${K[@]}" >/dev/null
"$P" set over.json room-0039 unit_cost 20 --line "Hardwood flooring" "${K[@]}" >/dev/null
OUT="$(page over.json)"
for W in '$462,621.18' 'Allowance: Living room $4,917.75' 'Living room: for its floor, base and ceiling, $8.00/SF on 614.72 SF' 'Chosen: Hardwood flooring' 'With overhead and profit, $12,131.10 more than the price, if what is chosen stays'; do says "$W" "$OUT"; done
says 'Allowance $4,917.75; chosen $15,129.11; $10,211.36 over' "$OUT"
"$P" set over.json room-0039 carry lines >/dev/null
OUT="$(page over.json)"
for W in '$474,752.26' 'Living room: the allowance was $4,917.75' 'In its place: Hardwood flooring' 'What is chosen is in the price: with overhead and profit, $12,131.10 more than its allowance'; do says "$W" "$OUT"; done

echo; echo "== 5. What the price leaves out =="
cp h.json door.json
"$P" door door.json wall-0012 "Door 3 ft × 6 ft 8 in" --offset "20 ft" --sill "0 ft" "${K[@]}" >/dev/null
OUT="$(page door.json)"
says '$468,249.45' "$OUT"; says "Leaves out: 1 door, not priced" "$(sed '/What you are buying/,$d' <<<"$OUT")"
never "Yours to decide" "$OUT"

echo; echo "== 6. What you are buying =="
OUT="$(sed -n '/What you are buying/,/The work, by part/p' <<<"$(page h.json)")"
for W in "1 exterior door" "8 interior doors" "Residential elevator, two stops" "Sauna, prefabricated" "Kitchen appliances" "Closet shelving" "water closet (2)" "receptacle (2)"; do says "$W" "$OUT"; done
"$P" new cot.json "Cottage (not a real job)" >/dev/null
"$P" level cot.json ground --elevation "0 ft" --height "8 ft" "${K[@]}" >/dev/null
"$P" type cot.json wall "wall 6 in" --thickness "6 in" "${K[@]}" >/dev/null
"$P" type cot.json door "Door 3 ft" --width "3 ft" --height "6 ft 8 in" "${K[@]}" >/dev/null
"$P" wall cot.json level-0002 type-0003 --points "0,0 24,0 24,16 0,16" --closed --height "8 ft" "${K[@]}" >/dev/null
"$P" wall cot.json level-0002 type-0003 --points "12,0 12,16" --height "8 ft" "${K[@]}" >/dev/null
for AT in "wall-0005 3" "wall-0009 2" "wall-0009 10"; do
  read -r W X <<<"$AT"; "$P" door cot.json "$W" "Door 3 ft" --offset "$X ft" --sill "0 ft" "${K[@]}" >/dev/null
done
OUT="$(page cot.json)"; says "1 exterior door" "$OUT"; says "2 interior doors" "$OUT"

echo; echo "== 7. What is drawn and not priced =="
cp h.json pipe.json
PIPE=(level-0007 pipe "Pipe 3/4 in round" --points "20,22 26,22" --height "1 ft" --system system-0089)
"$P" export subcontractor pipe.json one.csv --division 15 >/dev/null
"$P" run pipe.json "${PIPE[@]}" "${K[@]}" >/dev/null
OUT="$("$P" export subcontractor pipe.json two.csv --division 15)"; echo "$OUT"
says "1 drawn with no price of ours" "$OUT"
says "67.12 LF in all" "$(cat one.csv)"; says "73.12 LF in all" "$(cat two.csv)"
says 'pipe 1,"Piping, installed",6,LF,Known,no price of ours' "$(cat two.csv)"
sed 's/no price of ours,,,/no price of ours,30,180,/' two.csv > his.csv
if OUT="$("$P" import bid pipe.json his.csv --from "Drip Plumbing" 2>&1)"; then says 'their bid: $180.00' "$OUT"; else fail "$OUT"; fi
"$P" copy h.json added.json --for "Drip Plumbing" >/dev/null
"$P" run added.json "${PIPE[@]}" "${K[@]}" >/dev/null
says "added work with no price: 1 thing" "$("$P" compare h.json added.json)"
cp h.json back.json
says 'the job cost is as it was: $394,705.37; 1 thing added has no price yet' "$("$P" take back.json added.json --all)"

echo; echo "== 8. The trade's own word =="
if OUT="$("$P" export subcontractor h.json plumbing.csv --system Plumbing 2>&1)"; then
  echo "$OUT"
  is "rows, and Refs once each" "$(python3 - <<'PY'
import csv
refs = [r[0] for r in csv.reader(open("plumbing.csv", encoding="utf-8-sig")) if r and r[0].startswith("No. ")]
print(len(refs), len(set(refs)))
PY
)" "96 96"
  says "Scope: Plumbing" "$(cat plumbing.csv)"; never "Ductwork" "$(cat plumbing.csv)"
  says "51 other lines under 15 Mechanical are not in this list" "$(cat plumbing.csv)"
  sed 's/^Total,.*/Total,14500/' plumbing.csv > lump.csv
  OUT="$("$P" import bid h.json lump.csv --from "Drip Plumbing")"
  says 'their bid: $14,500.00' "$OUT"; says "96 lines" "$OUT"
else
  fail "$OUT"
fi

[ "$BAD" = 0 ] || { echo; echo "demos/partiestrue.sh: $BAD not as worked by hand"; exit 1; }
echo; echo "demos/partiestrue.sh: all as worked by hand"
