#!/usr/bin/env bash
# Alternates, made and compared in the window (DECISIONS.md calls 156 and 161; the command line's half
# is demos/options.sh and its figures are worked by hand in STATUS.md, "Two layouts side by
# side"). Three jobs are made with the command line in one folder (A, "Addition 12 ft", B,
# "Addition 16 ft", and a third, left empty), and a file that is no job (notes.json) lies beside
# them. A is opened in the window. On the sheet's Alternates tab "Save as alternate" is
# pressed: the title offered is the job's own with "B", Enter saves it, and the window writes
# the copy beside A (no file is copied by this script) and sets it beside A. It is kept again
# under A's own title, so that two alternates have one title and each column is headed by its file's
# name too. Both are removed; "Compare" lists the jobs in the folder by
# their titles (notes.json is not one); Addition 16 ft is picked and compared with A; removed.
# "Open alternate" lists the jobs; the kept copy is picked and opened in this window; with
# a change made and not saved, "Open alternate" says "Save first, then open the alternate." and opens
# nothing; saved, it opens A again. The window's tables are read from what it writes of the
# screen and set against `buildos options` row by row; A's file and the two others never
# change, byte for byte; the kept copy is A's, with its title.
# Run from the repository root:  demos/layoutsw.sh [folder for the pictures]
#
# It drives the real program with a real pointer and keyboard on a virtual display, which
# needs Xvfb, xdotool and a Vulkan driver (Mesa's software one will do). The jobs are made up
# (no real job data). Every step fails the script if the program does not do what it says.
#
# Worked by hand (STATUS.md): the Kitchen is 182.125 SF in A and 244.125 SF in B, +62 SF (B's
# addition is 4 ft deeper: 4 x 15.5); the job cost $5,885.00 and $7,245.00, +$1,360.00 (the
# addition's walls on their outside faces, 41 and 49 LF by 9 ft at $12, since call 511: $5,777.00 and $7,137.00 on their center lines). The
# kept copy is A with another title: every difference in its table is "same".
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/layoutsw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/layoutsw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"; APP="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/layoutsw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up survey")
N=(--status Assumed --source "made-up addition plan")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; head -60 "$1"; exit 1; }; printf '    %s\n' "$2"; }

