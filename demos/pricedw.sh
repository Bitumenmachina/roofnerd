#!/usr/bin/env bash
# The unpriced line of the estimate prices by type and by kind (call 374, M2Wa; the lines w0 to w8 are in demos/pricedw.md,
# written before it was built). The real program, a real pointer and keyboard, on a virtual display; the cottage of
# demos/pricedas.md drawn at the command line and opened in the window.
#
# Two sessions, each its own run of the program on its own made-up job:
#   a  the cottage, 26 things, no prices: the Estimate's "Priced as" (w0, w1), its ten groups (w2), a type picked (w3),
#      Undo (w4), the rest picked (w5), a wall drawn under a rule (w6)
#   b  the cottage with the type priced at the command line, and a wall of it marked to demolish then set back to new (w7)
#
# Run from the repository root:  [BUILDOS_BIN=<folder>] [ONLY="a b"] demos/pricedw.sh [folder for the pictures]
# w8 is the window demonstrations pricew, moneyw and fixes197w, run by tools/window-run.sh beside this one.
# Every step fails the script if the program does not do what the step says. The jobs and every figure are made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/pricedw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/pricedw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/pricedw}"; mkdir -p "$OUT"
ONLY="${ONLY:-a b}"
T="$(mktemp -d)"; trap '[ -z "${PRICEDW_KEEP:-}" ] || cp -r "$T" "$PRICEDW_KEEP"; rm -rf "$T"' EXIT
A=(--status Assumed --source made-up)
FAILS=0
pass() { echo "PASS $1: $2"; }
fail() { echo "FAIL $1: $2"; FAILS=$((FAILS + 1)); }
check() { if [ "$2" = yes ]; then pass "$1" "$3"; else fail "$1" "$3"; fi; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
paths() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | tr '\n' ' '; }
wants() { case " $ONLY " in *" $1 "*) return 0;; *) return 1;; esac; }
# A row of the sheet window on a map kept, and the words said, kept by the session.
inmap() { awk -F'\t' -v n="$2" '$1=="sheet" && $2==n {f=1} END {exit !f}' "$1" && echo yes || echo no; }
mapstarts() { awk -F'\t' -v n="$2" '$1=="sheet" && index($2, n)==1 {f=1} END {exit !f}' "$1" && echo yes || echo no; }
# The unpriced sentence as the sheet window letters it: the map's words, not a control's name (the sentence is no control).
mapsentence() { awk -F'\t' '$1=="text" && $2=="sheet" && index($3, "Nothing is priced on")==1 {print $3; exit}' "$1"; }
said_has() { grep -qF -- "$2" "$1" && echo yes || echo no; }
# The figure of one cost line of one thing, as the estimate sheet has it.
line_of() { awk -v t="($2)" -v l="  $3 " 'index($0, t) && /\[/ {on=1; next} on && /\[/ {on=0} on && index($0, l) == 1 {print; exit}' <<<"$1" | grep -oE '[0-9]+\.[0-9]+ [A-Za-z]+' | head -1; }

