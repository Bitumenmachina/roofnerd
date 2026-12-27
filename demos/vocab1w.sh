#!/usr/bin/env bash
# The job's menu in the trade's words (call 299, piece V1; demos/vocab1w.md, which is the standard).
# Three sessions: w (2560 by 1440, the window 1600 by 960, a new job: the job's menu, the size of the text, Import, Export, Activity log,
# Shortcuts and Getting started), h (the same screen, the made-up whole house: Layers and View) and s (720 by 520, a new job: the job's menu).
# The map is kept at each step. Every line of the check is printed (LINE v1 PASS ...); the script fails at its end if any line is red, so that
# the red proof on the programs of before reads line by line.
# Run from the root through tools/window-run.sh:  [BUILDOS_BIN=<folder>] demos/vocab1w.sh [pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/vocab1}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
H="$T/house.json"; "$P" sixteen "$H" >/dev/null

# What every session has beside the kit (as demos/lettersw.sh and demos/cardw.sh have it).
cat > "$T/kit.sh" <<'KIT'
win() { xdotool search --name 'BuildOS: model' | head -1; }
row() { grep $'^lettering\t' "$BUILDOS_MAP" 2>/dev/null | head -1 | cut -f2- | tr '\t' ' '; }
lines() { if [ -f "$BUILDOS_MAP.said" ]; then wc -l < "$BUILDOS_MAP.said"; else echo 0; fi; }
last_said() { tail -1 "$BUILDOS_MAP.said" 2>/dev/null || true; }
window_size() { awk -F'\t' '$1=="window" && $2=="model" {print $5, $6}' "$BUILDOS_MAP"; }
keep_map() { sleep 2; cp "$BUILDOS_MAP" "$OUT/m-$1.txt"; }
# Until the map's row reads the step shown wanted (a step is a redraw of everything, and slow).
wait_row() { local n=0; while [ "$n" -lt 60 ] && [ "$(row | cut -d' ' -f1)" != "$1" ]; do sleep 3; n=$((n + 1)); done; drawn_for 4 6; }
# Until something more has been said than the count given.
wait_said() { local n=0; while [ "$n" -lt 30 ] && [ "$(lines)" -le "$1" ]; do sleep 2; n=$((n + 1)); done; drawn_for 4 6; }
press() { xdotool windowraise "$(win)"; drawn_for 2 1; on "$1"; }
# A sheet put away with Escape, and waited on until its name is gone from the map (at most three presses).
shut() { local n=0; while [ -n "$(where model "$1")" ] && [ "$n" -lt 3 ]; do esc; n=$((n + 1)); done; park; }
# A sheet opened from its row of the job's menu, the map kept and a picture taken, then put away.
sheet_of() {   # $1 the row, $2 the sheet's name on the map, $3 the map's name here
  press "$1"; drawn_for 4 4; park; drawn_for 2 2
  keep_map "$3"; shot
  shut "$2"
}
KIT

# Session w: a new job, 1600 by 960, the text at its first size.
cat > "$T/steps-w.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-w.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$T/vocab.json"
park
echo "W WINDOW: $(window_size)"
echo "W ROW: $(row)"
echo "W SAID AT START: $(lines)"
# 01 the job's menu.
press "Job menu"; drawn_for 4 4; park; drawn_for 2 2
keep_map menu; shot
# The size of the text: Larger, Smaller, Smaller again.
b="$(lines)"; press "Larger text"; wait_said "$b"; wait_row 1; park
keep_map larger; echo "W LARGER SAID: $(last_said)"
b="$(lines)"; press "Smaller text"; wait_said "$b"; wait_row 0; park
keep_map smaller; echo "W SMALLER SAID: $(last_said)"
b="$(lines)"; press "Smaller text"; wait_said "$b"; park
keep_map smallest; echo "W SMALLEST SAID: $(last_said)"
shut "Job menu sheet"
# 02 Import, 03 Export, 04 Activity log, 05 Keyboard shortcuts.
sheet_of "Import" "Import sheet" import
sheet_of "Export" "Export sheet" export
# Each head opened, for the rows under it (call 498): one is open at a time.
for h in Estimate Model Field Bids Database; do press "Import: $h"; drawn_for 4 3; park; keep_map "import-$h"; done; shut "Import sheet"
for h in Estimate Reports Model Field Bids Database; do press "Export: $h"; drawn_for 4 3; park; keep_map "export-$h"; done; shut "Export sheet"
sheet_of "Activity log" "Activity log sheet" log
sheet_of "Shortcuts" "Shortcuts sheet" keys
# 06 Getting started, from its row of the job's menu (the next-step line above the menu has the same name and stands first on the map).
press "Job menu"; drawn_for 4 4; park
if [ -n "$(where model 'Getting started #2')" ]; then press "Getting started #2"; else press "Getting started"; fi
drawn_for 4 4; park; drawn_for 2 2
keep_map steps; shot
shut "Getting started sheet"
# Drawing, clicked: the list's heading and the line said (call 306, J2).
b="$(lines)"; press "Drawing"; wait_said "$b"; park; drawn_for 2 2
keep_map drawing; echo "W DRAWING SAID: $(last_said)"; shot
esc; park; drawn_for 2 2
close_window
STEPS

