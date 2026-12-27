#!/usr/bin/env bash
# One road for the walls found on a drawn sheet (DECISIONS.md calls 357 M3, 366). Run from the root:
#   demos/sheetroad.sh                                                          against the kept record, demos/sheetroad-was.txt
#   BUILDOS_OLD=<a folder holding the program as it was> demos/sheetroad.sh   against that program itself, and the record against it
#   BUILDOS_OLD=<that folder> SHEETROAD_KEEP=1 demos/sheetroad.sh             writes the record from that program
#
# Written before the move, from demos/sheetroad.md. Three made-up sheets (A: demos/bandwalls.py, B: demos/wallruns.py,
# C: the plan set the program writes itself, as demos/planwalls.sh makes it), each brought into an empty job and scaled as its own
# demonstration does. The same commands are given to the program as it was (BUILDOS_OLD, a folder holding `plumbline`) and to the
# program as it is (BUILDOS_BIN, or target/debug), each on its own copy of the job, and what each said (words and exit) and the
# job file each left are compared byte for byte. Where the program as it was is not at hand (a clean clone, tools/check.sh), what
# it said and left is in demos/sheetroad-was.txt, a line for each comparison (the reply's and the job file's sha256, the day a job
# is stamped with set aside, and the exit), and the program as it is is held to that. Lines s1 to s7 are that; s8 is a test beside the command line's (crates/cli/tests/sheetroad.rs). Python 3, standard library only.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
NEW="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
WAS=demos/sheetroad-was.txt
if [ -n "${BUILDOS_OLD:-}" ]; then
  [ -x "$BUILDOS_OLD/plumbline" ] || { echo "FAIL: BUILDOS_OLD must be a folder holding the program as it was"; exit 1; }
  OLD="$BUILDOS_OLD/plumbline"; HAVE_OLD=1
else
  [ -s "$WAS" ] || { echo "FAIL: $WAS is not there, and BUILDOS_OLD names no program as it was"; exit 1; }
  OLD="$NEW"; HAVE_OLD=0; echo "against the kept record $WAS (the program as it was is not at hand)"
fi
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
echo 0 > "$T/count"
sum() { sha256sum | cut -c1-16; }
# A job file with the day it was stamped set aside, and the program as it was, where its header names it (its id and its author),
# read with the name the program has now, as a reply is (calls 405, 409).
job_sum() { grep -v '"timestamp"' "$1" | sed -E "s/^(    \"(id|author)\": \")$(basename "$OLD")\b/\1$(basename "$NEW")/" | sum; }
A=(--status Assumed --source "made-up sheet")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
FAILS=0
# said <line> <what>: a line of the demonstration, PASS or FAIL.
verdict() { if [ "$2" = ok ]; then echo "$1 PASS: $3"; else echo "$1 FAIL: $3"; FAILS=$((FAILS + 1)); fi; }

