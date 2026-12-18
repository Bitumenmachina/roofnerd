<!-- The third judge of piece F1c: an Opus agent that did not build it and
had not judged it, 2026-12-12, on the programs of 7b8b81d against those of
c9e9435. Its report as handed back, whole. What is decided about it is call
335. -->

# Judgment: a maker's DWG model as an item, third and narrow (the mends of call 331 points 1 to 5 and call 334)

I used the frozen programs only: NEW = f1c/lead7/bin and OLD = lead5/bin. I ran no cargo, built nothing, ran no window and changed nothing under /home/user/roofnerd (`git status` is clean). I wrote only in `its scratch folder, `, and I worked out every expected size by hand in `notes.md` before running the file.
- Running notes: `its scratch folder, notes.md`
- File makers: `gen/obj.py`, `gen/obj_y2.py`, `gen/dwg.py` (with `gen/zero.py`, which writes the scale of 0 by hand), `gen/dwg3.py`
- Scripts: `imp.sh` (fresh job, import, job cksum before and after) and `roads.sh` (kind, import and drawing on one file)

## 1. Findings, worst first

**F1. Wrong size given as right. New with the mend (OLD had it right).**
- **File:** `obj/y2-second-part-forward.obj`. Object `base` is a 24 x 18 x 34.5 box at the origin, its points written before its faces. Object `top` has its 6 faces written first, then its 8 points: a 24 x 18 x 36 box at x = 100. The OBJ reader (tobj) takes this file, because it looks up a face's points only at the end of the object.
- **By hand:** 124 x 18 x 36 in, 2 objects.
- **NEW says:** "the file holds 2 objects, and the sizes are of the box round all of them" / "~ width 24 in" / "~ depth 18 in" / "~ height 34 1/2 in" / "8 points no face uses are left out of the extent".
- **OLD says:** 124 x 18 x 36 in.
- **Cause:** `obj.rs` `extent_wide` only counts a face's corner if its `v` line came before the face line (`filter(at < used.len())`). The reader itself resolves the corners later, so the size is taken from only part of the body the reader read.

**F2. Said wrong (new), and point 1 not kept whole on the same road (not new).**
- **New:** `obj/w-forward-half.obj` is the far-out box with 4 points, then the 6 faces, then the 4 top points. NEW says "? height  its body is flat in that direction (the file's z)", "4 points no face uses are left out of the extent" and "it is not drawn until it has sizes". By hand it is 34 1/2 in high. OLD said 24 x 18 x 34 1/2.
- **Not new:**
  - `v-forward-all.obj` (every face before every point, far out): NEW and OLD both say width "24 in" (by hand 24.0276) and "8 points no face uses are left out of the extent". That is false: every point is used. `extent_wide` finds no used point and falls back to the reader's single-width size.
  - `z-lines-only.obj` (see F6) is also off: width "24 in".

**F3. Ruling question: possibly a wrong size given as right.**
- **File:** `dwg/n1-scale-0xx.dwg`. The 6-face box, plus a block holding one 10 x 10 face, set at (5000, 0, 0) at scale (0, 1, 1). The converter confirms the file holds 41 = 0.
- **NEW says:** "the file holds 2 bodies, and the sizes are of the box round all of them" / "~ width 5000 in" / "7 faces read, in 1 block set in the model".
- **Why it matters:** the face now has no area, but it is a 10 in line, so call 325's rule that a thin face with length stays keeps it. Scale 0 in two or three directions is mended (see point 2). The lead should rule whether a face with no area, flattened by a scale of 0, may give a size.

**F4. Said wrong: one file, two answers. Not new, and against call 334 as written.**
- **Files:** `p5/pdf.dwg` (demos/plans/made-up-plan.pdf under a .dwg name) and `p5/dxf.dwg` (demos/dxf/plan-inches.dxf under a .dwg name).
- **`kind` and `import maker-model` say:** "not read: the file is not what its ending says: it is not written as a DWG file".
- **`drawing` takes them both and the job changes:**
  - pdf.dwg: 'drawing "A plan": page 1 of 1 of .../pdf.dwg (PDF), 792 by 612 points, 8 straight lines to snap to; no scale yet'
  - dxf.dwg: brought in as a DXF at true size.
- **Cause:** `dxf.rs` `closed_format` skips a file that begins `%PDF` and checks for a DXF first. OLD behaves the same.

**F5. Said wrong or not said: body counts for meshes. Not new; it comes from the narrowed count.**
- `dwg/m3b-three-apart-once.dwg`: three mesh boxes 100 apart in one block, set once. NEW and OLD say "~ width 224 in" and "3 meshes read, in 1 block set in the model". Nothing tells the person the size is a box round three separate things.
- `m9` is the same shape with a block holding the 6 faces and one mesh box: it says "the file holds 2 bodies".
- `m1` is a block of 2 mesh boxes 50 apart, set twice. By hand 274 x 18 x 34.5. It says "the file holds 2 bodies" (by hand 4 separate things; 2 by the narrowed rule).

