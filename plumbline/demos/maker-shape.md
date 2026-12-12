# maker-shape: a maker's OBJ or STEP model imported as an item (`demos/maker-shape.sh`)

Call 307 (lane F, piece F1b). Written before the program reads either kind.
Every file is made up and kept in `demos/maker-shape/`: `range-hood.obj` was
written by hand; `base-box.step` and `hinge-leaf.step` were made for the trial
of call 302 by a modelling program run beside this one, at made-up sizes;
`cut-short.step` is the first 2,600 bytes of `base-box.step`.

An item's size is shown as the program shows one today: in decimals of an
inch, as stored, to four places with the noughts cut (call 310: this page first
said sixteenths, which is how the program writes a placed thing's place and a
connection, not an item's size; an item's size written as the trade writes it
is its own piece, owed). By hand:

| file | the body, in the file | in inches | shown |
|---|---|---|---|
| `range-hood.obj`, said to be cm and to stand on y | 76.2 across, 45.72 high, 50.8 front to back | 76.2 / 2.54 = 30; 50.8 / 2.54 = 20; 45.72 / 2.54 = 18 | width 30 in, depth 20 in, height 18 in |
| `base-box.step`, mm stated | 600 x 500 x 850 | 600 / 25.4 = 23.6220; 500 / 25.4 = 19.6850; 850 / 25.4 = 33.4646 | width 23.622 in, depth 19.685 in, height 33.4646 in |
| `hinge-leaf.step`, mm stated | 100 x 45 x 10 | 100 / 25.4 = 3.9370; 45 / 25.4 = 1.7717; 10 / 25.4 = 0.3937 | width 3.937 in, depth 1.7717 in, height within 0.004 in of 0.3937 in |
| `base-box-inch.step`, inches stated the usual way (a millimetre statement first, as the base the inch is given in) | 600 x 500 x 850 | no conversion: 600; 500; 850 | width 600 in, depth 500 in, height 850 in |
| `two-boxes.obj`, said to be inches | two boxes of 10, one from x 0 to 10, one from x 100 to 110 | the box round both: 110; 10; 10 | width 110 in, depth 10 in, height 10 in |
| `flat-sheet.obj`, said to be inches | a sheet 10 by 20 at z 0 | 10; 20; nothing up | width 10 in, depth 20 in, height Unknown |

(The hinge leaf's height runs across a rounded edge, and a curve is read to
within 0.1 of the file's unit: 0.1 mm is 0.004 in. The size's source says so.
`base-box-inch.step` is `base-box.step` with its unit stated as inches and its
numbers left as they are: a file to prove the unit, not a thing anyone makes.)

## What a person does, and what he must be told

1. `plumbline kind demos/maker-shape/range-hood.obj` and the same for
   `base-box.step`: each is said to be "a maker's model".
2. A new job. `import maker-model <job> range-hood.obj --as equipment --unit cm
   --up y`: one item named "range-hood", equipment; width 30 in, depth 20 in,
   height 18 in, each Assumed, each naming the file and saying it is the extent
   of its body and that the unit was said by the person, not by the file. The
   reply says: 12 triangles read; maker and model Unknown, "not said in the
   model"; no connection is read from this kind of file; it is drawn as a box
   and the body's own shape was not kept. Nothing is placed.
3. The same file with no `--unit`, under another name (`--name "Hood, no
   unit"`): the item comes in with its three sizes Unknown, and the reply says
   the file states no unit, gives the body as it lies in the file (76.2 x 45.72
   x 50.8) and says how to say the unit. Nothing is guessed.
4. The same file with no `--as`: refused, saying a file of this kind does not
   say what the thing is and how to say it (fixture, equipment, furnishing).
   The job is byte for byte what it was.
5. `import maker-model <job> base-box.step --as furnishing --name "Base box"`:
   one item "Base box", a furnishing, width 23.622 in, depth 19.685 in,
   height 33.4646 in, Assumed, naming the file and "the extent of its body";
   the reply says the file states millimetres and counts what was read (1
   solid, 6 faces).
