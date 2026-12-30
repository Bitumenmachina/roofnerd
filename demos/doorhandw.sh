#!/usr/bin/env bash
# A door's swing drawn, its hand set with the Door tool and turned on its panel, and an opening drawn as an opening
# (contract 485O). The plan, every hand and the points worked by hand are in demos/doorhandw.md.
# Run from the repository root:  [BUILDOS_BIN=<folder>] demos/doorhandw.sh [folder for the pictures]
# The real program, a real pointer and keyboard, on a virtual display. The job is made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/doorhandw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/doorhandw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/doorhandw}"; mkdir -p "$OUT/again"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
mkdir -p "$T/job"; J="$T/job/house.json"

cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" JOB="$J" P="$P"
. "$PWD/demos/window.sh"
keep() { sleep 3; cp "\$T/map.txt" "\$T/map-\$1.txt"; cp "\$T/map.txt.said" "\$T/said-\$1.txt" 2>/dev/null || : > "\$T/said-\$1.txt"; }
save_as() { xdotool key F2; drawn_for 3 4; cp "\$JOB" "\$T/\$1.json"; }
over() { xdotool mousemove \$(plan_px "\$1" "\$2"); drawn_for 4 3; }
. "$T/steps.sh"
WRAP
chmod +x "$T/session.sh"
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
sleep 8; park
on "Add level"; sleep 2; typed "Ground, 0 ft, 9 ft"
tool "Wall" "6 in"
on "Centerline"; sleep 3                 # the figures here are on the walls' center lines (call 487)
at 0 0
len $(plan_px 10 0) "32 ft"
len $(plan_px 32 8) "16 ft"
len $(plan_px 10 16) "32 ft"
at 0 0
esc; esc; park
tool "Door" "3 ft"
over 4 0.2; shot                           # 01 D1 in hand, drawn with its swing
at 4 0.2; keep d1
on "Flip hinge"; on "Flip swing"
over 12 0.2; shot                          # 02 D2 in hand, both turned
at 12 0.2; keep d2
esc; esc
tool "Door"                                # its sizes as offered
at 20 0.2; keep d3
at 28 -0.2; keep d4
esc; esc; park; shot                       # 03 the four doors on plan, as set
save_as set
at 28 0; keep panel; shot                  # 04 D4 picked: its panel
on_right "Flip its hinge"; keep hinge; save_as hinge
on_right "Flip its swing"; save_as swing
on_right "Flip its swing"; save_as back
on_right "Mark swing Known"; keep known; save_as known
shot                                       # 05 its panel, the swing Known
esc; esc; park; shot                       # 06 the plan: the four hands
close_window
# No tool of the window draws an opening: two are put in at the command line, and a door with no hand said (demos/doorhandw.md, 5).
. "$T/openings.sh"
export BUILDOS_SHOTS="$OUT/again" MODEL_ORIGIN="16 8"
open_window "$JOB"
sleep 8; park
on "Zoom to fit"; view_rest; turn_to 0; park; shot         # again/01 the south wall from outside
SIDE=0                                                 # the way the view is turned: 0 looks north, 180 south
near() { on "Zoom to fit"; view_rest; turn_to "$SIDE"; model_to "$1" "$2" "$3"; drawn_for 2 1; for i in 1 2 3 4 5; do xdotool click 4; drawn_for 2 0.6; done; sleep 5; view_rest; park; shot; }
near 4 -0.25 3.5; near 12 -0.25 3.5; near 20 -0.25 3.5; near 28 -0.25 3.5     # again/02 to 05 each door from outside
on "Zoom to fit"; view_rest; turn_to 180; park; shot   # again/06 the north wall from outside
SIDE=180; near 24 16.25 3.5; near 8 16.25 3.5; near 16 16.25 3.5                        # again/07 to 09 the opening, the cased one, the door not said
on "Zoom to fit"; view_rest; xdotool key t; drawn_for 3 6; view_rest; park; shot      # again/10 the plan, all of it
at 16 16; keep notsaid; shot               # again/11 the door with no hand picked
esc; at 24 16; keep gap; shot              # again/12 the opening picked
close_window
STEPS
cat > "$T/openings.sh" <<'OPENINGS'
made() { grep -oE "[a-z]+-[0-9]+" <<<"$1" | head -1; }
K=(--status Known --source "made-up plan")
NORTH="$(python3 -I - "$JOB" <<'PY'
import json, sys
found = []
def walk(x):
    if isinstance(x, dict):
        if str(x.get("path", "")).startswith("wall-"): found.append(x["path"])
        for v in x.values(): walk(v)
    elif isinstance(x, list):
        for v in x: walk(v)
