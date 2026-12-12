#!/usr/bin/env bash
# The estimate window in the trade's words, piece a: VIF and cost impact (call 299, contract 299V4a; demos/vocab4w.md, which is the standard);
# piece d: line items, the Recap and an empty value's word (contract 299V4d): the Estimate and Budget tabs of the house turned to their foot a
# map at a time, the sheet window at its smallest, and a second session, job u, a new job with one wall drawn and one line item added by hand,
# priced, then a lavatory given Bought and set (a line item made of a material: Quotes) and Div 7 typed on two line items (d10, d11).
# One session, the made-up whole house at 1600 by 960, the text at its first size: the house opened (the price's caption, the next-step line, the
# price in both windows), the VIF list tab opened by a click, Getting started opened, and the price's caption clicked to open the list from the
# Estimate tab. The map is kept at each step. Every line of the check is printed (LINE a1 PASS ...); the script fails at its end if any line is red,
# so that the red proof on the programs of before reads line by line.
# Run from plumbline/ through tools/window-run.sh:  [PLUMBLINE_BIN=<folder>] demos/vocab4w.sh [pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet; fi
P="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline"; APP="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline-app"
OUT="${1:-$PWD/demos/captured/vocab4}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
H="$T/house.json"; "$P" sixteen "$H" >/dev/null
"$P" vif "$H" > "$OUT/vif.txt"

cat > "$T/kit.sh" <<'KIT'
win() { xdotool search --name 'BuildOS: model' | head -1; }
lines() { if [ -f "$PLUMBLINE_MAP.said" ]; then wc -l < "$PLUMBLINE_MAP.said"; else echo 0; fi; }
keep_map() { sleep 2; cp "$PLUMBLINE_MAP" "$OUT/m-$1.txt"; }
press() { xdotool windowraise "$(win)"; drawn_for 2 1; on "$1"; }
# A sheet put away with Escape, and waited on until its name is gone from the map (at most three presses).
shut() { local n=0; while [ -n "$(where model "$1")" ] && [ "$n" -lt 3 ]; do esc; n=$((n + 1)); done; park; }
# The middle of the sheet window, as the map has it (window, sheet, x, y, w, h): the wheel is turned there, at any size of the window
# (at its smallest, 880 by 420, a point at 600 down is below it).
over_sheet() { awk -F'\t' '$1=="window" && $2=="sheet" {printf "%d %d", $3 + $5 / 2, $4 + $6 / 2; f=1} END {if (!f) printf "2000 600"}' "$PLUMBLINE_MAP" 2>/dev/null; }
# Piece d. The sheet turned down by the wheel, $3 notches a turn (four if not given), a map kept after each, until two turns read alike (its foot) or $2
# turns. A turn must move less than the sheet shows at once: four (about 384 px on this renderer) is less at the opening size, not at the
# smallest (880 by 420, about 310 px shown), where two are turned (about 192 px).
scroll_keep() {
  local i=1 last="" now
  while [ "$i" -le "$2" ]; do
    xdotool mousemove $(over_sheet); drawn_for 1 0.5; xdotool click --repeat "${3:-4}" --delay 60 5; drawn_for 2 2; sleep 1
    now="$(grep -P '^text\tsheet\t' "$PLUMBLINE_MAP" | md5sum)"; keep_map "$1-$(printf %02d "$i")"
    [ "$now" = "$last" ] && break
    last="$now"; i=$((i + 1))
  done
  echo "$1: the foot after $i turns of the wheel"
}
# The name of a control of the sheet that begins with $1, as the map has it (on screen or not).
named_like() { awk -F'\t' -v n="$1" '$1=="sheet" && index($2, n) == 1 {print $2}' "$PLUMBLINE_MAP" 2>/dev/null | head -1; }
# The sheet turned down until a control whose name begins with $1 is on screen.
down_to() { local n=0; while [ -z "$(named_like "$1")" ] && [ "$n" -lt 60 ]; do xdotool mousemove $(over_sheet); drawn_for 1 0.5; xdotool click --repeat 4 --delay 60 5; drawn_for 2 2; n=$((n + 1)); done; sleep 2; }
# The sheet window at its smallest (screen.rs, SHEET_LEAST: 880 by 420).
smallest() { xdotool windowsize "$(xdotool search --name 'BuildOS: sheet' | head -1)" 880 420; sleep 10; drawn_for 3 3; park; }
KIT