# Session h: the made-up whole house, 1600 by 960: Activity log as the job opens, Layers (Pin, Pinned) and View (Sun, Tilt on zoom).
cat > "$T/steps-h.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-h.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park
echo "H WINDOW: $(window_size)"
echo "H SAID AT START: $(lines)"
echo "H FIRST SAID: $(head -1 "$BUILDOS_MAP.said" 2>/dev/null || true)"
# Activity log on a job just opened: it holds the one line said at opening ("No activity." is held by the window crate's test
# clusters::activity_log::an_empty_log_reads_no_activity: no person reaches a log with nothing in it).
press "Activity log"; drawn_for 4 4; park; drawn_for 2 2
keep_map log0
shut "Activity log sheet"
press "Layers"; drawn_for 4 4; park; drawn_for 2 2
keep_map layers
press "Pin"; drawn_for 4 4; park; drawn_for 2 2
keep_map pinned; shot
press "View"; drawn_for 4 4; park; drawn_for 2 2
keep_map view
b="$(lines)"; press "Tilt on zoom"; wait_said "$b"; park
echo "H TILT 1: $(last_said)"
b="$(lines)"; press "Tilt on zoom"; wait_said "$b"; park
echo "H TILT 2: $(last_said)"
close_window
STEPS

# Session s: a new job at 720 by 520: the job's menu.
cat > "$T/steps-s.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-s.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$T/small.json"
park
echo "S WINDOW: $(window_size)"
press "Job menu"; drawn_for 4 4; park; drawn_for 2 2
keep_map small; shot
close_window
STEPS

session_at() {   # $1 name, $2 screen WxH; the steps are in $T/steps-$1.sh
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="$H"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png "\$OUT"/m-*.txt "\$OUT"/said.txt
. "$PWD/demos/window.sh"
. "$T/kit.sh"
bash -n "$T/steps-$1.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps-$1.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 1800 xvfb-run -a -s "-screen 0 ${2}x24" "$T/session-$1.sh" || true
  cp "$T/map.txt.said" "$OUT/$1/said.txt" 2>/dev/null || true
  [ ! -s "$T/missing.txt" ] || { echo "MISSING ($1):"; head -8 "$T/missing.txt"; }
  if grep -q "panicked" "$T/app.log" 2>/dev/null; then echo "PANIC ($1):"; grep -A3 panicked "$T/app.log" | head; fi
  [ -e "$T/end-$1" ] && echo "END: session $1 reached its end" || echo "END: session $1 did not reach its end"
}

echo "---- session w (2560 by 1440, the window 1600 by 960, a new job)"; session_at w 2560x1440 | tee "$T/w.log"
echo "---- session h (2560 by 1440, the made-up whole house)"; session_at h 2560x1440 | tee "$T/h.log"
echo "---- session s (720 by 520, a new job)"; session_at s 720x520 | tee "$T/s.log"
cat "$T/w.log" "$T/h.log" "$T/s.log" > "$OUT/sessions.log"

# What is asserted, line by line of demos/vocab1w.md (the lines above are the evidence).
python3 -I - "$OUT" <<'PY'
import os, re, sys
out = sys.argv[1]
log = open(os.path.join(out, "sessions.log")).read().splitlines()
def got(key):
    for l in log:
        if l.startswith(key + ": "): return l[len(key) + 2:].strip()
    return None
