# Judgment: piece T3 (call 333), the sizes a trim line's words name, fourth reading

2026-12-12. A judge that did not build it (Sonnet), cold, on the frozen
programs: OLD is the program of d98592f (T2), NEW the program with T3 in
(the main tree at 7b8b81d with T3 laid in; committed as 187bf5a). Every
line was made up and worked by hand before it was run. Seats: the finish
carpenter, the siding man, the estimator. The judge changed nothing in the
repository. What is decided about it is call 337.

## Findings, worst first

1. **A real 5/4 size is lost to a number that only counts pieces.** New
   with this piece. Seat: finish carpenter.
   - Words: "Corner boards, 2 5/4x6 boards", "Corner boards, Item 12
     5/4x6", "Corner boards, 12 5/4x6", "Corner boards, 3-5/4 x 6".
   - By hand: 5/4x6, 1 in by 5 1/2 in. A carpenter reads "12 5/4x6" as
     twelve pieces of 5/4x6.
   - NEW: `3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: the
     line names no size)`. OLD drew 5 1/2 in wide, 1 in thick, from
     "5/4x6".
   - It is flagged, not silent, and it is the rule as written ("a whole
     number before a fraction-first size"). It does not agree with "4
     1x6", "24 2x4" and "2 1x6 and 1x8", which still read.
2. **Point 17 is not done for a hyphen with spaces round it.** Not new.
   Seats: finish carpenter, estimator.
   - Words: "Corner boards, 1 - 1/4 x 6". By hand: no size, as "1-1/4 x
     6".
   - NEW: `3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in:
     1/4x6 is not a size this draws)`: a size the words do not say.
   - "1-1/4 x 6", "1 1/4 x 6", "1 1/4x6" and "2-1/2 x 6" now all say "the
     line names no size". "1-1/4 x 6 over 1x8" is now 1x8 only.
3. **Smaller gaps in point 16.** Not new, and safe. Seat: finish
   carpenter.
   - "1x6 -1 /2" and "1x6 1/ 2" still draw a plain 1x6.
   - By the rule's letter these now name no size and fall to the flagged
     default: "1x6 - 1/2 round", "1x6 - 3/4 in thick", "1x6,5 pieces",
     "5/4 x 6 - 1/2" (OLD drew 5/4x6 for the last). A carpenter would call
     each a plain 1x6 or 5/4x6. Each is flagged and is mended by retyping.
4. **A size after a leading figure is no longer found.** New, deliberate,
   and the judge thinks it right. Seat: siding man.
   - "Corner boards, 8 x 1 x 6" and "6 x 5/4 x 8": OLD read the last two
     figures; NEW says the line names no size, since the first two (8x1)
     are none. It follows ruling 1 of call 333 and is flagged.

## What held (both programs; lines not listed were not run)

- Point 15 as written: "2 x 2 x 8", "2 x 2 by 8", "2 by 2 by 8", "2x2x8"
  (2x2 not drawn, no "2x8"); "1x2 x 8"; "2 x 4 x 8", "2 × 4 × 8", "2 x 4 x
  8'", "2 x 4 by 8 by 2" (2x4, no "4x8"); "2 x 4 x 8 x 2"; "1 x 6 x 8", "1
  x 6 x 8 ft", "1 by 6 by 8", "1x6x8 x 2", "1 x 6 x 8 x 10 over 1x8"
  (1x6); "5/4 x 6 x 8", "5/4 x 6 x 12 x 8" (5/4x6); "1 x 6.5 x 8" (no
  size).
- Chains and sizes are not confused: "1x6x8 over 1x8x10", "1 x 6 x 8 over
  1x2", "1x6x8 and 1x8", "1x6x8, 1x8" name the second size; "1x6 over
  1x8" and "1x6 1x2 1x8" are unchanged; "2x2x8 over 1x6" and "1x6 over
  2x2x8" read 1x6 and also name 2x2. "2x2x 8" and "2x 2 x8" read as 2x2.
- Point 16's near misses still read as plain 1x6: "1x6, 5.5 in", "1x6 - 2
  pieces", "1x6 / painted", "1x6 - 1 coat", "1x6 -2", "1x6 1 / painted",
  "1x6,  5". The five ruled forms, and "1x6 / 2", "1x6,5/4", "1x6 1/4",
  name no size.
- Point 17: "5/4 x 6" is 1 in by 5 1/2 in; "1x3 5/4x6" names 5/4x6; "1x6
  1x2 1x8" has its three; "qty 3 5/4 x 6", "1 5/4 x 6", "8 5/4 x 6",
  "1.1/4 x 6", "1 1/2 x 6" unchanged; "1 1x6", "2 - 1x6", "4 1x6", "24
  2x4" still read.
- **No money moved.** On the sixteen-division house, with twelve trim
  lines reworded (all twelve taken): `estimate`, `takeoff`, `trim`,
  `lines`, the CSV and the saved job byte for byte OLD against NEW;
  `check` differs only in the path it prints; the workbook's parts the
  same but for document properties. `trim --pieces`: 114 lines on both,
  the same LF and quantities; the pieces' sizes and sources differ, and
  the ends of the corner boards whose width changed, as a drawn size's
  change must.

## Does anything stand in the way

Finding 1 is the one to decide: a real 5/4x6 with a count before it loses
its size (flagged, but a size the program of before read). Finding 2
leaves point 17's own fault in place for one writing. Nothing breaks
money, and no false size is given "from the line's own words".