# A template is a folder holding job.json and its sheet; each comparison runs both programs on fresh copies of it.
mk() { # name sheet.pdf drawing-page: a folder $T/<name> with an empty job and the sheet brought in; prints nothing, sets D_<name>
  local name=$1 sheet=$2 page=${3:-1}
  mkdir -p "$T/$name"; cp "$sheet" "$T/$name/sheet.pdf"
  ( cd "$T/$name" && "$OLD" new job.json "A made-up building (not a real job)" >/dev/null &&
    L=$(made "$("$OLD" level job.json "First floor" --elevation "0 ft" --height "9 ft" "${A[@]}")") &&
    made "$("$OLD" drawing job.json "$L" "Made-up plan" --file sheet.pdf --page "$page" "${A[@]}")" > drawing.txt )
}
calib() { # name from to distance [status]
  ( cd "$T/$1" && "$OLD" calibrate job.json "$(cat drawing.txt)" --from "$2" --to "$3" --distance "$4" --status "${5:-Assumed}" --source "${6:-made-up sheet}" >/dev/null ) || echo "FAIL: the scale of $1 was not set"
}
# cmp <line> <what> <template> <wanted word or ""> <args after find-walls job drawing>
same() {
  local line=$1 what=$2 tpl=$3 want=$4; shift 4
  rm -rf "$T/o" "$T/n"; cp -r "$T/$tpl" "$T/o"; cp -r "$T/$tpl" "$T/n"
  local d; d=$(cat "$T/$tpl/drawing.txt")
  ( cd "$T/o" && "$OLD" find-walls job.json "$d" "$@" > ../o.out 2>&1; echo $? > ../o.code )
  # The program as it was says its own name in a reply; it is read with the name the program has now (call 405).
  sed -i "s/\\b$(basename "$OLD")\\b/$(basename "$NEW")/g" "$T/o.out"
  ( cd "$T/n" && "$NEW" find-walls job.json "$d" "$@" > ../n.out 2>&1; echo $? > ../n.code )
  local ok=ok why=""
  # Counted in a file: some comparisons are made inside a group of their own, where a count kept in the shell is lost.
  local N; N=$(( $(cat "$T/count") + 1 )); echo "$N" > "$T/count"
  if [ "$HAVE_OLD" = 1 ]; then
    cmp -s "$T/o.out" "$T/n.out" || { ok=no; why="$why the reply differs;"; }
    cmp -s "$T/o.code" "$T/n.code" || { ok=no; why="$why the exit differs;"; }
    cmp -s "$T/o/job.json" "$T/n/job.json" || { ok=no; why="$why the job file differs;"; }
    echo "$N $line $(sum < "$T/o.out") $(cat "$T/o.code") $(job_sum "$T/o/job.json")" >> "$T/was.txt"
  else
    local kept; kept="$(sed -n "${N}p" "$WAS")"
    local now="$N $line $(sum < "$T/n.out") $(cat "$T/n.code") $(job_sum "$T/n/job.json")"
    [ "$kept" = "$now" ] || { ok=no; why="$why not as the kept record has it (kept: $kept; now: $now);"; }
  fi
  cmp -s "$T/$tpl/job.json" "$T/n/job.json" && JOBSAME=1 || JOBSAME=0
  if [ -n "$want" ] && ! grep -qF -- "$want" "$T/o.out"; then ok=no; why="$why the program as it was did not say \"$want\" (the line proves nothing);"; fi
  if [ "$ok" = no ]; then diff "$T/o.out" "$T/n.out" | head -8 | cut -c1-200; fi
  verdict "$line" "$ok" "$what: $(wc -c < "$T/n.out") bytes of reply, exit $(cat "$T/n.code")$why"
}

