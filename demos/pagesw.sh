#!/usr/bin/env bash
# A plan set's sheets picked by sight, and the recovery card's words (contract 464W, piece W2; the figures are worked in
# demos/pagesw.md). The set is drawn here, five made-up sheets; the jobs are made up.
# Run from the repository root:  tools/window-run.sh pagesw
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/pagesw.sh needs $tool, which is not installed"; exit 2; }
done
python3 -c "import PIL" 2>/dev/null || { echo "demos/pagesw.sh needs python's PIL, to read the pictures"; exit 2; }
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/pagesw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/pagesw}"; mkdir -p "$OUT/a" "$OUT/b" "$OUT/c"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
mkdir -p "$T/job"
touch "$T/started"

echo "== Five made-up sheets, drawn here =="
python3 - "$T/job/made-up-set.pdf" <<'PY'
import sys
wide, tall = (2592, 1728), (1728, 2592)
sheets = [
    (wide, "0.85 0.1 0.1", [("MADE-UP HOUSE", 1900, 200, 48), ("FIRST FLOOR PLAN", 1900, 100, 36), ("KITCHEN", 1200, 1000, 18)]),
    (wide, "0.1 0.2 0.85", [("NORTH ELEVATION", 300, 820, 30), ("SOUTH ELEVATION", 300, 60, 30), ("ELEVATIONS", 2000, 100, 27)]),
    (wide, "0.05 0.6 0.15", [("SEE ROOF PLAN", 1200, 1000, 30), ("FOUNDATION PLAN   SCALE: 1/4\" = 1'-0\"", 1500, 100, 36)]),
    (tall, "0.7 0.1 0.7", []),
    (wide, "0.0 0.6 0.65", [("MADE-UP HOUSE", 1900, 200, 48), ("PLAN NO. 12", 1900, 100, 36)]),
]
objs = ["<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [%s] /Count %d >>" % (" ".join(f"{4 + 2 * i} 0 R" for i in range(len(sheets))), len(sheets)),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
for i, ((w, h), color, words) in enumerate(sheets):
    ink = f"6 w 60 60 {w - 120} {h - 120} re S 4 w 900 300 700 500 re S {color} rg 300 {h - 800} 500 500 re f 0 g\n"
    ink += "".join(f"BT /F1 {size} Tf {x} {y} Td ({said}) Tj ET\n" for said, x, y, size in words)
    objs.append(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] /Resources << /Font << /F1 3 0 R >> >> /Contents {5 + 2 * i} 0 R >>")
    objs.append(f"<< /Length {len(ink)} >>\nstream\n{ink}endstream")
pdf, at = b"%PDF-1.4\n", []
for i, body in enumerate(objs):
    at.append(len(pdf)); pdf += f"{i + 1} 0 obj\n{body}\nendobj\n".encode()
xref = len(pdf)
pdf += f"xref\n0 {len(objs) + 1}\n0000000000 65535 f \n".encode() + b"".join(f"{o:010} 00000 n \n".encode() for o in at)
pdf += f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()
open(sys.argv[1], "wb").write(pdf)
PY

echo "== A job as it was last saved, and work after it that was not: by the command line =="
K=(--status Known --source "made-up survey")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
S="$T/saved.json"; C="$T/copy.json"
"$P" new "$S" "Work kept (not a real job)" >/dev/null
L="$(made "$("$P" level "$S" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
cp "$S" "$C"
WT="$(made "$("$P" type "$C" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
W="$("$P" wall "$C" "$L" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | head -1)"
DT="$(made "$("$P" type "$C" door "door 3 ft" --width "3 ft" --height "7 ft" "${K[@]}")")"
"$P" door "$C" "$W" "$DT" --offset "6 ft" --sill "0 ft" "${K[@]}" >/dev/null
[ "$("$P" check "$C" >/dev/null; grep -oE '"(wall|door)-[0-9]+"' "$C" | sort -u | wc -l)" = 5 ] || { echo "FAIL: the copy is not four walls and a door"; exit 1; }
for n in b c; do
  mkdir -p "$T/$n"; cp "$S" "$T/$n/house.json"; touch -d '1 hour ago' "$T/$n/house.json"
done

session() {   # $1 its name; its steps on standard input
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  { cat <<HEAD
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" BUILDOS_SETTINGS="$T/settings-$1.txt"
. "$PWD/demos/window.sh"
HEAD
    cat; echo close_window; } > "$T/session-$1.sh"
  chmod +x "$T/session-$1.sh"
  LOG="$T/app-$1.log" timeout 900 xvfb-run -a -s "-screen 0 2560x1440x24" "$T/session-$1.sh" || true
  if [ -s "$T/missing.txt" ]; then echo "FAIL: session $1 stopped"; cat "$T/missing.txt"; exit 1; fi
  if grep -q "panicked" "$T/app-$1.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app-$1.log" | head; exit 1; fi
}

echo "== a: a new job; a level; Drawing; the set clicked; page 3 clicked; save =="
session a <<STEPS
open_window "$T/job/new-house.json"
sleep 4; park
on "Add level"; sleep 2; typed "Ground, 0 ft, 9 ft"
on "Drawing"; sleep 3
on "File made-up-set.pdf"; sleep 2
for i in \$(seq 1 60); do grep -q "reading" "\$BUILDOS_MAP" || break; sleep 2; done
drawn_for 4 6; park; cp "\$BUILDOS_MAP" "$T/m-list.txt"
shot                                    # a/01 the five sheets, each with its picture and its title
on "Page 3"; sleep 12; park
shot                                    # a/02 page 3 laid under the level
xdotool key F2; drawn_for 3 3
STEPS

echo "== b: opened with work beside it; taken; saved =="
cp "$C" "$T/b/house.json.recovery"; touch -d '12 minutes ago' "$T/b/house.json.recovery"
session b <<STEPS
open_window "$T/b/house.json"; park; cp "\$BUILDOS_MAP" "$T/m-card.txt"
shot                                    # b/01 the card
on "Take the recovered work"; sleep 4; park
shot                                    # b/02 the job is the work
xdotool key F2; drawn_for 3 4
STEPS

echo "== c: the same, left; saved =="
cp "$C" "$T/c/house.json.recovery"; touch -d '12 minutes ago' "$T/c/house.json.recovery"
session c <<STEPS
open_window "$T/c/house.json"; park
on "Leave it"; sleep 4; park
shot                                    # c/01 the job as it was saved
xdotool key F2; drawn_for 3 4
STEPS

echo
echo "== What was on the screen, and what was saved =="
python3 - "$T" "$OUT" <<'PY'
import json, sys
from PIL import Image
T, OUT = sys.argv[1:3]
bad = 0
def ok(good, said):
    global bad
    print(("    " if good else "    FAIL: ") + said); bad += not good
def lettering(path):   # the words on the model window: the middle of each, how tall, and what it says
    out = []
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        if f[0] == "type" and len(f) >= 9:
            x, y, w, h = map(float, f[4:8]); out.append((x + w / 2, y + h / 2, h, f[8]))
    return out
def places(path):
    return {f[1]: (float(f[2]), float(f[3])) for f in (l.rstrip("\n").split("\t") for l in open(path)) if f[0] == "model" and len(f) >= 4}

rows, words = places(f"{T}/m-list.txt"), lettering(f"{T}/m-list.txt")
want = ["FIRST FLOOR PLAN", "ELEVATIONS", "FOUNDATION PLAN", "no title read", "no title read"]
colors = [lambda r, g, b: r > 130 and g < 90 and b < 90, lambda r, g, b: b > 130 and r < 90 and g < 110, lambda r, g, b: g > 100 and r < 90 and b < 100,
          lambda r, g, b: r > 110 and b > 110 and g < 90, lambda r, g, b: g > 100 and b > 100 and r < 90]
least = [131, 131, 131, 67, 131]
shot = Image.open(f"{OUT}/a/01-model.png").convert("RGB")
for n, title in enumerate(want, 1):
    at = rows.get(f"Page {n}")
    if not at: ok(False, f"Page {n} is not in the list"); continue
    beside = [w for x, y, h, w in words if abs(y - at[1]) < 26 and w != f"Page {n}" and abs(x - at[0]) < 170]
    ok(beside == [title], f"Page {n}: {beside}, by hand {title!r}")
    x0, y0 = int(at[0]) - 170, int(at[1]) - 31
    dots = sum(colors[n - 1](*shot.getpixel((x, y))) for x in range(max(x0, 0), int(at[0]) + 170) for y in range(max(y0, 0), min(y0 + 62, shot.height)))
    ok(dots >= least[n - 1], f"Page {n}: {dots} dots of its own color in its row, {least[n - 1]} at the least")
data = json.load(open(f"{T}/job/new-house.json"))["data"]
drawings = [a for e in data for k, a in e.get("attributes", {}).items() if k == "pl::drawing"]
ok(len(drawings) == 1 and drawings[0]["page"] == 3 and drawings[0]["file"]["value"] == "made-up-set.pdf", "saved: one drawing, page 3 of the set")

card = lettering(f"{T}/m-card.txt")
line = [(h, w) for x, y, h, w in card if w.startswith("Not saved, ")]
ok([w for h, w in line] == ["Not saved, 12 minutes ago: 1 level, 4 walls, 1 door."], f"the card: {[w for h, w in line]}")
ok(bool(line) and line[0][0] < 24, f"on one line: {line and line[0][0]} tall")
said = [w for *_, w in card]
for answer, does in (("Take the recovered work", "replaces this job"), ("Leave it", "keeps this job as saved")):
    ok(answer in places(f"{T}/m-card.txt") and does in said, f"{answer}: {does}")
read = lambda p: open(f"{T}/{p}", "rb").read()
ok(read("b/house.json") == read("copy.json"), "taken and saved: the job is the copy, byte for byte")
ok(read("c/house.json") == read("saved.json"), "left and saved: the job is as it was saved, byte for byte")
sys.exit(1 if bad else 0)
PY
for f in a/01 a/02 b/01 b/02 c/01; do
  [ "$OUT/$f-model.png" -nt "$T/started" ] || { echo "FAIL: no picture $f from this run"; exit 1; }
done
echo "  PASS: each sheet of the set shows its picture and the title read from it, or that none was; the card says what the copy holds and when, and what each answer does"
