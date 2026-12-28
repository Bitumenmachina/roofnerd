# typed: a price typed on a line prices its material (call 392)

Written before it is built. A command-line demonstration (`demos/typed.sh`):
it drives `buildos` from an empty job. Every name and price is made up.

The job is `madeof`'s: one level 9 ft high; two walls, each 20 ft long, 6 in,
no opening; wall 1 priced as "Exterior wall, 2x6, lap siding", wall 2 as
"Exterior wall, 2x6, brick veneer"; the starter's assemblies brought in. Each
wall: 180.00 SF. By hand, as `madeof.md` has it: wall sheathing 180/32 =
5.625, whole: 6 sheets a wall; gypsum board 198/32 = 6.1875, whole: 7 sheets
a wall.

- **t0, as it was.** Nothing priced: wall 1's and wall 2's "Wall sheathing"
  both read no price; `price <job> list` shows Wall sheathing with no price.
- **t1, a price typed on the line prices the material.** `set <job> <wall 1>
  unit_cost --line "Wall sheathing" '$18.40' --status Assumed --source
  "made-up"`. Said: the estimator's price for Wall sheathing prices 2 lines
  on 2 things (the sentence `set <job> "Wall sheathing" price` says). Wall 1:
  6 x $18.40 = $110.40. Wall 2, which nobody touched: $110.40. `price list`:
  Wall sheathing $18.40/sheet, Assumed, made-up. Wall 1's line is still made
  of "Wall sheathing". Nothing says the line "no longer follows".
- **t2, typed again, it is the line's own (call 385 stands).** The same line
  at '$20': the material has a price now, so the line takes its own: wall 1
  6 x $20.00 = $120.00; wall 2 still $110.40; `price list` still
  $18.40/sheet; said: the line has its own price and no longer follows.
- **t3, tied back.** `set <job> <wall 1> made_of --line "Wall sheathing"
  "Wall sheathing"`: wall 1 $110.40 again.
- **t4, a $0 is never the material's.** `set <job> <wall 1> unit_cost --line
  "Gypsum board, hung and finished" '$0' ...`: the line's own, $0.00, marked, and it no longer
  follows; wall 2's gypsum board still has no price; `price list`: Gypsum
  board no price.
- **t5, the unit is the material's.** `unit_cost --line "Gypsum board, hung and
  finished" '$14.75/sheet'` on wall 2 (its material still unpriced): prices the
  material, wall 2 7 x $14.75 = $103.25; wall 1's line is its own from t4 and
  stays $0.00. A price typed per another unit than the material is bought by
  ('$0.46/SF') is refused in the words the price list uses, and nothing
  changes (the job file byte for byte).
- **t6, no price to unknown.** `unit_cost --line "Wall sheathing" unknown` on
  wall 2 while the material is priced: as today (the line's own, no price);
  the material keeps $18.40/sheet.
- **t7, saved and opened.** The job after t1 saved, opened and saved again:
  byte for byte (its day stamp set aside). A job the program as it was made
  (a line its own at a typed price, its material unpriced) opens and reads as
  it was: nothing is re-read into the material.
- **t8, nothing else moved.** `buildos sixteen` byte for byte
  (`ea720735ebadb007 (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before call 505, 945f47204b9a39b0 before call 464)`).

Red first: on the program as it was, t1 fails (wall 2 has no price, and the
line "no longer follows").

## After the judge (call 393)

- **t6 as ruled.** `unit_cost --line "Wall sheathing" unknown` on wall 2
  while the material is priced: the line is cut and has no price; said:
  the line no longer follows "Wall sheathing" in the price list; it has no
  price of its own. The material keeps $18.40/sheet; wall 1 still $110.40.
- **t9, unknown where there is nothing to clear.** On a job with nothing
  priced, the same typed on wall 1's sheathing: nothing changes (the job
  file byte for byte), the line is still made of "Wall sheathing", and the
  words are those `set <job> "Wall sheathing" price unknown` says.
- **t10, the material's own figure.** After t1 (Wall sheathing
  $18.40/sheet), '$18.40' typed on wall 2's sheathing: nothing changed, the
  job file byte for byte, the line still follows; '$18.40/sheet' the same.
  Then `set <job> "Wall sheathing" price '$19.00/sheet'`: both walls 6 x
  $19.00 = $114.00.
- **t11, which lines.** t1's reply also names the other line it priced:
  also priced: "Wall sheathing" on wall 2 (as the program names the wall).
- **t12, no number in a refusal.** '$18.40' typed with an empty source on
  an unpriced material's line: refused, the job as it was, and the words
  name "Wall sheathing" and no "material-" number.

## Contract 411D (call 423 point 3, call 429): what moved here

A sheet is worked exact on the line now and bought whole once on the yard's sheet. Each wall is 180 SF: its sheathing
180 / 32 = 5.625 sheet, at $18.40 $103.50 (was 6 sheets, $110.40), at $20 $112.50 (was $120.00), at $19.00 $106.875,
$106.88 (was $114.00); its board 180 x 1.10 / 32 = 6.1875 sheet, at $14.75 $91.265625, $91.27 (was 7 sheets, $103.25).
Points moved: t1b, t2, t3, t5b, t6, t10c, by those figures; the road and the words of each are as they were.

## Contract 452B2 (call 452): what moved here

The starter's sheathing carries 5 % waste, Assumed: 180 x 1.05 / 32 = 5.90625 sheet (was 5.625): at $18.40 $108.675, $108.68
(was $103.50); at $20 $118.125, $118.13 (was $112.50); at $19.00 $112.21875, $112.22 (was $106.88). Points moved: t1b, t2, t3, t6, t10c.