def load(path):
    m = {"rect": {}, "types": [], "names": [], "ways": [], "aways": [], "keyof": {}}
    if not os.path.exists(path): return None
    for line in open(path, encoding="utf-8", errors="replace"):
        f = line.rstrip("\n").split("\t")
        if f[0] == "rect" and f[1] == "model": m["rect"].setdefault(f[2], tuple(float(v) for v in f[3:7]))
        elif f[0] == "model": m["names"].append(f[1])
        elif f[0] == "type" and f[1] == "model": m["types"].append((float(f[2]), f[3], tuple(float(v) for v in f[4:8]), f[8] if len(f) > 8 else ""))
        elif f[0] == "way": m["ways"].append((f[1], f[2]))
        elif f[0] == "away": m["aways"].append(f[1])
        elif f[0] == "keyof": m["keyof"][f[1]] = f[2]
    return m
def mapped(s, name): return load(os.path.join(out, s, f"m-{name}.txt"))
def plain(n): return re.sub(r" #\d+$", "", n)
def holds(b, r):   # the box b holds the middle of the box r
    return b[0] - 0.5 <= r[0] + r[2] / 2 <= b[0] + b[2] + 0.5 and b[1] - 0.5 <= r[1] + r[3] / 2 <= b[1] + b[3] + 0.5
def inside(b, r, slack=0.5):   # the box r is whole inside the box b
    return r[0] >= b[0] - slack and r[1] >= b[1] - slack and r[0] + r[2] <= b[0] + b[2] + slack and r[1] + r[3] <= b[1] + b[3] + slack
def controls_in(m, sheet):   # the controls whose middle is in the sheet, top down, then left to right
    b = m["rect"].get(sheet)
    if b is None: return None
    cs = [(r[1], r[0], n) for n, r in m["rect"].items() if n != sheet and holds(b, r)]
    return [plain(n) for _, _, n in sorted(cs)]
def texts_in(m, box):   # the lettering whose middle is in the box, top down, then left to right
    return [t[3] for t in sorted(m["types"], key=lambda t: (round(t[2][1]), t[2][0])) if holds(box, t[2])]
lines = []
def line(name, what, ok, seen): lines.append((name, ok)); print(f"LINE {name} {'PASS' if ok else 'FAIL'}: {what}: {seen}")
# Builder: whose job it is, typed here and printed on its pages (call 505, contract 488F piece 1; call 515).
ROWS = ["Import", "Export", "Save", "Save as", "Builder", "Activity log", "Shortcuts", "Getting started", "Smaller text", "Larger text"]
OLD = ["Bring in", "Write out", "Save job", "Save a copy", "Messages", "What was said", "Keys", "Next steps", "The first job", "Help"]

# 1. The menu's rows, in order, by the names on the map; nothing written under a row but Save's key.
m = mapped("w", "menu")
rows = controls_in(m, "Job menu sheet") if m else None
line("v1", "the menu's rows in order: " + ", ".join(ROWS), rows == ROWS, rows)
if m and m["rect"].get("Job menu sheet"):
    key = m["keyof"].get("Save", "")
    words = texts_in(m, m["rect"]["Job menu sheet"])
    extra = [w for w in words if w not in ROWS + ["Text size: 1 of 4", "Smaller", "Larger", key]]
    line("v1b", f"nothing written in the menu but its rows, Save's key ({key}) and the size of the text", not extra and key in words, f"also written: {extra or 'nothing'}; all: {words}")
else:
    line("v1b", "nothing written in the menu but its rows, Save's key and the size of the text", False, "no menu on the map")
# 2. None of the words they replace is on the map with the menu open (the map's own row `lettering` is not a word on the screen).
if m:
    seen = set(plain(n) for n in m["names"]) | set(plain(n) for n in m["rect"]) | set(w for w, _ in m["ways"]) | set(o for _, o in m["ways"]) | set(t[3] for t in m["types"])
    old = sorted(w for w in seen if w in OLD or w.startswith("Lettering"))
    line("v2", "none of " + ", ".join(OLD) + " or Lettering on the map", not old, old or "none")
else:
    line("v2", "none of the old words on the map", False, "no map")
# 3. The size of the text said as a count.
def row_of(name):
    mm = mapped("w", name)
    if not mm or "Job menu sheet" not in mm["rect"]: return None
    return [w for w in texts_in(mm, mm["rect"]["Job menu sheet"]) if w.startswith("Text size")]
