#!/usr/bin/env bash
# A maker's OBJ or STEP model imported as an item (call 307, piece F1b, contract 301F1b). At the command line. Written to demos/maker-shape.md,
# whose figures are worked by hand; every file is made up and kept in demos/maker-shape/. By hand (a length as the program shows one, to the
# sixteenth of an inch):
#  1. `kind` says "a maker's model" of range-hood.obj and of base-box.step.
#  2. range-hood.obj, --as equipment --unit cm --up y: 76.2 / 2.54 = 30 wide, 50.8 / 2.54 = 20 deep (z), 45.72 / 2.54 = 18 high (y); each Assumed,
#     naming the file, "the extent of its body" and that the unit was said by the person; 12 triangles; maker and model Unknown.
#  3. The same, no --unit, as "Hood, no unit": the three sizes Unknown; the body as it lies, 76.2 x 45.72 x 50.8; how to say the unit.
#  4. No --as: refused; the job byte for byte what it was.
#  5. base-box.step, 600 x 500 x 850 mm: 23.622 = 23 5/8, 19.685 = 19 11/16, 33.465 = 33 7/16 in; 1 solid, 6 faces.
#  6. hinge-leaf.step, 100 x 45 x 10 mm: 3.937 = 3 15/16, 1.772 = 1 3/4, 0.394 = 3/8 in; 12 faces.
#  7. cut-short.step: refused in the reader's own words; the job byte for byte what it was.
#  8. base-box.step again, same name: refused by name; the job byte for byte what it was.
#  9. A level made and "Base box" placed: takeoff counts 1 furnishing; estimate and check run.
# 10. The saved job is read back and written again byte for byte (check says so).
# 11 to 13 (call 310) and 14 to 18 (call 312): the page has each, with its figures.
# Also: --unit on a file that states its unit is refused with the reason.
# The program shows an item's size in decimals of an inch (23.622 in, which is 23 5/8 to the sixteenth), not in sixteenths: the checks say what it shows.
# Run from the repository root:  demos/maker-shape.sh   Every step fails the script if the program does not say what it expects.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet -p plumbline; fi
P="${PLUMBLINE_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/plumbline"
F="$PWD/demos/maker-shape"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source "made-up job")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
lacks() { if grep -qF -- "$2" "$1"; then echo "FAIL: it says what it should not: $2"; cat "$1"; exit 1; fi; printf '    (not said: %s)\n' "$2"; }
same() { cmp "$1" "$2" || { echo "FAIL: the job changed"; exit 1; }; printf '    the job is the same, byte for byte\n'; }
newjob() { "$P" new "$1" "A job (not a real one)" >/dev/null; }

echo "== 1. What each file is said to be =="
"$P" kind "$F/range-hood.obj" "$F/base-box.step" > "$T/1.txt"
cat "$T/1.txt"
says "$T/1.txt" "range-hood.obj: a maker's model"
says "$T/1.txt" "base-box.step: a maker's model"

echo "== 2. The OBJ, said to be cm and to stand on y: 30 x 20 x 18 in, each Assumed =="
J="$T/j.json"; newjob "$J"
"$P" import maker-model "$J" "$F/range-hood.obj" --as equipment --unit cm --up y > "$T/2.txt"
cat "$T/2.txt"
says "$T/2.txt" "range-hood, a piece of equipment (as you said)"
says "$T/2.txt" "~ width   30 in"
says "$T/2.txt" "~ depth   20 in"
says "$T/2.txt" "~ height  18 in"
says "$T/2.txt" "range-hood.obj: the extent of its body, across"
says "$T/2.txt" "the unit (cm) was said by the person, not by the file"
says "$T/2.txt" "12 triangles read"
says "$T/2.txt" "? maker   not said in the model"
says "$T/2.txt" "? model   not said in the model"
says "$T/2.txt" "no connection is read from this kind of file"
says "$T/2.txt" "drawn as a box of its sizes, and the body's own shape was not kept"
says "$T/2.txt" "nothing is placed"
"$P" show "$J" > "$T/show.txt"
lacks "$T/show.txt" "[level]"
lacks "$T/show.txt" "[equipment]"
"$P" items "$J" "range-hood" > "$T/items.txt"
says "$T/items.txt" "range-hood.obj"