walk(json.load(open(sys.argv[1])))
print(sorted(set(found))[2])   # drawn third: from (32,16) west to (0,16)
PY
)"
{
  OT="$(made "$("$P" type "$JOB" opening "4 ft by 7 ft opening" --width "4 ft" --height "7 ft" "${K[@]}")")"
  DT="$(made "$("$P" type "$JOB" door "3 ft by 7 ft door" --width "3 ft" --height "7 ft" "${K[@]}")")"
  "$P" opening "$JOB" "$NORTH" "$OT" --at "24,16" --sill "0 ft" "${K[@]}"
  CASED="$(made "$("$P" opening "$JOB" "$NORTH" "$OT" --at "8,16" --sill "0 ft" "${K[@]}")")"
  "$P" line "$JOB" "$CASED" "Casing, 1x4 primed pine" casing_length --cost-type material
  "$P" door "$JOB" "$NORTH" "$DT" --at "16,16" --sill "0 ft" "${K[@]}"
  "$P" show "$JOB" "$CASED"
} > "$T/openings.txt" 2>&1
OPENINGS
timeout 4500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; head -3 "$T/missing.txt"; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
echo "  pictures in $OUT"
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
said() { grep -F "Added " "$T/said-$1.txt" 2>/dev/null | tail -1 || true; }
hand() { [[ "$(said "$2")" == *"$3 (hardware), $4 (yard)"*"(Assumed)"* ]] && r=yes || r=no; check "1 $1" $r "$3, $4: $(said "$2" | cut -c1-260)"; }
hand D1 d1 LH "left hand"; hand D2 d2 RHR "left hand"; hand D3 d3 RH "right hand"; hand "D4 as set" d4 RHR "left hand"
"$P" show "$J" > /dev/null 2>&1 || true
cat > "$T/read.py" <<'PY'
import json, sys
def flat(x, at=""):
    if isinstance(x, dict):
        name = x.get("path") if isinstance(x.get("path"), str) else None
        for k, v in x.items(): yield from flat(v, f"{at}/{k}")
    elif isinstance(x, list):
        for i, v in enumerate(x):
            n = v.get("path") if isinstance(v, dict) else None
            yield from flat(v, f"{at}/{n or i}")
    else: yield at, x
def job(name):
    try: return dict(flat(json.load(open(f"{sys.argv[1]}/{name}.json"))))
    except OSError: return {}
def differ(a, b):
    x, y = job(a), job(b)
    return sorted(k for k in x.keys() | y.keys() if x.get(k, "-") != y.get(k, "-"))
def fact(j, d, what, part="value"): return next((v for k, v in j.items() if f"/{d}/" in k and k.endswith(f"/{what}/{part}")), None)
bad = 0
def check(n, ok, said):
    global bad; bad += not ok; print("PASS" if ok else "FAIL", f"{n}: {said}")
def doors(j): return sorted({p for k in j for p in k.split("/") if p.startswith("door-") and p[5:].isdigit()})
s, h = job("set"), job("hinge")
D = doors(s)
check("2", len(D) == 4, f"four doors in the saved job: {D}")
D = (D + ["none"] * 4)[:4]
for d, name, want in zip(D, ("D1", "D2", "D3", "D4 as set"), (("first", "left"), ("second", "right"), ("second", "left"), ("second", "right"))):
    got = (fact(s, d, "hinge"), fact(s, d, "swing")); st = (fact(s, d, "hinge", "status"), fact(s, d, "swing", "status"))
    check(f"2 {name}", got == want and st == ("Assumed", "Assumed"), f"{got} {st}, by hand {want}")
for a, b, what, now in (("set", "hinge", "hinge", "first"), ("hinge", "swing", "swing", "left"), ("swing", "back", "swing", "right")):
    ch = differ(a, b)
    ok = bool(ch) and all(f"/{D[3]}/" in c and f"/{what}/" in c for c in ch) and fact(job(b), D[3], what) == now
    check(f"3 {what} to {now}", ok, f"what the two saves differ in: {ch[:6]}")
