# madeof: a line says what it is made of, and the price list prices it (call 384, M5a)

Written before it is built. A command-line demonstration (`demos/madeof.sh`):
it drives `buildos` from an empty job. Every name and price is made up.

The job: one level 9 ft high; two walls, each 20 ft long, 6 in, no opening.
Wall 1 is priced as "Exterior wall, 2x6, lap siding", wall 2 as "Exterior
wall, 2x6, brick veneer" (`type ... priced_as`, as `pricedcardw` c9 does).
Each wall: face 180.00 SF, net 180.00 SF, no gable.

By hand, from the starter's rows as they stand:

| line | quantity | ordered | at | comes to |
| Lap siding (wall 1) | 180.00 SF | 180.00 SF | $4.25/SF | $765.00 |
| Wall sheathing (each wall) | 180.00 SF | 180/32 = 5.625, whole: 6 sheets | $18.40/sheet | $110.40 |
| Gypsum board (each wall) | 180.00 SF, 10% waste: 198.00 SF | 198/32 = 6.1875, whole: 7 sheets | $14.75/sheet | $103.25 |

- **m0, the starter names its materials.** `import assemblies <job> starter`,
  then `price <job> list`: a row for each material the starter's Material
  lines are made of, none priced, each with the unit it is bought by. The
  count is the worker's to report and the lead's to read against the table;
  "Wall sheathing" is one row though four assemblies have the line. No row
  for a Labor, Subcontract, Equipment or General conditions line.
- **m1, a line reads what it is made of.** The two walls drawn. `lines` on
  wall 1: "Lap siding" is made of "Lap siding" (the worker's table has the
  names), price Unknown, "no price entered"; quantity 180.00 SF as before.
- **m2, one price, every line.** `set <job> "Wall sheathing" price '$18.40/sheet'`
  says it prices 2 lines on 2 things. `lines`: wall 1's and wall 2's
  sheathing each 6 sheets, $110.40. `set <job> "Lap siding" price '$4.25/SF'`:
  1 line on 1 thing, $765.00.
- **m3, waste and the piece bought are kept.** Gypsum board priced
  $14.75/sheet: each wall 7 sheets, $103.25 (the line's 10% waste, the
  material's 32 SF a sheet, whole sheets).
- **m4, a supplier's list lands.** A made-up list of five rows (Material,
  Bought by, Price) brought in with `--supplier "North Yard"`: four name
  materials of the job, one ("Cedar shakes") names nothing. Said: 4 prices
  taken, 1 row names nothing the job is made of, and it is named. `price
  list` shows North Yard's column beside the estimator's on those four; the
  estimate's supplier comparison counts the lines made of them.
- **m5, a price typed on the line is the line's own (call 385).** `set <job> <wall 1> unit_cost
  --line "Lap siding" '$5'` is taken: wall 1's lap siding is 180.00 SF at $5.00/SF, $900.00, and the
  reply says it is the line's own price and that the line no longer follows "Lap siding" in the price
  list. Wall 2's sheathing is still $110.40. `set <job> <wall 1> made_of --line "Lap siding" "Lap
  siding"` puts it back: $765.00 again, and the reply says the line's own price is dropped.
- **m6, one material, two prices, refused.** An assembly table with two rows
  made of "Test board", one at $10/sheet and one at $12/sheet: refused, both
  rows named, nothing brought in.
- **m7, a table alone brings it back.** `export assemblies` then `import
  assemblies` into a new empty job: `price list` has the same rows, units
  and "ordered at"; `export assemblies` of the second job is the first's,
  byte for byte.
- **m8, a job saved before reads as it was.** A job made by the program as
  it was (the frozen copy named in the contract), with the starter in it and
  the two walls priced line by line: opened by the new program, its
  `estimate` is the same line for line and its file saved again is the same
  byte for byte (its day stamp set aside).
- **m9, nothing else moved.** `buildos house` is byte for byte
  (`ea720735ebadb007 (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before call 505, 945f47204b9a39b0 before call 464)`); `tools/check.sh` passes.

Red first: on the program as it was, m0 fails (the price list is empty after
the starter comes in) and the rest is not run.

## Contract 411D (call 423 point 3, call 429): what moved here

A sheet is worked exact on the line now and bought whole once on the yard's sheet: each wall's sheathing 180 / 32 =
5.625 sheet, $103.50 at $18.40 (was 6, $110.40) and $100.6875, $100.69 at North Yard's $17.90 (was $107.40); the board
198 / 32 = 6.1875 sheet, $91.27 at $14.75 (was 7, $103.25). Points moved: m2a, m3, m4c, m5a. m8 (a job saved before)
is not run here; a saved job keeps the order its lines were saved with.

## Contract 452B2 (call 452): what moved here

The starter's siding carries 10 % waste and its sheathing 5 %, both Assumed. Lap siding 180 x 1.10 = 198.00 SF (was 180.00):
$841.50 at $4.25 (was $765.00), $990.00 at $5.00 (was $900.00). Sheathing 180 x 1.05 / 32 = 5.9063 sheet (was 5.6250): $108.68
at $18.40 (was $103.50), $105.72 at North Yard's $17.90 (was $100.69). Points moved: m1, m2a, m2b, m4c, m5a, m5b. Labor is
not wasted: the hanging of the siding is on 180.00 SF still.