python3 demos/bandwalls.py "$T/a.pdf" || { echo "FAIL: sheet A was not drawn"; exit 1; }
python3 demos/wallruns.py "$T/b.pdf" || { echo "FAIL: sheet B was not drawn"; exit 1; }
# Sheet C: the house of demos/planwalls.sh (36 by 16 ft, a door and a window), its proposed plan (page 3) as a drawing.
K=(--status Known --source "made-up survey")
JA="$T/jobc.json"; "$OLD" new "$JA" "A house to draw (not a real job)" >/dev/null
SA="$(made "$("$OLD" level "$JA" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$OLD" type "$JA" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
DT="$(made "$("$OLD" type "$JA" door "door 3068" --width "3 ft" --height "6 ft 8 in" "${K[@]}")")"
NT="$(made "$("$OLD" type "$JA" window "window 5036" --width "5 ft" --height "3 ft 8 in" "${K[@]}")")"
read -r SOUTH EAST NORTH WEST <<<"$("$OLD" wall "$JA" "$SA" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
"$OLD" mark "$JA" "$EAST" demolish "${K[@]}" >/dev/null
"$OLD" mark "$JA" "$SOUTH" "$NORTH" "$WEST" existing "${K[@]}" >/dev/null
read -r ADDS ADDE ADDN <<<"$("$OLD" wall "$JA" "$SA" "$WT" --points "24,0 36,0 36,16 24,16" --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
"$OLD" room-line "$JA" "$SA" --points "24,0 24,16" "${K[@]}" >/dev/null
"$OLD" door "$JA" "$ADDE" "$DT" --offset "8 ft" --sill "0 ft" "${K[@]}" >/dev/null
"$OLD" window "$JA" "$SOUTH" "$NT" --offset "10.5 ft" --sill "3 ft" "${K[@]}" >/dev/null
"$OLD" room "$JA" "$SA" "Living" --at "6,8" "${K[@]}" >/dev/null
"$OLD" room "$JA" "$SA" "Kitchen" --at "30,8" "${K[@]}" >/dev/null
# The sheet is written by the program as it is: a PDF names the program that wrote it, and a job keeps its sheet's sum (call 409).
"$NEW" plan-set "$JA" "$SA" "$T/c.pdf" --date 2026-11-22 >/dev/null || { echo "FAIL: sheet C was not drawn"; exit 1; }
# (Its overall is from outside face to outside face since call 511: 36 ft 6 in, 657 points; 36 ft and 648 before. The corner is 3 in in from its end.)
overall=$("$OLD" page "$T/c.pdf" --page 3 --lines | python3 -c '
import re, sys
L = [tuple(map(float, re.findall(r"-?\d+\.\d+", l)[:4])) for l in sys.stdin if l.startswith("line ")]
H = [l for l in L if abs(l[1] - l[3]) < 1e-6 and abs(abs(l[2] - l[0]) - 657) < 0.01]
n = max(H, key=lambda l: l[1]); print("%s,%s %s,%s" % (n[0], n[1], n[2], n[3]))')
read -r CFROM CTO <<<"$overall"
CCORNER=$("$OLD" page "$T/c.pdf" --page 3 --lines | python3 -c '
import re, sys
L = [tuple(map(float, re.findall(r"-?\d+\.\d+", l)[:4])) for l in sys.stdin if l.startswith("line ")]
H = [l for l in L if abs(l[1] - l[3]) < 1e-6 and abs(l[2] - l[0]) >= 200]
top = max([l for l in H if abs(abs(l[2] - l[0]) - 657) < 0.01], key=lambda l: l[1])
x = round(min(top[0], top[2]) + 4.5, 3)
ys = sorted(set(round((a[1] + b[1]) / 2, 3) for a in H for b in H if abs(abs(a[1] - b[1]) - 9) < 0.01 and a[1] < b[1] and min(a[0], a[2]) < max(b[0], b[2]) and min(b[0], b[2]) < max(a[0], a[2])))
print("%s,%s" % (x, ys[0]))')

mk A "$T/a.pdf"; calib A "306,402" "720,402" "23 ft"
mk B "$T/b.pdf"; calib B "120,248" "264,248" "16 ft"
mk C "$T/c.pdf" 3; calib C "$CFROM" "$CTO" "36 ft 6 in"
# C is lined up with the job (its southwest corner), A and B are not: both ways the places are said are asked.
( cd "$T/C" && "$OLD" lineup job.json "$(cat drawing.txt)" --page-point "$CCORNER" --plan-point "0,0" --status Assumed --source "made-up sheet" >/dev/null ) || echo "FAIL: sheet C was not lined up"
# A sheet with a scale that is Known, to be scaled by a string (the refusal), and one with none (the sheet's own strings give it).
mk AK "$T/a.pdf"; calib AK "306,402" "720,402" "23 ft" Known "made-up survey"
mk A0 "$T/a.pdf"
# A sheet with a second drawing: a plan set's other pages are drawings of one sheet where the page holds several (sheet C page 1 is the cover).
mk C1 "$T/c.pdf" 1; calib C1 "$CFROM" "$CTO" "36 ft 6 in"

# Sheet D: two houses on one page (a plan and a second plan beside it), and sheet E: a page with no lines at all, both made here.
python3 - "$T/d.pdf" "$T/e.pdf" <<'PY'
import sys
def pdf(path, ops, w=1000, h=500):
    body = "\n".join(ops).encode("latin-1") if ops else b""
    objs = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            ("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 %d %d] /Contents 4 0 R /Resources << >> >>" % (w, h)).encode(),
            b"<< /Length %d >>\nstream\n" % len(body) + body + b"\nendstream"]
    out = bytearray(b"%PDF-1.4\n"); offs = []
    for i, o in enumerate(objs):
        offs.append(len(out)); out += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
    x = len(out); out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1)
    for o in offs: out += b"%010d 00000 n \n" % o
    out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x)
    open(path, "wb").write(out)
def house(ox, oy, w, h, t=9):
    ops = ["0 G 0.5 w"]
    for (x0, y0, x1, y1) in [(ox, oy, ox + w, oy + h), (ox + t, oy + t, ox + w - t, oy + h - t)]:
        for a, b, c, d in [(x0, y0, x1, y0), (x1, y0, x1, y1), (x1, y1, x0, y1), (x0, y1, x0, y0)]:
            ops.append("%g %g m %g %g l S" % (a, b, c, d))
    return ops
