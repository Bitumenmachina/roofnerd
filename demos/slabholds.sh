#!/usr/bin/env bash
# A floor by its walls holds what it rests on, and a wall typed by a face holds that face
# (contract 452C4, calls 466 and 470). demos/slabholds.md has the figures worked by hand.
# Run from the repository root:  demos/slabholds.sh
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
G=(--status Assumed --source "made-up guess")
FAILED=0
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' | head -1; }
is() { if [ "$2" = "$3" ]; then printf '  PASS %-66s %s\n' "$1" "$2"; else printf '  FAIL %-66s got %s, by hand %s\n' "$1" "$2" "$3"; FAILED=1; fi; }
says() { local what="$1" text="$2" ok=yes; shift 2; for s in "$@"; do grep -qF -- "$s" <<<"$text" || { ok="no: $s"; break; }; done; is "$what" "$ok" yes; [ "$ok" = yes ] || sed 's/^/       | /' <<<"$text" | head -12; }
silent() { if grep -qF -- "$3" <<<"$2"; then is "$1" "says: $3" silent; else is "$1" silent silent; fi; }
fig() { python3 -I - "$1" "$2" <<'PY'
import sys, json
e = next((x for x in json.load(open(sys.argv[1]))["data"] if x["path"] == sys.argv[2]), None)
m = e and e["attributes"].get("pl::measure", {})
key = "plan_area" if m and "plan_area" in m else "floor_area"
if not m: print("no floor")
elif key == "floor_area": print("%s SF %s" % (round(m[key]["value"], 4), m[key]["status"]))
else: print("%s SF %s LF %s" % (round(m["plan_area"]["value"], 4), round(m["perimeter"]["value"], 4), m["plan_area"]["status"]))
PY
}
line() { python3 -I -c 'import json,sys;e=next(x for x in json.load(open(sys.argv[1]))["data"] if x["path"]==sys.argv[2]);print(" ".join("%s,%s"%(round(p[0],4),round(p[1],4)) for p in e["attributes"]["pl::wall"]["line"]["value"]))' "$1" "$2"; }
start() { rm -f "$1"; "$P" new "$1" "Made up (not a real job)" >/dev/null
  S="$("$P" level "$1" ground --elevation "0 ft" --height "9 ft" "${K[@]}" | made)"
  W="$("$P" type "$1" wall "2x6 wall" --thickness "6 in" "${K[@]}" | made)"
  FT="$("$P" type "$1" floor "House slab, 4 in" --thickness "4 in" "${K[@]}" | made)"; }
ftype() { "$P" type "$J" floor "$1" --thickness "${2:-4 in}" "${K[@]}" | made; }
wall() { "$P" wall "$J" "$S" "$W" --points "$1" ${2:+$2} --height "9 ft" "${K[@]}"; }
house() { start "$J"; wall "0,0 32,0 32,24 0,24" --closed >/dev/null; }
lay() { OUT="$("$P" floor "$J" "${ON:-$S}" "$FT" --walls "$@" 2>&1)"; RC=$?; F="$(made <<<"$OUT")"; }
J="$T/a.json"

echo "== 1. No surer than its walls, or than how it was laid =="
house; lay "${G[@]}"
is "laid as a guess" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Assumed"
"$P" measure "$J" "$W" "wall thickness" "8 in" --source tape >/dev/null
is "the walls taped 8 in: a guess still" "$(fig "$J" "$F" | awk '{printf "%.2f %.2f %s", $1, $3, $5}')" "805.78 114.67 Assumed"
house; lay "${K[@]}"
"$P" set "$J" "$F" edge center "${G[@]}" >/dev/null
is "set edge given as Assumed is Assumed" "$(fig "$J" "$F")" "768.0 SF 112.0 LF Assumed"
"$P" set "$J" "$F" edge outside "${K[@]}" >/dev/null
is "and said Known, Known" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Known"

