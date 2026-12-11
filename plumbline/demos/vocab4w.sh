#!/usr/bin/env bash
# The estimate window in the trade's words, piece a: VIF and cost impact (call 299, contract 299V4a; demos/vocab4w.md, which is the standard).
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
cp "$T/h.log" "$OUT/sessions.log"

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
if "END: session h reached its end" not in log: line("h-end", "the session reached its end", False, "it did not")
red = [n for n, ok in lines if not ok]
print(f"lines: {len(lines)}, red: {', '.join(red) or 'none'}")
sys.exit(1 if red else 0)
PY
echo "PASS: VIF and cost impact in the estimate window (demos/vocab4w.md, piece a, every line)"