part = ["0 G 0.5 w", "240 69 m 240 303 l S", "247 69 m 247 303 l S"]
pdf(sys.argv[1], house(60, 60, 360, 252) + part + house(1000, 60, 580, 400), 1700, 600)
pdf(sys.argv[2], [])
PY
mk D "$T/d.pdf"; calib D "60,60" "420,60" "20 ft"
mk E "$T/e.pdf"; calib E "60,60" "420,60" "20 ft"

echo "=== the lines (the program as it was beside the program as it is)"
doubt() { # a wall number in doubt, as the reply says it: (--take N)
  grep -oE '\(--take [0-9]+\)' "$1" | head -1 | grep -oE '[0-9]+'
}
for s in A B C; do
  same "s1[$s]" "find-walls, sheet $s" $s "wall 1:"
done
BOXA=("--within" "5,5" "45,30"); BOXB=("--within" "13,14" "33,30"); BOXC=("--within" "-5,-5" "45,25")
same "s2[A]" "a box round the house, sheet A" A "wall 1:" "${BOXA[@]}"
same "s2[B]" "a box round the room, sheet B" B "wall 1:" "${BOXB[@]}"
same "s2[C]" "a box round the house, sheet C" C "wall 1:" "${BOXC[@]}"
same "s2[A off]" "a box half off the sheet A" A "runs off the sheet" --within "-5,0" "20,30"
same "s1[D]" "two drawings on one sheet, none chosen" D "" 
same "s1[E]" "a sheet with no lines" E "no drawn lines of its own"
same "s4[E]" "--lay on a sheet with no lines" E "no drawn lines of its own" --lay
same "s4[D none]" "--lay with two drawings and none said (refused)" D "nothing is laid" --lay
same "s4[D plan]" "--lay of one of two drawings" D "laid on" --lay --plan 1
same "s4[D plan2]" "--lay of the other of two drawings" D "laid on" --lay --plan 2
same "s4[D box]" "--lay of one of two drawings by a box" D "laid on" --lay --within "0,0" "30,25"
same "s2[A plan]" "the plan chosen by number, sheet A" A "" --plan 1
same "s3[A]" "--dimensions, sheet A" A "string 1:" --dimensions
same "s3[B]" "--dimensions, sheet B" B "" --dimensions
same "s3[C]" "--dimensions, sheet C" C "" --dimensions
same "s3[A0]" "--dimensions, sheet A without its scale" A0 "string 1:" --dimensions
same "s3[A0 by]" "--scale-by 1, sheet A without its scale" A0 "scaled by string 1" --scale-by 1
same "s3[A0 by lay]" "--scale-by 1 with --lay, sheet A without its scale" A0 "laid on" --scale-by 1 --lay
same "s3[AK by]" "--scale-by 1 on a Known scale (refused)" AK "add --anyway" --scale-by 1
same "s3[AK anyway]" "--scale-by 1 --anyway on a Known scale" AK "it replaces the scale the sheet had" --scale-by 1 --anyway
same "s3[A by 9]" "--scale-by 9 (no such string)" A0 "--scale-by 9" --scale-by 9
same "s3[A0 none]" "no scale, no --dimensions (refused)" A0 "has no scale yet" --lay
same "s4[A]" "--lay, sheet A" A "laid on First floor" --lay
same "s4[B]" "--lay, sheet B" B "laid on First floor" --lay
same "s4[C]" "--lay, sheet C" C "laid on" --lay
same "s4[A box]" "--lay in a box, sheet A" A "laid on First floor" --lay "${BOXA[@]}"
same "s4[C1]" "--lay on another page of a sheet of many" C1 "" --lay
same "s5[A]" "--lay with a door's head and a window's sill and head, sheet A" A "said when the walls were found" --lay --doors "6 ft 8 in" --windows "3 ft" "6 ft 8 in"
same "s5[B]" "--lay with heights, sheet B" B "" --lay --doors "6 ft 8 in" --windows "3 ft" "6 ft 8 in"
same "s5[C]" "--lay with heights, sheet C" C "said when the walls were found" --lay --doors "6 ft 8 in" --windows "3 ft" "6 ft 8 in"
same "s5[A doors]" "--lay with doors only, sheet A" A "laid on First floor" --lay --doors "6 ft 8 in"
same "s5[A windows]" "--lay with windows only, sheet A" A "laid on First floor" --lay --windows "3 ft" "6 ft 8 in"
# The wall in doubt on sheet A, the shelf, by the number the program gave it.
same "s6[A look]" "what is in doubt, sheet A" A "in doubt" 
cp "$T/n.out" "$T/doubt.out"
N=$(doubt "$T/doubt.out")
if [ -z "$N" ]; then verdict "s6" no "no wall in doubt was named on sheet A (--take N)"; else
  same "s6[A take]" "--lay --take $N, sheet A" A "laid on First floor" --lay --take "$N"
  same "s6[A take all]" "--lay --take 1,$N, sheet A" A "laid on First floor" --lay --take "1,$N"