**F6. Took what should be refused. Not new.**
- **File:** `obj/z-lines-only.obj` holds only `l` lines of 4 points each, far from the origin.
- **NEW and OLD say:** item made, "~ width 24 in", "12 triangles read", "8 points no face uses are left out of the extent".
- **Why it matters:** `obj.rs`'s own rule is that a line alone is not a body. tobj makes faces of an `l` line of 3 or more points.
- **Related:** in `g-line3.obj` the line now rightly gives no size (OLD gave width 1234591 1/4 in), but "13 triangles read" still counts it.

**F7. Words.** In `n4-mesh-scale0.dwg` the reply says "6 faces and 1 mesh read", but the mesh gave nothing: all 6 of its faces have no size. The second judge noted the same.

## 2. The six points

1. **OBJ road keeps a size whole: holds for every case brief point 1 lists. Breaks on faces written before their points (F1, F2) and on files of lines only (F6).** Holding cases:
   - all give 24.0276 x 18 x 34 1/2 in (OLD gave 24 in): the base box, negative indices, `v/vt/vn` and `v//vn` corners, tabs, CRLF, CR alone, `v` with w = 1, `v` with colours, weight 2 (said), the numbers .5 / 2.45276e1 / +0 / 18. / 0. / 3.45E+1, two groups (124.0276 in), and mm, in and ft with `--unit` (OLD: 24.0157 and 24.0938).
   - Far points no face uses do not widen the size and are said: "2 points no face uses are left out of the extent".
   - A face of two corners, an `l` of 2, and `p`: ignored.
   - 1e308 or nan at a used point: refused. The same at an unused point: comes in, right, and is said.
   - A missing point, or index 0: refused, "a face names a point the file does not have".
   - 3e38: refused as more than a job holds.
   - The box at the origin: the same as OLD.
2. **A face set at no size: holds** for scale 0 in two or three directions, turned and tilted, in a block of a block (with or without an offset), as a row of three, and for a mesh in such a block. Each gives 24 x 18 x 34 1/2 with "N face(s) of no size". OLD gave 5000, 2797.501 x 4160.2515, and 5060. Scale 0 in one direction is F3.
3. **A mesh set more than once is a body each time: holds:**

   | File | Result |
   |---|---|
   | mesh-in-a-row | 84 in, 3 bodies |
   | grid of 2 x 3 | 54 x 58 x 34 1/2, 6 bodies |
   | block of a block set twice | 54 in, 2 bodies |
   | a loose mesh plus a block | 124 in, 2 bodies |
   | three touching meshes set once | 1 body, no line, as before |

   The same in 2000 to 2018. Counts by hand for separated meshes inside one placement: F5.
4. **A mesh face naming a point the mesh does not hold: holds.**
   - Corner 99, -99, or 9 of 8: width, depth and height Unknown, "1 damaged part of the file not read: save it again from the program that made it", in every year including 2000.
   - A bad mesh set twice is counted once; one bad mesh of two makes the sizes Unknown.
   - A bad mesh in a block never set, or on a layer that is off, does not count against the file.
   - No good file was called damaged: mesh triangles (4th corner 0), negative (invisible-edge) corners, the 40 made-up files and the 9 real ones.
5. **One file, one answer: holds for every first-six-bytes case:**
   - AC1009, AC1006, AC1000, AC1011: kind and import say "saved before AutoCAD Release 13 ... save it as AutoCAD 2004 or later"; drawing says "(DWG, before Release 13) ... save it as a DXF".
   - AC1013, AC1016, AC1099, AC1040: kind and import say "a year that is not read (AC10xx): save it as AutoCAD 2004 or later"; drawing says "(DWG, version AC10xx)".
   - AC10AB, words beginning "AC10AB", plain words, an empty file, 5 bytes, a job file and an OBJ, all named .dwg: all three roads say "not what its ending says: it is not written as a DWG file".
   - The job was the same after every refusal (cksum).
   - **Breaks** for a PDF or a DXF under a .dwg name (F4).
6. **What a mend may have broken: none of the pages or files the brief lists; F1 and F2 are breaks from point 1's mend.**
   - With NEW, `maker-dwg.sh`, `maker-shape.sh`, `dxf.sh` and `kind.sh` all pass. With OLD the first three fail on their new steps, and `kind.sh` passes.
   - OLD against NEW on 58 files (40 DWG, 5 OBJ, 4 STEP, 9 real), job path masked, only 4 files differ, each from one of points 1 to 4: face-set-at-no-size, mesh-face-no-point, mesh-in-a-row, and box-far-from-origin.obj. No real file changed by a word.
   - **What the mend did break:** OBJ files whose faces come before their points (F1, F2).

## 3. What I tried that held (briefly)
- All of the files listed under points 1 to 5 above, each against a figure worked by hand.
- The converter's own reading (dwg2dxf) of the scale-0 inserts and of the mesh corner indices matched what I meant to write.
- A real DWG under the endings .dxf, .pdf, .png, .obj and none: the three roads agree, each giving its own answer for a DWG.

## 4. One line
F1 stands in the way of accepting the piece: point 1's mend gives a wrong size, with the reply saying it is the box round both objects, for an OBJ file the reader takes (faces written before their points), where OLD was right. F3 needs a ruling, and F4 to F6 are older but still stand against points 4 and 5 as written.
