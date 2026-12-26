#!/usr/bin/env bash
# A maker's DWG model imported as an item (call 320, piece F1c, contract 320F1c). At the command line, from an empty job. Written to
# demos/maker-dwg.md, whose figures are worked by hand; every file is made up and kept in demos/maker-dwg/. By hand (an item's size as
# the program shows one: decimals of an inch to four places, the noughts cut):
#  2. box-faces-in.dwg (AutoCAD 2000, inches): 24 x 18 x 34.5 in; 6 faces read.
#  3. box-faces-mm.dwg (AutoCAD 2018, mm): 610 / 25.4 = 24.0157, 457 / 25.4 = 17.9921, 876 / 25.4 = 34.4882 in.
#  4. box-faces-ft.dwg (feet): 2 x 12 = 24, 1.5 x 12 = 18, 2.875 x 12 = 34.5 in.
#  5, 6. box-mesh-nounit.dwg: no unit, Unknown; said in: 24 x 18 x 34.5; said mm: 0.9449 x 0.7087 x 1.3583 in.
#  8. box-in-block-x2.dwg: 48 x 18 x 34.5.  9. two-boxes.dwg: 124 x 18 x 34.5, 2 bodies.  10. box-and-sheet.dwg: 24 x 18 x 34.5, 1 sheet.
#  11. solid-body.dwg, 12. mesh-ac1015.dwg: Unknown.  13 to 15: refused, the job untouched.
#  20. box-with-notes.dwg: 24 x 18 x 34.5 (the box round everything is 60 x 60 x 50).  21. turned: 18 x 24 x 34.5.
#  22. block in block: 18 x 48 x 34.5.  23. tilted, up along x: 34.5 x 24 x 18.
#  29. row.dwg: 149 x 2 + 1 = 299 x 1 x 1, 150 bodies.  30, 31: the file fails its own check, refused.  32, 33: 24 x 18 x 34.5, the stray
#  face or point left out.  34. two-face-boxes.dwg: 124 x 18 x 34.5, 2 bodies.  35. box-and-xref.dwg: Unknown, the xref not read.
#  36. tiny.dwg: 0.00004 in each way, under a ten-thousandth: Unknown.  37. box-faces-in.dwg as box.pdf and box: 24 x 18 x 34.5.
#  46. face-set-at-no-size.dwg: 24 x 18 x 34.5, the face set at no size left out.  47. mesh-in-a-row.dwg: 24 + 30 + 30 = 84 x 18 x 34.5, 3 bodies.
#  48. mesh-face-no-point.dwg: damaged, Unknown.  49, 50: refused by the first bytes.
#  51. face-flattened-to-a-line.dwg: a face set at a scale of 0 across is of no size: 24 x 18 x 34.5, one body.
#  41, 42: 24 x 18 x 34.5.  44. 0.6667 yd x 36, 6.096 dm x 100/25.4, 1.999996 US survey ft x 12.000024: 24; and so on to 18 and 34.5.
# 34.5 in is shown by the program as 34 1/2 in (an exact sixteenth is shown as a fraction, as every length is shown today); the checks say what it shows.
# Run from the repository's buildos folder:  demos/maker-dwg.sh   Every step fails the script if the program does not say what it expects.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
F="$PWD/demos/maker-dwg"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source "made-up job")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
lacks() { if grep -qF -- "$2" "$1"; then echo "FAIL: it says what it should not: $2"; cat "$1"; exit 1; fi; printf '    (not said: %s)\n' "$2"; }
same() { cmp "$1" "$2" || { echo "FAIL: the job changed"; exit 1; }; printf '    the job is the same, byte for byte\n'; }
newjob() { "$P" new "$1" "A job (not a real one)" >/dev/null; }
refused() { # job, file, out, flags...
  local j="$1" f="$2" o="$3"; shift 3
  cp "$j" "$T/before.json"
  if "$P" import maker-model "$j" "$f" "$@" > "$o" 2>&1; then echo "FAIL: $(basename "$f") was taken"; cat "$o"; exit 1; fi
  cat "$o"
  same "$j" "$T/before.json"
}
# No word of the program's insides and no name of the reader in anything a person is told.
clean() { for w in cadkit entity entities polyface layout parse Unknown\ \{ dwg. AcDb; do lacks "$1" "$w"; done; }

echo "== 1. What a DWG is said to be; a text file named .dwg is not one =="
"$P" kind "$F/box-faces-in.dwg" > "$T/1.txt"
cat "$T/1.txt"
says "$T/1.txt" "box-faces-in.dwg: a maker's model"
printf 'A plan, written as text.\n' > "$T/plan.dwg"
"$P" kind "$T/plan.dwg" > "$T/1b.txt"
cat "$T/1b.txt"
says "$T/1b.txt" "plan.dwg: not read: the file is not what its ending says: it is not written as a DWG file"
lacks "$T/1b.txt" "AC10"

echo "== 2. box-faces-in.dwg, AutoCAD 2000, inches: 24 x 18 x 34.5 in, each Assumed =="
J="$T/j.json"; newjob "$J"
"$P" import maker-model "$J" "$F/box-faces-in.dwg" --as fixture > "$T/2.txt"
cat "$T/2.txt"
says "$T/2.txt" "box-faces-in.dwg: a maker's model (DWG saved as AutoCAD 2000, the file states inches): 1 item made"
says "$T/2.txt" "box-faces-in, a fixture (as you said)"
says "$T/2.txt" "~ width   24 in"
says "$T/2.txt" "~ depth   18 in"
says "$T/2.txt" "~ height  34 1/2 in"
says "$T/2.txt" "box-faces-in.dwg: the extent of its body, across (the file's x); the file states inches"
says "$T/2.txt" "6 faces read"
says "$T/2.txt" "? maker   not said in the model"
says "$T/2.txt" "? model   not said in the model"
says "$T/2.txt" "no connection is read from this kind of file"
says "$T/2.txt" "drawn as a box of its sizes, and the body's own shape was not kept"
says "$T/2.txt" "nothing is placed"
clean "$T/2.txt"
"$P" show "$J" > "$T/show.txt"
lacks "$T/show.txt" "[level]"
"$P" items "$J" "box-faces-in" > "$T/items.txt"
says "$T/items.txt" "box-faces-in.dwg"

echo "== 3. box-faces-mm.dwg, AutoCAD 2018, millimetres: 24.0157 x 17.9921 x 34.4882 in =="
"$P" import maker-model "$J" "$F/box-faces-mm.dwg" --as fixture --name "Box, metric" > "$T/3.txt"
cat "$T/3.txt"
says "$T/3.txt" "(DWG saved as AutoCAD 2018, the file states millimetres)"
says "$T/3.txt" "~ width   24.0157 in"
says "$T/3.txt" "~ depth   17.9921 in"
says "$T/3.txt" "~ height  34.4882 in"

echo "== 4. box-faces-ft.dwg, feet: 24 x 18 x 34.5 in =="
"$P" import maker-model "$J" "$F/box-faces-ft.dwg" --as fixture --name "Box, feet" > "$T/4.txt"
cat "$T/4.txt"
says "$T/4.txt" "the file states feet"
says "$T/4.txt" "~ width   24 in"
says "$T/4.txt" "~ depth   18 in"
says "$T/4.txt" "~ height  34 1/2 in"

echo "== 5. box-mesh-nounit.dwg, no unit: the three sizes Unknown, the body as it lies, nothing guessed =="
"$P" import maker-model "$J" "$F/box-mesh-nounit.dwg" --as fixture --name "No unit" > "$T/5.txt"
cat "$T/5.txt"
says "$T/5.txt" "(DWG saved as AutoCAD 2010, no unit stated)"
says "$T/5.txt" "? width   the file states no unit: its body is 24 x 18 x 34.5 in the file's own numbers (x, y, z). Say the unit with --unit in, ft, mm, cm or m"
says "$T/5.txt" "? depth"
says "$T/5.txt" "? height"
says "$T/5.txt" "1 mesh read"
lacks "$T/5.txt" "~ width"

echo "== 6. The same, said to be inches, then millimetres =="
"$P" import maker-model "$J" "$F/box-mesh-nounit.dwg" --as fixture --unit in --name "Said inches" > "$T/6.txt"
cat "$T/6.txt"
says "$T/6.txt" "~ width   24 in"
says "$T/6.txt" "~ depth   18 in"
says "$T/6.txt" "~ height  34 1/2 in"
says "$T/6.txt" "the unit (in) was said by the person, not by the file"
"$P" import maker-model "$J" "$F/box-mesh-nounit.dwg" --as fixture --unit mm --name "Said mm" > "$T/6b.txt"
cat "$T/6b.txt"
says "$T/6b.txt" "~ width   0.9449 in"
says "$T/6b.txt" "~ depth   0.7087 in"
says "$T/6b.txt" "~ height  1.3583 in"
says "$T/6b.txt" "the unit (mm) was said by the person, not by the file"

echo "== 7. --unit on a file that states its unit: refused; the job as it was =="
refused "$J" "$F/box-faces-in.dwg" "$T/7.txt" --as fixture --unit mm --name "Again"
says "$T/7.txt" "--unit is for a file that states no unit, and this one states inches"

echo "== 8. box-in-block-x2.dwg: a block set at twice its width: 48 x 18 x 34.5 in =="
"$P" import maker-model "$J" "$F/box-in-block-x2.dwg" --as furnishing > "$T/8.txt"
cat "$T/8.txt"
says "$T/8.txt" "box-in-block-x2, a furnishing (as you said)"
says "$T/8.txt" "~ width   48 in"
says "$T/8.txt" "~ depth   18 in"
says "$T/8.txt" "~ height  34 1/2 in"
says "$T/8.txt" "1 mesh read, in 1 block set in the model"

echo "== 9. two-boxes.dwg: 2 bodies, 124 x 18 x 34.5 in =="
"$P" import maker-model "$J" "$F/two-boxes.dwg" --as fixture > "$T/9.txt"
cat "$T/9.txt"
says "$T/9.txt" "the file holds 2 bodies, and the sizes are of the box round all of them"
says "$T/9.txt" "~ width   124 in"
says "$T/9.txt" "~ depth   18 in"
says "$T/9.txt" "~ height  34 1/2 in"
says "$T/9.txt" "2 meshes read"

echo "== 10. box-and-sheet.dwg: the model only, 24 x 18 x 34.5 in; 1 sheet left out =="
"$P" import maker-model "$J" "$F/box-and-sheet.dwg" --as fixture > "$T/10.txt"
cat "$T/10.txt"
says "$T/10.txt" "~ width   24 in"
says "$T/10.txt" "~ depth   18 in"
says "$T/10.txt" "~ height  34 1/2 in"
says "$T/10.txt" "1 layout sheet left out"
lacks "$T/10.txt" "1000"

echo "== 11. solid-body.dwg: a solid is not read; the three sizes Unknown =="
"$P" import maker-model "$J" "$F/solid-body.dwg" --as fixture > "$T/11.txt"
cat "$T/11.txt"
says "$T/11.txt" "? width   1 solid not read: export the model as STEP or OBJ"
says "$T/11.txt" "? depth   1 solid not read"
says "$T/11.txt" "? height  1 solid not read"
says "$T/11.txt" "Without all three sizes it has no shape"
lacks "$T/11.txt" "~ width"
clean "$T/11.txt"
lacks "$T/11.txt" "3DSOLID"

echo "== 12. mesh-ac1015.dwg: a mesh in a 2000 file is not vouched for; the three sizes Unknown =="
"$P" import maker-model "$J" "$F/mesh-ac1015.dwg" --as fixture > "$T/12.txt"
cat "$T/12.txt"
says "$T/12.txt" "? width   a mesh in a DWG saved as AutoCAD 2000 is not vouched for: save it as AutoCAD 2004 or later"
says "$T/12.txt" "? depth   a mesh in a DWG saved as AutoCAD 2000"
says "$T/12.txt" "? height  a mesh in a DWG saved as AutoCAD 2000"
lacks "$T/12.txt" "~ width"
lacks "$T/12.txt" "~ height"

echo "== 13. drawing-only.dwg: a drawing, not a model: refused; the job as it was =="
refused "$J" "$F/drawing-only.dwg" "$T/13.txt" --as fixture
says "$T/13.txt" "the file is a drawing, not a model: 8 lines and 1 circle, and no body"
clean "$T/13.txt"
lacks "$T/13.txt" " 64"

echo "== 14. nothing-read.dwg: nothing read: refused; the job as it was =="
refused "$J" "$F/nothing-read.dwg" "$T/14.txt" --as fixture
says "$T/14.txt" "nothing in the file was read"
clean "$T/14.txt"

echo "== 15. cut-short.dwg: not a whole DWG file: refused in one plain line, the reader's words in brackets; the job as it was =="
refused "$J" "$F/cut-short.dwg" "$T/15.txt" --as fixture
says "$T/15.txt" "the file is not a whole DWG file, or it is damaged: save it again from the program that made it ("
[ "$(wc -l < "$T/15.txt")" = 1 ] || { echo "FAIL: the refusal is more than one line"; exit 1; }
printf '    one line\n'
clean "$T/15.txt"

echo "== 16. No --as: refused as an OBJ or a STEP file is; the same name twice: refused by name =="
refused "$J" "$F/box-faces-in.dwg" "$T/16.txt" --name "Another box"
says "$T/16.txt" "does not say what the thing is"
says "$T/16.txt" "--as fixture, --as equipment or --as furnishing"
refused "$J" "$F/box-faces-in.dwg" "$T/16b.txt" --as fixture
says "$T/16b.txt" "refused: box-faces-in"
says "$T/16b.txt" "already has an item of that name"

echo "== 17. A level made and box-faces-in placed: takeoff counts 1 fixture; estimate and check run =="
L="$("$P" level "$J" "Level 1" --elevation "0 ft" --height "9 ft" "${A[@]}" | grep -oE 'level-[0-9]+' | head -1)"
IT="$(grep -oE '^type-[0-9]+' "$T/2.txt" | head -1)"
"$P" place "$J" "$L" "$IT" --at "10,20" "${A[@]}" > "$T/place.txt"
"$P" takeoff "$J" > "$T/take.txt"
cat "$T/take.txt"
says "$T/take.txt" "fixture"
"$P" estimate "$J" > "$T/est.txt"
"$P" check "$J" > "$T/check.txt"

echo "== 18. The saved job is read back and written again byte for byte (check says so) =="
cat "$T/check.txt"
says "$T/check.txt" "saving it back writes the same file"

echo "== 19. The sample whole house is what it was =="
"$P" sixteen "$T/house.json" > /dev/null
H="$(sha256sum "$T/house.json" | cut -c1-16)"
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
[ "$H" = 4ef18e97639121c1 ] || { echo "FAIL: the sample whole house is $H, not 4ef18e97639121c1"; exit 1; }
printf '    the sample whole house is 4ef18e97639121c1\n'

echo "== 20. box-with-notes.dwg: the faces alone, 24 x 18 x 34.5 in; what was left out said by count =="
J="$T/j20.json"; newjob "$J"
"$P" import maker-model "$J" "$F/box-with-notes.dwg" --as fixture > "$T/20.txt"
cat "$T/20.txt"
says "$T/20.txt" "~ width   24 in"
says "$T/20.txt" "~ depth   18 in"
says "$T/20.txt" "~ height  34 1/2 in"
says "$T/20.txt" "left out of its sizes: 2 lines, 1 circle, 1 text, 1 label and 1 construction line"
lacks "$T/20.txt" "60 in"
clean "$T/20.txt"

echo "== 21. box-in-block-turned.dwg: turned a quarter, 18 x 24 x 34.5 in =="
"$P" import maker-model "$J" "$F/box-in-block-turned.dwg" --as fixture > "$T/21.txt"
cat "$T/21.txt"
says "$T/21.txt" "~ width   18 in"
says "$T/21.txt" "~ depth   24 in"
says "$T/21.txt" "~ height  34 1/2 in"

echo "== 22. block-in-block.dwg: twice as wide, then turned: 18 x 48 x 34.5 in =="
"$P" import maker-model "$J" "$F/block-in-block.dwg" --as fixture > "$T/22.txt"
cat "$T/22.txt"
says "$T/22.txt" "~ width   18 in"
says "$T/22.txt" "~ depth   48 in"
says "$T/22.txt" "~ height  34 1/2 in"

echo "== 23. box-in-block-tilted.dwg: up along x, as AutoCAD lays it: 34.5 x 24 x 18 in =="
"$P" import maker-model "$J" "$F/box-in-block-tilted.dwg" --as fixture > "$T/23.txt"
cat "$T/23.txt"
says "$T/23.txt" "~ width   34 1/2 in"
says "$T/23.txt" "~ depth   24 in"
says "$T/23.txt" "~ height  18 in"
echo "== 24. block-tilted-away.dwg: a tilted block set away from the origin, its place along its own directions: 74 1/2 x 34 x 34 1/2 in =="
"$P" import maker-model "$J" "$F/block-tilted-away.dwg" --as fixture > "$T/24.txt"
cat "$T/24.txt"
says "$T/24.txt" "~ width   74 1/2 in"
says "$T/24.txt" "~ depth   34 in"
says "$T/24.txt" "~ height  34 1/2 in"
says "$T/24.txt" "the file holds 2 bodies, and the sizes are of the box round all of them"

echo "== 25. box-and-hidden.dwg: what is not shown is not the thing: 24 x 18 x 34 1/2 in, 7 faces left out =="
"$P" import maker-model "$J" "$F/box-and-hidden.dwg" --as fixture > "$T/25.txt"
cat "$T/25.txt"
says "$T/25.txt" "~ width   24 in"
says "$T/25.txt" "~ depth   18 in"
says "$T/25.txt" "~ height  34 1/2 in"
says "$T/25.txt" "left out, on layers not shown: 7 faces"
lacks "$T/25.txt" "100 in"
lacks "$T/25.txt" "60 in"
echo "== 26. block-on-off-layer.dwg: a block on a layer only switched off shows its parts on layers of their own: 24 x 18 x 34 1/2 in =="
"$P" import maker-model "$J" "$F/block-on-off-layer.dwg" --as fixture > "$T/26.txt"
cat "$T/26.txt"
says "$T/26.txt" "~ width   24 in"
says "$T/26.txt" "~ depth   18 in"
says "$T/26.txt" "~ height  34 1/2 in"
says "$T/26.txt" "left out, on layers not shown: 6 faces"

echo "== 27. block-on-frozen-layer.dwg: a block on a frozen layer is left out whole: 24 x 18 x 34 1/2 in =="
"$P" import maker-model "$J" "$F/block-on-frozen-layer.dwg" --as fixture > "$T/27.txt"
cat "$T/27.txt"
says "$T/27.txt" "~ width   24 in"
says "$T/27.txt" "~ depth   18 in"
says "$T/27.txt" "~ height  34 1/2 in"
says "$T/27.txt" "left out, on layers not shown: 1 block"

echo "== 28. all-hidden.dwg: a body none of which is shown: refused, nothing written =="
refused "$J" "$F/all-hidden.dwg" "$T/28.txt" --as fixture
says "$T/28.txt" "nothing in the file is shown (left out, on layers not shown: 6 faces)"
clean "$T/28.txt"
echo "== 29. row.dwg: 150 cubes of loose faces, none touching: 299 x 1 x 1 in, 150 bodies =="
"$P" import maker-model "$J" "$F/row.dwg" --as fixture > "$T/29.txt"
cat "$T/29.txt"
says "$T/29.txt" "~ width   299 in"
says "$T/29.txt" "~ depth   1 in"
says "$T/29.txt" "~ height  1 in"
says "$T/29.txt" "the file holds 150 bodies, and the sizes are of the box round all of them"

echo "== 30. row-damaged.dwg: one bit turned, the file fails its own check: refused, nothing written =="
refused "$J" "$F/row-damaged.dwg" "$T/30.txt" --as fixture
says "$T/30.txt" "the file is damaged (it fails its own check): save it again from the program that made it"
lacks "$T/30.txt" "302 in"
clean "$T/30.txt"

echo "== 31. row-damaged-2000.dwg: the same, saved as AutoCAD 2000: refused in the same words =="
refused "$J" "$F/row-damaged-2000.dwg" "$T/31.txt" --as fixture
says "$T/31.txt" "the file is damaged (it fails its own check): save it again from the program that made it"
lacks "$T/31.txt" "340 in"

echo "== 32. box-and-stray-face.dwg: a face of no size far off is no part of the thing: 24 x 18 x 34 1/2 in =="
"$P" import maker-model "$J" "$F/box-and-stray-face.dwg" --as fixture > "$T/32.txt"
cat "$T/32.txt"
says "$T/32.txt" "~ width   24 in"
says "$T/32.txt" "~ depth   18 in"
says "$T/32.txt" "~ height  34 1/2 in"
says "$T/32.txt" "left out of its sizes: 1 face of no size"
lacks "$T/32.txt" "5000"

echo "== 33. box-and-stray-point.dwg: a point of the mesh no face uses: 24 x 18 x 34 1/2 in =="
"$P" import maker-model "$J" "$F/box-and-stray-point.dwg" --as fixture > "$T/33.txt"
cat "$T/33.txt"
says "$T/33.txt" "~ width   24 in"
says "$T/33.txt" "~ depth   18 in"
says "$T/33.txt" "~ height  34 1/2 in"
says "$T/33.txt" "left out of its sizes: 1 point no face uses"
lacks "$T/33.txt" "500 in"

echo "== 34. two-face-boxes.dwg: two boxes of loose faces: 124 x 18 x 34 1/2 in, 2 bodies =="
"$P" import maker-model "$J" "$F/two-face-boxes.dwg" --as fixture > "$T/34.txt"
cat "$T/34.txt"
says "$T/34.txt" "~ width   124 in"
says "$T/34.txt" "~ depth   18 in"
says "$T/34.txt" "~ height  34 1/2 in"
says "$T/34.txt" "the file holds 2 bodies, and the sizes are of the box round all of them"

echo "== 35. box-and-xref.dwg: an xref, its body in another file: the sizes are not known =="
"$P" import maker-model "$J" "$F/box-and-xref.dwg" --as fixture > "$T/35.txt"
cat "$T/35.txt"
says "$T/35.txt" "box-and-xref.dwg: a maker's model (DWG saved as AutoCAD 2010"
says "$T/35.txt" "? width   1 xref not read: bind it in the CAD program and save"
says "$T/35.txt" "? depth   1 xref not read: bind it in the CAD program and save"
says "$T/35.txt" "? height  1 xref not read: bind it in the CAD program and save"
lacks "$T/35.txt" "~ width"
lacks "$T/35.txt" "and the sizes are of the box round all of them"
clean "$T/35.txt"
echo "== 36. tiny.dwg: a box 0.00004 in each way: under a ten-thousandth, no size, and not flat =="
"$P" import maker-model "$J" "$F/tiny.dwg" --as fixture > "$T/36.txt"
cat "$T/36.txt"
says "$T/36.txt" "1 item made"
says "$T/36.txt" "? width   its body is under 0.0001 in in that direction (the file's x)"
says "$T/36.txt" "? depth   its body is under 0.0001 in in that direction (the file's y)"
says "$T/36.txt" "? height  its body is under 0.0001 in in that direction (the file's z)"
lacks "$T/36.txt" "flat"

echo "== 37. A DWG by another name, and by none: told and read as a .dwg is =="
cp "$F/box-faces-in.dwg" "$T/box.pdf"
cp "$F/box-faces-in.dwg" "$T/box"
for f in box.pdf box; do
  "$P" kind "$T/$f" > "$T/37k-$f.txt"
  cat "$T/37k-$f.txt"
  says "$T/37k-$f.txt" "$f: a maker's model"
  lacks "$T/37k-$f.txt" "closed format"
  lacks "$T/37k-$f.txt" "not a kind BuildOS reads"
  "$P" import maker-model "$J" "$T/$f" --as fixture --name "Box by the name $f" > "$T/37-$f.txt"
  cat "$T/37-$f.txt"
  says "$T/37-$f.txt" "~ width   24 in"
  says "$T/37-$f.txt" "~ depth   18 in"
  says "$T/37-$f.txt" "~ height  34 1/2 in"
  lacks "$T/37-$f.txt" "IFC"
done

echo "== 38. old.dwg: a DWG saved before Release 13: kind and the import refuse it in one sentence =="
printf 'AC1009\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0' > "$T/old.dwg"
"$P" kind "$T/old.dwg" > "$T/38k.txt"
cat "$T/38k.txt"
says "$T/38k.txt" "old.dwg: not read: the file is a DWG saved before AutoCAD Release 13, which is not read: save it as AutoCAD 2004 or later"
refused "$J" "$T/old.dwg" "$T/38.txt" --as fixture
says "$T/38.txt" "old.dwg: the file is a DWG saved before AutoCAD Release 13, which is not read: save it as AutoCAD 2004 or later"
lacks "$T/38.txt" "AC1009"

echo "== 39. sheet-only.dwg: the body on a layout sheet, nothing in model space: refused, nothing written =="
refused "$J" "$F/sheet-only.dwg" "$T/39.txt" --as fixture
says "$T/39.txt" "nothing is in model space (1 layout sheet left out): put the body in model space in the CAD program and save"
lacks "$T/39.txt" "save it again"

echo "== 40. lines-and-sheet-body.dwg: a line in model space, the body on a sheet: refused, the sheet said =="
refused "$J" "$F/lines-and-sheet-body.dwg" "$T/40.txt" --as fixture
says "$T/40.txt" "the file is a drawing, not a model: 1 line, and no body (1 layout sheet left out)"

echo "== 41. hidden-face.dwg: a face hidden in the CAD program is left out as hidden: 24 x 18 x 34 1/2 in =="
"$P" import maker-model "$J" "$F/hidden-face.dwg" --as fixture > "$T/41.txt"
cat "$T/41.txt"
says "$T/41.txt" "~ width   24 in"
says "$T/41.txt" "~ depth   18 in"
says "$T/41.txt" "~ height  34 1/2 in"
says "$T/41.txt" "left out, hidden: 1 face"
lacks "$T/41.txt" "on layers not shown"

echo "== 42. box-and-empty-mesh.dwg: a mesh with no points is of no size: 24 x 18 x 34 1/2 in, Assumed =="
"$P" import maker-model "$J" "$F/box-and-empty-mesh.dwg" --as fixture > "$T/42.txt"
cat "$T/42.txt"
says "$T/42.txt" "~ width   24 in"
says "$T/42.txt" "~ depth   18 in"
says "$T/42.txt" "~ height  34 1/2 in"
says "$T/42.txt" "left out of its sizes: 1 mesh of no size"
lacks "$T/42.txt" "with no points"

echo "== 43. mesh-ac1015.dwg: a mesh not vouched for is not said read =="
"$P" import maker-model "$J" "$F/mesh-ac1015.dwg" --as fixture --name "mesh-ac1015 again" > "$T/43.txt"
cat "$T/43.txt"
says "$T/43.txt" "1 mesh, not vouched for"
lacks "$T/43.txt" "1 mesh read"
says "$T/43.txt" "? width   a mesh in a DWG saved as AutoCAD 2000 is not vouched for: save it as AutoCAD 2004 or later"
says "$T/43.txt" "? depth   a mesh in a DWG saved as AutoCAD 2000"
says "$T/43.txt" "? height  a mesh in a DWG saved as AutoCAD 2000"

echo "== 44. box-yd.dwg, box-dm.dwg, box-usft.dwg: yards, decimetres and US survey feet are read: 24 x 18 x 34 1/2 in =="
for pair in "box-yd:yards" "box-dm:decimetres" "box-usft:US survey feet"; do
  f="${pair%%:*}"; u="${pair#*:}"
  "$P" import maker-model "$J" "$F/$f.dwg" --as fixture > "$T/44-$f.txt"
  cat "$T/44-$f.txt"
  says "$T/44-$f.txt" "~ width   24 in"
  says "$T/44-$f.txt" "~ depth   18 in"
  says "$T/44-$f.txt" "~ height  34 1/2 in"
  says "$T/44-$f.txt" "$f.dwg: the extent of its body, across (the file's x); the file states $u"
  says "$T/44-$f.txt" "$f.dwg: the extent of its body, up (the file's z); the file states $u"
  lacks "$T/44-$f.txt" "a length unit that is not read"
done

echo "== 45. cut-past-model.dwg: cut after its model: Unknown, and the damage's advice =="
"$P" import maker-model "$J" "$F/cut-past-model.dwg" --as fixture > "$T/45.txt"
cat "$T/45.txt"
says "$T/45.txt" "1 item made"
says "$T/45.txt" "? width   1 damaged part of the file not read: save it again from the program that made it"
says "$T/45.txt" "? depth   1 damaged part of the file not read: save it again from the program that made it"
says "$T/45.txt" "? height  1 damaged part of the file not read: save it again from the program that made it"
lacks "$T/45.txt" "export the model as STEP or OBJ"
echo "== 46. face-set-at-no-size.dwg: a face set at a scale of 0 is one point as it stands: 24 x 18 x 34 1/2 in, 1 body =="
"$P" import maker-model "$J" "$F/face-set-at-no-size.dwg" --as fixture > "$T/46.txt"
cat "$T/46.txt"
says "$T/46.txt" "~ width   24 in"
says "$T/46.txt" "~ depth   18 in"
says "$T/46.txt" "~ height  34 1/2 in"
says "$T/46.txt" "left out of its sizes: 1 face of no size"
lacks "$T/46.txt" "the file holds"
lacks "$T/46.txt" "5000"

echo "== 47. mesh-in-a-row.dwg: a block of one mesh set as a row of 3, 30 apart: 84 x 18 x 34 1/2 in, 3 bodies =="
"$P" import maker-model "$J" "$F/mesh-in-a-row.dwg" --as fixture > "$T/47.txt"
cat "$T/47.txt"
says "$T/47.txt" "~ width   84 in"
says "$T/47.txt" "~ depth   18 in"
says "$T/47.txt" "~ height  34 1/2 in"
says "$T/47.txt" "the file holds 3 bodies, and the sizes are of the box round all of them"

echo "== 48. mesh-face-no-point.dwg: a face names a point the mesh does not hold: a damaged part, no size =="
"$P" import maker-model "$J" "$F/mesh-face-no-point.dwg" --as fixture > "$T/48.txt"
cat "$T/48.txt"
says "$T/48.txt" "1 item made"
says "$T/48.txt" "? width   1 damaged part of the file not read: save it again from the program that made it"
says "$T/48.txt" "? depth   1 damaged part of the file not read: save it again from the program that made it"
says "$T/48.txt" "? height  1 damaged part of the file not read: save it again from the program that made it"
lacks "$T/48.txt" "~ width"

echo "== 49. later.dwg: a year no program has written (AC1099): kind says what the import says, 2004 advised =="
{ printf 'AC1099'; tail -c +7 "$F/box-faces-in.dwg"; } > "$T/later.dwg"
"$P" kind "$T/later.dwg" > "$T/49k.txt"
cat "$T/49k.txt"
says "$T/49k.txt" "later.dwg: not read: the file is a DWG saved in a year that is not read (AC1099): save it as AutoCAD 2004 or later"
refused "$J" "$T/later.dwg" "$T/49.txt" --as fixture
says "$T/49.txt" "later.dwg: the file is a DWG saved in a year that is not read (AC1099): save it as AutoCAD 2004 or later"
lacks "$T/49.txt" "2000 or later"

echo "== 50. The plan road: a DWG before Release 13 named by its year; a file named .dwg not written as one said so =="
PJ="$T/plan.json"; newjob "$PJ"
LV="$("$P" level "$PJ" "First Floor" --elevation "0 ft" --height "9 ft" --status Known --source "made up" | sed -E 's/^([a-z]+-[0-9]+).*/\1/' | head -1)"
printf 'AC1009\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0' > "$T/r12.dwg"
cp "$PJ" "$T/plan-before.json"
if "$P" drawing "$PJ" "$LV" "An old plan" --file "$T/r12.dwg" "${A[@]}" > "$T/50b.txt" 2>&1; then echo "FAIL: r12.dwg was taken"; exit 1; fi
cat "$T/50b.txt"
says "$T/50b.txt" "is an AutoCAD drawing (DWG, before Release 13). To trace over it, save it as a DXF in the CAD program (Save As, DXF) and bring that in"
lacks "$T/50b.txt" "AC1009"
same "$PJ" "$T/plan-before.json"
printf 'AC10AB and words' > "$T/not-a.dwg"
"$P" kind "$T/not-a.dwg" > "$T/50k.txt"
cat "$T/50k.txt"
says "$T/50k.txt" "not-a.dwg: not read: the file is not what its ending says: it is not written as a DWG file"
if "$P" drawing "$PJ" "$LV" "Not a plan" --file "$T/not-a.dwg" "${A[@]}" > "$T/50a.txt" 2>&1; then echo "FAIL: not-a.dwg was taken"; exit 1; fi
cat "$T/50a.txt"
says "$T/50a.txt" "the file is not what its ending says: it is not written as a DWG file"
same "$PJ" "$T/plan-before.json"

echo "== 51. face-flattened-to-a-line.dwg: a face set by a block at a scale of 0 across is of no size: the cabinet's 24 x 18 x 34 1/2 in =="
J="$T/j51.json"; newjob "$J"
"$P" import maker-model "$J" "$F/face-flattened-to-a-line.dwg" --as fixture > "$T/51.txt"
cat "$T/51.txt"
says "$T/51.txt" "~ width   24 in"
says "$T/51.txt" "~ depth   18 in"
says "$T/51.txt" "~ height  34 1/2 in"
says "$T/51.txt" "left out of its sizes: 1 face of no size"
lacks "$T/51.txt" "the file holds"
lacks "$T/51.txt" "5000"
echo "maker-dwg: all steps passed"