echo "== 3. The same with no unit, as another item: the sizes Unknown, nothing guessed =="
"$P" import maker-model "$J" "$F/range-hood.obj" --as equipment --name "Hood, no unit" > "$T/3.txt"
cat "$T/3.txt"
says "$T/3.txt" "Hood, no unit, a piece of equipment (as you said)"
says "$T/3.txt" "? width"
says "$T/3.txt" "the file states no unit"
says "$T/3.txt" "76.2 x 45.72 x 50.8 in the file's own numbers"
says "$T/3.txt" "--unit in, ft, mm, cm or m"
says "$T/3.txt" "taken as standing on z"
says "$T/3.txt" "it is not drawn until it has sizes"
lacks "$T/3.txt" "~ width"

echo "== 4. No --as: refused, saying how; the job is byte for byte what it was =="
cp "$J" "$T/before.json"
if "$P" import maker-model "$J" "$F/range-hood.obj" --name "Another hood" > "$T/4.txt" 2>&1; then echo "FAIL: a file of this kind was taken without being told what it is"; exit 1; fi
cat "$T/4.txt"
says "$T/4.txt" "does not say what the thing is"
says "$T/4.txt" "--as fixture, --as equipment or --as furnishing"
same "$J" "$T/before.json"

echo "== 5. The STEP box, millimetres stated: 23 5/8 x 19 11/16 x 33 7/16 in =="
J="$T/j5.json"; newjob "$J"
"$P" import maker-model "$J" "$F/base-box.step" --as furnishing --name "Base box" > "$T/5.txt"
cat "$T/5.txt"
says "$T/5.txt" "Base box, a furnishing (as you said)"
says "$T/5.txt" "~ width   23.622 in"
says "$T/5.txt" "~ depth   19.685 in"
says "$T/5.txt" "~ height  33.4646 in"
says "$T/5.txt" "base-box.step: the extent of its body"
says "$T/5.txt" "the file states millimetres"
says "$T/5.txt" "1 solid, 6 faces read"
says "$T/5.txt" "? maker   not said in the model"
"$P" items "$J" "Base box" > "$T/5i.txt"
says "$T/5i.txt" "23.622 in wide, 19.685 in deep, 33.465 in high"

echo "== 6. The part with arcs: read, 12 faces =="
"$P" import maker-model "$J" "$F/hinge-leaf.step" --as furnishing > "$T/6.txt"
cat "$T/6.txt"
says "$T/6.txt" "hinge-leaf, a furnishing (as you said)"
says "$T/6.txt" "~ width   3.937 in"
says "$T/6.txt" "~ depth   1.7717 in"
says "$T/6.txt" "curves read to within 0.1 mm"
H="$(grep -oE '~ height  [0-9.]+ in' "$T/6.txt" | grep -oE '[0-9.]+')"
awk -v h="$H" 'BEGIN { d = h - 0.3937; if (d < 0) d = -d; exit !(d <= 0.004) }' || { echo "FAIL: the leaf's height $H in is not within 0.004 in of 0.3937"; exit 1; }
printf '    ~ height  %s in (within 0.004 in of 0.3937)\n' "$H"
says "$T/6.txt" "1 solid, 12 faces read"

echo "== 7. A STEP file cut short: refused in the reader's own words; the job as it was =="
cp "$J" "$T/before7.json"
if "$P" import maker-model "$J" "$F/cut-short.step" --as furnishing > "$T/7.txt" 2>&1; then echo "FAIL: a file cut short was taken"; exit 1; fi
cat "$T/7.txt"
says "$T/7.txt" "the file is not a whole STEP file, or it is damaged: export it again from the program that made it ("
lacks "$T/7.txt" "monstertruck"
lacks "$T/7.txt" "Parse("
same "$J" "$T/before7.json"

