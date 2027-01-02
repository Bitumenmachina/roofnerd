#!/usr/bin/env bash
# A roof is priced once (DECISIONS.md call 100): an assembly given to one plane of a hip
# roof goes on its other planes too; a price typed on one plane's line is taken by the
# same line on the others; a production rate is said in squares on a line that comes
# out in SF. Each is said in the window as it happens.
# Run from the repository root:  demos/roofw.sh
#
# It drives the real program with a real pointer and keyboard. The job and every price
# are made up (no real job data). Every step fails the script if the program does not
# do what the step says. The figures are worked by hand in the comments and in
# STATUS.md ("A roof priced once, in the window").
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/roofw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/roofw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/roofw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
says() { grep -qF -- "$2" <<<"$3" || { echo "FAIL: $1: not said: $2"; echo "$3" | head -60; exit 1; }; printf '    %s\n' "$2"; }

echo "== The job: a hip roof 40 ft by 26 ft at 5:12, scaled off a plan; nothing priced =="
"$P" new "$J" "A roof priced once (not a real job)" >/dev/null
"$P" level "$J" ground --elevation "0 ft" --height "9 ft" --status Known --source "made-up plan" >/dev/null
"$P" roof "$J" "Main roof" --points "0,0 40,0 40,26 0,26" --pitch 5:12 --eave-height "9 ft" --status Assumed --source "scaled off a made-up plan" >/dev/null
"$P" check "$J"
cp "$J" "$T/before.json"
# Four planes. On plan the two on the 40 ft eaves are (40 + 14) / 2 x 13 = 351 SF and
# the two on the 26 ft eaves 26 x 13 / 2 = 169 SF: 1,040 SF, the footprint. At 5:12
# the slope factor is 13/12: 380.25 SF and 183.0833 SF, 1,126.67 SF in all.
SHOWN="$("$P" show "$J")"
[ "$(grep -cE "= ~ surface area +380.25 SF" <<<"$SHOWN")" = 2 ] && [ "$(grep -cE "= ~ surface area +183.0833 SF" <<<"$SHOWN")" = 2 ] || { echo "FAIL: the four planes are not 380.25 SF and 183.0833 SF, two of each"; exit 1; }
echo "    four planes: 380.25 SF on the two long eaves, 183.0833 SF on the two short"

echo
echo "== The session: starter assemblies; a plane clicked; shingles; a price and a rate typed once =="
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
export MODEL_ORIGIN="20 13"               # the middle of the roof on plan: 40 by 26 ft
open_window "$J"
sleep 8; park
on "Sample assemblies"; sleep 5         # thirty assemblies, no prices
at_model 10 3.3 10.4; sleep 4              # a plane of the roof, on the model (call 250: the south plane, 10 ft east, 3.3 ft in from its eave, 10.4 ft up: 9 + 3.3 * 5 / 12)
on "Assembly"; sleep 4
shot                                     # 01 the assemblies that go on a roof plane
on "Assembly Asphalt shingle roof"; sleep 6
shot                                     # 02 on the plane clicked, and on the other three: said
sheet_at "Unit cost of Asphalt shingles on plane 1"; sleep 3
xdotool type --delay 250 -- "105/SQ"; drawn_for 3 1; xdotool key Return; drawn_for 3 5
focus
shot                                     # 03 \$105.00/SQ, \$35.00/bundle, on plane 1's shingles, and on the same line of the others
sheet_at "Production rate of Lay underlayment and shingles on plane 1"; sleep 3
shot                                     # 04 the field open: it says what could be typed
xdotool type --delay 250 -- "2 hr/SQ"; drawn_for 3 1; xdotool key Return; drawn_for 3 5
focus
shot                                     # 05 hours on every plane, from a rate said in squares
xdotool key F2; drawn_for 3 3                  # save
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
ls "$OUT" | tr '\n' ' '; echo
for n in 01 02 03 04 05; do
  [ "$OUT/$n-model.png" -nt "$T/before.json" ] && [ "$OUT/$n-sheet.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n of both windows from this run"; exit 1; }
done
echo "  10 pictures saved to $OUT (model and sheet, after each of 5 steps)"

