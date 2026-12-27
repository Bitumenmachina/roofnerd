#!/usr/bin/env bash
# Walls typed by the face a plan or a tape is to: outside, inside, or center as before; each
# wall's length said; and a name already in the job said with what has it.
# demos/wallface.md has the figures worked by hand.
# Run from the repository root:  demos/wallface.sh
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
FAILED=0
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' | head -1; }
is() { if [ "$2" = "$3" ]; then printf '  PASS %-62s %s\n' "$1" "$2"; else printf '  FAIL %-62s got %s, by hand %s\n' "$1" "${2:-nothing}" "$3"; FAILED=1; fi; }
figure() { # $1 job, $2 path, $3 measure: to four places, and how sure
  python3 -I - "$1" "$2" "$3" <<'PY'
import sys, json
e = next((x for x in json.load(open(sys.argv[1]))["data"] if x["path"] == sys.argv[2]), None)
d = e and e["attributes"].get("pl::measure", {}).get(sys.argv[3])
print("none" if not d or d["value"] is None else "%s %s" % (round(d["value"], 4), d["status"]))
PY
}
line_of() { # $1 job, $2 which wall (1 the first laid), $3 value, status or source: of its center line
  python3 -I - "$1" "$2" "$3" <<'PY'
import sys, json
walls = [x["attributes"]["pl::wall"]["line"] for x in json.load(open(sys.argv[1]))["data"] if "pl::wall" in x["attributes"]]
n = int(sys.argv[2])
if n > len(walls): print("none"); sys.exit()
v = walls[n - 1][sys.argv[3]]
print(" to ".join(",".join("%g" % round(c, 4) for c in p) for p in v) if sys.argv[3] == "value" else v)
PY
}
start() { # $1 job: a level, 6 in and 12 in wall types and a slab type, into S, W, W12 and FT
  "$P" new "$1" "Walls by a face (not a real job)" >/dev/null
  S="$("$P" level "$1" ground --elevation "0 ft" --height "9 ft" "${K[@]}" | made)"
  W="$("$P" type "$1" wall "wall 6 in" --thickness "6 in" "${K[@]}" | made)"
  W12="$("$P" type "$1" wall "wall 12 in" --thickness "12 in" "${K[@]}" | made)"
  FT="$("$P" type "$1" floor "slab 4 in" --thickness "4 in" "${K[@]}" | made)"
}
wall() { local j="$1" w="$2" p="$3"; shift 3; "$P" wall "$j" "$S" "$w" --points "$p" --height "9 ft" "$@" "${K[@]}" 2>&1; }
slab() { local f; f="$("$P" floor "$1" "$S" "$FT" --walls "${K[@]}" 2>/dev/null | made)"; echo "$(figure "$1" "$f" plan_area), $(figure "$1" "$f" perimeter)"; }
says() { grep -qxF -- "$2" <<<"$1" && echo yes || { echo no; }; }
refused() { # $1 what, $2 words it says, $3 job, then the wall as typed: refused, saying so, the job as it was
  local what="$1" words="$2" j="$3" out rc; shift 3
  cp "$j" "$T/kept.json"; out="$(wall "$j" "$@")"; rc=$?
  is "$what" "$([ $rc != 0 ] && grep -qF -- "$words" <<<"$out" && cmp -s "$j" "$T/kept.json" && echo refused || echo "not so: $(head -1 <<<"$out" | cut -c1-120)")" "refused"
}