echo "== 8. The box again under the same name: refused by name; the job as it was =="
if "$P" import maker-model "$J" "$F/base-box.step" --as furnishing --name "Base box" > "$T/8.txt" 2>&1; then echo "FAIL: the same name was taken twice"; exit 1; fi
cat "$T/8.txt"
says "$T/8.txt" "refused: Base box"
says "$T/8.txt" "already has an item of that name"
same "$J" "$T/before7.json"

echo "== A unit said for a file that states its own is refused, with the reason =="
if "$P" import maker-model "$J" "$F/base-box.step" --as furnishing --name "Base box two" --unit in > "$T/u.txt" 2>&1; then echo "FAIL: --unit was taken on a file that states its unit"; exit 1; fi
says "$T/u.txt" "--unit is for a file that states no unit, and this one states millimetres"
same "$J" "$T/before7.json"

echo "== 9. A level made and Base box placed: takeoff counts it; estimate and check run =="
L="$("$P" level "$J" "Level 1" --elevation "0 ft" --height "9 ft" "${A[@]}" | grep -oE 'level-[0-9]+' | head -1)"
IT="$(grep -oE '^type-[0-9]+' "$T/5.txt" | head -1)"
"$P" place "$J" "$L" "$IT" --at "10,20" "${A[@]}" > "$T/place.txt"
"$P" takeoff "$J" > "$T/take.txt"
cat "$T/take.txt"
says "$T/take.txt" "furnishing"
"$P" estimate "$J" > "$T/est.txt"
"$P" check "$J" > "$T/check.txt"

echo "== 10. The saved job is read back and written again byte for byte (check says so) =="
cat "$T/check.txt"
says "$T/check.txt" "saving it back writes the same file"
echo "== 11. A STEP file stated in inches the usual way (the millimetre statement first): 600 x 500 x 850 in =="
J="$T/j11.json"; newjob "$J"
"$P" import maker-model "$J" "$F/base-box-inch.step" --as furnishing --name "Inch box" > "$T/11.txt"
cat "$T/11.txt"
says "$T/11.txt" "the file states inches"
says "$T/11.txt" "~ width   600 in"
says "$T/11.txt" "~ depth   500 in"
says "$T/11.txt" "~ height  850 in"
lacks "$T/11.txt" "states millimetres"
# The same file with its two unit statements in the other order.
MM='#346 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );'
grep -vF -- "$MM" "$F/base-box-inch.step" > "$T/turned.step"
awk -v mm="$MM" '/^ENDSEC;/ && !done && seen { print mm; done = 1 } /^DATA;/ { seen = 1 } { print }' "$T/turned.step" > "$T/turned2.step"
"$P" import maker-model "$J" "$T/turned2.step" --as furnishing --name "Inch box, turned" > "$T/11b.txt"
says "$T/11b.txt" "the file states inches"
says "$T/11b.txt" "~ width   600 in"

echo "== 12. Two objects in one OBJ file: said, and the sizes are of the box round both =="
J="$T/j12.json"; newjob "$J"
"$P" import maker-model "$J" "$F/two-boxes.obj" --as fixture --unit in > "$T/12.txt"
cat "$T/12.txt"
says "$T/12.txt" "the file holds 2 objects, and the sizes are of the box round all of them"
says "$T/12.txt" "~ width   110 in"
says "$T/12.txt" "~ depth   10 in"
says "$T/12.txt" "~ height  10 in"

echo "== 13. A flat sheet: width and depth kept, height Unknown and the file's z named =="
J="$T/j13.json"; newjob "$J"
"$P" import maker-model "$J" "$F/flat-sheet.obj" --as fixture --unit in > "$T/13.txt"
cat "$T/13.txt"
says "$T/13.txt" "~ width   10 in"
says "$T/13.txt" "~ depth   20 in"
says "$T/13.txt" "? height  its body is flat in that direction (the file's z)"
says "$T/13.txt" "Without all three sizes it has no shape"