echo
echo "== What the program said as it went =="
# Every message the window gave, in the words on the screen (crates/app/src/map.rs).
LOG="$(cat "$T/map.txt.said")"
# Whichever plane the click landed on, the other three are named.
grep -qE 'is now "Asphalt shingle roof": 5 line items added\. So are plane [1-4], plane [1-4] and plane [1-4]: the same lines on each, 20 line items in all\.' <<<"$LOG" || { echo "FAIL: the assembly was not said to go on the other three planes"; echo "$LOG"; exit 1; }
echo "    the assembly: on the plane clicked, 5 line items; so are the other three, the same lines on each, 20 in all"
# The shingles are a material of the job's price list, so the price typed on plane 1's line is the material's and the
# other three planes follow it; the window says the price list's road and names them (calls 392 and 393).
# Contract 452B2: the row buys bundles, 3 to the square, and a price typed by the square is taken: \$105.00 / 3 = \$35.00/bundle.
says "the price" "Asphalt shingles: \$35.00/bundle; \$105.00/SQ taken as \$35.00/bundle. The estimator's price for Asphalt shingles prices 4 lines on 4 things." "$LOG"
says "the other planes" "Also priced: \"Asphalt shingles\" on plane 2; \"Asphalt shingles\" on plane 3; \"Asphalt shingles\" on plane 4." "$LOG"
says "the rate" "Plane 1: production rate of \"Lay underlayment and shingles\" set to 2 hr/SQ. The same line on plane 2, plane 3 and plane 4 had the same rate: they take it too." "$LOG"

echo
echo "== What the session left in the saved job =="
"$P" check "$J"
AFTER="$("$P" estimate "$J" | tr -s ' ')"
# Shingles by the bundle, 3 to the square, with 15 % waste (contract 452B2; 3.8025 and 1.8308 SQ, \$399.26 and \$192.23,
# before it): 380.25 SF is 3.8025 SQ, x 1.15 = 4.3729, x 3 = 13.1187 bundles, at \$35.00 \$459.15; 183.0833 SF is 1.8308 SQ,
# 2.1054, 6.3162 bundles, \$221.07. Two of each: \$1,360.44; 38.8698 bundles, 39 bought once for the roof. Laying at 2 hr
# a square is 0.02 hr/SF: 380.25 x 0.02 = 7.6050 hr, and 183.0833 x 0.02 = 3.6617 hr.
# Everything rests on a roof scaled off a plan, so every figure is flagged.
[ "$(grep -cF "Asphalt shingles ~13.1187 bundles ~\$35.00/bundle ~\$459.15" <<<"$AFTER")" = 2 ] || { echo "FAIL: not two planes of 13.1187 bundles at \$35.00"; echo "$AFTER" | head -50; exit 1; }
[ "$(grep -cF "Asphalt shingles ~6.3162 bundles ~\$35.00/bundle ~\$221.07" <<<"$AFTER")" = 2 ] || { echo "FAIL: not two planes of 6.3162 bundles at \$35.00"; echo "$AFTER" | head -50; exit 1; }
echo "    shingles: 13.1187 bundles and \$459.15 on two planes, 6.3162 bundles and \$221.07 on two"
[ "$(grep -cF "Lay underlayment and shingles ~7.605 hr" <<<"$AFTER")" = 2 ] && [ "$(grep -cF "Lay underlayment and shingles ~3.6617 hr" <<<"$AFTER")" = 2 ] || { echo "FAIL: the hours are not 7.6050 and 3.6617, two planes each"; echo "$AFTER" | head -50; exit 1; }
echo "    laying: 7.6050 hr on two planes, 3.6617 hr on two"
python3 - "$J" <<'PY'
import sys, json
data = json.load(open(sys.argv[1]))["data"]
d = [e for e in data if e["path"].startswith("plane")]
ok = len(d) == 4
# The shingles' price is the material's (call 392): one material, typed at $105.00/SQ and held at $35.00/bundle (contract 452B2), Assumed, entered on screen; each plane's
# line is made of it and carries no price of its own (call 393).
at = [e["attributes"]["pl::supply"]["price"] for e in data if e["path"].startswith("material")]
at = [p for p in at if p["value"] == 35.0]
ok = ok and len(at) == 1 and at[0]["unit"] == "$/bundle" and at[0]["status"] == "Assumed" and "entered on screen" in at[0]["source"] and "typed as $105.00/SQ" in at[0]["source"]
for e in d:
    lines = {l["description"]: l for l in e["attributes"]["pl::cost"]["lines"]}
    shingles, rate = lines["Asphalt shingles"], lines["Lay underlayment and shingles"]["order"]["factor"]
    ok = ok and len(lines) == 5 and shingles.get("made_of") == "Asphalt shingles" and (shingles.get("unit_cost") or {}).get("value") is None
    ok = ok and abs(rate["value"] - 0.02) < 1e-12 and rate["unit"] == "hr/SF" and rate["status"] == "Assumed"
