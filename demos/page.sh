#!/usr/bin/env bash
# The job written out as one page any party opens (contract 396P, PROPOSALS 52): the shed worked by hand, the points and the
# sample house are in demos/page.md, written before it was built. At the command line, then in a browser where one is.
# Run from the root:  demos/page.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
command -v python3 >/dev/null || { echo "demos/page.sh needs python3"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
bad() { echo "FAIL $1"; FAILS=$((FAILS + 1)); }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
K=(--status Known --source made-up); A=(--status Assumed --source made-up)
J="$T/shed.json"

echo "== The shed"
"$P" new "$J" "A made-up shed (not a real job)" >/dev/null
python3 - "$T/wall.csv" <<'PY'
import csv, sys
head = ["Assembly", "Goes on", "Cost code", "Code title", "Code scheme", "Code: how sure", "Code: where from", "Line", "Cost type", "Quantity", "Stretch-out", "Stretch-out: how sure", "Stretch-out: where from", "Waste %", "Waste: how sure", "Waste: where from", "Ordered by", "Ordered at", "Whole ones only", "Ordered at: how sure", "Ordered at: where from", "Unit cost", "Unit cost: how sure", "Unit cost: where from", "Made of the element's material", "Off", "Division", "Made of"]
def row(line, kind, order, cost, unit, division):
    r = dict.fromkeys(head, "")
    r.update({"Assembly": "Siding wall", "Goes on": "Wall", "Code: how sure": "Unknown", "Code: where from": "not coded", "Line": line, "Cost type": kind, "Quantity": "net_area", "Unit cost": "$%s/%s" % (cost, unit), "Unit cost: how sure": "Known", "Unit cost: where from": "made-up", "Made of the element's material": "no", "Off": "no", "Division": division})
    if order:
        r.update({"Ordered by": "hr", "Ordered at": order, "Whole ones only": "no", "Ordered at: how sure": "Known", "Ordered at: where from": "made-up"})
    return [r[h] for h in head]
csv.writer(open(sys.argv[1], "w", newline="")).writerows([head, row("Lap siding", "Material", "", "6.13", "SF", "7"), row("Hang siding", "Labor", "40 SF/hr", "61.10", "hr", "7"), row("Paint", "Subcontract", "", "1.37", "SF", "9")])
PY
"$P" import assemblies "$J" "$T/wall.csv" >/dev/null || exit 1
LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
TYPE="$(first "$("$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${K[@]}")")"
W1="$(first "$("$P" wall "$J" "$LEVEL" "$TYPE" --points "0,0 20,0" --height "9 ft" "${A[@]}")")"
"$P" wall "$J" "$LEVEL" "$TYPE" --points "20,0 20,10" --height "9 ft" "${K[@]}" >/dev/null
"$P" set "$J" job-0001 overhead 11 "${K[@]}" >/dev/null
"$P" set "$J" job-0001 profit 9 "${K[@]}" >/dev/null
"$P" apply "$J" "$W1" "Siding wall" --source made-up >/dev/null
"$P" estimate "$J" | grep -E "Job cost|Overhead at|Profit at|PRICE" | head -4

page() { "$P" export page "$@" 2>&1; }
for who in owner architect supplier pm; do page "$J" "$T/shed-$who.html" --for $who >/dev/null || bad "shed: no page for $who"; done
page "$J" "$T/shed-subcontractor.html" --for subcontractor --division 9 >/dev/null || bad "shed: no page for the subcontractor"

echo "== The sample whole house"
"$P" sixteen "$T/h.json" >/dev/null; SUM="$(sha256sum "$T/h.json" | cut -c1-16)"
for who in owner architect supplier subcontractor pm; do page "$T/h.json" "$T/h-$who.html" --for $who >/dev/null || bad "sample: no page for $who"; done
for l in estimate supplier subcontractor pm vif; do "$P" export $l "$T/h.json" "$T/h-$l.csv" >/dev/null; done
"$P" export gltf "$T/h.json" "$T/h.glb" >/dev/null
"$P" estimate "$T/h.json" > "$T/h-estimate.txt"
"$P" proposal "$T/h.json" > "$T/h-proposal.txt" 2>/dev/null
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
[ "$SUM" = 4ef18e97639121c1 ] && [ "$(sha256sum "$T/h.json" | cut -c1-16)" = "$SUM" ] && echo "PASS s5: the job is 4ef18e97639121c1 before and after" || bad "s5: the job moved"

"$P" new "$T/words.json" 'Shed </script><img src=x onerror=alert(1)> & Co' >/dev/null
page "$T/words.json" "$T/words.html" --for owner >/dev/null || bad "p7: no page for a job with nothing drawn"

python3 -I demos/page/check.py "$T" || FAILS=$((FAILS + 1))

echo "== A party's page opens on that party's work (469P)"
page "$T/h.json" "$T/h-sub15.html" --for subcontractor --division 15 >/dev/null || bad "469P: no page for division 15"
"$P" new "$T/none.json" "A made-up job with nothing drawn" >/dev/null
for n in 6 7 16; do page "$T/h.json" "$T/h-sub$n.html" --for subcontractor --division $n >/dev/null || bad "469P: no page for division $n"; done
for who in supplier subcontractor; do page "$T/none.json" "$T/empty-$who.html" --for $who >/dev/null || bad "469P: no page for a job with nothing drawn"; done
"$P" new "$T/long.json" "$(python3 -c 'print(("Made-up long title of a house that is not real " * 9)[:299] + "x", end="")')" >/dev/null
page "$T/long.json" "$T/long-owner.html" --for owner >/dev/null || bad "q8: no page for a long title"
python3 -I demos/page/parties.py "$T" || FAILS=$((FAILS + 1))

echo "== p8. What is refused"
refused() { local said; if said="$(page "${@:2}")"; then bad "p8: taken: ${*:2}"; elif grep -qiF -- "$1" <<<"$said"; then echo "PASS p8: $(head -1 <<<"$said" | cut -c1-150)"; else bad "p8: it does not say \"$1\": $said"; fi; }
refused "who it is for" "$J" "$T/x.html"
refused "owner, architect, supplier, subcontractor or pm" "$J" "$T/x.html" --for plumber
refused "division" "$J" "$T/x.html" --for supplier --division 9
refused "division" "$J" "$T/x.html" --for owner --division 9
refused ".html" "$J" "$T/x.pdf" --for owner
cp "$J" "$T/copy.html"; refused "is a job" "$J" "$T/copy.html" --for owner
[ -e "$T/x.html" ] && bad "p8: a refused page was written"

echo "== In a browser"
if command -v node >/dev/null && node -e 'require("playwright")' 2>/dev/null; then
  mkdir -p demos/captured/page
  node demos/page/look.cjs "$T" demos/captured/page || FAILS=$((FAILS + 1))
  node demos/page/parties.cjs "$T" demos/captured/page || FAILS=$((FAILS + 1))
else
  echo "NOT CHECKED in a browser here (no Playwright): b1 to b5"
fi
[ "$FAILS" = 0 ] && echo "page: every point passed" || { echo "page: FAIL"; exit 1; }