cat > "$T/steps-h.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-h.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$JOB"
park
# The house opened, on the Estimate tab: the price's caption and the next-step line (a1, a2), the price in both windows (a7).
drawn_for 4 6; park; drawn_for 2 2
keep_map rest; shot
# The tab, clicked (a3, a4).
if [ -n "$(where sheet 'VIF list')" ]; then sheet "VIF list"; else sheet "Verify in field"; fi
sleep 4; park; drawn_for 2 2
keep_map list; shot
# Getting started, from the job's menu (a5): the next-step line above the menu has the same name and stands first on the map.
press "Job menu"; drawn_for 4 4; park
if [ -n "$(where model 'Getting started #2')" ]; then press "Getting started #2"; else press "Getting started"; fi
drawn_for 4 4; park; drawn_for 2 2
keep_map steps; shot
shut "Getting started sheet"
# The price's caption, clicked from the Estimate tab: it opens the list too (a3).
sheet "Estimate"; sleep 4; park; drawn_for 2 2
if [ -n "$(where model 'VIF')" ]; then press "VIF"; else press "To verify"; fi
sleep 4; park; drawn_for 2 2
keep_map caption
# Piece d: the Estimate tab from its top to its foot, a map at each turn of the wheel (d1 to d5); the Budget tab the same way (d5).
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map d-est-00; shot; echo "picture 04: the Estimate tab at its top, the window as it opened"
scroll_keep d-est 200
sheet "Budget"; sleep 4; park; drawn_for 2 2
keep_map d-bud-00
scroll_keep d-bud 60
# The smallest sheet window, the Estimate tab at its top (point 13 of contract 299V4d).
smallest; sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map d-small; shot; echo "picture 05: the Estimate tab at its top, the sheet window at its smallest"
close_window
STEPS

cat > "$T/steps-u.sh" <<'STEPS'
# Piece d, job u: a new job; one wall 20 ft by 9 ft drawn in the window and one line item added to it by hand, no unit cost (d6 to d8).
# A new, empty job offers no Estimate tab (sheet.rs offers a tab with nothing under it only while it is the one open): d9 is read at the end,
# the Estimate tab open and the line item undone.
export PLUMBLINE_SETTINGS="$T/settings-u.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$JOB"
park; drawn_for 4 6
keep_map empty; shot; echo "picture 01: a new job, empty"
xdotool key t; drawn_for 3 4
on "Add level"; sleep 2; typed "Ground, 0 ft, 9 ft"
tool "Wall" "6 in, 9 ft"
at -10 0
len $(plan_px 10 0) "20 ft"
esc; esc
at 0 0
# (The programs of before this piece name the button "Add cost line": the red proof reads d6 to d8 on their words, not on a click that missed.)
if [ -n "$(where model 'Add cost line')$(away 'Add cost line')$(way_of 'Add cost line')" ]; then on "Add cost line"; else on "Add line item"; fi; sleep 3
xdotool type --delay 250 "Housewrap"; drawn_for 3 1
on "Priced by face area"; sleep 3
xdotool type --delay 250 "material"; drawn_for 3 1
xdotool key Return; drawn_for 3 5
focus; park
xdotool key F2; drawn_for 3 3
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map recap; shot; echo "picture 02: the Recap with one line item not priced"
down_to "Unit cost of Housewrap on "
keep_map line; shot; echo "picture 03: the line item, its unit cost and its total"
# Point 13: the line priced by hand, $2.10/SF, so that the Recap and the Budget carry dollars Assumed; at the opening size, then the smallest.
sheet "$(named_like 'Unit cost of Housewrap on ')"; sleep 2
xdotool type --delay 300 "2.10"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
focus; park
sheet "Budget"; sleep 4; park; drawn_for 2 2
keep_map priced-bud; shot; echo "picture 04: the Budget tab, the line priced"
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map priced; shot; echo "picture 05: the Recap, the line priced"
# d10, d11 (call 321): a lavatory set down 4 ft north of the wall and given "Bought and set" from the sample assemblies, so that a line item made
# of a material stands (library/sixteen-divisions.csv: "The item itself", Material, 1 EA, no division, no unit cost; "Set in place", Labor,
# Div 11, no rate). Div 7 typed on Housewrap and on The item itself in Line items. By hand: Div 7 then holds Housewrap, 180 SF x $2.10/SF =
# $378.00 Assumed (priced), and The item itself, no unit cost (not priced): "1 priced, 1 not"; Div 11 holds Set in place: "1 not priced".
# Neither new line item has a figure, so the Assumed part of the job is still $378.00 (ASSUMED below, at both sizes).
focus; on "Sample assemblies"; sleep 5; park
tool "Fixture" "Lavatory, 2 x 1.5 x 3, 0 ft"
at 0 4
esc; esc
at 0 4
on "Assembly"; sleep 4; park
on "Assembly Bought and set"; sleep 6; park
xdotool key F2; drawn_for 3 3
for it in "Housewrap" "The item itself"; do
  sheet "Budget"; sleep 4; park; drawn_for 2 2
  sheet "Estimate"; sleep 4; park; drawn_for 2 2
  down_to "Division of $it on "
  sheet "$(named_like "Division of $it on ")"; sleep 2
  xdotool type --delay 300 "7"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
  focus; park