line("v3a", "the row reads \"Text size: 1 of 4\"", m is not None and m["rect"].get("Job menu sheet") is not None and "Text size: 1 of 4" in texts_in(m, m["rect"]["Job menu sheet"]), row_of("menu"))
line("v3b", "Larger: the row reads \"Text size: 2 of 4\"; said \"Text size: 2 of 4.\"", row_of("larger") == ["Text size: 2 of 4"] and got("W LARGER SAID") == "Text size: 2 of 4.", f"{row_of('larger')}; said {got('W LARGER SAID')}")
line("v3c", "Smaller: the row reads \"Text size: 1 of 4\"; said \"Text size: 1 of 4.\"", row_of("smaller") == ["Text size: 1 of 4"] and got("W SMALLER SAID") == "Text size: 1 of 4.", f"{row_of('smaller')}; said {got('W SMALLER SAID')}")
line("v3d", "Smaller again: said \"Text size: 1 of 4, the smallest.\"", row_of("smallest") == ["Text size: 1 of 4"] and got("W SMALLEST SAID") == "Text size: 1 of 4, the smallest.", f"{row_of('smallest')}; said {got('W SMALLEST SAID')}")
# 4 and 5. Import and Export: the title, and the rows.
def title_and_rows(name, sheet):
    mm = mapped("w", name)
    if not mm or sheet not in mm["rect"]: return None, None
    return texts_in(mm, mm["rect"][sheet])[:1], controls_in(mm, sheet)
# (Call 498, contract 498X: the rows the command line had and the window had not, and the heads the rest stand under. Every row of before
# is here by the name it had. A sheet opens on its first rows and its heads; a head's rows are read with it open, and are in its place.)
def whole_sheet(kind):   # the sheet as it opens, each head followed by the rows it opens
    sheet = f"{kind.capitalize()} sheet"
    t, rows = title_and_rows(kind, sheet)
    if rows is None: return t, rows, rows
    all_rows = []
    for r in rows:
        all_rows.append(r)
        if r.startswith(f"{kind.capitalize()}: "):
            _, opened = title_and_rows(f"{kind}-{r.split(': ', 1)[1]}", sheet)
            all_rows += [x for x in opened or [] if x not in rows]
    return t, rows, all_rows
t, shut_rows, rows = whole_sheet("import")
IMPORT = ["Any file", "Drawing", "Price list", "Sample assemblies", "Sample catalog",
          "Import: Estimate", "Estimate", "Markups",
          "Import: Model", "3D scan", "IFC model", "IFC model, MEP only", "Product model", "Spec sheet", "Job copy back",
          "Import: Field", "Field sheet",
          "Import: Bids", "Bid",
          "Import: Database", "Database", "Catalog", "Assemblies", "Shapes", "Connections", "Cabinet codes", "Crew rates", "Mounting heights", "Sample database"]
line("v4", "Import: titled Import; its rows " + ", ".join(IMPORT), t == ["Import"] and rows == IMPORT, f"title {t}; rows {rows}")
line("v4f", "Import opens on five rows and its heads, all shut", shut_rows is not None and shut_rows == [r for i, r in enumerate(IMPORT) if i < 5 or r.startswith("Import: ")], shut_rows)
mi = mapped("w", "import")
seen_i = (set(plain(n) for n in mi["names"]) | set(plain(n) for n in mi["rect"]) | set(w for w, _ in mi["ways"]) | set(t[3] for t in mi["types"])) if mi else set()
oldi = sorted(w for w in seen_i if w in ("Add drawing", "Add a drawing", "Starter assemblies", "Starter tool chest"))
line("v4b", "none of Add drawing, Starter assemblies, Starter tool chest on the map", mi is not None and not oldi, oldi or "none")
md = mapped("w", "drawing")
heads = [t[3] for t in md["types"] if t[3] in ("Import: Drawing", "Add drawing")] if md else None
line("v4c", "Drawing clicked: the list's heading reads \"Import: Drawing\" and the program says \"Drawing: pick from the list, or drop the file here.\"",
     heads == ["Import: Drawing"] and got("W DRAWING SAID") == "Drawing: pick from the list, or drop the file here.", f"heading {heads}; said {got('W DRAWING SAID')!r}")
words_d = [t[3] for t in md["types"]] if md else []
line("v4d", "the list reads \"Pick a drawing (PDF or image), or drop it here.\", \"No drawing here. Look in a folder, or go back.\" and \"Enter imports. Esc cancels.\"",
     md is not None and all(w in words_d for w in ("Pick a drawing (PDF or image), or drop it here.", "No drawing here. Look in a folder, or go back.", "Enter imports. Esc cancels.")), words_d)