6. `import maker-model <job> hinge-leaf.step --as furnishing`: one item
   "hinge-leaf", width 3.937 in, depth 1.7717 in, height within 0.004 in of
   0.3937 in, its source saying curves are read to within 0.1 mm (the part
   with arcs on which the first reader tried in call 302 took memory without
   limit: it is read, 12 faces).
7. `cut-short.step`: refused in one plain line that says the file is not a
   whole STEP file or is damaged and to export it again, with the reader's own
   words after it in brackets (no name of a library, nothing of the program's
   insides); the job is byte for byte what it was.
8. `base-box.step` a second time under the same name: refused by name, the job
   byte for byte what it was.
9. A level made and "Base box" placed: `takeoff` counts 1 furnishing placed on
   the level; `estimate` and `check` run as before.
10. The saved job is read back and written again byte for byte; nothing in its
    format is new: the items are rows as an IFC maker's model makes them.

11. `base-box-inch.step --as furnishing --name "Inch box"`: width 600 in,
    depth 500 in, height 850 in, and the reply says the file states inches.
    The same file with its two unit statements in the other order says the
    same. (Call 310, M1: the first unit statement in the text was taken, which
    in a file stated in inches is the millimetre the inch is given in.)
12. `two-boxes.obj --as fixture --unit in`: width 110 in, depth 10 in, height
    10 in, and the reply says the file holds 2 objects and the sizes are of
    the box round both.