echo "== 14. One context listing the inch and the millimetre: no size, and both named =="
J="$T/j14.json"; newjob "$J"
sed 's/((#351,#347,#348))/((#351,#346,#347,#348))/' "$F/base-box-inch.step" > "$T/inch-mm.step"
sed 's/((#351,#347,#348))/((#346,#351,#347,#348))/' "$F/base-box-inch.step" > "$T/mm-inch.step"
grep -qF '((#351,#346,#347,#348))' "$T/inch-mm.step" && grep -qF '((#346,#351,#347,#348))' "$T/mm-inch.step" || { echo "FAIL: the copies were not made"; exit 1; }
"$P" import maker-model "$J" "$T/inch-mm.step" --as furnishing > "$T/14.txt"
cat "$T/14.txt"
says "$T/14.txt" "? width   the file names two different length units (inches and millimetres)"
says "$T/14.txt" "? depth   the file names two different length units (inches and millimetres)"
says "$T/14.txt" "? height  the file names two different length units (inches and millimetres)"
lacks "$T/14.txt" "~ width"
lacks "$T/14.txt" "the file states inches"
"$P" import maker-model "$J" "$T/mm-inch.step" --as furnishing > "$T/14b.txt"
says "$T/14b.txt" "? width   the file names two different length units (millimetres and inches)"
lacks "$T/14b.txt" "~ width"
lacks "$T/14b.txt" "the file states millimetres"

echo "== 15. two-boxes.obj with the three bytes a Windows editor writes first: 110 x 10 x 10 in, as in step 12 =="
J="$T/j15.json"; newjob "$J"
# The copy leaves out the file's notes and names its first object after its points, so that the three bytes stand before a point.
{ printf '\357\273\277'; awk '/^#/ || $0 == "o left" { next } /^f / && !named { print "o left"; named = 1 } { print }' "$F/two-boxes.obj"; } > "$T/two-boxes-bom.obj"
head -c 10 "$T/two-boxes-bom.obj" | od -An -c | grep -qF '357 273 277   v' || { echo "FAIL: the copy does not begin with the three bytes and a point"; exit 1; }
"$P" import maker-model "$J" "$T/two-boxes-bom.obj" --as fixture --unit in > "$T/15.txt"
cat "$T/15.txt"
says "$T/15.txt" "the file holds 2 objects, and the sizes are of the box round all of them"
says "$T/15.txt" "~ width   110 in"
says "$T/15.txt" "~ depth   10 in"
says "$T/15.txt" "~ height  10 in"
lacks "$T/15.txt" "no face uses"
"$P" kind "$T/two-boxes-bom.obj" > "$T/15k.txt"
says "$T/15k.txt" "two-boxes-bom.obj: a maker's model"

echo "== 16. A wedge of four points, the last with a fourth number, 2: 10 x 10 x 10 in, and the fourth number said not used =="
J="$T/j16.json"; newjob "$J"
printf 'v 0 0 0\nv 0 10 0\nv 0 0 10\nv 10 0 0 2\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n' > "$T/weight.obj"
"$P" import maker-model "$J" "$T/weight.obj" --as fixture --unit in > "$T/16.txt"
cat "$T/16.txt"
says "$T/16.txt" "~ width   10 in"
says "$T/16.txt" "~ depth   10 in"
says "$T/16.txt" "~ height  10 in"
says "$T/16.txt" "1 point has a fourth number, which is not used"