old_d = sorted(w for w in words_d if any(o in w for o in ("brings it in", "picture", "Pick the plan", "No plan here")))
line("v4e", "nothing on the map with the list open holds brings it in, picture, Pick the plan or No plan here", md is not None and not old_d, old_d or "none")
EXPORT = ["Estimate (Excel)", "Supplier report", "Subcontractor report", "IFC",
          "Export: Estimate", "Estimate (CSV)", "Proposal (PDF)",
          "Export: Reports", "PM report", "Job page",
          "Export: Model", "Plan set (PDF)", "CAD drawing (DXF)", "3D file", "Clash list", "Job copy",
          "Export: Field", "VIF list", "Field sheet (Excel)",
          "Export: Bids", "Bid request",
          "Export: Database", "Database (Excel)", "Catalog (CSV)", "Assemblies (CSV)", "Price list (CSV)", "Shapes (CSV)", "Connections (CSV)", "Cabinet codes (CSV)", "Crew rates (CSV)", "Mounting heights (CSV)"]
t, shut_rows, rows = whole_sheet("export")
line("v5", "Export: titled Export; its rows " + ", ".join(EXPORT), t == ["Export"] and rows == EXPORT, f"title {t}; rows {rows}")
line("v5b", "Export opens on four rows and its heads, all shut", shut_rows is not None and shut_rows == [r for i, r in enumerate(EXPORT) if i < 4 or r.startswith("Export: ")], shut_rows)
# 6. Activity log: newest first, "Text size: 1 of 4, the smallest."; on a job just opened, the one line said at opening.
mm = mapped("w", "log")
said = texts_in(mm, mm["rect"]["Activity log sheet"]) if mm and "Activity log sheet" in mm["rect"] else None
line("v6", "Activity log: titled Activity log, newest first \"Text size: 1 of 4, the smallest.\"", said is not None and said[:2] == ["Activity log", "Text size: 1 of 4, the smallest."], said)
m0 = mapped("h", "log0")
empty = texts_in(m0, m0["rect"]["Activity log sheet"]) if m0 and "Activity log sheet" in m0["rect"] else None
first = got("H FIRST SAID") or ""
line("v6b", "on a job just opened: the one line said at opening, by the words on the screen", got("H SAID AT START") == "1" and first != "" and empty == ["Activity log", first], f"said at the start {got('H SAID AT START')} ({first!r}); {empty}")
# 7. Keyboard shortcuts: twenty-three rows, a key and one to three words each, as the table.
mk = mapped("w", "keys")
key = (mk or {}).get("keyof", {}).get("Save", "?")
KEYS = [("1 to 6", "Wall, Door, Window, Floor, Room, Roof"), ("7 to 0", "Duct, Pipe, Conduit, Cable"), ("P, M and G", "Pitch, eave, gable"),
        ("Delete", "Delete"), ("Esc", "Cancel"), ("T", "Plan or 3D"), ("V", "Walk"), ("F", "Zoom to fit"), ("X", "See through"), ("Drag", "Pan"),
        ("Right-drag", "Orbit"), ("Wheel", "Zoom"), ("Double-click", "Fly to"), ("Tab", "Hide panels"), ("Shift+Tab", "Next roof plane"),
        ("Q", "Rotate"), ("C", "Assembly"), ("U", "Unit cost"), ("B", "Allowance"), (f"{key} or F2", "Save"), ("Ctrl+Z", "Undo"),
        ("Ctrl+Y", "Redo"), ("F12", "Save picture")]
pairs = None
if mk and "Shortcuts sheet" in mk["rect"]:
    b = mk["rect"]["Shortcuts sheet"]
    ts = sorted([t for t in mk["types"] if holds(b, t[2])], key=lambda t: t[2][1] + t[2][3] / 2)
    title = ts[0][3] if ts else None
    rows, now = [], []
    for t in ts[1:]:
        if now and abs((t[2][1] + t[2][3] / 2) - (now[0][2][1] + now[0][2][3] / 2)) > 4: rows.append(now); now = []
        now.append(t)
    if now: rows.append(now)
    pairs = [tuple(x[3] for x in sorted(r, key=lambda t: t[2][0])) for r in rows]
    long = [p for p in pairs[2:] if len(p) > 1 and len(p[1].split()) > 3]
    line("v7", "Keyboard shortcuts: titled so; twenty-three rows as the table; no row's words more than three", title == "Keyboard shortcuts" and pairs == KEYS and not long,
         f"title {title}; {len(pairs)} rows; differing: {[(p, k) for p, k in zip(pairs, KEYS) if p != k] or ('none' if len(pairs) == len(KEYS) else pairs)}; over three words: {long or 'none'}")