# The cottage, drawn at the command line a person uses (demos/pricedas.sh draws it the same way).
draw() {
  local X="$P" J="$1"
  "$X" new "$J" "A made-up cottage (not a real job)" >/dev/null
  "$X" import assemblies "$J" starter >/dev/null
  LEVEL="$(first "$("$X" level "$J" "Main" --elevation "0 ft" --height "9 ft" "${A[@]}")")"
  OUTSIDE="$(first "$("$X" type "$J" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"
  PARTITION="$(first "$("$X" type "$J" wall "Partition, 4 in" --thickness "4 in" "${A[@]}")")"
  read -r SOUTH EAST NORTH WEST <<<"$(paths "$("$X" wall "$J" "$LEVEL" "$OUTSIDE" --points "0,0 30,0 30,20 0,20" --closed --height "9 ft" "${A[@]}")")"
  PART="$(first "$("$X" wall "$J" "$LEVEL" "$PARTITION" --points "18,0 18,20" --height "9 ft" "${A[@]}")")"
  DOORT="$(first "$("$X" type "$J" door "Door, 3 ft" --width "3 ft" --height "6 ft 8 in" "${A[@]}")")"
  WINT="$(first "$("$X" type "$J" window "Window, 3 ft" --width "3 ft" --height "4 ft" "${A[@]}")")"
  "$X" door "$J" "$SOUTH" "$DOORT" --offset "5 ft" --sill "0 ft" "${A[@]}" >/dev/null
  "$X" door "$J" "$PART" "$DOORT" --offset "8 ft" --sill "0 ft" "${A[@]}" >/dev/null
  "$X" window "$J" "$SOUTH" "$WINT" --offset "12 ft" --sill "3 ft" "${A[@]}" >/dev/null
  "$X" window "$J" "$SOUTH" "$WINT" --offset "20 ft" --sill "3 ft" "${A[@]}" >/dev/null
  "$X" window "$J" "$NORTH" "$WINT" --offset "10 ft" --sill "3 ft" "${A[@]}" >/dev/null
  FLOORT="$(first "$("$X" type "$J" floor "Floor, 12 in" --thickness "12 in" "${A[@]}")")"
  "$X" floor "$J" "$LEVEL" "$FLOORT" --walls "${A[@]}" >/dev/null
  "$X" room "$J" "$LEVEL" "Living" --at "8,10" "${A[@]}" >/dev/null
  "$X" room "$J" "$LEVEL" "Bath" --at "24,10" "${A[@]}" >/dev/null
  "$X" roof "$J" "Main roof" --points "0,0 30,0 30,20 0,20" --pitch 6:12 --eave-height "9 ft" "${A[@]}" >/dev/null
}
LAP="Exterior wall, 2x6, lap siding"
mkdir -p "$T/a" "$T/b"
draw "$T/a/cottage.json"
cp "$T/a/cottage.json" "$T/drawn.json"
echo "drawn: $(grep -F 'nothing is priced on' <<<"$("$P" estimate "$T/drawn.json" 2>&1)" | cut -c1-200)"

# One session: its steps (a file of shell, using the helpers of demos/window.sh) run in the window on a job.
session() {
  mkdir -p "$OUT/$1"
  rm -f "$T/map.txt.said"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="$2" NAME="$1"
. "$PWD/demos/window.sh"
keep_map() { sleep 3; cp "\$T/map.txt" "\$T/map-\$NAME-\$1.txt"; }
keep_said() { cp "\$T/map.txt.said" "\$T/said-\$NAME-\$1.txt"; }
# The list of groups is open when the group asked for is on the map; if it is not, "Priced as" opens it.
open_list() { sleep 3; [ -n "\$(where sheet "\$1")" ] || sheet_at "Priced as"; sleep 3; }
bash -n "$T/steps-$1.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps-$1.sh"
WRAP
  chmod +x "$T/session-$1.sh"
  rm -f "$T/missing.txt"
  timeout 2400 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session-$1.sh" || true
  if [ -s "$T/missing.txt" ]; then echo "FAIL: session $1 stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
  if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
  cp "$T/map.txt.said" "$T/said-$1.txt" 2>/dev/null || true
  rm -f "$T/map.txt" "$T/map.txt.said"
}

if wants a; then
echo
echo "== Session a: the cottage; Priced as in the Estimate: w0 to w6 =="
cat > "$T/steps-a.sh" <<'STEPS'
export MODEL_ORIGIN="15 10"                # the middle of the cottage on plan: 30 by 20 ft
open_window "$JOB"
sleep 8; park
sleep 3; if [ -n "$(where sheet "Estimate")" ]; then sheet "Estimate"; sleep 5; park; fi
shot; keep_map 01                          # 01 the Estimate: the sentence and "Priced as" beside it
[ -n "$(where sheet "Priced as")" ] || { echo "no control named Priced as in the Estimate" > "$T/w0.txt"; close_window; exit 0; }
sheet_at "Priced as"; sleep 5; park
shot; keep_map 02                          # 02 the ten groups
sheet_at "4 walls, Outside, 6 in"; sleep 5; park
shot; keep_map 03                          # 03 the outside walls opened: what goes on a wall
sheet_at "Priced as Exterior wall, 2x6, lap siding"; sleep 6; park
keep_said 04
shot                                       # what the pick says, in both windows, before anything else is said (call 376)
xdotool key F2; drawn_for 3 4
cp "$JOB" "$T/a-lap.json"
shot; keep_map 04                          # 04 picked: the sentence says 22 things; the group is gone
on "Undo"; sleep 6; park
xdotool key F2; drawn_for 3 4
cp "$JOB" "$T/a-undone.json"
sleep 3; keep_map 04u
open_list "4 walls, Outside, 6 in"
sheet_at "4 walls, Outside, 6 in"; sleep 4; park
sheet_at "Priced as Exterior wall, 2x6, lap siding"; sleep 6; park
keep_map 04r                               # the same pick made again
for step in "1 wall, Partition, 4 in|Interior partition, 2x4" "2 doors, Door, 3 ft|Interior door" "3 windows, Window, 3 ft|Window" "1 floor, Floor, 12 in|Framed floor" "2 rooms|Room, hardwood floor" "4 roof planes|Asphalt shingle roof" "4 eaves|Gutter" "4 hips|Hip cap"; do
  open_list "${step%%|*}"
  sheet_at "${step%%|*}"; sleep 4; park
  sheet_at "Priced as ${step##*|}"; sleep 6; park
done
open_list "1 ridge"
sheet_at "1 ridge"; sleep 4; park
sheet_at "Priced as Ridge, steel beam and cap"; sleep 6; park
xdotool key F2; drawn_for 3 4
cp "$JOB" "$T/a-all.json"
shot; keep_map 05                          # 05 the last pick: the sentence and its control are gone
tool "Wall" "6 in, 9 ft"
on "Centerline"; sleep 3                 # the figures here are on the walls' center lines (call 487)
at 34 3; sleep 3                           # on the plan, east of the cottage: feet east and north of the job's zero
at 34 14; sleep 5; park
keep_said 06
shot; keep_map 06                          # 06 a wall drawn at 6 in: what the window says of it
esc; park
xdotool key F2; drawn_for 3 4
cp "$JOB" "$T/a-drawn.json"
sheet "Estimate"; sleep 5; park
shot; keep_map 06e                         # 06b the Estimate after: still no sentence
close_window
STEPS
session a "$T/a/cottage.json"
echo "  pictures in $OUT/a"
if [ -s "$T/w0.txt" ]; then fail w0 "$(cat "$T/w0.txt"): the program has nothing to click; the rest is not run"; echo "$FAILS failed"; exit 1; fi

M="$T/map-a"
check w0 "$([ "$(inmap "$M-01.txt" "Priced as")" = yes ] && echo yes || echo no)" "the Estimate has a control named \"Priced as\""
S1="$(mapsentence "$M-01.txt")"
check w1 "$([ "$S1" = "Nothing is priced on 26 things that could be (5 walls, 2 doors, 3 windows, 1 floor, 2 rooms, 4 roof planes, 4 eaves, 4 hips, 1 ridge): they are in no line and no total above." ] && [ "$(inmap "$M-01.txt" "Priced as")" = yes ] && echo yes || echo no)" "the sentence: $S1"
GROUPS_OK=yes; N=0
for g in "4 walls, Outside, 6 in" "1 wall, Partition, 4 in" "2 doors, Door, 3 ft" "3 windows, Window, 3 ft" "1 floor, Floor, 12 in" "2 rooms" "4 roof planes" "4 eaves" "4 hips" "1 ridge"; do
  if [ "$(inmap "$M-02.txt" "$g")" = yes ]; then N=$((N + 1)); else GROUPS_OK=no; echo "  missing group: $g"; fi
done
check w2 "$GROUPS_OK" "the groups listed: $N of 10 (4+1+2+3+1+2+4+4+4+1 = 26)"
W3a="$([ "$(inmap "$M-03.txt" "Priced as $LAP")" = yes ] && [ "$(inmap "$M-03.txt" "Priced as Gutter")" = no ] && echo yes || echo no)"
check w3a "$W3a" "the outside walls opened: the lap siding wall is among the assemblies, Gutter is not"
check w3b "$([ "$(said_has "$T/said-a-04.txt" "\"Outside, 6 in\" is now priced as \"$LAP\"; 4 walls take it")" = yes ] && echo yes || echo no)" "what is said: $(grep -F 'is now priced as' "$T/said-a-04.txt" | head -1 | cut -c1-150)"
S4="$(mapsentence "$M-04.txt")"
check w3c "$([[ "$S4" == "Nothing is priced on 22 things that could be (1 wall, "* ]] && [ "$(mapstarts "$M-04.txt" "4 walls, Outside")" = no ] && echo yes || echo no)" "the sentence after: $(cut -c1-120 <<<"$S4"); the group is gone from the list"
"$P" estimate "$T/a-lap.json" > "$T/est-a-lap.txt" 2>&1
cp "$T/drawn.json" "$T/twin-lap.json"; "$P" set "$T/twin-lap.json" "Outside, 6 in" priced_as "$LAP" >/dev/null 2>&1
"$P" estimate "$T/twin-lap.json" > "$T/est-twin-lap.txt" 2>&1
SIDING="$(for w in $SOUTH $EAST $NORTH $WEST; do line_of "$(cat "$T/est-a-lap.txt")" "$w" "Lap siding"; done | tr '\n' ' ')"
check w3d "$(cmp -s "$T/est-a-lap.txt" "$T/est-twin-lap.txt" && [ -s "$T/est-a-lap.txt" ] && echo yes || echo no)" "the saved job's estimate against the command line's set priced_as: $(wc -l < "$T/est-a-lap.txt") lines and $(wc -l < "$T/est-twin-lap.txt"); lap siding by line: ${SIDING:-none read}"
check w3e "$([ "$(grep -cE 'Lap siding.* (253\.55|202\.95|288\.75) SF|Lap siding' "$T/est-a-lap.txt")" -ge 4 ] && grep -qE '253\.55 SF' "$T/est-a-lap.txt" && grep -qE '288\.75 SF' "$T/est-a-lap.txt" && [ "$(grep -cE '202\.95 SF' "$T/est-a-lap.txt")" -ge 2 ] && echo yes || echo no)" "the lap siding reads 253.55, 202.95, 288.75 and 202.95 SF (230.50, 184.50, 262.50 and 184.50 on the outside faces with 10 % waste, contract 452B2)"
S4u="$(mapsentence "$M-04u.txt")"
check w4a "$([[ "$S4u" == "Nothing is priced on 26 things that could be ("* ]] && cmp -s "$T/a-undone.json" "$T/drawn.json" && echo yes || echo no)" "Undo: $(cut -c1-60 <<<"$S4u"); the saved job against the cottage as drawn: $(cmp "$T/a-undone.json" "$T/drawn.json" 2>&1 | head -1 | cut -c1-80)"
S4r="$(mapsentence "$M-04r.txt")"
check w4b "$([[ "$S4r" == "Nothing is priced on 22 things that could be ("* ]] && echo yes || echo no)" "the pick made again: $(cut -c1-60 <<<"$S4r")"
check w5a "$([ "$(inmap "$M-05.txt" "Priced as")" = no ] && [ -z "$(mapsentence "$M-05.txt")" ] && echo yes || echo no)" "after the ninth pick the sentence and its control are gone"
cp "$T/drawn.json" "$T/twin-all.json"
for r in "Outside, 6 in|$LAP" "Partition, 4 in|Interior partition, 2x4" "Door, 3 ft|Interior door" "Window, 3 ft|Window" "Floor, 12 in|Framed floor"; do "$P" set "$T/twin-all.json" "${r%%|*}" priced_as "${r##*|}" >/dev/null 2>&1 || true; done
"$P" set "$T/twin-all.json" rooms priced_as "Room, hardwood floor" >/dev/null 2>&1 || true
"$P" apply "$T/twin-all.json" "roof planes" "Asphalt shingle roof" >/dev/null 2>&1 || true
"$P" apply "$T/twin-all.json" eaves "Gutter" >/dev/null 2>&1 || true
"$P" apply "$T/twin-all.json" hips "Hip cap" >/dev/null 2>&1 || true
"$P" apply "$T/twin-all.json" ridges "Ridge, steel beam and cap" >/dev/null 2>&1 || true
"$P" export estimate "$T/a-all.json" "$T/win.csv" >/dev/null 2>&1; "$P" export estimate "$T/twin-all.json" "$T/twin.csv" >/dev/null 2>&1
python3 -I - "$T/win.csv" "$T/twin.csv" > "$T/csv.txt" <<'PY'
import csv, sys
def rows(path):
    with open(path, newline="") as f:
        r = list(csv.reader(f))
    if not r:
        return [], []
    head = r[0]
    keep = [i for i, h in enumerate(head) if "source" not in h.lower() and "where from" not in h.lower()]
    return [h for i, h in enumerate(head) if i not in keep], [[row[i] for i in keep if i < len(row)] for row in r]
try:
    (gone_a, a), (gone_b, b) = rows(sys.argv[1]), rows(sys.argv[2])
except FileNotFoundError as e:
    print("no file:", e.filename); sys.exit(0)
same = a == b and len(a) > 1
print(("same" if same else "differ"), len(a), "rows and", len(b), "set aside:", ", ".join(gone_a) or "nothing", "differing rows:", sum(1 for x, y in zip(a, b) if x != y) + abs(len(a) - len(b)))
PY
check w5b "$([ "$(said_has "$T/csv.txt" "same ")" = yes ] && echo yes || echo no)" "the estimate's CSV, the window's against the command line's (each line's \"where from\" set aside): $(cat "$T/csv.txt")"
W6="$(cat "$T/said-a-06.txt" 2>/dev/null)"
check w6a "$([ "$(said_has "$T/said-a-06.txt" "priced as \"$LAP\", by its type \"Outside, 6 in\"")" = yes ] && echo yes || echo no)" "a wall drawn at 6 in says: $(grep -F 'priced as' "$T/said-a-06.txt" | tail -1 | cut -c1-150)"
check w6b "$([ -z "$(mapsentence "$M-06e.txt")" ] && echo yes || echo no)" "the Estimate has no unpriced sentence after the wall is drawn"
fi

if wants b; then
echo
echo "== Session b: the cottage with its type priced and a wall set back to new: w7 =="
cp "$T/drawn.json" "$T/b/cottage.json"
WING="$(first "$("$P" wall "$T/b/cottage.json" "$LEVEL" "$OUTSIDE" --points "30,0 40,0" --height "9 ft" "${A[@]}" 2>&1)")"
echo "the wing: $WING"
MARK=(--status Known --source "made-up survey")
"$P" mark "$T/b/cottage.json" "$WING" demolish "${MARK[@]}" >/dev/null 2>&1
"$P" set "$T/b/cottage.json" "Outside, 6 in" priced_as "$LAP" >/dev/null 2>&1
"$P" mark "$T/b/cottage.json" "$WING" new "${MARK[@]}" >/dev/null 2>&1
echo "before: $(grep -F 'nothing is priced on' <<<"$("$P" estimate "$T/b/cottage.json" 2>&1)" | cut -c1-200)"
cat > "$T/steps-b.sh" <<'STEPS'
export MODEL_ORIGIN="20 10"
open_window "$JOB"
sleep 8; park
sheet "Estimate"; sleep 5; park
sheet_at "Priced as"; sleep 5; park
sheet_at "1 wall, Outside, 6 in"; sleep 5; park
shot; keep_map 07                          # 07 the wall that missed the rule: the rule is offered alone
sheet_at "Priced as Exterior wall, 2x6, lap siding"; sleep 6; park
keep_said 08
shot                                       # what taking it up says, in both windows (call 376)
xdotool key F2; drawn_for 3 4
cp "$JOB" "$T/b-after.json"
shot; keep_map 08                          # 08 taken up
close_window
STEPS
session b "$T/b/cottage.json"
M="$T/map-b"
check w7a "$([ "$(inmap "$M-07.txt" "1 wall, Outside, 6 in")" = yes ] && [ "$(inmap "$M-07.txt" "Priced as $LAP")" = yes ] && [ "$(awk -F'\t' '$1=="sheet" && index($2, "Priced as ")==1' "$M-07.txt" | wc -l)" = 1 ] && echo yes || echo no)" "the list has \"1 wall, Outside, 6 in\" and offers the rule alone: $(awk -F'\t' '$1=="sheet" && index($2, "Priced as ")==1 {print $2}' "$M-07.txt" | tr '\n' '|')"
"$P" estimate "$T/b-after.json" > "$T/est-b.txt" 2>&1
check w7b "$([ "$(said_has "$T/said-b-08.txt" "already priced as \"$LAP\"; 1 wall takes it")" = yes ] && [ "$(line_of "$(cat "$T/est-b.txt")" "$WING" "Lap siding")" = "96.53 SF" ] && echo yes || echo no)" "said: $(grep -F 'already priced' "$T/said-b-08.txt" | head -1 | cut -c1-140); the wing's lap siding $(line_of "$(cat "$T/est-b.txt")" "$WING" "Lap siding")"
fi

echo
echo "w8: pricew, moneyw and fixes197w are run by tools/window-run.sh beside this one"
[ "$FAILS" = 0 ] || { echo "$FAILS failed"; exit 1; }
echo "all passed"