echo "== 17. The hinge leaf stated in metres: the sizes of step 6, curves read to within 0.1 mm =="
J="$T/j17.json"; newjob "$J"
"$P" import maker-model "$J" "$F/hinge-leaf-m.step" --as furnishing > "$T/17.txt"
cat "$T/17.txt"
says "$T/17.txt" "the file states metres"
# Each size on a curve is the hand figure to within what is promised, 0.1 mm = 0.004 in, checked as a number (call 312, as ruled after the build).
for SIZE in "width 3.937" "depth 1.7717" "height 0.3937"; do
  set -- $SIZE
  V="$(grep -oE "~ $1 +[0-9.]+ in" "$T/17.txt" | grep -oE '[0-9.]+' || true)"
  [ -n "$V" ] || { echo "FAIL: no $1 is read"; exit 1; }
  awk -v v="$V" -v h="$2" 'BEGIN { d = v - h; if (d < 0) d = -d; exit !(d <= 0.004) }' || { echo "FAIL: the leaf's $1 $V in is not within 0.004 in of $2"; exit 1; }
  printf '    ~ %s %s in (within 0.004 in of %s)\n' "$1" "$V" "$2"
done
[ "$(grep -c '~ .*curves read to within 0.1 mm' "$T/17.txt")" = 3 ] || { echo "FAIL: not every size says curves are read to within 0.1 mm"; exit 1; }
printf '    each of the three sizes: curves read to within 0.1 mm\n'
lacks "$T/17.txt" "0.1 m;"

echo "== 18. A file that is not what its ending says: refused in the words kind gives it, and never as IFC =="
J="$T/j18.json"; newjob "$J"
cp "$J" "$T/before18.json"
cp "$F/base-box.step" "$T/base-box.obj"
cp "$F/two-boxes.obj" "$T/two-boxes.step"
for X in base-box.obj two-boxes.step; do
  if "$P" import maker-model "$J" "$T/$X" --as fixture --unit in > "$T/18-$X.txt" 2>&1; then echo "FAIL: $X was taken"; exit 1; fi
  cat "$T/18-$X.txt"
  "$P" kind "$T/$X" > "$T/18k-$X.txt"
  W="$(sed -n 's/.*: not read: //p' "$T/18k-$X.txt")"
  case "$W" in "the file is not what its ending says"*) ;; *) echo "FAIL: kind does not say of $X that it is not what its ending says"; cat "$T/18k-$X.txt"; exit 1;; esac
  says "$T/18-$X.txt" "$W"
  lacks "$T/18-$X.txt" "IFC"
  same "$J" "$T/before18.json"
done

echo "== 19. The wedge with its far point written with a capital (V 500 0 0): no size, and the line quoted with its number =="
J="$T/j19.json"; newjob "$J"
printf 'v 0 0 0\nv 0 10 0\nv 0 0 10\nV 500 0 0\nv 1 0 0\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n' > "$T/upper.obj"
"$P" import maker-model "$J" "$T/upper.obj" --as fixture --unit in > "$T/19.txt"
cat "$T/19.txt"
says "$T/19.txt" "? width   1 line of the file was not read (line 4: \"V 500 0 0\")"
says "$T/19.txt" "? depth   1 line of the file was not read"
says "$T/19.txt" "? height  1 line of the file was not read"
lacks "$T/19.txt" "~ width"
lacks "$T/19.txt" "~ depth"
lacks "$T/19.txt" "~ height"

echo "== 20. A sound wedge with the end-of-file mark of old DOS programs after its faces: 10 x 10 x 10 in, and no word of a line not read =="
J="$T/j20.json"; newjob "$J"
printf 'v 0 0 0\nv 0 10 0\nv 0 0 10\nv 10 0 0\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n\032\n' > "$T/ctrlz.obj"
"$P" import maker-model "$J" "$T/ctrlz.obj" --as fixture --unit in > "$T/20.txt"
cat "$T/20.txt"
says "$T/20.txt" "~ width   10 in"
says "$T/20.txt" "~ depth   10 in"
says "$T/20.txt" "~ height  10 in"
lacks "$T/20.txt" "not read ("

