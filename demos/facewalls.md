# facewalls: a plan drawn with both faces of its walls and no border

Written before the mend it shows (call 461 point 2, contract 461P; the
finding is A3 of `record/research/judgment-files-1225.md`). A house drawn
large on its sheet, as two nested rectangles, had its outside lines taken
for the sheet's border: one wall was found, in doubt, where there are
five. The script is `demos/facewalls.sh`.

## The sheets (`demos/facewalls.py`; every size invented)

Letter sheet on its side, 792 by 612 points, at 1/4" = 1'-0" (18 points a
foot). The page itself is written by `tools/made-up-plan.py`.

The house: 40' 0" by 24' 0" outside, its southwest outside corner at 36,
126 points. The outside face is one rectangle, 720 by 432 points; the
inside face is another, 6" (9 points) in. One partition, two lines 4 1/2"
apart, the first 24' 0" from the west outside face, from inside face to
inside face. 4 + 4 + 2 = 10 lines.

- **bare**: the house and nothing else. The outside rectangle covers
  720 x 432 / (792 x 612) = 0.64 of the sheet.
- **border**: a border 9 points in from the sheet's edge, and a title
  block of 4 lines with 2 lines across it. 10 + 4 + 6 = 20 lines.
- **double**: the same with the border drawn as two lines 6 points apart
  (4" at scale, as far apart as a thin wall). 24 lines.
- **shell**: the two rectangles and no partition. Nothing on the sheet
  tells four walls from a border drawn with two lines. 8 lines.

The scale is set from the south outside line: 36,126 to 756,126 is 40 ft.

## What is there, by hand

Center lines. An outside wall's stands 3" inside its outside face, so an
outside wall is 6" shorter than the house. The partition is drawn 23' 0"
long and runs to the center lines of the walls it meets: 3" more each end.

| Wall | Length | Thick |
|---|---|---|
| South, north | 40' 0" - 6" = 39' 6" | 6" |
| West, east | 24' 0" - 6" = 23' 6" | 6" |
| Partition | 23' 0" + 6" = 23' 6" | 4 1/2" |

## The checks

1. **f1** bare: 5 walls, these lengths and thicknesses, none in doubt.
2. **f2** bare: no line is called the sheet's border; the walls close.
3. **f3** border: the same 5, none in doubt; the border's 4 lines and the
   title block's 6 are counted as such.
4. **f4** double: the same 5, none in doubt; the border's 8 lines said.
5. **f5** shell: the 4 outside walls, each in doubt, and why.
6. **f6** bare, laid with `--lay`: 5 walls in the job, all Assumed.
