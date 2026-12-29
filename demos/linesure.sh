#!/usr/bin/env bash
# A line is no surer than the thing it is on, everywhere it is printed (call 482 points 1 to 4, contract 482E; the
# figures are in demos/linesure.md, worked by hand before it was built). Every name and price is made up.
# Run from the root:  demos/linesure.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
K=(--status Known --source made-up); A=(--status Assumed --source made-up)
q() { "$P" "$@" >/dev/null || echo "FAIL: buildos $*" | tee -a "$T/refused"; }
begin() {
  J="$T/$1.json"; q new "$J" "Made-up things (not a real job)"
  LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
  WT="$(first "$("$P" type "$J" wall "Six" --thickness "6 in" "${K[@]}")")"
  W1="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "0,0 20,0" --height "9 ft" "${K[@]}")")"
}
# thing, line, quantity, division, price
line() { local n=(); [[ "$3" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); q line "$J" "$1" "$2" "$3" "${n[@]}" --division "$4" --cost-type material; [ -z "${5:-}" ] || q set "$J" "$1" unit_cost "$5" --line "$2" "${K[@]}"; }
# Everything printed of a job, under a name: the estimate, its CSV and workbook, the lenses, a request for each division given.
printed() {
  local to="$T/$1"; shift
  "$P" estimate "$J" > "$to.txt"
  q export estimate "$J" "$to.csv"; q export estimate "$J" "$to.xlsx"
  q export pm "$J" "$to-pm.csv"; q export supplier "$J" "$to-yard.csv"
  q export page "$J" "$to-arch.html" --for architect
  [ $# = 0 ] || printf '%s\n' "$@" | xargs -P 2 -I{} "$P" export subcontractor "$J" "$to-sub{}.csv" --division {} >/dev/null || echo "FAIL: a bid request of $1" >> "$T/refused"
}

# ---- 1. three things, three lines
begin three
W2="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "0,30 20,30" --height "9 ft" "${K[@]}")")"
NT="$(first "$("$P" type "$J" window "Made-up 3040" --width "3 ft" --height "4 ft" "${A[@]}")")"
q measure "$J" "$NT" height "4 ft" --source made-up
WIN="$(first "$("$P" window "$J" "$W2" "$NT" --offset "10 ft" --sill "3 ft" "${K[@]}")")"
HP="$(first "$("$P" place "$J" "$LEVEL" equipment "Heat pump" --at "10,10" --offset "0 ft" --size "3,2,4" "${A[@]}")")"
line "$W1" "Access panel" 2 9 '$45/EA'
line "$HP" "Heat pump, set" 1 15 '$4200/EA'
line "$WIN" "Window unit" 1 8 '$612/EA'
printed three 8 9 15
cp "$J" "$T/turned.json"
q measure "$J" "$NT" width "3 ft" --source made-up
for v in "what it is" position "height above its level" size; do
  case "$v" in height*) r="0 ft";; *) r=same;; esac
  "$P" measure "$J" "$HP" "$v" "$r" --source made-up >/dev/null 2>>"$T/refused" || echo "FAIL: measure $v" >> "$T/refused"
done
printed known 8 9 15

# ---- 5. the list to verify
J="$T/turned.json"
q turn "$J" "$HP" --by 90 "${A[@]}"
"$P" vif "$J" > "$T/vif.txt"; q export vif "$J" "$T/vif.csv"; q export pm "$J" "$T/vif-pm.csv"

# ---- 3. what a head says
begin head
line "$W1" "Skim coat" 2 9 '$1/EA'; line "$W1" "Paint, two coats" 3 9 '$1/EA'
printed head 9; q export page "$J" "$T/head-9.html" --for subcontractor --division 9
PT="$(first "$("$P" type "$J" pipe "Made-up 1 in" --round "1 in" "${K[@]}")")"
q run "$J" "$LEVEL" pipe "$PT" --points "10,-5 10,5" --height "4 ft" "${A[@]}"
printed hole 9; q export page "$J" "$T/hole-9.html" --for subcontractor --division 9

# ---- 4. rows of nothing
begin nothing
line "$W1" "Primer" 4 9 '$1/EA'; line "$W1" "Corner bead" 0 9 '$1/EA'; line "$W1" "Touch up" 0 9 '$1/EA'
printed nothing 9; q export page "$J" "$T/nothing-9.html" --for subcontractor --division 9
python3 -I - "$T/nothing-sub9.csv" "$T/back.csv" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1])))
for r in rows:
    if r and r[0] == "Total": r[1] = "$500"
