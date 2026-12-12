# Judgment: piece T (posts, beams and pad footings in the takeoff; a lumber size written "5/4 x 6"), cold

A judge (Opus) that did not build it, on programs frozen from the tree of
835c8a6 beside the programs of f0224a4, 2026-12-12. It built nothing, wrote
only in a scratch folder of its own, made every job up, and worked each
figure by hand before running it. Its report came back as text and is
written here by the lead the turn it arrived; what is decided is
`DECISIONS.md` call 326.

**No wrong money.** No quantity or dollar moved between the two programs on
any job, and the takeoff's new lines matched every hand figure.

## Findings, worst first

**1. A panel's size in feet is now read as lumber** (the finish carpenter,
the framer). New with this piece; a misleading drawn size, no money. "2 x 4
ft panel", "2 x 4' panel", "Plywood 2 x 4 ft", "2 x 8 ft lattice" on a
corner-board line: each names a sheet in feet and should be drawn 3 1/2 in
by 3/4 in, saying it names no size. The program draws a 2x4 (1 1/2 in by 3
1/2 in) and, for the lattice, a 2x8. The program of before read none of
these; it did and does misread "2x4 ft" written without spaces. "3 x 5 ft
landing" escapes only because 3 is not a lumber thickness. "1 x 6 ft" and
"1 x 6 in" are read as 1x6.

**2. A second size in the same words is passed over without a word** (the
finish carpenter). "1 x 4 over 5/4 x 6" is 1x4; "1 x 6 - 2 x 4" is 1x6; "1
x 4, 2 x 6 backer" is 1x4. Nothing says another size was there.

**3. Temporary pads, posts and beams are counted as work to build, and the
word is lost** (the remodeler). As walls and strip footings already are. A
temporary pad is in "to build"; a temporary beam alone prints its line with
no "as it stands". Shoring that comes out again reads as new work.

**4. The three ways do not add to the total shown** (the estimator). Three
pads of 0.1929 CY, one new, one existing, one to demolish: "0.58 CY as it
stands", then 0.19, 0.19 and 0.19, which add to 0.57.

**5. Four places a pad moves the total a hundredth** (the concrete man, the
estimator). Three pads 34 in square by 15 in: each 0.371656 CY, held
0.3717; the line says 1.12 CY where the geometry gives 1.11497. The
estimate prices the same 0.3717 CY a pad, so one arithmetic holds.

**6. A size the trade writes and the program does not read is said to be no
size** (the finish carpenter). "1 x 2", "6/4 x 6", "2 x 2", "4 x 4", "3/4 x
6", "6 x 5/4": each "drawn at 3 1/2 in by 3/4 in: the line names no size".
The program of before does the same.

**7. Smaller.** Pads and posts give their three ways on one line that
repeats the name where walls, footings, beams and concrete give a table.
`show` on a pad prints "base, above its level's floor -2.166666667 ft"; a
pad typed 4 ft by 2 ft shows length 2 ft and width 4 ft; a pad of unknown
thickness shows "plan area unknown" though plan area is width by length. A
thickness of 0 in the file is refused with "nobody gave one". A beam with a
missing type is "not a run type". The usage's "a beam for each pair of
points" reads as separate pairs. `type pad --round` is offered in the usage
and then refused, so a round pier cannot be taken off. `structure` writes
"8 LF tall" of a post and lists pads to demolish and existing with no mark.
(All but the first are the program of before's as well.)

## What held

- Two levels with its own sizes: each level's lines hold only its own; the
  difference from the program of before is only the new lines. Known
  concrete carries no mark, Assumed carries its mark.
- Three pads 2 ft 6 in square by 10 in: 0.58 CY; `show` gives 0.1929 CY
  each; the estimate and the CSV price 0.1929 CY a pad.
- Every mix of new, existing and to demolish across pads, posts and beams
  matched by hand; nothing counted twice.
- `sixteen` makes the same file on both programs (880d9fd3c364b5f7), its
  takeoff and estimate the same to the byte; its `trim --pieces` changes
  only the pieces' size, source and a 1 in offset, as meant.
- A thickness, a type's width, a beam's line, both pads of a level made not
  known: each "no total, N of M missing" with the pads or the beam named;
  never 0.00, never the part sum. `check` says the file's figures do not
  agree with what is drawn.
- Read rightly: 5/4 x 6 with x, X and the times sign; 1 x 8 with extra
  spaces; 2 x 4; 1 x 3, 5, 10, 12; 5/4 x 3 to 12; 2 x 3 to 12; a size at
  the start or the end of the words. Rightly not read: "1x", "x 6", "1 1 x
  6", "24 x 36 window casing", "paint 2 x coats", "6 x 5/4", "10 x 1", "1
  by 8", "5 / 4 x 6", "1-1/4 x 6", "11 x 6", "15/4 x 6".
- The same trim job built by each program: estimate, takeoff, trim, lines,
  finishes, the CSV and the workbook the same; the BIM file differs only in
  its own name.
- Refused as they should be: beams one over another, a beam of no length,
  two pads in one place, lines whose words differ only in spacing.

## Not done

The window. The VIF dollars riding on Assumed pad and beam types. The BIM
file's pads, posts and beams checked by the outside checker. Whether a pad
drawn over a strip footing counts concrete twice (the clash list says pads
are not tested against footings). Lumber sizes in casing, fascia and rake
lines beyond the sample house's.