13. `flat-sheet.obj --as fixture --unit in`: width 10 in and depth 20 in,
    Assumed; height Unknown, saying the body is flat in that direction (the
    file's z); without all three sizes it has no shape, and that is said.

14. `base-box-inch.step` with its one context listing both the inch and the
    millimetre (a copy the script makes, in either order): no size is given.
    Width, depth and height are Unknown, and the reply says the file names two
    different length units and names them. (Call 312, N1: the first one listed
    was taken, so one file read 600 in or 23.622 in by the order of a list.)
15. `two-boxes.obj` with the three bytes a Windows editor puts first (a copy
    the script makes): the reply of step 12, figure for figure: 110 in, 10 in,
    10 in. (N4: the first point was lost and every face read one point off.)
16. A wedge of four points, (0, 0, 0), (0, 10, 0), (0, 0, 10) and (10, 0, 0),
    its four faces, the last point written with a fourth number, 2 (a file
    the script writes), `--unit in`: width 10 in, depth 10 in, height 10 in,
    and the reply says 1 point has a fourth number, which is not used (call
    314, T4: it said "carries a weight"). (N5: the
    point was divided by it and the width read 5 in. In an OBJ file the
    fourth number is a weight for curves; a face does not use it.)
17. `hinge-leaf-m.step`, the hinge leaf of step 6 stated in metres (every
    length a thousandth of the millimetre file's): each of its three sizes
    within 0.004 in of the hand figure (width 3.937 in, depth 1.7717 in,
    height 0.3937 in), checked as numbers, and each size's source says curves
    are read to within 0.1 mm. (N8: a curve was read to within 0.1 of the
    file's own unit, which in metres is 3.9 in. A curve is cut into flats at
    different places at different scales, so a size on a curve is the hand
    figure to within what is promised, 0.1 mm, which is 0.004 in, and not to
    the last figure shown: call 312, as ruled after the build.)
18. `base-box.step` under the name `base-box.obj`, and `two-boxes.obj` under
    the name `two-boxes.step` (copies the script makes): each is refused in
    the words `plumbline kind` gives it, "the file is not what its ending
    says", and neither refusal speaks of IFC. (N7.)

19. A wedge as in step 16 with its far point written `V 500 0 0` (a capital,
    which OBJ does not have), the three other points and four faces as they
    were, and a fifth point (1, 0, 0) after it so that every face still
    finds a point (a file the script writes), `--unit in`: width, depth and
    height are Unknown, and the reply says 1 line was not read and quotes
    it, `V 500 0 0`, with its line number. (Call 314, T1: the line was
    passed over, the faces read one point off, and the width came in as
    1 in, Assumed, where the file says 500 in.) Where one line is not
    read the reply says "1 line of the file was not read (line 4: ...)";
    "the first" is said only where there are more (call 316, U5).
20. The wedge of step 16 without its fourth number, and after its faces a
    line that holds one byte, the end-of-file mark old DOS programs write
    (Ctrl-Z), `--unit in`: 10 in x 10 in x 10 in, Assumed, as the wedge is
    without the mark, and no word of a line not read. (Call 316, U1: the
    three sizes were Unknown and the line quoted was `"?"`.)
21. The same wedge with every line ended by a carriage return alone, as an
    old Mac program writes: 10 in x 10 in x 10 in, Assumed. (Call 316, U3:
    the file was refused as having no faces.)
22. `box-far-from-origin.obj --as fixture --unit m`: a box 0.6103 m by
    0.4572 m by 0.8763 m whose corner stands at (500000, 4500000, 0), as a
    model keeps a site's own coordinates. By hand 0.6103 / 0.0254 =
    24.0276 in, 0.4572 / 0.0254 = 18 in, 0.8763 / 0.0254 = 34.5 in: width
    24.0276 in, depth 18 in, height 34 1/2 in, Assumed. (Call 331, point 1:
    width 24.6063 in and depth 19.685 in, given as right. The OBJ reader
    kept each number to seven figures and the size was lost among the
    figures of where the thing stands.)
23. `two-parts-faces-first.obj --as fixture --unit in`: two objects; the
    first a box 24 by 18 by 34.5 at the origin, its points written before
    its faces; the second a box 24 by 18 by 36 standing at x = 100, its six
    faces written before its eight points. By hand, across 0 to 124, front
    to back 0 to 18, up 0 to 36: width 124 in, depth 18 in, height 36 in,
    "the file holds 2 objects", and no line of points no face uses. (Call
    335: width 24 in, height 34 1/2 in and "8 points no face uses", given
    as the box round both.)
24. `far-faces-before-points.obj --as fixture --unit in`: step 22's box at
    a site's coordinates, in inches (1234567.25 to 1234591.2776 across,
    7654321.5 to 7654339.5 front to back, 100.125 to 134.625 up), every
    face written before every point. By hand: width 24.0276 in, depth 18
    in, height 34 1/2 in; no line of points no face uses. (Today width 24
    in and "8 points no face uses".)
25. `far-half-points-after.obj --as fixture --unit in`: the same box, its
    four lower points, then its six faces, then its four upper points. By
    hand the same three sizes; no line of points no face uses. (Today its
    height is said to be flat, and "4 points no face uses".)
26. `lines-only.obj --as fixture --unit in`: the same eight points and six
    `l` lines of four points each, no face. Refused: "the file has no
    faces, so there is no body to size", and nothing is written to the
    job. (Today an item is made, 24 in wide, "12 triangles read".)
27. `box-and-a-line.obj --as fixture --unit in`: step 24's box with its
    points first, three points more at (0, 0, 0), (1, 1, 1) and (2, 0, 5),
    and one `l` line through the three. By hand the box's three sizes, "12
    triangles read" and "3 points no face uses are left out of the
    extent". (Today "13 triangles read".)

Red before the piece: 1, 2, 3, 5, 6 (the program says of each file that it is
not a kind it reads). Green after. Red before the fixes of call 310: 7 (the
refusal's words), 11, 12, 13. Red before the fixes of call 312: 14 to 18. Red before
the fix of call 314: 19. Red before the fixes of call 316: 20, 21, and
19's words. Red before the fix of call 331: 22. Red before the fix of call 335: 23 to 27
(23 and 25 were right before call 331's fix and wrong after it).