k = job("known")
got = (fact(k, D[3], "swing", "status"), fact(k, D[3], "hinge", "status"))
check("4", got == ("Known", "Assumed"), f"D4's swing and hinge: {got}")
sys.exit(1 if bad else 0)
PY
python3 -I "$T/read.py" "$T" || FAILS=$((FAILS + 1))
on_map() { awk -F'\t' -v n="$2" '$1=="model" && $2==n {f=1} $1=="away" && $2==n {f=1} END {exit !f}' "$T/map-$1.txt" 2>/dev/null && echo yes || echo no; }
reads() { awk -F'\t' '$1=="text" && $2=="model" {print $3}' "$T/map-$1.txt" 2>/dev/null | grep -qiF -- "$2" && echo yes || echo no; }
check "3 the panel" "$(reads hinge "LHR")" "D4's panel says LHR once its hinge is flipped"
r=yes; for n in "Flip its hinge" "Flip its swing" "Mark hinge Known" "Mark swing Known"; do [ "$(on_map panel "$n")" = yes ] || r=no; done
check "3 its controls" $r "Flip its hinge, Flip its swing, Mark hinge Known and Mark swing Known on D4's panel"
[ "$(on_map known "Mark swing Known")" = no ] && [ "$(on_map known "Mark hinge Known")" = yes ] && r=yes || r=no
check "4 the panel" $r "with the swing Known only the hinge is still to mark"
grep -qE "18(\.0+)? LF" "$T/openings.txt" 2>/dev/null && r=yes || r=no; check "5 casing" $r "the cased opening's casing 18 LF: $(grep -m1 -E 'LF' "$T/openings.txt" 2>/dev/null | cut -c1-120)"
check "5 not said" "$(reads notsaid "hand not said")" "the door's panel says hand not said"
[ "$(reads notsaid "Set hinge")" = yes ] && [ "$(reads notsaid "Set swing")" = yes ] && r=yes || r=no; check "5 set" $r "and offers Set hinge and Set swing"
[ -s "$T/map-gap.txt" ] && [ "$(on_map gap "Flip its hinge")$(on_map gap "Flip its swing")$(reads gap "hand not said")" = nonono ] && [ "$(reads gap "opening")" = yes ] && r=yes || r=no; check "5 the opening" $r "an opening's panel has no hand and nothing to flip"
# Contract 500W, A: the sizes, whose hand is whose, a carpenter's words, and the finish's words inside the panel.
figure() { r="$(python3 -I demos/picked.py "$T/map-$1.txt" figure "$2" "$3" 2>&1)" && check "500W $1" yes "$2 $3" || check "500W $1" no "$r"; }
figure panel Width "3' 0\""; figure panel Height "6' 8\""; figure gap Width "4' 0\""; figure gap Height "7' 0\""
r=yes; for n in "Hardware hand" "RHR" "hinges right from outside, swings out" "Yard hand" "left hand" "back to the hinges, it opens to the left"; do [ "$(reads panel "$n")" = yes ] || { r=no; echo "    not on D4's panel: $n"; }; done
check "500W hands" $r "D4's two hands on two lines, each with how it is read"
r=yes; for m in panel known notsaid gap; do for n in "first end" "second end" "wall's line" "wall's end" "(hardware)"; do [ "$(reads $m "$n")" = no ] || { r=no; echo "    on the panel ($m): $n"; }; done; done
check "500W words" $r "no panel says an end or the line of a wall"
r="$(python3 -I - "$T/map-panel.txt" <<'PY'
import sys
rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="utf-8")]
leaf = [[float(v) for v in r[4:8]] for r in rows if r[0] == "type" and r[1] == "model" and r[8].lower().startswith("a frame and a")]
floats = [[float(v) for v in r[2:6]] for r in rows if r[0] == "float" and r[1] == "model"]
if not leaf: sys.exit("no: the finish is not on the panel")
x, y, w, h = leaf[0]
card = [f for f in floats if f[0] <= x <= f[0] + f[2] and f[1] <= y <= f[1] + f[3]]
if not card: sys.exit("no: the finish is on no panel")
right = min(f[0] + f[2] for f in card)
# The row's caret stands after the words: 11 dots of it, 8 before it, and the panel's own margins of 6 and 14.
print("yes" if x + w <= right - 32 else "no", f"it ends at {x + w:.0f}, the panel at {right:.0f}, and its caret takes 32 of that")
PY
)" 2>&1 || true
check "500W finish" "${r%% *}" "\"A frame and a plain leaf\" ends inside the panel: ${r#* }"
# An inch mark and then the closing mark, or a mark with a stroke before it, is a quotation inside another.
r=yes; for d in d1 d2 d3 d4; do s="$(said $d; grep -F 'priced as' "$T/said-$d.txt" | tail -1)"; [ -n "$s" ] && ! grep -qE '""|\\"' <<<"$s" || r=no; done
check "500W message" $r "no quotation inside another: $(grep -F 'priced as' "$T/said-d3.txt" | tail -1 | cut -c1-200)"
[ "$FAILS" = 0 ] || { echo "$FAILS failed"; exit 1; }
echo "PASS: a door is drawn with its swing, takes its hand from the tool, is turned on its panel, and an opening has no door in it"