print("    in the file: 4 planes, 5 lines each; shingles $105.00/SQ, $35.00/bundle, Assumed, entered on screen; laying 0.02 hr/SF Assumed" if ok else "    in the file: not as typed")
sys.exit(0 if ok else 1)
PY
echo "  PASS: an assembly given to one plane went on the whole roof and said so, a price typed once priced the shingles of all four planes, a rate said in squares gave each plane its hours, and the saved job says the same"

echo
echo "== A roof drawn on walls has eaves (call 487; the figures by hand in demos/roofw.md, part 2) =="
E="$T/eaves.json"; EAVES_OUT="$OUT/eaves"; mkdir -p "$EAVES_OUT"
A=(--status Assumed --source "made-up plan")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
"$P" new "$E" "A roof with eaves (not a real job)" >/dev/null
S="$(made "$("$P" level "$E" ground --elevation "0 ft" --height "8 ft" "${A[@]}")")"
WT="$(made "$("$P" type "$E" wall "wall 6 in" --thickness "6 in" "${A[@]}")")"
"$P" wall "$E" "$S" "$WT" --points "0,0 40,0 40,26 0,26" --closed --height "8 ft" "${A[@]}" >/dev/null
cp "$E" "$T/by-hand.json"
"$P" roof "$T/by-hand.json" "roof" --points "-1.25,-1.25 41.25,-1.25 41.25,27.25 -1.25,27.25" --pitch 6:12 --eave-height "8 ft" "${A[@]}" >/dev/null
rm -f "$T/map.txt.said" "$T/missing.txt"
cat > "$T/eaves.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$EAVES_OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
open_window "$E"
sleep 8
on "Plan"; sleep 4
tool "Roof" "6:12, 8 ft"                 # the overhang is left as the tool offers it
found model "Overhang field" > "$T/overhang-field.txt"
shot                                     # 01 the tool's bar: pitch, eave height, overhang
at 0 0; at 40 0; at 40 26; at 0 26       # the walls' corners in turn
at 0 0                                   # and the first again
sleep 4; park
shot                                     # 02 the roof on the plan, past the walls
on "3D"; sleep 8
shot                                     # 03 the house: no wall top above the roofing
xdotool key F2; drawn_for 3 3            # save
close_window
SESSION
chmod +x "$T/eaves.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/eaves.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
for n in 01 02 03; do
  [ "$EAVES_OUT/$n-model.png" -nt "$T/by-hand.json" ] || { echo "FAIL: no picture $n of the roof with eaves from this run"; exit 1; }
done
[ -s "$T/overhang-field.txt" ] || { echo "FAIL: the Roof tool's bar has no Overhang field"; exit 1; }
says "the message" "overhang 1 ft" "$(cat "$T/map.txt.said")"
"$P" check "$E"
python3 - "$E" "$T/by-hand.json" <<'PY'
import json, sys
def roof(path):
    data = json.load(open(path))["data"]
    of = lambda k: [e["attributes"]["pl::measure"] for e in data if e["attributes"].get("pl::class") == k]
    total = lambda k, name: (len(of(k)), round(sum(m[name]["value"] for m in of(k)), 2))
    return {"planes": total("RoofPlane", "surface_area"), "eaves": total("Eave", "true_length"), "ridge": total("Ridge", "true_length"), "hips": total("Hip", "true_length")}
want = {"planes": (4, 1354.22), "eaves": (4, 142.0), "ridge": (1, 14.0), "hips": (4, 85.5)}
drawn, verb = roof(sys.argv[1]), roof(sys.argv[2])
for k in want:
    print("    %-8s by hand %-14s drawn %-14s the command line's roof %s" % (k, want[k], drawn[k], verb[k]))
if not (drawn == want == verb):
    print("FAIL: the roof drawn is not the one worked by hand"); sys.exit(1)
points = [e["attributes"]["pl::footprint"]["points"] for e in json.load(open(sys.argv[1]))["data"] if "pl::footprint" in e["attributes"]][0]
if points["status"] != "Assumed" or not points["source"].endswith("overhang 1 ft from the walls' outside face, the tool's starting figure"):
    print("FAIL: the outline does not say its overhang:", points["status"], points["source"]); sys.exit(1)
print("    the outline is Assumed and says: " + points["source"])
PY
TRIM="$("$P" trim "$E")"
[ "$(grep -cE 'eave [1-4] .*, ~1 ft overhang' <<<"$TRIM")" = 4 ] || { echo "FAIL: not 1 ft of overhang on each of the four eaves"; echo "$TRIM" | head -20; exit 1; }
echo "    trim: 1 ft of overhang on each of the four eaves"
echo "  PASS: a roof drawn on the walls went out past their outside faces by the overhang the tool offers, and is the roof the command line makes there"