else:
    line("v7", "Keyboard shortcuts: titled so; twenty-three rows as the table", False, "no sheet on the map")
# 8. Getting started: titled so; the line reads "Next: {step} · {n} of {m}" and does not end in "done".
ms = mapped("w", "steps")
title = texts_in(ms, ms["rect"]["Getting started sheet"])[:1] if ms and "Getting started sheet" in ms["rect"] else None
nxt = [t[3] for t in ms["types"] if t[3].startswith("Next: ")] if ms else []
ok = title == ["Getting started"] and len(nxt) >= 1 and all(re.fullmatch(r"Next: .+ · \d+ of \d+", n) and not n.endswith("done") for n in nxt)
line("v8", "Getting started: titled so; the next-step line reads \"Next: {step} · {n} of {m}\", not ending in done", ok, f"title {title}; line {nxt}")
allw = [t[3] for t in ms["types"]] if ms else []
line("v8b", "Getting started: the second step reads \"Import a drawing and set its scale\", and \"Add a drawing\" is not on the screen",
     "Import a drawing and set its scale" in allw and not [w for w in allw if "Add a drawing" in w or "Add drawing" in w], [w for w in allw if "drawing" in w.lower()])
# 9. Layers: Pin, then Pinned; Tilt on zoom a switch; nothing written under Sun.
ml, mp, mv = mapped("h", "layers"), mapped("h", "pinned"), mapped("h", "view")
def words_of(mm, name): return texts_in(mm, mm["rect"][name]) if mm and name in mm["rect"] else None
line("v9a", "Layers: the switch that keeps the sheet reads Pin, and Pinned once clicked", words_of(ml, "Pin") == ["Pin"] and words_of(mp, "Pin") == ["Pinned"], f"{words_of(ml, 'Pin')}, then {words_of(mp, 'Pin')}")
t1, t2 = got("H TILT 1") or "", got("H TILT 2") or ""
tilt = sorted([t1.startswith("Tilt on zoom is on"), t2.startswith("Tilt on zoom is on")]) == [False, True] and all(t.startswith("Tilt on zoom is ") for t in (t1, t2))
line("v9b", "\"Tilt on zoom\" is a switch: its row reads Tilt on zoom, and two clicks say it on and off", words_of(mv, "Tilt on zoom") == ["Tilt on zoom"] and tilt, f"row {words_of(mv, 'Tilt on zoom')}; said {t1[:40]!r}, {t2[:40]!r}")
line("v9c", "nothing written under Sun", words_of(mv, "Sun") == ["Sun"], words_of(mv, "Sun"))
# 10. The same menu at 720 by 520: every row whole inside the sheet, none cut.
mm = mapped("s", "small")
if mm and "Job menu sheet" in mm["rect"]:
    b = mm["rect"]["Job menu sheet"]
    rows = controls_in(mm, "Job menu sheet")
    cut = [n for n, r in mm["rect"].items() if plain(n) in ROWS and holds(b, r) and not inside(b, r)]
    cut += [t[3] for t in mm["types"] if holds(b, t[2]) and not inside(b, t[2])]
    away = [n for n in mm["aways"] if n in ROWS]
    line("v10", "at 720 by 520: every row of the menu whole inside the sheet, none cut", got("S WINDOW") == "720 520" and rows == ROWS and not cut and not away,
         f"window {got('S WINDOW')}; rows {rows}; cut {cut or 'none'}; scrolled away {away or 'none'}")
else:
    line("v10", "at 720 by 520: every row of the menu whole inside the sheet", False, "no menu on the map")
line("v0", "the window is 1600 by 960, the text at its first size", got("W WINDOW") == "1600 960" and (got("W ROW") or "").startswith("0 1.00"), f"{got('W WINDOW')}; {got('W ROW')}")
for s in "whs":
    if f"END: session {s} reached its end" not in log: line(f"{s}-end", f"session {s} reached its end", False, "it did not")
red = [n for n, ok in lines if not ok]
print(f"lines: {len(lines)}, red: {', '.join(red) or 'none'}")
sys.exit(1 if red else 0)
PY
echo "PASS: the job's menu in the trade's words (demos/vocab1w.md, every line)"