# A layout (as demos/options.sh makes it): the house, its east wall to demolish, an addition
# $3 ft out from it, two rooms and a room line, the addition's walls priced at $12/SF and the
# Kitchen's floor at $8/SF.
layout() {
  local J="$1" title="$2" x="$3" S WT SOUTH EAST NORTH WEST NEW KITCHEN
  "$P" new "$J" "$title" >/dev/null
  S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
  WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
  read -r SOUTH EAST NORTH WEST <<<"$("$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
  "$P" mark "$J" "$SOUTH" "$NORTH" "$WEST" existing --keep "${K[@]}" >/dev/null
  "$P" mark "$J" "$EAST" demolish "${K[@]}" >/dev/null
  NEW="$("$P" wall "$J" "$S" "$WT" --points "24,0 $x,0 $x,16 24,16" --height "9 ft" "${N[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
  "$P" room-line "$J" "$S" --points "24,0 24,16" "${N[@]}" >/dev/null
  "$P" room "$J" "$S" "Living" --at "6,8" "${K[@]}" >/dev/null
  KITCHEN="$(made "$("$P" room "$J" "$S" "Kitchen" --at "$((x - 6)),8" "${K[@]}")")"
  for w in $NEW; do
    "$P" line "$J" "$w" "Wall, framed and finished" face_area --cost-type material --division 6 >/dev/null
    "$P" set "$J" "$w" unit_cost '$12.00/SF' --line "Wall, framed and finished" --status Known --source "made-up price" >/dev/null
  done
  "$P" line "$J" "$KITCHEN" "Flooring" floor_area --cost-type material --division 9 >/dev/null
  "$P" set "$J" "$KITCHEN" unit_cost '$8.00/SF' --line "Flooring" --status Known --source "made-up price" >/dev/null
}

echo "== Three jobs made from empty with the command line, in one folder =="
mkdir -p "$T/jobs"
layout "$T/jobs/addition-12.json" "Addition 12 ft" 36
layout "$T/jobs/addition-16.json" "Addition 16 ft" 40
"$P" new "$T/jobs/nothing-yet.json" "Nothing drawn yet" >/dev/null
echo '{"notes": "a file that is no job"}' > "$T/jobs/notes.json"
for f in addition-12 addition-16 nothing-yet; do cp "$T/jobs/$f.json" "$T/$f.before"; done
"$P" options "$T/jobs/addition-12.json" "$T/jobs/addition-16.json" | tr -s ' ' | sed 's/^ //' > "$T/cli.txt"
says "$T/cli.txt" "Kitchen ~182.125 SF ~244.125 SF +62 SF"
says "$T/cli.txt" "job cost ~\$5,885.00 ~\$7,245.00 +\$1,360.00"
cp "$T/jobs/addition-12.json" "$T/before.json"

echo
echo "== The session: A open; Save as alternate, twice; remove them; Compare (Addition 16 ft); Open alternate =="
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
open_window "$T/jobs/addition-12.json"
sheet "Alternates"; park
cp "$T/map.txt" "$T/map-tab.txt"
shot                                     # 01 the Alternates tab, nothing compared
sheet "Save as alternate"; sleep 3; park
cp "$T/map.txt" "$T/map-ask.txt"
shot                                     # 02 the title asked for: this job's, and B
xdotool key Return; drawn_for 3 10; park       # Enter saves what is offered
cp "$T/map.txt" "$T/table-kept.txt"
cp "$T/jobs/addition-12-ft-b.json" "$T/b.kept"
shot                                     # 03 the alternate saved and compared
sheet "Save as alternate"; sleep 3
xdotool type --delay 250 "Addition 12 ft"; drawn_for 3 1   # A's own title: two alternates with one title
xdotool key Return; drawn_for 3 10; park
cp "$T/map.txt" "$T/table-alike.txt"
shot                                     # 04 three jobs, two with one title: each column headed by its file as well
sheet "Remove"; sleep 5
sheet "Remove"; sleep 6; park      # both removed
sheet "Compare"; sleep 3; park
cp "$T/map.txt" "$T/map-beside-list.txt"
shot                                     # 05 the jobs in this job's folder, by their titles
sheet "Alternate addition-16"; sleep 6; park
cp "$T/map.txt" "$T/table.txt"
shot                                     # 06 A and Addition 16 ft compared
sheet "Remove"; sleep 6; park
cp "$T/map.txt" "$T/away.txt"
sheet "Open alternate"; sleep 3; park
cp "$T/map.txt" "$T/map-open-list.txt"
shot                                     # 07 the jobs again, to open one in this window
sheet "Alternate addition-12-ft-b"; sleep 14; park
shot                                     # 08 the kept copy is open in this window
on "Sample catalog"; sleep 6              # a change not saved
sheet "Open alternate"; sleep 3; park
cp "$T/map.txt" "$T/map-grey.txt"
sheet "Alternate addition-12"; sleep 5; park
shot                                     # 09 refused: Save first, then open the alternate.; nothing opened; the list grey
cp "$T/map.txt" "$T/map-card.txt"        # where the program says the message card is, at this moment of picture 09 (call 254, point 4)
xdotool key F2; drawn_for 3 4                  # saved: the kept copy, which is the program's own to write
sheet "Alternate addition-12"; sleep 14; park
cp "$T/map.txt" "$T/map-reopened.txt"
shot                                     # 10 A open again
sheet "Estimate"; sleep 3; park          # overhead and profit typed on A's Recap, where they stand (call 318, point 9)
sheet_at "Overhead percent" 4; sleep 2; xdotool type --delay 300 "10"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
sheet_at "Profit percent"; sleep 2; xdotool type --delay 300 "8"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
sheet "Alternates"; sleep 3; park
sheet "Compare"; sleep 3; park
sheet "Alternate addition-16"; sleep 6; park
cp "$T/map.txt" "$T/table-priced.txt"
shot                                     # 11 A with its markup against Addition 16 ft without: a price, and what the other needs
close_window
SESSION
chmod +x "$T/session.sh"
timeout 2400 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
for n in 01 02 03 04 05 06 07 08 09 10 11; do
  [ "$OUT/$n-model.png" -nt "$T/before.json" ] && [ "$OUT/$n-sheet.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n of both windows from this run"; exit 1; }
done
[ -s "$T/table-priced.txt" ] || { echo "FAIL: the session did not run to its end"; exit 1; }
echo "  22 pictures saved to $OUT (model and sheet, after each of 11 steps)"

echo
echo "== What the window said =="
cp "$T/map.txt.said" "$T/said.txt"
says "$T/said.txt" "Save as: type a title, then Enter."
says "$T/said.txt" "Saved alternate Addition 12 ft B. Compared on Alternates."
says "$T/said.txt" "Saved alternate Addition 12 ft. Compared on Alternates."
says "$T/said.txt" "Comparing Addition 16 ft. Neither file changed."
says "$T/said.txt" "Addition 16 ft: no longer compared. Not deleted."
says "$T/said.txt" "Opened Addition 12 ft B."
says "$T/said.txt" "Save first, then open the alternate."
says "$T/said.txt" "Opened Addition 12 ft."
if grep -qiE 'tmp|\.json|beside::|Entry|layout_name' "$T/said.txt"; then echo "FAIL: the window said a file's ending or a program word"; grep -iE 'tmp|\.json|Entry' "$T/said.txt"; exit 1; fi

echo
echo "== The copy the window kept (no file was copied by this script): A with another title =="
[ -s "$T/b.kept" ] || { echo "FAIL: no copy was kept beside A"; ls "$T/jobs"; exit 1; }
"$P" check "$T/b.kept"
ls "$T/jobs" | tr '\n' ' '; echo
[ -s "$T/jobs/addition-12-ft.json" ] || { echo "FAIL: the second copy, kept under A's own title, is not beside A"; exit 1; }
python3 -I - "$T/addition-12.before" "$T/b.kept" <<'PY'
import sys
a, b = open(sys.argv[1]).read(), open(sys.argv[2]).read()
# The title is the one thing that differs: it is in the job's own record, once.
na, nb = a.count("Addition 12 ft"), b.count("Addition 12 ft B")
print("    A names its title %d times, the copy names its own %d times" % (na, nb))
if na < 1 or na != nb:
    sys.exit("FAIL: the copy does not name its title where A does")
if a.replace("Addition 12 ft", "Addition 12 ft B") != b:
    sys.exit("FAIL: the copy differs from A in more than its title")
print("    the copy is A word for word but for its title")
PY
cp "$T/jobs/addition-12-ft-b.json" "$T/b.after"
"$P" options "$T/jobs/addition-12.json" "$T/b.kept" > "$T/cli-kept.txt" 2>&1 || true
"$P" options "$T/jobs/addition-12.json" "$T/jobs/addition-12-ft-b.json" "$T/jobs/addition-12-ft.json" | sed 's/^/    /' > "$T/cli-alike.txt"

echo
echo "== The lists the window showed, from what it writes of the screen =="
python3 -I - "$T" <<'PY'
import sys
t = sys.argv[1]
def names(f):
    out = []
    for line in open(f):
        p = line.rstrip("\n").split("\t")
        if len(p) >= 4 and p[0] == "sheet" and p[1].startswith("Alternate "):
            out.append(p[1][len("Alternate "):])
    return sorted(out)
beside, opening = names(t + "/map-beside-list.txt"), names(t + "/map-open-list.txt")
print("    Compare lists:        %s" % beside)
print("    Open alternate lists: %s" % opening)
if "notes" in beside or "notes" in opening:
    sys.exit("FAIL: notes.json is no job and is in a list")
if beside != ["addition-12-ft", "addition-12-ft-b", "addition-16", "nothing-yet"] and beside != ["addition-12-ft", "addition-12-ft-b", "addition-16", "nothing-yet"]:
    sys.exit("FAIL: the list is not the jobs in the folder but this one")
if opening != beside:
    sys.exit("FAIL: Open alternate does not list the same jobs")
print("    only files that are jobs, and not the one open")
PY

echo
echo "== The tables the sheet showed, read from the screen, against what \`buildos options\` gives =="
python3 -I - "$T" <<'PY'
import sys, subprocess
t = sys.argv[1]
def rows(path):
    out = []
    for line in open(path):
        parts = line.rstrip("\n").split("\t")
        if len(parts) >= 4 and parts[0] == "sheet" and parts[1].startswith("Alternates row | "):
            out.append(" ".join(parts[1][len("Alternates row | "):].replace(" | ", " ").split()))
    return out
# The same rows from the top of the table down (the map lists a window's controls by name; a row's place is its last figure).
def rows_down(path):
    out = []
    for line in open(path):
        parts = line.rstrip("\n").split("\t")
        if len(parts) >= 4 and parts[0] == "sheet" and parts[1].startswith("Alternates row | "):
            out.append((float(parts[3]), " ".join(parts[1][len("Alternates row | "):].replace(" | ", " ").split())))
    return [r for _, r in sorted(out)]
def heading(path):
    for line in open(path):
        parts = line.rstrip("\n").split("\t")
        if len(parts) >= 4 and parts[0] == "sheet" and parts[1].startswith("Alternates heading | "):
            return parts[1][len("Alternates heading | "):]
def cli_rows(text):
    return [" ".join(l.split()) for l in text.splitlines() if l.strip() and not l.startswith("flags:") and " less " not in l]
# 1. A and its kept copy: every row the same, and the row that says what the job cost leaves out.
kept = rows(t + "/table-kept.txt")
print("    the kept copy's heading: " + heading(t + "/table-kept.txt"))
if heading(t + "/table-kept.txt") != "Addition 12 ft | Addition 12 ft B | Addition 12 ft B less Addition 12 ft":
    sys.exit("FAIL: the heading is not the two titles and the last less the first")
# Each one's price (call 318): neither job has overhead or profit entered, and the row says so.
price = [r for r in kept if r.startswith("price ")]
if price != ["price needs overhead and profit needs overhead and profit not worked"]:
    sys.exit("FAIL: the table's price row reads: %s" % price)
print("    " + price[0])
# What the job cost and the price leave out is counted in the row right under the price (call 318, point 8).
left = "left out of job cost and price none none same"
down = rows_down(t + "/table-kept.txt")
if left not in down or down.index(left) != down.index(price[0]) + 1 or down.index(price[0]) != down.index("job cost ~$5,885.00 ~$5,885.00 same") + 1:
    sys.exit("FAIL: from the top down the cost rows are not job cost, price, '%s': %s" % (left, down))
print("    " + left)
if any(not (r.endswith("same") or r.endswith("none none same") or r.endswith("not worked")) for r in kept):
    sys.exit("FAIL: the copy is A with another title: every row reads same\n  " + "\n  ".join(kept))
cli = cli_rows(open(t + "/cli-kept.txt").read())
if [c for c in cli if c not in kept] or [k for k in kept if k not in cli]:
    sys.exit("FAIL: the sheet and the command line differ\n  only on the command line: %s\n  only on the sheet: %s" % ([c for c in cli if c not in kept], [k for k in kept if k not in cli]))
print("    all %d rows are the command line's rows, word for word" % len(kept))
# 2. Two alternates with one title: each column headed by its title and its file's name.
head = heading(t + "/table-alike.txt")
print("    three jobs: " + head)
want = "Addition 12 ft (addition-12) | Addition 12 ft B (addition-12-ft-b) | Addition 12 ft (addition-12-ft) | Addition 12 ft (addition-12-ft) less Addition 12 ft (addition-12)"
if head != want:
    sys.exit("FAIL: the heading under like titles is not each title and its file's name: wanted\n  " + want)
print("    where two jobs have one title, each column carries its file's name")
# 3. A and Addition 16 ft: the figures worked by hand, and the command line's rows.
shown, away = rows(t + "/table.txt"), rows(t + "/away.txt")
head = heading(t + "/table.txt")
print("    the sheet's heading: " + head)
if head != "Addition 12 ft | Addition 16 ft | Addition 16 ft less Addition 12 ft":
    sys.exit("FAIL: the heading is not the two titles and the last less the first")
for want in ("Kitchen ~182.125 SF ~244.125 SF +62 SF", "all rooms ~550.25 SF ~612.25 SF +62 SF", "job cost ~$5,885.00 ~$7,245.00 +$1,360.00", "6 Wood and Plastics ~$4,428.00 ~$5,292.00 +$864.00", "9 Finishes ~$1,457.00 ~$1,953.00 +$496.00"):
    if want not in shown:
        sys.exit("FAIL: the sheet has no row reading: %s\n  it has: %s" % (want, "\n  ".join(shown)))
    print("    " + want)
cli = cli_rows(open(t + "/cli.txt").read())
missing = [c for c in cli if c not in shown]
extra = [s for s in shown if s not in cli]
if missing or extra:
    sys.exit("FAIL: the sheet and the command line differ\n  only on the command line: %s\n  only on the sheet: %s" % (missing, extra))
print("    all %d rows are the command line's rows, word for word" % len(shown))
if away:
    sys.exit("FAIL: after Remove the table is still on the sheet: %s" % away)
print("    after Remove: no row of the table is on the sheet")
# 4. Overhead 10 and profit 8 typed on A's Estimate tab, A compared with Addition 16 ft, which has neither (call 318, point 9).
# By hand: 5,885.00 + 588.50 = 6,473.50; profit 517.88; price 6,991.38, so ~$6,991.38. No other row moves.
priced = rows(t + "/table-priced.txt")
for want in ("job cost ~$5,885.00 ~$7,245.00 +$1,360.00", "price ~$6,991.38 needs overhead and profit not worked", "left out of job cost and price none none same"):
    if want not in priced:
        sys.exit("FAIL: with A's markup entered the sheet has no row reading: %s\n  it has: %s" % (want, "\n  ".join(priced)))
    print("    " + want)
down = rows_down(t + "/table-priced.txt")
at = down.index("job cost ~$5,885.00 ~$7,245.00 +$1,360.00")
if down[at:at + 3] != ["job cost ~$5,885.00 ~$7,245.00 +$1,360.00", "price ~$6,991.38 needs overhead and profit not worked", "left out of job cost and price none none same"]:
    sys.exit("FAIL: from the top down the cost rows are not job cost, price, and what both leave out: %s" % down[at:at + 3])
print("    from the top down: job cost, price, what both leave out")
moved = [r for r in priced if not r.startswith("price ") and r not in shown] + [r for r in shown if not r.startswith("price ") and r not in priced]
if moved:
    sys.exit("FAIL: a row other than the price moved when overhead and profit were typed: %s" % moved)
print("    every other row is as it was before the markup was typed")
PY

echo
echo "== The list with changes not saved is grey; a job is named by its title, its file's name only where two titles are alike (call 169) =="
# The sheet window is 880 pixels wide at the right of the screen (the map's places are the
# screen's). The row of "Addition 16 ft" (its title alone) and of "Addition 12 ft" (two jobs have it)
# are read from picture 09, with changes not saved, and the first from picture 07, with none.
# Measured on a run of these steps: the title's darkest pixel is luminance 25 in 07 and 133 in 09; the
# stem's place (130 to 260 pixels across) has 0 pixels under 200 for Addition 16 ft and 121 for the
# two Addition 12 ft rows. Run on the picture from before this change (demos/captured/layoutsw/09-sheet.png
# at the commit before it: the title in full ink, a stem and the word job on every row) the first check
# fails (darkest 25, wanted over 100) and the second fails (161 pixels where 0 are wanted).
python3 -I - "$OUT" "$T/map-grey.txt" "$T/map-open-list.txt" <<'PY'
import sys
from PIL import Image
out, mapfile, mapfile7 = sys.argv[1], sys.argv[2], sys.argv[3]
def row_y(name, mapfile=mapfile):
    for line in open(mapfile):
        p = line.rstrip("\n").split("\t")
        if len(p) >= 4 and p[0] == "sheet" and p[1] == name:
            return int(float(p[3]))
sixteen, twelve, sixteen7 = row_y("Alternate addition-16"), row_y("Alternate addition-12"), row_y("Alternate addition-16", mapfile7)
if sixteen is None or twelve is None or sixteen7 is None:
    sys.exit("FAIL: the rows are not on the map")
def darkest(name, y):
    im = Image.open("%s/%s-sheet.png" % (out, name)).convert("L")
    return min(im.getpixel((x, yy)) for x in range(40, 128) for yy in range(y - 8, y + 9))
def stem_ink(name, y):
    im = Image.open("%s/%s-sheet.png" % (out, name)).convert("L")
    return sum(1 for x in range(130, 260) for yy in range(y - 8, y + 9) if im.getpixel((x, yy)) < 200)
print("    the title's darkest pixel: no changes (07) %d, changes not saved (09) %d" % (darkest("07", sixteen7), darkest("09", sixteen)))
print("    a stem beside the title: Addition 16 ft %d pixels, Addition 12 ft %d pixels" % (stem_ink("09", sixteen), stem_ink("09", twelve)))
# Grey is told against the same title when it can be opened, not against a fixed number: call
# 178 (item 8: nothing fainter than can be read) darkened the faintest ink, and the grey title's
# darkest pixel went from 133 to 100. It must still be lighter than the open title by 60 or more
# (25 against 100 now; 25 against 25 where the list is not grey, which fails).
ok = darkest("07", sixteen7) < 90 and darkest("09", sixteen) >= darkest("07", sixteen7) + 60 and stem_ink("09", sixteen) == 0 and stem_ink("09", twelve) > 10
print("    grey when nothing can be opened, a file's name only beside a title that is not alone: %s" % ("as wanted" if ok else "FAIL"))
sys.exit(0 if ok else 1)
PY

echo
echo "== The words (demos/vocab4bw.md): b1, b2, b6, b8 and b12, from what the window writes of the screen =="
python3 -I - "$T" <<'PY'
import glob, re, sys
t = sys.argv[1]
def sheet_texts(path):
    return [" ".join(l.rstrip("\n").split("\t")[2].split()) for l in open(path) if l.startswith("text\tsheet\t")]
def sheet_names(path):
    return [re.sub(r" #\d+$", "", l.split("\t")[1]) for l in open(path) if l.startswith("sheet\t")]
bad = []
def line(name, what, ok, seen):
    print("LINE %s %s: %s: %s" % (name, "PASS" if ok else "FAIL", what, seen))
    if not ok: bad.append(name)
tab = sheet_texts(t + "/map-tab.txt"); names = sheet_names(t + "/map-tab.txt")
line("b1", "the tab and the card's title read Alternates, with nothing written under it", tab.count("Alternates") == 2 and not any(w.startswith("Try a job") for w in tab) and "Alternates" in names, [w for w in tab if "lternate" in w or w.startswith("Try")])
line("b2", "the three buttons read Save as alternate, Compare, Open alternate", all(n in names for n in ("Save as alternate", "Compare", "Open alternate")), [n for n in names if n in ("Save as alternate", "Compare", "Open alternate")])
kept = sheet_texts(t + "/table-kept.txt")
# Contract 473L (call 473, point 2): the key carries the model window's two marks with their words, not the signs "~" and "?".
key = "(no mark) Known"
line("b8", "the table's title reads Compare alternates, its count this job and 1 alternate, the key stands alone", "Compare alternates" in kept and "this job and 1 alternate" in kept and key in kept and "Assumed" in kept and "Unknown" in kept and not any(w.startswith(("~", "?", "Flags")) for w in kept), [w for w in kept if "lternates" in w or "Assumed" in w or w.startswith("Flags")])
alike = sheet_texts(t + "/table-alike.txt")
most = "This job and 2 alternates is the most. Remove one first."
line("p1", "three jobs side by side: what a price waits on is said in a cell's words, needs markup, in each cell (call 318)", alike.count("needs markup") == 3 and "needs overhead and profit" not in alike, [w for w in alike if w.startswith("needs")] or "no such words")
line("p2", "two jobs side by side: the same words", kept.count("needs markup") == 2 and "needs overhead and profit" not in kept, [w for w in kept if w.startswith("needs")] or "no such words")
def cut(path):
    return [" ".join(l.rstrip("\n").split("\t")[2].split()) for l in open(path) if l.startswith("cut\tsheet\t")]
cuts = {f: cut(t + "/" + f) for f in ("table-kept.txt", "table-alike.txt", "table.txt", "table-priced.txt")}
priced = sheet_texts(t + "/table-priced.txt")
line("p4", "with overhead 10 and profit 8 typed on this job: its price is a figure, ~$6,991.38, once; the other job's cell reads needs markup; no $0.00", priced.count("$6,991.38") == 1 and priced.count("needs markup") == 1 and "$0.00" not in " ".join(priced), [w for w in priced if w.startswith("needs") or w == "$6,991.38" or "$0.00" in w] or "no such words")
line("p3", "no word or figure of the estimate window is cut at the side of its cell, with one alternate, with two, with another job, and with a price in the row", not any(cuts.values()), {f: c for f, c in cuts.items() if c} or "none cut")
line("b6", "with two compared the card reads: " + most, most in alike and "this job and 2 alternates" in alike and not any("compared, the most" in w for w in alike), [w for w in alike if "the most" in w] or "no such line")
# Contract 473L, point 5: with things that have no line (the model window's "N drawn, no line"), no cell of the row says None left out.
left_row = [w for w in kept if re.fullmatch(r"\d+ drawn, no line", w)]
line("p5", "where no line is left out and things have no line at all, the left-out cells say so in the top bar's words, one for each job", len(left_row) >= 2, left_row or "no such words")
old = re.compile(r"layout|set beside|take it away|lets go", re.I)
found = []
for f in sorted(glob.glob(t + "/map*.txt") + glob.glob(t + "/table*.txt") + [t + "/away.txt", t + "/said.txt"]):
    try: lines = open(f).read().splitlines()
    except OSError: continue
    for l in lines:
        if f.endswith("said.txt") or l.split("\t")[0] in ("text", "sheet", "type", "way", "ways"):
            if old.search(l): found.append("%s: %s" % (f.rsplit("/", 1)[-1], l[:100]))
line("b12", "none of layout, Layouts, set beside, Take it away or lets go on either map or in what was said", not found, found[:4] or "none")
if bad: sys.exit("FAIL: " + ", ".join(bad))
PY

echo
echo "== No file was written over: A and the two others are byte for byte as they were =="
for f in addition-12 addition-16 nothing-yet; do cmp "$T/jobs/$f.json" "$T/$f.before"; done
echo "    addition-12.json, addition-16.json and nothing-yet.json are unchanged (the kept copy was written by the window, and saved again with the starter items: its own to change)"
echo
echo
echo "== A thing to do first is blue (call 178) =="
CARD_BOX="$(awk -F'\t' '$1=="message" {printf "%d,%d,%d,%d", $3 - 8, $4 - 8, $3 + $5 + 8, $4 + $6 + 8; exit}' "$T/map-card.txt")"
[ -n "$CARD_BOX" ] || { echo "FAIL: the map has no message card at picture 09"; exit 1; }
CARD_BOX="${CARD_BOX_OFF:-$CARD_BOX}" python3 -W ignore -I "$PWD/demos/cardcolour.py" "$OUT/09-model.png" blue
echo "  PASS: in the window, the Alternates tab saved A as an alternate under a title it offered (a copy of A with that title, written beside it by the window and set beside A), and again under A's own title (each column headed by its file's name too); Set beside another layout listed the jobs in the folder by their titles and not notes.json, and set Addition 16 ft beside A: Kitchen 182.125 SF and 244.125 SF (+62 SF), job cost \$5,885.00 and \$7,245.00 (+\$1,360.00), the row 'left out of the job cost' there, every row the command line's; Open another layout opened the kept copy in the window, said Save this job first, then open the other layout. with a change not saved and opened A when saved; no job file but the copies changed"