echo "== 1. A plan 40 ft by 28 ft outside to outside, 6 in walls, typed as it reads =="
J="$T/out.json"; start "$J"; OUT="$(wall "$J" "$W" "0,0 40,0 40,28 0,28" --closed --face outside)"
is "wall 1 says both its lengths" "$(says "$OUT" "  wall 1: 40 ft on its outside face, 39 ft 6 in on its center line")" "yes"
is "wall 2 says both its lengths" "$(says "$OUT" "  wall 2: 28 ft on its outside face, 27 ft 6 in on its center line")" "yes"
is "wall 1's center line" "$(line_of "$J" 1 value)" "0.25,0.25 to 39.75,0.25"
is "its source says which face the points were on" "$(line_of "$J" 1 source)" "made-up plan; points on its outside face"
is "the slab by its walls, 40 x 28, and its edge" "$(slab "$J")" "1120.0 Known, 136.0 Known"
J="$T/cw.json"; start "$J"; wall "$J" "$W" "0,28 40,28 40,0 0,0" --closed --face outside >/dev/null
is "the same typed the other way round" "$(slab "$J")" "1120.0 Known, 136.0 Known"
J="$T/again.json"; start "$J"; wall "$J" "$W" "0,0 40,0 40,28 0,28 0,0" --face outside >/dev/null
is "the same, the first corner typed again to close it" "$(slab "$J")" "1120.0 Known, 136.0 Known"

echo "== As before: the points are the center lines =="
J="$T/bare.json"; start "$J"; OUT="$(wall "$J" "$W" "0,0 40,0 40,28 0,28" --closed)"
# (Since call 515 the outside is said first where it is not the length typed: 40 ft 6 in to the corners' outside.)
is "wall 1 says its length" "$(says "$OUT" "  wall 1: 40 ft 6 in on its outside face, 40 ft on its center line")" "yes"
is "its center line is as typed" "$(line_of "$J" 1 value)" "0,0 to 40,0"
is "its source is as typed" "$(line_of "$J" 1 source)" "made-up plan"
is "the slab, 40.5 x 28.5" "$(slab "$J")" "1154.25 Known, 138.0 Known"
J="$T/center.json"; start "$J"; wall "$J" "$W" "0,0 40,0 40,28 0,28" --closed --face center >/dev/null
is "--face center is the same" "$(line_of "$J" 1 value), $(line_of "$J" 1 source), $(slab "$J")" "0,0 to 40,0, made-up plan, 1154.25 Known, 138.0 Known"

echo "== 2. The same house, its front wall 12 in thick =="
J="$T/front.json"; start "$J"
wall "$J" "$W12" "0,0 40,0" --face outside --side left >/dev/null
wall "$J" "$W" "40,0 40,28 0,28 0,0" --face outside --side left >/dev/null
is "the front's center line, 6 in back" "$(line_of "$J" 1 value)" "0,0.5 to 40,0.5"
is "the slab, still 40 x 28" "$(slab "$J")" "1120.0 Known, 136.0 Known"
R="$("$P" room "$J" "$S" Whole --at "20,14" "${K[@]}" | made)"
is "the room inside, 39 x 26.5" "$(figure "$J" "$R" floor_area)" "1033.5 Known"

echo "== 3. A remodel measured inside =="
J="$T/in.json"; start "$J"; OUT="$(wall "$J" "$W" "0,0 14,0 14,12 0,12" --closed --face inside)"
is "wall 1 says both its lengths" "$(says "$OUT" "  wall 1: 15 ft on its outside face, 14 ft on its inside face, 14 ft 6 in on its center line")" "yes"
R="$("$P" room "$J" "$S" Bath --at "7,6" "${K[@]}" | made)"
is "the room is as measured, 14 x 12" "$(figure "$J" "$R" floor_area)" "168.0 Known"
is "a slab under it, 15 x 13" "$(slab "$J")" "195.0 Known, 56.0 Known"
J="$T/ell.json"; start "$J"; wall "$J" "$W" "0,0 20,0 20,10 12,10 12,16 0,16" --closed --face inside >/dev/null
R="$("$P" room "$J" "$S" Den --at "6,6" "${K[@]}" | made)"
is "an L, 20 x 10 and 12 x 6" "$(figure "$J" "$R" floor_area)" "272.0 Known"