echo "== 2. A wall typed by a face holds that face =="
start "$J"; OUT="$("$P" wall "$J" "$S" "$W" --points "0,0 40,0 40,28 0,28" --closed --face outside --height "9 ft" "${K[@]}")"
FRONT="$(grep -oE 'wall-[0-9]+' <<<"$OUT" | head -1)"; lay "${K[@]}"
is "as dimensioned, 40 x 28 outside" "$(fig "$J" "$F")" "1120.0 SF 136.0 LF Known"
OUT="$("$P" measure "$J" "$W" "wall thickness" "8 in" --source tape)"
is "taped 8 in: 40 x 28 still" "$(fig "$J" "$F")" "1120.0 SF 136.0 LF Known"
is "the front's center line moved in to 4 in" "$(line "$J" "$FRONT")" "0.3333,0.3333 39.6667,0.3333"
says "the reply says the walls kept their face" "$OUT" "kept on the outside face"
says "it reads and saves back the same" "$("$P" check "$J")" "job checks out"
start "$J"; "$P" wall "$J" "$S" "$W" --points "0,0 14,0 14,12 0,12" --closed --face inside --height "9 ft" "${K[@]}" >/dev/null
R="$("$P" room "$J" "$S" "den" --at "7,6" "${K[@]}" | made)"
is "a room 14 x 12 inside" "$(fig "$J" "$R")" "168.0 SF Known"
"$P" measure "$J" "$W" "wall thickness" "8 in" --source tape >/dev/null
is "taped 8 in: 14 x 12 still" "$(fig "$J" "$R")" "168.0 SF Known"

echo "== 3. It follows because the job says so, never by the words of a source =="
house; OUT="$("$P" floor "$J" "$S" "$FT" --points "0,0 32,0 32,24 0,24" --status Known --source "the outside face of the walls on ground, per plan")"; F="$(made <<<"$OUT")"
silent "typed corners are not said to be to a face" "$OUT" "to the outside face"
"$P" measure "$J" "$W" "wall thickness" "10 in" --source tape >/dev/null
is "typed corners do not move" "$(fig "$J" "$F")" "768.0 SF 112.0 LF Known"
house; lay "${K[@]}"
is "a floor by its walls says it in the job" "$(python3 -I -c 'import json,sys;print(next("yes" if x["attributes"]["pl::floor"].get("by_walls") else "no" for x in json.load(open(sys.argv[1]))["data"] if "pl::floor" in x["attributes"]))' "$J")" yes

echo "== 4. A line guessed from a word is Assumed, and asked =="
house; FT="$(ftype 'Wood floor')"; lay "${K[@]}"
is "a framed floor to the outside face, as a slab is" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Assumed"
says "unpriced, the list asks which line too" "$("$P" vif "$J")" "floor 1" "edge"
"$P" line "$J" "$F" "Finish" plan_area --cost-type material >/dev/null; "$P" set "$J" "$F" unit_cost '$2.00/SF' --line Finish "${K[@]}" >/dev/null
OUT="$("$P" vif "$J")"
says "the list asks which line, with its dollars" "$OUT" "edge" '$1,592.50'
OUT="$("$P" set "$J" "$F" edge center "${K[@]}")"
is "answered Known" "$(fig "$J" "$F")" "768.0 SF 112.0 LF Known"
silent "and asked no more" "$("$P" vif "$J")" "edge"
house; FT="$(ftype 'SOG, 4 in')"; lay "${K[@]}"
is "a slab by its name is no guess" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Known"

echo "== 12. A floor that says neither: by where it is =="
house; FT="$(ftype 'floor 4 in')"; lay "${K[@]}"
is "on the lowest level, a slab" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Assumed"
"$P" export ifc "$J" "$T/p.ifc" >/dev/null
is "and it goes out as a slab on grade" "$(grep -c 'IFCSLAB(.*\.BASESLAB\.)' "$T/p.ifc")" 1
OUT="$("$P" measure "$J" "$FT" "floor thickness" "12 in" --source tape --anyway)"
is "its type taped 12 in: framed, and where it was" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Assumed"
silent "and no change of its area is said" "$OUT" "768 SF"
"$P" export ifc "$J" "$T/p.ifc" >/dev/null
is "and no slab on grade" "$(grep -c 'IFCSLAB(.*\.BASESLAB\.)' "$T/p.ifc")" 0
house; FT="$(ftype 'Floor, 6 in' '6 in')"; lay "${K[@]}"
is "6 in is still a slab" "$(fig "$J" "$F" | cut -d' ' -f1-2)" "796.25 SF"
house; FT="$(ftype 'Floor, 12 in' '12 in')"; lay "${K[@]}"
is "12 in is framed, to the same line" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Assumed"
start "$J"; wall "0,0 32,0 32,24 0,24" --closed >/dev/null
ON="$("$P" level "$J" second --elevation "10 ft" --height "9 ft" "${K[@]}" | made)"
"$P" wall "$J" "$ON" "$W" --points "0,0 32,0 32,24 0,24" --closed --height "9 ft" "${K[@]}" >/dev/null
FT="$(ftype 'floor 4 in')"; lay "${K[@]}"
is "on a level with one below, framed, to the same line" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Assumed"
unset ON