done
xdotool key F2; drawn_for 3 3
sheet "Budget"; sleep 4; park; drawn_for 2 2
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map mixed-00; shot; echo "picture 06: the Recap and By division, Div 7 with one line item priced and one not"
scroll_keep mixed 40
shot; echo "picture 07: the foot of the Estimate tab: Quotes"
smallest
sheet "Budget"; sleep 4; park; drawn_for 2 2
keep_map small-bud; shot; echo "picture 08: the Budget tab, the sheet window at its smallest"
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map small; shot; echo "picture 09: the Recap, the sheet window at its smallest"
scroll_keep small 60 2
xdotool key F2; drawn_for 3 3
# d9: everything done to the line items undone, one step at a time until the tab says the job has none (at most 12), the Estimate tab still
# open: the job has a wall and no line item.
focus; n=0
while ! grep -qF "No line items or allowances in this job." "$PLUMBLINE_MAP" && [ "$n" -lt 12 ]; do xdotool key z; drawn_for 3 4; n=$((n + 1)); done
park; echo "d9: $n steps undone"
keep_map undone; shot; echo "picture 10: the line items undone, on the Estimate tab"
close_window
STEPS

session_at() {   # $1 name, $2 screen WxH; the steps are in $T/steps-$1.sh
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="${3:-$H}"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png "\$OUT"/m-*.txt "\$OUT"/said.txt
. "$PWD/demos/window.sh"
. "$T/kit.sh"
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

echo "---- session h (2560 by 1440, the made-up whole house)"; session_at h 2560x1440 | tee "$T/h.log"
U="$T/u.json"; "$P" new "$U" "One wall (not a real job)" >/dev/null
echo "---- session u (2560 by 1440, a new job: one wall drawn, one line item added by hand)"; session_at u 2560x1440 "$U" | tee "$T/u.log"
cat "$T/h.log" "$T/u.log" > "$OUT/sessions.log"
# Job u as the window saved it, read back by the command line: the wall's face is 20 ft x 9 ft = 180 SF.
"$P" estimate "$U" > "$OUT/u-estimate.txt" 2>&1 || true

# What is asserted, line by line of demos/vocab4w.md piece a (the maps above are the evidence).
python3 -I - "$OUT" <<'PY'
import os, re, sys
out = sys.argv[1]
log = open(os.path.join(out, "sessions.log")).read()
def load(name):
    path = os.path.join(out, "h", f"m-{name}.txt")
    m = {"text": [], "names": [], "rows": []}
    if not os.path.exists(path): return None
    for line in open(path, encoding="utf-8", errors="replace"):
        f = line.rstrip("\n").split("\t")
        if f[0] == "text" and len(f) >= 5: m["text"].append((f[1], f[2], float(f[3]), float(f[4])))
        elif f[0] == "rect" and f[1] == "sheet" and f[2].startswith("Verify ") and len(f) >= 7: m["rows"].append(tuple(float(v) for v in f[3:7]))
        elif f[0] in ("model", "sheet") and len(f) >= 2: m["names"].append(f[1])
        elif f[0] == "type" and f[1] == "model" and len(f) > 8: m["text"].append(("model", f[8], float(f[4]), float(f[5])))
    return m
def words(m, window): return [re.sub(r"\s+", " ", w).strip() for win, w, _, _ in (m["text"] if m else []) if win == window]
lines = []
def line(name, what, ok, seen): lines.append((name, ok)); print(f"LINE {name} {'PASS' if ok else 'FAIL'}: {what}: {seen}")
rest, lst, steps, cap = load("rest"), load("list"), load("steps"), load("caption")
# a1, a2: the model window's caption and the next-step line, on the house opened.
mw = words(rest, "model")
line("a1", "the caption under the price reads \"85 VIF, $17,060.62 cost impact\"", "85 VIF, $17,060.62 cost impact" in mw, [w for w in mw if "VIF" in w or "verify" in w.lower()])
line("a2", "the line under the job's name reads \"Next: Clear the VIF list · 9 of 10\"", "Next: Clear the VIF list · 9 of 10" in mw, [w for w in mw if w.startswith("Next:")])
# a3: the tab named VIF list with 85 beside it, and the price's caption opens the list too.
def tab_of(m):
    ws = [(y, x, w) for win, w, x, y in (m["text"] if m else []) if win == "sheet"]
    tabs = sorted((y, x) for y, x, w in ws if w == "VIF list")
    return tabs[0] if tabs else None
tab = tab_of(lst)
beside = [w for win, w, x, y in (lst["text"] if lst else []) if win == "sheet" and tab and w == "85" and abs(y - tab[0]) < 8 and x > tab[1]]
line("a3", "the estimate window has a tab named \"VIF list\" with 85 beside it", tab is not None and bool(beside), f"tab at {tab}; beside {beside}")
opened = [w for w in words(cap, "sheet") if w == "VIF list"]
line("a3b", "the price's caption opens the VIF list", len(opened) >= 2, f"\"VIF list\" read {len(opened)} times on the sheet after the caption was clicked")
# a4: the table's title, its count line, its second column.
sw = words(lst, "sheet")
count = [w for w in sw if re.match(r"85 · \$17,060\.62 cost impact", w)]
line("a4", "the table's title reads \"VIF list\", its count begins \"85 · $17,060.62 cost impact\", its second column is headed \"Cost impact\"", sw.count("VIF list") >= 2 and bool(count) and "cost impact" in [w.lower() for w in sw], f"title x{sw.count('VIF list')}; count {count[:1]}; column {'cost impact' in [w.lower() for w in sw]} (the screen letters a heading in capitals)")
# a5: Getting started's ninth step.
st = words(steps, "model")
line("a5", "Getting started's ninth step reads \"Clear the VIF list\"", "Clear the VIF list" in st and "Next: Clear the VIF list · 9 of 10" in st, [w for w in st if "VIF" in w][:3])
# a6: none of the old words, in any letter case, on either window's map with the list open and with Getting started open.
def spoken(m):
    # The words the model writes into a row of the list ("Where it stands is still to verify.") are piece V5's, not this piece's (demos/vocab4w.md).
    inrow = lambda x, y: any(r[0] - 1 <= x <= r[0] + r[2] + 1 and r[1] - 1 <= y <= r[1] + r[3] + 1 for r in (m["rows"] if m else []))
    ws = [w for _, w, x, y in (m["text"] if m else []) if not inrow(x, y)]
    # The names a script clicks a row by ("Verify {name}") are not words on a screen; the old tab's own name is.
    return ws + [n for n in (m["names"] if m else []) if not n.startswith("Verify ") or n == "Verify in field"]
old = re.compile(r"verify in field|to verify|riding", re.I)
found = sorted({w for m in (rest, lst, steps, cap) for w in spoken(m) if old.search(w)})
line("a6", "none of \"Verify in field\", \"to verify\", \"riding\" on either map", all(m is not None for m in (rest, lst, steps)) and not found, found[:4] or "none")
# a7: the figures have not moved.
price = "$468,050.22"
line("a7a", "the price reads $468,050.22 in both windows", price in words(rest, "model") and price in words(rest, "sheet"), f"model {price in words(rest, 'model')}, sheet {price in words(rest, 'sheet')}")
cli = open(os.path.join(out, "vif.txt")).read().splitlines()
first = next((re.search(r"(\$[\d,]+\.\d\d), \d+ lines?$", l).group(1) for l in cli[1:] if l.startswith("  ") and not l.startswith("      ") and re.search(r"\$[\d,]+\.\d\d, \d+ lines?$", l)), None)
ws = sorted(((y, x, w) for win, w, x, y in (lst["text"] if lst else []) if win == "sheet"))
head = next((y for y, x, w in ws if w.lower() == "cost impact"), None)
row = next((w for y, x, w in ws if head is not None and y > head and w.startswith("$")), None)
line("a7b", "the first row of the VIF list carries the dollars `plumbline vif` gives its first question", first is not None and row == first, f"list {row}; plumbline vif {first}")
# ---- Piece d (demos/vocab4w.md, d1 to d9; contract 299V4d point 13).
def raw(session, name):
    path = os.path.join(out, session, f"m-{name}.txt")
    if not os.path.exists(path): return None
    m = {"text": [], "named": [], "cut": []}
    for l in open(path, encoding="utf-8", errors="replace"):
        f = l.rstrip("\n").split("\t")
        if f[0] in ("text", "cut") and len(f) >= 5: m[f[0]].append((f[1], re.sub(r"\s+", " ", f[2]).strip(), float(f[3]), float(f[4])))
        elif f[0] in ("model", "sheet") and len(f) >= 4: m["named"].append((f[0], f[1], float(f[2]), float(f[3])))
    return m
def series(session, prefix):
    # Only the turns of the wheel, numbered: m-small-bud is not one of m-small's.
    names = sorted(n[2:-4] for n in os.listdir(os.path.join(out, session)) if n.startswith(f"m-{prefix}-") and n.endswith(".txt") and n[len(prefix) + 3:-4].isdigit()) if os.path.isdir(os.path.join(out, session)) else []
    return [raw(session, n) for n in names]
est, bud = series("h", "d-est"), series("h", "d-bud")
# d1: the tables' titles, top to bottom, read off the map's "Count of {title}: {count}" as the wheel took the tab down.
titles, counts = [], {}
for m in est:
    for win, n, x, y in sorted((r for r in m["named"] if r[0] == "sheet" and r[1].startswith("Count of ")), key=lambda r: r[3]):
        t, _, c = n[len("Count of "):].partition(": ")
        # "Open items" stands under every tab (sheet.rs, the notes), not one of the Estimate tab's own tables.
        if t not in titles and t != "Open items": titles.append(t)
        counts[t] = c
# Quotes stands only where a line item is made of a material (sheet.rs, `made`); the sample house has none, so it is read where it stands.
want = ["Recap", "By division", "By item", "Line items"] + (["Quotes"] if "Quotes" in titles or "Suppliers, side by side" in titles else [])
line("d1", "the tables read, top to bottom: Recap, By division, By item, Line items, Quotes (where a line item is made of a material)", titles == want, f"{titles} over {len(est)} maps")
# d2: the first column of Line items and of Quotes is headed Item (the screen letters a heading in capitals).
def first_heads(after, ms=None):
    heads = []
    for m in (est if ms is None else ms):
        sheet_text = [(w, x, y) for win, w, x, y in m["text"] if win == "sheet"]
        for w, x, y in sheet_text:
            if w == after:
                row = sorted((x2, w2) for w2, x2, y2 in sheet_text if abs(y2 - y) < 6)
                heads.append(row[0][1] if row else None)
    return heads
li, qu = first_heads("QUANTITY"), first_heads("GENERIC")
line("d2", "the first column of Line items and of Quotes (where it stands) is headed \"Item\"", bool(li) and ("Quotes" not in titles or bool(qu)) and all(h == "ITEM" for h in li + qu), f"Line items {sorted(set(li))}; Quotes {sorted(set(qu)) if qu else 'not on this job'}")
# d3: the counts beside Line items and By item.
lic, bic = counts.get("Line items", ""), counts.get("By item", "")
bm = re.fullmatch(r"(\d+) items? from (\d+) line items?", bic)
lm = re.fullmatch(r"(\d+) line items?", lic)
line("d3", "the count beside Line items ends \"line items\"; beside By item \"{n} items from {m} line items\", {m} the same number", bool(lm) and lic.endswith("line items") and bool(bm) and bm.group(2) == lm.group(1), f"Line items: {lic!r}; By item: {bic!r}")
# d4: the price as before the piece, in both windows.
e0 = est[0] if est else None
w0 = lambda window: [w for win, w, _, _ in (e0["text"] if e0 else []) if win == window]
line("d4", "the price reads $468,050.22 in both windows", price in w0("model") and price in w0("sheet"), f"model {price in w0('model')}, sheet {price in w0('sheet')}")
# d5: none of the old words on either window's map, the Estimate tab open and then the Budget tab.
oldd = re.compile(r"cost line|no figure|no lines|none entered|to price|left out|leaves out|rests on something|side by side", re.I)
said5 = [w for m in est + bud for win, w, _, _ in m["text"]] + [n for m in est + bud for win, n, _, _ in m["named"]]
hits = sorted({w for w in said5 if oldd.search(w) or w.lower() in ("the recap", "the sheet") or w.lower().startswith(("count of the recap", "count of the sheet"))})
line("d5", "on neither map, Estimate then Budget: \"the recap\", \"the sheet\" as titles, \"cost line\", \"no figure\", \"no lines\", \"none entered\", \"to price\", \"left out\", \"leaves out\", \"rests on something\", \"side by side\"", bool(est) and bool(bud) and not hits, hits[:6] or f"none, in {len(est)} maps of the Estimate tab and {len(bud)} of the Budget tab")
# d6 to d8, job u.
ue, ur, ul = raw("u", "undone"), raw("u", "recap"), raw("u", "line")
uw = lambda m: [(w, x, y) for win, w, x, y in (m["text"] if m else []) if win == "sheet"]
field = [r for r in (ul["named"] if ul else []) if r[0] == "sheet" and r[1].startswith("Unit cost of Housewrap on ")]
fy = field[0][3] if field else None
row6 = sorted((x, w) for w, x, y in uw(ul) if fy is not None and abs(y - fy) < 8)
line("d6", "the line item's unit cost reads \"Not priced\" and its total \"Unknown\"", [w for _, w in row6].count("Not priced") == 1 and "Unknown" in [w for _, w in row6], [w for _, w in row6])
def row_of(m, name):
    ys = [y for w, x, y in uw(m) if w == name]
    return [w for _, w in sorted((x, w) for w, x, y in uw(m) if ys and abs(y - ys[0]) < 6)]
rec = [y for w, x, y in uw(ur) if w == "Recap"]; bdv = [y for w, x, y in uw(ur) if w == "By division"]
recap_cells = [w for w, x, y in uw(ur) if rec and y > rec[0] and (not bdv or y < bdv[0])]
mat, job = row_of(ur, "Material"), row_of(ur, "Job cost")
line("d7", "the Recap's Material row reads \"1 not priced\" and \"Unknown\"; Job cost \"Unknown\"; no cell \"$0.00\"", "1 not priced" in mat and "Unknown" in mat and "Unknown" in job and "$0.00" not in recap_cells, f"Material {mat}; Job cost {job}; $0.00 in the Recap: {'$0.00' in recap_cells}")
exl = [w for w, x, y in uw(ur) if w.startswith("Excluded from job cost: ")]
line("d8", "under the Recap the line of what is out of the job cost begins \"Excluded from job cost: \"", bool(exl), exl[:1] or [w for w, x, y in uw(ur) if "job cost:" in w.lower()][:2])
line("d9", "no line item in the job (job u, its line item undone): the Estimate tab reads \"No line items or allowances in this job.\"", "No line items or allowances in this job." in [w for w, x, y in uw(ue)], [w for w, x, y in uw(ue) if "job" in w.lower()][:3])
# d10, d11: job u with the lavatory given Bought and set and Div 7 typed on two line items, the tab from its top to its foot at the opening size
# (mixed) and at the smallest (small).
mixed, smalls = series("u", "mixed"), [raw("u", "small")] + series("u", "small")
qt = sorted({n for m in mixed if m for win, n, x, y in m["named"] if win == "sheet" and n.startswith("Count of Quotes: ")})
qh = first_heads("GENERIC", [m for m in mixed if m])
line("d10", "Quotes stands on job u (a line item made of a material): its title reads \"Quotes\" and its first column \"Item\"", bool(qt) and bool(qh) and all(h == "ITEM" for h in qh), f"title {qt[:1] or 'not seen'}; first column {sorted(set(qh)) or 'not seen'}; over {len(mixed)} maps")
def div_rows(ms, words):
    seen = set()
    for m in ms:
        if not m: continue
        st = [(w, x, y) for win, w, x, y in m["text"] if win == "sheet"]
        for w, x, y in st:
            if w == words: seen.add(" | ".join(w2 for _, w2 in sorted((x2, w2) for w2, x2, y2 in st if abs(y2 - y) < 6)))
    return sorted(seen)
def cut_of(ms, words): return sorted({f"{w} @ {x:.0f},{y:.0f}" for m in ms if m for win, w, x, y in m["cut"] if win == "sheet" and (w == words or words.startswith(w) or w.startswith(words[:5]))})
r7o, r7s = div_rows(mixed, "1 priced, 1 not"), div_rows(smalls, "1 priced, 1 not")
c7 = cut_of(mixed + smalls, "1 priced, 1 not")
ok7 = lambda rows: any(r.split(" | ")[:1] == ["7"] for r in rows)
line("d11", "Div 7, one line item priced and one not, reads \"1 priced, 1 not\" in By division, whole in its cell, at the opening size and at the smallest", ok7(r7o) and ok7(r7s) and not c7, f"opening {r7o[:1] or 'not seen'}; smallest {r7s[:1] or 'not seen'}; cut {c7 or 'none'}")
print("SEEN (Div 11, one line item not priced): opening " + str(div_rows(mixed, "1 not priced")[:1]) + "; smallest " + str(div_rows(smalls, "1 not priced")[:1]) + "; cut " + str(cut_of(mixed + smalls, "1 not priced") or "none"))
uest = open(os.path.join(out, "u-estimate.txt")).read()
line("d-u", "job u as saved: Housewrap on the wall, 180 SF (20 ft x 9 ft by hand), and $378.00 once priced at $2.10/SF by hand", bool(re.search(r"Housewrap\s+~?180\.00 SF", uest)) and "378.00" in uest, [l.strip() for l in uest.splitlines() if "Housewrap" in l][:2])
# Point 13: no cut piece of the sheet's words on the Estimate tab begins with "$" or holds a figure, at the opening size and at the smallest.
def bad_cut(ms): return sorted({w for m in ms if m for win, w, _, _ in m["cut"] if win == "sheet" and (w.startswith("$") or re.search(r"\d", w))})
op, sm = est + [raw("u", "recap"), raw("u", "line"), raw("u", "priced")] + mixed, [raw("h", "d-small")] + smalls
line("d13a", "the opening size: no cut row of the sheet on the Estimate tab begins with \"$\" or holds a figure", all(m is not None for m in op) and not bad_cut(op), bad_cut(op)[:4] or "none")
line("d13b", "the smallest sheet window: no cut row of the sheet on the Estimate tab begins with \"$\" or holds a figure", all(m is not None for m in sm) and not bad_cut(sm), bad_cut(sm)[:4] or "none")
for label, ms in (("Estimate, opening size", op), ("Budget, opening size", bud + [raw("u", "priced-bud")]), ("Estimate, smallest", sm), ("Budget, smallest", [raw("u", "small-bud")])):
    print(f"CUT ({label}): " + (" | ".join(sorted({f"{w} @ {x:.0f},{y:.0f}" for m in ms if m for win, w, x, y in m["cut"] if win == "sheet"})) or "none"))
for label, m in (("opening size", raw("u", "priced")), ("opening size, the lavatory's line items added", raw("u", "mixed-00")), ("smallest, the lavatory's line items added", raw("u", "small")), ("Budget, opening size", raw("u", "priced-bud")), ("Budget, smallest", raw("u", "small-bud"))):
    print(f"ASSUMED ({label}): " + str([w for win, w, x, y in (m["text"] if m else []) if win == "sheet" and "of it Assumed" in w]))
if "END: session u reached its end" not in log: line("u-end", "session u reached its end", False, "it did not")
if "END: session h reached its end" not in log: line("h-end", "the session reached its end", False, "it did not")
red = [n for n, ok in lines if not ok]
print(f"lines: {len(lines)}, red: {', '.join(red) or 'none'}")
sys.exit(1 if red else 0)
PY
echo "PASS: the estimate window in the trade's words (demos/vocab4w.md, pieces a and d, every line)"