echo "== 4. An open run =="
J="$T/left.json"; start "$J"
refused "with no side said" "--side left or --side right" "$J" "$W" "0,0 20,0 20,10" --face outside
OUT="$(wall "$J" "$W" "0,0 20,0 20,10" --face outside --side left)"
is "walls to the left: wall 1" "$(says "$OUT" "  wall 1: 20 ft on its outside face, 19 ft 9 in on its center line")" "yes"
is "walls to the left: wall 2" "$(says "$OUT" "  wall 2: 10 ft on its outside face, 9 ft 9 in on its center line")" "yes"
is "their center lines" "$(line_of "$J" 1 value); $(line_of "$J" 2 value)" "0,0.25 to 19.75,0.25; 19.75,0.25 to 19.75,10"
J="$T/right.json"; start "$J"; OUT="$(wall "$J" "$W" "0,0 20,0 20,10" --face outside --side right)"
is "walls to the right: wall 1" "$(says "$OUT" "  wall 1: 20 ft on its outside face, 20 ft 3 in on its center line")" "yes"
is "their center lines" "$(line_of "$J" 1 value); $(line_of "$J" 2 value)" "0,-0.25 to 20.25,-0.25; 20.25,-0.25 to 20.25,10"

echo "== 5. How sure: Known points on a wall whose thickness is Assumed =="
J="$T/sure.json"; start "$J"
WA="$("$P" type "$J" wall "wall 8 in" --thickness "8 in" --status Assumed --source "a guess" | made)"
wall "$J" "$WA" "0,0 40,0 40,28 0,28" --closed --face outside >/dev/null
is "the center line is Assumed" "$(line_of "$J" 1 status)" "Assumed"
is "and says why" "$(line_of "$J" 1 source)" "made-up plan; points on its outside face, its thickness Assumed"

echo "== 6. Refused, the job as it was =="
J="$T/no.json"; start "$J"
refused "a side said of a closed run" "--side is for an open run" "$J" "$W" "0,0 40,0 40,28 0,28" --closed --face outside --side left
refused "a side with no face" "--side goes with --face" "$J" "$W" "0,0 40,0" --side left
refused "a side with the center" "--side goes with --face" "$J" "$W" "0,0 40,0" --face center --side left
refused "a face that is not one" "outside, inside or center" "$J" "$W" "0,0 40,0" --face front --side left
refused "a run that crosses itself" "crosses itself" "$J" "$W" "0,0 20,20 20,0 0,20" --closed --face outside
refused "a bump too narrow for its walls" "too short for a wall 6 in thick" "$J" "$W" "0,0 20,0 20,10 10.2,10 10.2,11 10,11 10,10 0,10" --closed --face outside

echo "== The verb list =="
is "says the points are on the center line unless --face is given" "$("$P" wall 2>&1 | grep '^  buildos wall <file>' | grep -F -- '--face outside|inside|center' | grep -cF 'center line unless --face')" "1"

echo "== 7. A name already in the job =="
J="$T/name.json"; start "$J"
F="$("$P" type "$J" floor "Slab on grade, 4 in" --thickness "4 in" "${K[@]}" | made)"; cp "$J" "$T/kept.json"
OUT="$("$P" import assemblies "$J" starter 2>&1)"
is "the starter's refusal names what the job has" "$(grep -cF "\"Slab on grade, 4 in\" is the job's floor type ($F): rename one of them" <<<"$OUT")" "1"
is "and the job is as it was" "$(cmp -s "$J" "$T/kept.json" && echo yes || echo no)" "yes"
OUT="$("$P" type "$J" wall "Slab on grade, 4 in" --thickness "6 in" "${K[@]}" 2>&1)"
is "so does a second type of the name" "$(grep -cF "\"Slab on grade, 4 in\" is the job's floor type ($F): rename one of them" <<<"$OUT")" "1"

echo
if [ "$FAILED" = 0 ]; then echo "PASS: walls typed by their outside or inside face come to the figures as dimensioned"; else echo "FAIL: see above"; exit 1; fi