echo "== 5. The words of the trade =="
word() { house; FT="$(ftype "$1")"; lay "${K[@]}"; is "$1" "$(fig "$J" "$F")" "796.25 SF 114.0 LF $2"; }   # a slab by its name is no guess, a framed floor's line is one
for n in "SOG 4 in" 'S.O.G. 4"' "Conc. 4 in" "4in conc." "Flatwork, 4 in" "Monolithic pour" "Basement floor" "Garage, 4 in" "Garage"; do word "$n" Known; done
for n in "Lightweight concrete topping on 2x10 joists" "Concrete tile on 2x10 joists" "Plank floor on concrete beams" "Joist floor, walk-off mat" "Non-slab wood floor" "I-joist floor" "Floor truss, 14 in"; do word "$n" Assumed; done
house; FT="$(ftype 'SOG 4 in')"; lay "${K[@]}"; "$P" export ifc "$J" "$T/s.ifc" >/dev/null
is "a SOG goes out as a slab on grade" "$(grep -c 'IFCSLAB(.*\.BASESLAB\.)' "$T/s.ifc")" 1

echo "== 6. A slab assembly on the floor itself =="
start "$J"; "$P" level "$J" basement --elevation "-9 ft" --height "9 ft" "${K[@]}" >/dev/null
wall "0,0 32,0 32,24 0,24" --closed >/dev/null; "$P" import assemblies "$J" starter >/dev/null
FT="$(ftype 'Lower level floor' '6 in')"; lay "${K[@]}"
is "on a level over another, to the outside face, a guess" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Assumed"
OUT="$("$P" apply "$J" "$F" "Slab on grade, by its thickness" --source "made up")"
is "the assembly says it is a slab: no guess" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Known"
says "and says so" "$OUT" "outside face" "796.25 SF" "now Known"

echo "== 8. Walls that part in two =="
start "$J"; wall "0,0 32,0 32,24 0,24" --closed >/dev/null; OUT="$(wall "32,0 40,0")"; LINK="$(grep -oE 'wall-[0-9]+' <<<"$OUT" | head -1)"; wall "32,24 40,24" >/dev/null; wall "40,0 60,0 60,24 40,24" --closed >/dev/null; lay "${K[@]}"
is "a house with a link to a second part, 60.5 x 24.5" "$(fig "$J" "$F")" "1482.25 SF 170.0 LF Known"
OUT="$("$P" remove "$J" "$LINK")"
is "the link out: the larger keeps the floor" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Known"
says "and the other is said to have none" "$OUT" "502.25 SF" "no floor"

echo "== 9. An opening left in a floor is held by its point =="
start "$J"; wall "0,0 40,0 40,40 0,40" --closed >/dev/null; OUT="$(wall "15,15 25,15 25,25 15,25" --closed)"; EAST="$(grep -oE 'wall-[0-9]+' <<<"$OUT" | sed -n 2p)"; lay --open "20,20" "${K[@]}"
is "a court left open" "$(fig "$J" "$F")" "1550.0 SF 200.0 LF Known"
"$P" remove "$J" "$EAST" >/dev/null
is "its east wall out: the court is in the floor" "$(fig "$J" "$F")" "1640.25 SF 162.0 LF Known"
W8="$("$P" type "$J" wall "8 in wall" --thickness "8 in" "${K[@]}" | made)"
OUT="$("$P" wall "$J" "$S" "$W8" --points "25,15 25,25" --height "9 ft" "${K[@]}")"
is "drawn again: open again, 9'-5\" x 9'-6\" (89.4583 SF off)" "$(fig "$J" "$F" | awk '{printf "%.2f %.2f %s", $1, $3, $5}')" "1550.79 199.83 Known"
says "and said" "$OUT" "left open"

echo "== 11. Points in feet and inches =="
start "$J"; OUT="$("$P" wall "$J" "$S" "$W" --points "0,0 38'-5\",0 38'-5\",27'-9 1/2\" 0,27'-9 1/2\"" --closed --face outside --height "9 ft" "${K[@]}" 2>&1)"; lay "${K[@]}"
is "38'-5\" x 27'-9 1/2\" outside" "$(fig "$J" "$F" | awk '{printf "%.2f %s", $1, $5}')" "1067.66 Known"

echo
if [ "$FAILED" = 0 ]; then echo "PASS: a floor by its walls holds what it rests on"; else echo "FAIL: see above"; exit 1; fi