csv.writer(open(sys.argv[2], "w", newline=""), lineterminator="\n").writerows(rows)
PY
"$P" import bid "$J" "$T/back.csv" --from "Made-up Painting" > "$T/back.txt" 2>&1
"$P" bids "$J" > "$T/bids.txt" 2>&1

# ---- 6. a line of 0 waits for no price
begin unpriced
line "$W1" "Primer" 4 9 '$1/EA'; line "$W1" "Touch up" 0 9 '$1/EA'; line "$W1" "Corner bead" 0 9; line "$W1" "Paint" 3 9
printed unpriced

# ---- 7. a bid priced on the request as it was written before
begin bid
HP="$(first "$("$P" place "$J" "$LEVEL" equipment "Heat pump" --at "10,10" --offset "0 ft" --size "3,2,4" "${A[@]}")")"
line "$W1" "Skim coat" 2 9 '$1/EA'; line "$W1" "Paint, two coats" 3 9 '$1/EA'; line "$W1" "Corner bead" 0 9 '$1/EA'; line "$HP" "Pad, painted" 1 9 '$4200/EA'
PT="$(first "$("$P" type "$J" pipe "Made-up 1 in" --round "1 in" "${K[@]}")")"
q run "$J" "$LEVEL" pipe "$PT" --points "5,-5 5,5" --height "4 ft" "${A[@]}"
q export subcontractor "$J" "$T/now.csv" --division 9
python3 -I - "$T" "$W1" <<'PY'
import csv, sys
T, wall = sys.argv[1:]
now = list(csv.reader(open(f"{T}/now.csv", encoding="utf-8-sig")))
head = next(i for i, r in enumerate(now) if r and r[0] == "Ref")
# As the program at b5e798c wrote it: the row of 0 in its place, no Note, no count of what is left off.
was = [list(r) for r in now]
# Contract 501F: a Ref was the thing's number and the line in double quotes (12 "Paint, two coats"); it is No. 12: Paint, two coats now.
for r in was[head + 1:]:
    if r and r[0].startswith("No. "): r[0] = f'{r[0].split(":")[0][4:]} "{r[2]}"'
for r in was[head + 1:head + 4]: r[6] = ""
was.insert(head + 3, [f'{wall} "Corner bead"', "wall 1", "Corner bead", "0", "EA", "Known", "", "", "", "new work", "9 Finishes", ""])
# Nor the columns Level and Size, which contract 469Y added.
for r in was[head:]: del r[12:]
left = next(i for i, r in enumerate(was) if r and r[0].startswith("There is no Corner bead on wall 1"))
del was[left - 1:left + 1]
was[-1] = ["4 rows are on things still to verify on site"]
def out(name, rows, change=lambda r: None):
    rows = [list(r) for r in rows]
    for r in rows[head + 1:]:
        if len(r) < 9: break
        r[7] = "$4500" if r[2] == "Pad, painted" else "$2"
        change(r)
    csv.writer(open(f"{T}/{name}.csv", "w", newline=""), lineterminator="\n").writerows(rows)
def note(words):
    def change(r):
        if r[2] == "Paint, two coats": r[6] = (r[6] + words).strip()
    return change
def known(r): r[5] = "Known"
csv.writer(open(f"{T}/was.csv", "w", newline=""), lineterminator="\n").writerows(was)
out("bid-was", was); out("bid-his", was, note("by others")); out("bid-in-ours", now, note(" Cutting by others.")); out("bid-known", was, known); out("bid-now", now)
PY
for b in was his in-ours known now; do
  cp "$J" "$T/bid-$b.json"
  "$P" import bid "$T/bid-$b.json" "$T/bid-$b.csv" --from "Made-up Painting" > "$T/bid-$b.read" 2>&1
  [ $b != now ] || for v in "what it is" position "height above its level" size; do
    case "$v" in height*) r="0 ft";; *) r=same;; esac
    q measure "$T/bid-$b.json" "$HP" "$v" "$r" --source made-up
  done
  "$P" bids "$T/bid-$b.json" > "$T/bid-$b.txt" 2>&1
done

# ---- 2. the sample house, both ways (the assembled one has no line in division 5, and a request for nothing is refused)
( J="$T/h.json"; q sixteen "$J"; printed h $(seq 1 16) ) &
( J="$T/h2.json"; q sixteen "$J" --assembled; printed h2 $(seq 1 4) $(seq 6 16) ) &
wait
python3 -I demos/linesure/check.py "$T"