echo "== 21. The same wedge, every line ended by a carriage return alone: 10 x 10 x 10 in =="
J="$T/j21.json"; newjob "$J"
printf 'v 0 0 0\rv 0 10 0\rv 0 0 10\rv 10 0 0\rf 1 2 3\rf 1 2 4\rf 1 3 4\rf 2 3 4\r' > "$T/cr.obj"
"$P" import maker-model "$J" "$T/cr.obj" --as fixture --unit in > "$T/21.txt"
cat "$T/21.txt"
says "$T/21.txt" "~ width   10 in"
says "$T/21.txt" "~ depth   10 in"
says "$T/21.txt" "~ height  10 in"
lacks "$T/21.txt" "not read ("
echo "== 22. box-far-from-origin.obj, in metres at a site's own coordinates: 0.6103 / 0.0254 = 24.0276 in, 18 in, 34.5 in =="
J="$T/j22.json"; newjob "$J"
"$P" import maker-model "$J" "$F/box-far-from-origin.obj" --as fixture --unit m > "$T/22.txt"
cat "$T/22.txt"
says "$T/22.txt" "~ width   24.0276 in"
says "$T/22.txt" "~ depth   18 in"
says "$T/22.txt" "~ height  34 1/2 in"
lacks "$T/22.txt" "24.6063"
echo "== 23. two-parts-faces-first.obj: the second box's faces before its points: 124 x 18 x 36 in, the box round both =="
J="$T/j23.json"; newjob "$J"
"$P" import maker-model "$J" "$F/two-parts-faces-first.obj" --as fixture --unit in > "$T/23.txt"
cat "$T/23.txt"
says "$T/23.txt" "~ width   124 in"
says "$T/23.txt" "~ depth   18 in"
says "$T/23.txt" "~ height  36 in"
says "$T/23.txt" "the file holds 2 objects, and the sizes are of the box round all of them"
lacks "$T/23.txt" "no face uses"
echo "== 24. far-faces-before-points.obj: every face before every point: 24.0276 x 18 x 34.5 in =="
J="$T/j24.json"; newjob "$J"
"$P" import maker-model "$J" "$F/far-faces-before-points.obj" --as fixture --unit in > "$T/24.txt"
cat "$T/24.txt"
says "$T/24.txt" "~ width   24.0276 in"
says "$T/24.txt" "~ depth   18 in"
says "$T/24.txt" "~ height  34 1/2 in"
lacks "$T/24.txt" "no face uses"
echo "== 25. far-half-points-after.obj: four points, the faces, four points: the same three sizes =="
J="$T/j25.json"; newjob "$J"
"$P" import maker-model "$J" "$F/far-half-points-after.obj" --as fixture --unit in > "$T/25.txt"
cat "$T/25.txt"
says "$T/25.txt" "~ width   24.0276 in"
says "$T/25.txt" "~ depth   18 in"
says "$T/25.txt" "~ height  34 1/2 in"
lacks "$T/25.txt" "flat"
lacks "$T/25.txt" "no face uses"
echo "== 26. lines-only.obj: lines and no face: refused as a file with no faces; the job as it was =="
J="$T/j26.json"; newjob "$J"
cp "$J" "$T/before26.json"
if "$P" import maker-model "$J" "$F/lines-only.obj" --as fixture --unit in > "$T/26.txt" 2>&1; then echo "FAIL: lines-only.obj was taken"; cat "$T/26.txt"; exit 1; fi
cat "$T/26.txt"
says "$T/26.txt" "the file has no faces, so there is no body to size"
lacks "$T/26.txt" "item made"
same "$J" "$T/before26.json"
echo "== 27. box-and-a-line.obj: a line through three points more is no face: 12 triangles, 3 points left out =="
J="$T/j27.json"; newjob "$J"
"$P" import maker-model "$J" "$F/box-and-a-line.obj" --as fixture --unit in > "$T/27.txt"
cat "$T/27.txt"
says "$T/27.txt" "~ width   24.0276 in"
says "$T/27.txt" "~ depth   18 in"
says "$T/27.txt" "~ height  34 1/2 in"
says "$T/27.txt" "12 triangles read"
says "$T/27.txt" "3 points no face uses are left out of the extent"
lacks "$T/27.txt" "13 triangles"
echo "maker-shape: all steps passed"