fi
same "s6[A other]" "--lay --take of a wall not in doubt" A "laid on First floor" --lay --take 1
same "s7[take]" "--take 99 (refused)" A "numbered 1 to" --lay --take 99
same "s7[take0]" "--take 0 (refused)" A "numbered 1 to" --lay --take 0
same "s7[plan]" "--plan 9 (refused)" A "" --plan 9
same "s7[plan lay]" "--plan 9 with --lay (refused)" A "" --lay --plan 9
[ "$JOBSAME" = 1 ] && verdict "s7[job]" ok "the job file is untouched by --plan 9" || verdict "s7[job]" no "the job file was written by --plan 9"
same "s7[off]" "a box wholly off the sheet (refused)" A "the box lies off the sheet" --within "500,500" "510,510"
same "s7[off lay]" "a box wholly off the sheet with --lay (refused)" A "the box lies off the sheet" --lay --within "500,500" "510,510"
same "s7[take no lay]" "--take without --lay (refused)" A "they go with --lay" --take 1
same "s7[doors0]" "--doors 0 (refused)" A "a door's head is above the floor" --lay --doors "0 ft"
same "s7[win]" "--windows with its head under its sill (refused)" A "the head is above the sill" --lay --windows "6 ft" "3 ft"
same "s7[winneg]" "--windows below the floor (refused)" A "a window's sill is at the floor" --lay --windows "-1 ft" "6 ft"
same "s7[anyway]" "--anyway without --scale-by (refused)" A "goes with --scale-by" --anyway
same "s7[flag]" "a flag a drawing does not take (refused)" A "does not take" --level x
# A job laid twice: the second is refused by the model, and the job is as the first left it.
rm -rf "$T/twice"; cp -r "$T/A" "$T/twice"
( cd "$T/twice" && "$OLD" find-walls job.json "$(cat drawing.txt)" --lay >/dev/null )
same "s7[twice]" "--lay on a level that has the walls already (refused)" twice "already has" --lay
# The sheet's file changed since the drawing was made from it.
rm -rf "$T/chg"; cp -r "$T/A" "$T/chg"; printf '\n%% changed\n' >> "$T/chg/sheet.pdf"
same "s7[chg]" "a sheet whose file has changed (refused)" chg "HAS CHANGED"
same "s7[chg dims]" "--dimensions on a sheet whose file has changed (refused)" chg "HAS CHANGED" --dimensions
rm -rf "$T/gone"; cp -r "$T/A" "$T/gone"; rm "$T/gone/sheet.pdf"
same "s7[gone]" "a sheet whose file is gone (refused)" gone "cannot read the sheet's file"

N="$(cat "$T/count")"
echo "=== s8: the road called without the command line is a test, crates/cli/tests/sheetroad.rs, run with the command line's tests"
if [ "$HAVE_OLD" = 1 ]; then
  if [ "${SHEETROAD_KEEP:-}" = 1 ]; then
    cp "$T/was.txt" "$WAS"; echo "kept: $WAS written from the program in $BUILDOS_OLD ($N comparisons)"
  elif cmp -s "$T/was.txt" "$WAS"; then
    verdict "record" ok "the kept record is what the program as it was says and leaves ($N comparisons)"
  else
    verdict "record" no "the kept record $WAS is not what the program in $BUILDOS_OLD says and leaves"
  fi
elif [ "$(wc -l < "$WAS")" != "$N" ]; then
  verdict "record" no "the kept record has $(wc -l < "$WAS") comparisons and the script made $N"
fi
if [ "$FAILS" -gt 0 ]; then echo "sheetroad: $FAILS line(s) FAILED"; exit 1; fi
echo "sheetroad: every line s1 to s7 passed"
