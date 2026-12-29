# yard: the yard's sheet goes out and comes back (call 389, M5b)

Written before it is built. A command-line demonstration (`demos/yard.sh`):
it drives `buildos` from an empty job. Every name and price is made up.

The job is `madeof`'s: one level 9 ft high; two walls, each 20 ft long, 6 in,
no opening. Wall 1 is priced as "Exterior wall, 2x6, lap siding", wall 2 as
"Exterior wall, 2x6, brick veneer". Each wall: face 180.00 SF, net 180.00 SF.

By hand, from the starter's rows as they stand (both walls together):

| what is bought | quantity | ordered |
| Wall sheathing | 2 x 180.00 SF | 2 x 6 = 12 sheets (180/32 = 5.625, whole: 6) |
| Gypsum board | 2 x 198.00 SF (10% waste) | 2 x 7 = 14 sheets (198/32 = 6.1875, whole: 7) |
| Lap siding (wall 1) | 180.00 SF | 180.00 SF |
| Batt insulation | 2 x 180.00 SF | 360.00 SF |
| Paint | 2 x 180.00 SF | 2 x 2 = 4 gal (180/175 = 1.029, whole: 2; call 402) |

The sheet to quote has 12 rows: eleven materials the two walls' lines are
made of (Stud, 2x6; Plate, 2x6; Header; Sill, 2x6; Wall sheathing; Weather
barrier; Batt insulation; Lap siding; Corner board; Gypsum board; Paint) and
"Brick ties and flashing", a line of wall 2 that names no material (call 385).

- **y0, the sheet to quote has a place for the yard's price.** `export
  supplier <job> quote.csv`: the heading row ends with a column "Unit price" (headed "Price" until call
  410), empty on all 12 rows; every column that was there is where it was (call 411 took off "Lines" and "Work": y12). Its second line
  still says none of our prices are in it. The same for `quote.xlsx`.
- **y1, the yard's sheet comes back.** On a copy of `quote.csv` the yard has
  typed: Wall sheathing 19.10, Gypsum board 13.90, Lap siding 4.05, Paint 0,
  Brick ties and flashing 0.42; eight rows left empty. `import prices <job>
  back.csv --supplier "North Yard" --status Assumed --source "made-up quote"`:
  - 3 quotes taken, each North Yard's, Assumed, "made-up quote"; the job had
    no price for the three and takes North Yard's (call 108), and says so;
  - Paint: $0.00 is not a quote: not taken, its row named;
  - Brick ties and flashing: the price list has nothing of that name; it is a
    row of the sheet, so it is taken, and set on its line (call 542): 180 SF x
    $0.42 = $75.60;
  - 8 rows North Yard did not quote (13 less those five; Corner board, Header and
    Sill, at 0 LF, are no rows: call 464 D): one line with the count. No quote of
    "no price" is set for them: `price list` shows no North Yard row on Batt
    insulation, and Paint has no price and no quote.
  - The sheet's "How sure" is the quantity's: the three quotes are Assumed
    though nothing in that column says so of a price.
  `estimate`: Wall sheathing 12 sheets at $19.10 = $229.20; Gypsum board 14
  sheets at $13.90 = $194.60; Lap siding 180.00 SF at $4.05 = $729.00; the
  job cost $1,152.80; the two Paint lines have no figure (not $0.00).
  The same sheet as `back.xlsx` gives the same.
- **y2, our own price list under a yard's name.** A fresh copy of the job;
  the estimator's own prices: Wall sheathing $18.40/sheet, Lap siding
  $4.25/SF, Gypsum board $14.75/sheet (job cost 12 x 18.40 + 180 x 4.25 +
  14 x 14.75 = 220.80 + 765.00 + 206.50 = $1,192.30). `export prices`: 54
  rows. On the copy that comes back the yard has typed over two cells: Wall
  sheathing 19.10 and Batt insulation 0.88; 52 rows are as they went out.
  `import prices <job> back.csv --supplier "North Yard" --status Assumed
  --source "made-up quote"`:
  - 2 quotes taken: Wall sheathing $19.10/sheet beside the estimator's $18.40
    (which stands); Batt insulation $0.88/SF, which the job had no price for
    and takes;
  - 52 rows are our own, unchanged: not taken as North Yard's; one line with
    the count;
  - `price list`: Lap siding and Gypsum board have no North Yard row;
  - job cost $1,192.30 + 360 x 0.88 = $1,192.30 + $316.80 = $1,509.10.
  The same list brought in without `--status` and `--source` (call 389,
  rule 3 as ruled at the first hand-back): the list is ours come back (52 of
  its rows are our own, unchanged), so the two rows typed over do not keep
  our words: both quotes are taken, Assumed, where from "North Yard, typed on
  our price list", and one line says so. Nothing of North Yard's reads
  "made-up". The figures are the same: $1,509.10.
  A one-row list of a supplier's own, with its own how sure and where from
  that happen to read as ours do, is not ours come back (no row of it is our
  own, unchanged): its row is taken with its own words, as before.
- **y3, two rows, two prices.** A yard's own list (Material, Bought by,
  Price): Batt insulation 0.85, Batt insulation 0.95, Paint 46.00, Paint 46.00.
  Brought in for "East Yard": neither Batt insulation row is taken and both
  are named with their rows; Paint is taken once at $46.00/gal (by the gallon since call 402; made up).
- **y4, a zero somebody typed on purpose still stands.** `set <job> Paint
  price '$0/gal' --status Assumed --source "owner furnishes"` is taken (call
  206). `export database` and into an empty job: Paint is $0.00 there, Assumed,
  "owner furnishes", and the workbook written from the second job is the
  first's, byte for byte. A yard's list with a row at 0 brought in with
  `--status` and `--source`: that row is not taken and is named.
- **y5, a line at $0.00 is counted where the money is read.** With Paint at
  $0.00 on purpose: `estimate`'s recap says 2 lines are priced at $0.00, once;
  with no such line it says nothing of it. `export estimate out.csv`: each of
  the two Paint lines carries in its Note the mark the screen has ("its price
  is $0.00 as entered"). The workbook the same.
- **y6, nothing else moved.** `buildos kind back.csv` says what it is in a
  builder's words (a price list). `buildos house` is byte for byte
  (`ea720735ebadb007 (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before call 505, 945f47204b9a39b0 before call 464)`). `madeof`, `pricelist`, `imports`, `lists`, `export`,
  `judged-1125` and `database` pass unchanged; `tools/check.sh` passes.

Red first: on the program as it was, y0 fails (the sheet has no Price column)
and the rest is not run.

## After the judge (call 390)

- **y7, every row typed over (Y4).** The job of y2 with our own price on
  Wall sheathing ($18.40/sheet, Assumed, "made-up") and no other. `export
  prices`; a price typed on every row (Wall sheathing 19.10, each other
  row 1.00); brought in as "North Yard" with no `--status`: every row is
  taken as North Yard's, Assumed, where from "North Yard, typed on our
  price list"; none is "not used"; no price of North Yard's reads
  "made-up". Our own Wall sheathing is still $18.40/sheet.
- **y8, the earlier price stands, and is said (Y3); many changed (Y2).**
  North Yard's sheet of y1 brought in; then the same sheet with Gypsum
  board left empty and two other prices changed: "1 of them has North
  Yard's earlier price; it stands" and "2 of North Yard's N prices
  changed" (N as the sheet of y1 set).
- **y9, a counter man's unit (Y6).** A row whose Unit reads "each" for a
  material bought by the EA is taken; "pcs" the same.
- **y10, an old sheet (Y8).** The sheet to quote with its Unit price column
  cut away: refused, the job as it was, in words that name the missing
  column.
- **y11, quantity 0 in the file (Y1).** A wall with no corner: its corner
  boards line is 0.00 LF; the estimate written out carries "the line's
  quantity is 0, so it comes to nothing" on that row.

## The yard's sheet buys whole, once (call 411, contract 411A)

Written before it is built. Call 411 points 2 to 4: a material sold whole is
quoted as the whole number to buy, rounded up once on the job's total; the
Note says what it was rounded from; "Lines" and "Work" come off as columns.
Sold whole is told by the unit: EA, piece, sheet, roll, gal, qt, box, bag,
bundle, pail, tube, case, their plurals, whatever the capitals. A total within
a ten-thousandth of a whole number (the sheet holds four places) is that
number and is not rounded up.

The sample whole house (`buildos sixteen <file> --assembled`: 709 lines;
Material $123,336.42), `export supplier`. By hand, from the sheet as it is
written today (each total is the sum of its lines, to four places):

| row | worked out | on the sheet | Note begins |
| Weather barrier | 2.5039 roll | 3 roll | `2.5039 roll worked out` |
| Underlayment | 1.4088 roll | 2 roll | `1.4088 roll worked out` |
| Vapor barrier | 0.381 roll | 1 roll | `0.381 roll worked out` |
| Paint | 33.0479 gal | 34 gal | `33.0479 gal worked out` |
| Header (LF) | 198.36 LF | 198.36 LF | as today: empty |
| Concrete (CY) | 24.6816 CY | 24.6816 CY | as today: empty |
| Stud, 2x6 (whole) | 389 EA | 389 EA | as today: empty |

Every other row of the sample's sheet is whole already or in a unit of
measure (51 rows; the four above are the only rows in a unit sold whole whose
total is not whole). Since contract 410C (call 420) the sample's sheet has 59
rows and four more are rounded, each worked in `demos/samplejob.md` round 8:
joint compound 63 gal, primer 19 gal, thinset 2 bags, grout 1 bag; the four
above are as they were. Every row of the sample is new work, so no Note gains
the work's words.

- **y12, the headings and the second row.** The heading row is
  `What to quote|Quantity|Unit|How sure|Note|Unit price`, once, in the CSV
  and in the workbook; the second row is `Quantities only, by what is bought
  and the unit it is bought by. Quote every row. A quantity marked Assumed can
  change before the order. None of our prices are in this list.` 59 rows, the
  last column of each empty (the sheet of y0's job: 12 and 12).
- **y13, the four rows bought whole and the rows left as they are.** The
  table above, row by row: Quantity, Unit and the Note as written there.
- **y14, the Work column's words go first in the Note.** y0's two walls,
  wall 2 marked existing to remain with its lines kept (`mark <job> <wall 2>
  existing --keep`). The sheet today reads Work "new work; existing to
  remain" on each row both walls make, "existing to remain" on Brick ties and
  flashing (wall 2's alone) and "new work" on Lap siding and Corner board
  (wall 1's alone). After: Weather barrier 0.4 roll worked out, so 1 roll,
  Note `includes 0.2 roll on work existing to remain; 0.4 roll worked out`;
  Paint 1.8 gal, so 2 gal, Note `includes 0.9 gal on work existing to remain;
  1.8 gal worked out`; Stud, 2x6 36 EA, Note `includes 18 EA on work existing
  to remain`; Brick ties and flashing 180 SF, Note `all of it on work existing
  to remain`; Lap siding 180 SF, Note empty. (Call 418 point 3 put these words
  in the place of 411A's "new work and existing to remain" and "existing to
  remain": y17.)
- **y15, the sheet filled in comes back.** On the sample's sheet the yard
  types Stud, 2x6 7.10, Weather barrier 180.00, Paint 48.00. Brought in
  (`--status Known --source "a yard's prices on our sheet (made up)"`): 3 materials set, on 5 rows (the studs' three; call 538),
  none not used, and no note that a price reads like a row's total. The same
  three prices brought in from a list of the yard's own (Material, Bought by,
  Price, Size, the studs a row a size as the job asks them; call 538) land the same: the two estimates are the same, line for line. The
  studs by hand: 389 x ($7.10 - $6.85) = $97.25 of the move.
- **y16, a roll row's total typed as its price is said.** On the sample's
  sheet, Weather barrier typed 525.00 (3 rolls x $175.00, the row's total at
  the job's price): taken, and the note `Weather barrier: $525.00/roll is 3
  times $175.00: it reads like the row's total; a unit price was wanted`,
  once. (The sheet of today says 2.5039 rolls, and 2.5039 x $175.00 is
  $438.18, not $525.00: no such note.) Since contract 410Y4 a price three times
  the job's is held, `Weather barrier: $525.00/roll is 3 times the job's
  $175.00/roll; it reads like the row's total (3 x $175.00)`; the point brings
  the sheet with `--take-far`, and holds as it did.

Red first: on the program as it was, y12, y13, y14 and y16 fail; y15 passes
on it too (the reader is as it was).

## The yard's sheet says what is on work not new, quotes what it can, reads a counter's units (call 418, contract 411C)

Written before it is built. Call 418 points 3 to 6. The quantity of a row is
as it was: every material line the estimate prices. The Note now says how
much of it is on work existing to remain, to demolish or temporary; a row
some of whose lines have no quantity quotes the rest and names what it left
out; the units sold whole are read the way a price list reads a counter's
units; the reply counts the rows to quote. The parts of a Note go in this
order, `; ` between them: what is not in it, then the work not new, then what
it was rounded from, then what the Note held before. A kind of work's sum is
in the row's unit, to the four places the sheet holds, the kinds in the order
the program lists them (existing to remain, to demolish, temporary); new work
is not named. It takes the place of y14's words ("new work and existing to
remain"), so y14's Notes move to the words of y17.

- **y17, work not new, with its quantity.** y0's two walls, each line of
  either wall worked out by hand above and in the estimate: Stud, 2x6 18 EA
  a wall; Plate, 2x6 5 piece; Header and Sill, 2x6 0 LF (no opening); Wall
  sheathing 6 sheet; Weather barrier 180/900 = 0.2 roll; Batt insulation 180
  SF; Gypsum board 7 sheet; Paint 180/200 = 0.9 gal; on wall 1 alone Lap
  siding 180 SF and Corner board 0 LF; on wall 2 alone Brick ties and flashing
  180 SF. Wall 2 marked existing to remain, its lines kept (`mark <job> <wall
  2> existing --keep`):

  | row | Quantity | Note |
  | Stud, 2x6 | 36 EA | `includes 18 EA on work existing to remain` |
  | Plate, 2x6 | 10 EA (it was `piece` until call 533: one word for a counted thing) | `includes 5 EA on work existing to remain` |
  | Wall sheathing | 12 sheet | `includes 6 sheet on work existing to remain` |
  | Weather barrier | 1 roll | `includes 0.2 roll on work existing to remain; 0.4 roll worked out` |
  | Batt insulation | 360 SF | `includes 180 SF on work existing to remain` |
  | Gypsum board | 14 sheet | `includes 7 sheet on work existing to remain` |
  | Paint | 2 gal | `includes 0.9 gal on work existing to remain; 1.8 gal worked out` |
  | Brick ties and flashing | 180 SF | `all of it on work existing to remain` |
  | Lap siding | 180 SF | empty (new work only) |

  Then wall 1 marked to demolish, its lines kept (a second mark, the second
  kind of work not new): Stud, 2x6 36 EA, `includes 18 EA on work existing
  to remain, 18 EA on work to demolish`; Weather barrier 1 roll, `includes 0.2
  roll on work existing to remain, 0.2 roll on work to demolish; 0.4 roll
  worked out`; Lap siding 180 SF, `all of it on work to demolish`; Brick ties
  and flashing as before, `all of it on work existing to remain`. No row's
  Quantity moves on either mark (36, 1, 180, 180 as on the sheet before them).
- **y18, a row quotes what it can.** The sample whole house, its south wall
  (wall-0010) marked existing to remain and its east wall (wall-0011) to
  demolish, lines kept (the judge's way, W3): a wall to demolish bounds no
  room, so the living room and the office lose their floor area and their
  ceiling and floor lines have no quantity. By hand from the estimate's lines
  (each line's figure, made of the material, summed):

  | row | lines | with a quantity | their sum | on the sheet |
  | Gypsum board | 26 | 24 | 213 sheet (12 on the south wall, 10 on the east) | 213 sheet |
  | Paint | 26 | 24 | 29.2346 gal (1.65 on the south wall, 1.4 on the east) | 30 gal |
  | Hardwood flooring | 7 | 5 | 1161.2305 SF of floor, and 5 % of waste (contract 410C): 1219.292 SF | 1219.292 SF |
  | Base and trim | 10 | 8 | 342.675 LF | 342.675 LF |

  Notes: Gypsum board `2 of its lines have no quantity and are not in this:
  living room, office; includes 12 sheet on work existing to remain, 10 sheet
  on work to demolish`; Paint `2 of its lines have no quantity and are not in
  this: living room, office; includes 1.65 gal on work existing to remain, 1.4
  gal on work to demolish; 29.2346 gal worked out`; Hardwood flooring `2 of its
  lines have no quantity and are not in this: living room, office`; Base and
  trim the same (what it held, `bath: less 6.3 ft behind 2 things set
  against the walls`, is off the sheet since contract 469Y2). The places left out are parted by ", " (call 419 point
  2: "; " parts the parts of a Note and nothing inside one). How sure is
  Assumed on all four: the board's and the paint's wall lines are marked
  Assumed in the estimate; the floor's and the base's counted lines are Known,
  and a row that leaves a line out is never Known (call 419 point 1: its
  quantity can change before the order); each read Unknown, from the two lines
  that are not in it, before the row quoted what it could. No Note has empty
  brackets. Then a material none of whose lines has a quantity: "Rug pad",
  bought by the SF, a line of it on the living room and on the office, each
  the room's floor area: the row reads `no quantity`, Unknown, Note `2 of its
  lines have no quantity: living room, office`.
  A part of nothing is not written (call 419 point 3): in y17 the two walls
  have no opening, so "Header" is 0 LF; since call 464 D it is no row, and is named
  under the list as none on the job.
- **y19, a counter's units.** A small job of one material, "Stock", bought by
  the unit, ordered at 250 SF to the unit to the exact amount (the price list
  written out, "Whole ones only" typed no, brought back), two lines on the job
  of 600 SF and 250 SF made of it: 600/250 + 250/250 = 2.4 + 1 = 3.4 units, so
  4 to buy, Note `3.4 <unit> worked out`, for each of gallon, gallons, pc,
  pcs, bx, ctn, carton, cartons, bdl, bdls, rl, rls, sht, shts (each read
  as written on the sheet's Unit). The same job bought by the SQ at 100 SF to
  the SQ: 6 + 2.5 = 8.5 SQ, left as worked out, Note empty (a yard sells the
  bundle). On the program as it was, each of the fourteen read 3.4.
- **y20, the count in the reply and the workbook's cell.** `export supplier`
  of the sample says `59 rows to quote` (51 before contract 410C; CSV and workbook); of a `sample`
  job, whose lines have no cost type and are all under "Not in this list", `0
  rows to quote` (it said "8 rows under its headings"). In the sample's
  workbook Paint's Quantity, read back with openpyxl, is 34 with the number
  format `#,##0` (it was `#,##0.00##`, shown 34.00); Concrete's is 24.6816
  with `#,##0.00##`, as it was.

Red first: on the program as it was, y17, y18, y19 and y20 fail, and y14
fails on its new words.

## The estimate says what buying whole adds; a line says its waste (call 411 point 5, call 418 point 2, call 421 point 4; contract 411B)

Written before it is built. The estimate stays exact: a line carries its share of a
roll or a gallon and is priced on it (call 411 point 1). The yard's sheet buys a
material sold whole as the whole number, rounded up once on the job's total (y13).
What that adds is said on the estimate, never put in it: for each row of the yard's
sheet that is bought whole above what was worked out, the dollars the estimate's lines
of that row come to, times (the whole number over the figure worked out, less one), to
the cent; the sum of those, and how many materials. It is worked from the same rule
the sheet is (`export::bought_whole`) over the same rows. A row one of whose lines has
no price cannot be worked, and is counted, not guessed.

- **y21a, the sample's recap.** The sample whole house as it stands since contract
  410C (Material $125,536.43, 475 lines). The eight rows the sheet rounds (y13 and
  `demos/samplejob.md` round 8), each by hand from the estimate's own lines: the
  dollars of the row's lines added, then times (whole / worked out - 1), to the cent,
  half up.

  | row | lines | worked out | whole | the lines' dollars | x (whole / worked - 1) | adds |
  | Vapor barrier | 1 | 0.381 roll | 1 | $129.54 (0.381 x $340) | 1.624672 | $210.46 |
  | Weather barrier | 8 | 2.5039 roll | 3 | $438.18 ($175/roll) | 0.198131 | $86.82 |
  | Joint compound | 26 | 62.1296 gal | 63 | $310.65 ($5/gal) | 0.014009 | $4.35 |
  | Primer | 26 | 18.8844 gal | 19 | $604.34 ($32/gal) | 0.006121 | $3.70 |
  | Paint | 26 | 33.0479 gal | 34 | $1,520.23 ($46/gal) | 0.028810 | $43.80 |
  | Thinset mortar | 3 | 1.8826 bag | 2 | $45.19 ($24/bag) | 0.062361 | $2.82 |
  | Grout | 3 | 0.9041 bag | 1 | $19.90 ($22/bag) | 0.106072 | $2.11 |
  | Underlayment | 4 | 1.4088 roll | 2 | $133.84 ($95/roll) | 0.419648 | $56.17 |
  | the eight | | | | | | **$410.23** |

  The judge's four (vapor barrier, weather barrier, paint, underlayment) come to
  $397.25 by this rule; the judge wrote $397.24 because it worked the underlayment as
  the shortfall times the price, 0.5912 x $95 = $56.16, where the four lines are each
  priced to the cent and come to $133.84, not 1.4088 x $95 = $133.836: the cent is the
  lines' own rounding, and the rule takes the dollars the estimate carries. Every
  line of the eight is Assumed, so the figure is: `estimate` prints, under the PRICE
  row of the recap (call 424 point 2: it is in no total, so it stands in no column of
  costs),
  `  Bought whole             ~+$410.23   8 materials sold whole; not in the price`
  (the recap's columns: the name in 20, the figure in 14, its mark first as every
  figure of the recap has it), and under it each material it is made of, in the yard's
  sheet's order, the figure in the same column: the first
  `                             ~+$210.46     Vapor barrier: 1 roll, 0.381 worked out`,
  the eighth `~+$56.17     Underlayment: 2 roll, 1.4088 worked out`. The workbook's Recap
  has the same eight under its row (the name, the dollars, `1 roll, 0.381 worked out`).
  A material sold whole one of whose lines has no quantity is said too (call 424 point
  1): with the two walls of y18 marked, the ceilings of two rooms lose their quantity,
  and their board, compound, primer and paint are four such materials: the words end
  `; 4 have a line with no quantity, not in this` and the figure is Assumed at best. Material, the job cost and the price are as they were,
  to the cent: $125,536.43, $358,885.22, $426,355.64. The workbook's Recap tab has,
  after the Price, a blank row and then `Bought whole`, 410.23, and the Note `8
  materials sold whole; not in the price; as written: Assumed`, a figure and no
  formula, under no total (the job cost is the sum of the rows above it). The CSV of
  the estimate is its lines alone and has no recap (`crates/files/src/write.rs`): it
  carries no such row.
- **y21b, the plain house does not move.** `sixteen` without `--assembled` has no
  material sold whole that is not whole and no line with waste: its printed estimate
  is the same bytes (sha256 begins e40f1f5c4e8e8aff; bd41f4b088fdafc9 before contract 543K said the level of 44 things whose name both floors have; e36b663604ce8868 before contract 538F put the receptacles line on it; 9bb0832b8fe2768c before contract 488F2; 1dbf7c35fc5d40ac before call 511's first ruling; 9cad1d90dcab7a82 before contract 465W3 moved its words and no figure; a725434ae45676b0 before contract 482E), with no "Bought whole".
- **y21c, a row with a line with no price.** y19's job, "Stock" by the roll at 250 SF
  to the roll to the exact amount, two lines of 600 SF and 250 SF: 3.4 roll worked
  out, 4 to buy. With no price on Stock: no "Bought whole" figure can be worked;
  the recap says `  Bought whole             no figure   ? 1 material sold whole has a line with no price`.
  Stock at $50.00 the roll: the lines are 2.4 x $50 = $120.00 and 1 x $50 = $50.00,
  $170.00; times (4 / 3.4 - 1) = 0.176471 is $30.00: `~+$30.00   1 material sold
  whole; not in the price`. A second material, "Wrap", by the roll, 250 SF to it
  exact, one line of 100 SF and no price (0.4 roll, 1 to buy): `~+$30.00   1 material
  sold whole; not in the price; 1 more has a line with no price`. The Material row is
  $170.00 in both, as before.
- **y21d, a line says its waste.** In the sample: the living room's "Hardwood
  flooring" (645.4547 SF, 5 % of waste) has under it `made of "Hardwood flooring",
  includes 5 % waste`; the first floor bath's "Tile flooring" `made of "Tile flooring",
  includes 10 % waste`. The estimate's CSV and workbook Note of that line is `made of
  "Hardwood flooring"; includes 5 % waste`, and the PM's sheet's the same. On the yard's
  sheet, a row every counted line of which has the same waste: Hardwood flooring
  2053.6852 SF, written 2053.69 (y43), Note `includes 5 % waste` (7 lines, each 5 %); Tile flooring 176.0173 SF, written 176.02,
  `includes 10 % waste` (3 lines); Gypsum board 241 sheet, `includes 10 % waste` (26 lines:
  8 inside faces, 8 both sides, 10 ceilings, each 10 %); Concrete 24.6816 CY, `with
  5 % waste` (four footings and four walls, each 5 %); Paint 34 gal, `33.0479 gal
  worked out` (no waste on its lines); and y13's Stud, 2x6 389 EA (ten wall lines, each
  10 %) `includes 10 % waste`, its Concrete as above, its Header empty. On y0's two walls the
  studs, the plates and the board hold 10 % each: y14's and y17's Stud, 2x6, y17's Plate,
  2x6 and Gypsum board rows gain `; includes 10 % waste` after the work not new, and y18's
  Gypsum board (`; includes 10 % waste`) and Hardwood flooring (`; includes 5 % waste`) the same
  after theirs. No quantity and no dollar moves.
- **y21e, a waste over half.** `set <job> room-0039 waste 60 --line "Hardwood
  flooring"`: taken as today (614.7188 x 1.6 = 983.5501 SF, printed 983.55: at two places it still
  comes to its amount at $7.80, $7,671.69), the reply `set room-0039
  waste = 60 % (Assumed): over half again; check it`; 50 says no more than it does
  today.

**Report, not a change** (call 418 point 7, W5). `set <material> order "350 SF/gal"`
with neither `whole` nor `exact` after it buys whole ones: the default is "whole" when
the unit the material is priced by is under the stroke (so many SF to the gallon), and
"exact" when it is over it (so many lb to the SF). It is decided in three places, by the
same rule: `crates/world/src/job.rs`, the `order` field of a material (`unwrap_or(bottom
== bought)`) and of a line (`unwrap_or(round_up)`), and `crates/world/src/tables/prices.rs`
for a price list's row whose "Whole ones only" is empty. It rounds each line up on the
estimate. A material "Coating" by the gallon at 350 SF and $30.00, five lines of 230,
410, 95, 600 and 180 SF: 0.6571, 1.1714, 0.2714, 1.7143, 0.5143 gal, each rounded up to
1, 2, 1, 2, 1: 7 gal, $210.00 on the estimate and 7 gal on the yard's sheet with an
empty Note; the exact sum is 1,515 / 350 = 4.3286 gal ($129.86), rounded once 5 gal
($150.00). The reply to `set` says `350 SF/gal` and not that whole ones will be
bought. The "Bought whole" line says nothing of it: each line is already whole.

Red first: on the program as it was, y21a, y21c, y21d and y21e fail; y21b passes on it
(the plain house has nothing to add).

## Sheets rounded once on the job; paper by the roll; ready-mix by the whole yard; a note said once (call 423 point 3, contract 411D)

Written before it is built. The starter ordered board, sheathing and subfloor "whole
ones only", so each wall's line rounded up to a sheet with its waste already in it, and
the sample asked for more board than a hanger would (W5). Sheet goods now work exact on
the line, as paint does, and the yard's sheet asks for the whole number once (y13's
rule); "Bought whole" says what that adds. Every figure below is worked by hand from the
lines' own areas (each wall's, floor's, room's and plane's measures as the job holds
them, the line's formula and waste worked here), every price made up.

- **y22a, the sheet goods.** By hand, sheets = the lines' SF with their waste, over 32
  SF to the sheet, each line's to the four places a quantity is held to; each line priced
  on its own share to the cent; the yard's row the whole number above the sum of the
  lines.

  | row | lines | SF of the lines (with waste) | sheets worked out | yard asks | lines' dollars | before (each line whole) |
  | Gypsum board | 26 | 6,609.5252 x 1.10 = 7,270.4777 | 227.2027 (7,270.4777 / 32 is 227.2024; the 26 lines at four places each add to 227.2027) | 228 | $3,226.30 at $14.20 | 241, $3,422.20 |
  | Wall sheathing | 8 | 2,584 (no waste) | 80.75 | 81 | $1,728.06 at $21.40 | 84, $1,797.60 |
  | Roof sheathing | 4 | 452.8038 x 2 + 251.5576 x 2 = 1,408.7228 | 44.0226 | 45 | $1,038.92 at $23.60 | 15 + 8 + 15 + 8 = 46, $1,085.60 |
  | Subfloor | 1 | 1,120 | 35 | 35 | $1,277.50 at $36.50 | 35, $1,277.50 |

  The living room's ceiling board, one line: 614.7188 SF x 1.10 / 32 = 21.1310 sheet,
  where it read 22. The yard's sheet: `Gypsum board|228|sheet|includes 10 % waste;
  227.2027 sheet worked out`, `Wall sheathing|81|sheet|80.75 sheet worked out`, `Roof
  sheathing|45|sheet|44.0226 sheet worked out`, `Subfloor|35|sheet|` (already whole: no
  figure worked out).
- **y22b, paper by the roll.** "Underlayment paper" is ordered by the roll of 500 SF
  (Roberts' Aquabar B, the maker's own page: "500 sq. ft. roll measuring 3 ft. x 167
  ft."), Assumed, not whole on the line, at a made-up $58.00 the roll (it was $0.12 the
  SF, $60.00 a roll's worth). Seven lines, 1,955.8907 SF: each line's rolls to four places, 3.9117 roll worked
  out (1,955.8907 / 500 is 3.9118), 4 to buy; the lines come to $226.88 where they came to $234.71.
- **y22c, ready-mix by the whole yard.** `CY` is sold whole. The "Concrete" row (four
  footings and four walls, each with 5 % waste, the lines as the estimate has them:
  3.1112 x 2 + 2.1778 x 2 + 4.1481 x 2 + 2.9037 x 2 = 24.6816 CY, $3,899.68 at $158)
  reads `Concrete|25|CY|includes 5 % waste; 24.6816 CY worked out`. The gravel (14 CY)
  and the slab (15 CY) are whole on their lines already and are as they were. A row in
  LF, SF or lb is not a whole number (Header 198.36 LF, Hardwood flooring 2053.69 SF, Board screws 17.8457 lb). "Pad
  concrete" gains the 5 % waste the other concrete rows have (NRMCA CIP 31); the sample
  has no pad footing, so no figure of it moves.
- **y22f, tape by the roll and compound by the pail** (call 429: one figure, the maker's
  rate of use over the package, the where-from naming both). Tape: USG's 370 ft of tape
  to 1,000 SF of board over the 250 ft roll of USG's paper joint tape (submittal J1736),
  0.37 / 250 = 0.00148 roll/SF exactly. Compound: USG's 9.4 gal to 1,000 SF over the
  4.5 gal pail of Plus 3, USG's lightweight compound (catalog J1424, item 381466),
  0.0094 / 4.5 = 0.002088889 pail/SF. Neither is whole on the line; both are sold whole.
  The 26 lines of each lie on 6,609.5252 SF of board: tape 9.7819 roll worked out (the
  lines at four places; 6,609.5252 x 0.00148 is 9.7821), 10 to buy, at a made-up $4.80
  the roll the lines come to $46.94 (they came to $48.91 at $0.02 the LF); compound
  13.8066 pail worked out, 14 to buy, at a made-up $21.75 the pail $300.33 (was $310.65
  at $5 the gal). The south wall's tape: 329.99 x 0.00148 = 0.4884 roll, $2.34. The
  yard's sheet: `Joint tape|10|roll|9.7819 roll worked out`, `Joint compound|14|pail|13.8066
  pail worked out`. **Screws stay by the lb** (2.7 lb to 1,000 SF): no maker's own page
  opened sells a drywall screw's box by its weight (Grip-Rite's coarse-thread page gives
  counts, 258 to 8,000; Simpson Strong-Tie's DWC 2,500; SENCO's 06A by the count), so the
  row is stopped as call 429 says: `Board screws|17.8457|lb|`.
- **y22d, the recap.** Material moves by the sheet rows, the paper, the tape and the
  compound:

  | row | before | after | moves |
  | Gypsum board | $3,422.20 | $3,226.30 | -$195.90 |
  | Wall sheathing | $1,797.60 | $1,728.06 | -$69.54 |
  | Roof sheathing | $1,085.60 | $1,038.92 | -$46.68 |
  | Underlayment paper | $234.71 | $226.88 | -$7.83 (the made-up price by the roll) |
  | Joint compound | $310.65 | $300.33 | -$10.32 (the made-up price by the pail) |
  | Joint tape | $48.91 | $46.94 | -$1.97 (the made-up price by the roll) |
  | Subfloor, Concrete, Board screws | | | none |
  | Material | $125,536.43 | $125,204.19 | -$332.24 |

  Job cost $358,885.22 - $332.24 = $358,552.98; overhead 10 % $35,855.30 (35,855.298);
  profit 8 % on cost and overhead 394,408.28 x 0.08 = $31,552.66; PRICE $425,960.94 (was
  $426,355.64, -$394.70). "Bought whole": the eight of y21a ($410.23), compound's now
  $300.33 x (14 / 13.8066 - 1) = $4.21 where it was $4.35, and six more, each the lines'
  dollars x (whole / worked out - 1): gypsum board $3,226.30 x (228 / 227.2027 - 1) =
  $11.32; wall sheathing $1,728.06 x (81 / 80.75 - 1) = $5.35; roof sheathing $1,038.92 x
  (45 / 44.0226 - 1) = $23.07; underlayment paper $226.88 x (4 / 3.9117 - 1) = $5.12;
  concrete $3,899.68 x (25 / 24.6816 - 1) = $50.31; joint tape $46.94 x (10 / 9.7819 - 1)
  = $1.05: `Bought whole ~+$506.31   14 materials sold whole; not in the price`. The
  yard's sheet still has 59 rows to quote (65 since call 464 D, here and in y12 and y20: the
  17 window units are six sizes, a row each, and the 8 interior doors two; 59 + 5 + 1).
- **y22e, a note many lines share is said once.** (Contract 469Y2 since: these are the builder's working notes and are not on
  the sheet at all; the check now reads `8 ft`, nothing, and `over 20 ft: ask the yard; longest 28'-0"`. The wrap stands.) The rafters' row read the same two
  sentences four times, a plane each; it reads `4 roof planes: 1
  piece under 6 in left out; blocking, hangers and doubled members are not in this
  count`. The anchor bolts' four counts read `4 walls: a count is
  whole` (walls and planes were listed until call 464 D). The joists' one place reads as it did. Notes that differ are each said. In the
  workbook the yard's Note column wraps.
- **Stopped first, then ruled** (call 429): the worker stopped on tape, screws and
  compound because a row holds one "ordered at" figure; the ruling is that figure worked
  from the rate and the package, both named where it is from (y22f).

**Points moved by y22, each by the hand figures above** (call 429): y1c (each wall's sheathing 5.625 x $19.10 = $107.44,
its board 6.1875 x $13.90 = $86.01, the job cost $1,115.90); y2a ($207.00 + $765.00 + $182.54 = $1,154.54); y2c and y2d
($1,154.54 + 360 x $0.88 = $1,471.34); y13 (Concrete 25 CY, `includes 5 % waste; 24.6816 CY worked out`); y17a (Wall
sheathing 12, `includes 5.625 sheet on work existing to remain; 11.25 sheet worked out`; Gypsum board 13, `includes
6.1875 sheet ...; includes 10 % waste; 12.375 sheet worked out`); y18 (Gypsum board 201: the house's 227.2027 less the
living room's 21.131 and the office's 6.1855, and 1.1 more on the east wall, whose two windows go with it, 280 x 1.10 /
32 = 9.625: 200.9862 worked out; the south wall 11.3434); y20b (Concrete 25 `#,##0`; the header's 198.36 `#,##0.00##`
read beside it, as a fraction is); y21a (`~+$506.31   14 materials`, the vapor barrier first, the underlayment
thirteenth; the job cost $358,552.98, Material $125,204.19, PRICE $425,960.94; the workbook 506.31); y21d (Gypsum board
228 and Concrete 25 with what each was worked out from).

Red first: on the program as it was, y22a to y22f fail.

## The slab's yards exact on the line; a roof plane's sheathing takes its waste (contract 410D points 5 and 6, call 433 point 3)

Written before the rows move, from the sample's own figures at b57f392d (`demos/samplejob.md` round 9 has the recap).

- **y23a, the slab.** "Gravel base, 4 in" and "Concrete, 4 in slab" of "Slab on grade, 4 in" are not whole on the line
  (they were "whole ones only": 14 CY and 15 CY on the line). The slab, 1,120 SF: gravel 1,120 / 81 = **13.8272 CY**,
  $525.43 at $38; concrete with its 5 %, 1,176 / 81 = **14.5185 CY**, $2,395.55 at $165. The yard's sheet buys each
  whole once: `Gravel base, 4 in|14|CY|13.8272 CY worked out`, `Concrete, 4 in slab|15|CY|includes 5 % waste; 14.5185
  CY worked out`. What that adds is under the price: gravel (14 - 13.8272) x $38 = **$6.57**, slab concrete (15 -
  14.5185) x $165 = **$79.45** (the judge's $79.44 is the exact 14.518519; the line is priced at four places).
- **y23b, the roof's sheathing.** Each plane's "Roof sheathing" takes 10 %: 1,408.7228 x 1.10 / 32 = **48.4248 sheet**
  on the four lines (15.5651 + 8.6473 + 15.5651 + 8.6473), $1,142.84 at $23.60. The yard's sheet: `Roof sheathing|49|
  sheet|includes 10 % waste; 48.4248 sheet worked out`; bought whole (49 - 48.4248) x $23.60 = **$13.57**.
- **y23c, the recap.** Material $125,204.19 + 17.90 = **$125,222.09**; job cost **$358,570.88**; overhead **$35,857.09**;
  profit **$31,554.24**; PRICE **$425,982.21**. `Bought whole ~+$582.83   16 materials sold whole; not in the price`:
  y22d's 506.31, the roof sheathing's 23.07 now 13.57, and the gravel 6.57 and the slab's concrete 79.45 more. The two
  slab materials come first among them, in the order the starter makes its materials: the gravel first, the vapor
  barrier second, the slab's concrete third; the underlayment is then fifteenth. The yard's sheet still has 59 rows
  to quote.

**Points moved by y23**: y2b (the starter's two new materials: 65 rows sent, 63 of them the job's own prices; it read 63 and 61); y21a (`~+$582.83   16 materials`, the gravel first, the underlayment fifteenth; Material
$125,222.09, job cost $358,570.88, PRICE $425,982.21; the workbook 582.83); y22a (Roof sheathing 49, `includes 10 %
waste; 48.4248 sheet worked out`); y22c (Gravel base, 4 in 14, `13.8272 CY worked out`; Concrete, 4 in slab 15,
`includes 5 % waste; 14.5185 CY worked out`); y22d (the recap above, 16 materials). **Added**: y23, the slab's two
lines and a plane's sheathing on the estimate. Red first: on the program as it is, y23 fails.

## Retaken for call 483 point 1 (forms are priced once)

The assembled sample's four poured walls are no longer formed twice: their labor places the concrete by the CY (`net_area * thickness`, 1.5 CY/hr, $50/hr, made up) where it was "Form and place the wall" by both faces at 12 SF/hr, $55/hr. Two walls 26.6667 hr $1,466.67 > 2.6337 hr $131.69; two 18.6667 hr $1,026.67 > 1.8436 hr $92.18; together -$4,538.94. Labor $46,734.56 > $42,195.62, hours 841.4611 > 759.7489, Division 3 $20,490.95 > $15,952.01, job cost $358,570.88 > $354,031.94, overhead $35,857.09 > $35,403.19, profit $31,554.24 > $31,154.81, price $425,982.21 > $420,589.94. Every other figure above that is built on these moves by the same $4,538.94; the figures above are as they were first worked.

## Retaken for call 464 (a wall's finish is measured on its face)

y21a and y22d: Material $125,222.09 > $125,257.25, job cost $354,031.94 > $353,959.81, overhead $35,403.19 > $35,395.98, profit $31,154.81 > $31,148.46, price $420,589.94 > $420,504.25, Bought whole ~+$582.83 > ~+$574.51 on the same 16 materials. The seven that moved are worked in `demos/samplejob.md`, "Retaken for call 464".

## Contract 452B2 (call 452): what moved here

The starter's waste, Assumed (siding, wrap and roofing underlayment 10 %, sheathing and subfloor 5 %).

- Two walls of 180 SF: sheathing 180 x 1.05 / 32 = 5.90625 sheet, $112.81 at $19.10 (was $107.44), $108.68 at $18.40 (was
  $103.50); siding 198 SF, $801.90 at $4.05 (was $729.00), $841.50 at $4.25 (was $765.00). y1c job cost 225.62 + 172.02 +
  801.90 = $1,199.54 (was $1,115.90), and $1,275.14 with the brick ties' $75.60 since call 542; y2a 217.36 + 841.50 + 182.54 = $1,241.40 (was $1,154.54); y2c, y2d + 316.80 = $1,558.20
  (was $1,471.34).
- y14, y17a, y17b: the wrap 0.22 roll a wall, 0.44 in all (0.2 and 0.4); siding 198 SF (180); sheathing 5.9063 and 11.8126
  sheet (5.625 and 11.25), 12 to buy as before. Each Note says the waste it includes.
- y13, y22a on the sample: wrap 2.8006 roll, 3 as before (2.546); underlayment 1.5496, 2 as before (1.4088); sheathing
  86.0346, 87 sheets (81.9376, 82); subfloor 36.75, 37 sheets (35 and 35).
- y21a, y22d: the recap of `samplejob.md`, round 10. Bought whole $545.03 on 17 (574.51 on 16): sheathing 0.9654 x 21.40 =
  20.66, wrap 0.1994 x 175 = 34.90, underlayment 0.4504 x 95 = 42.79, subfloor 0.25 x 36.50 = 9.13, new; the
  underlayment is sixteenth.

## A yard and a sub quote from sizes (contract 469Y; calls 469 point 7, 482 point 10)

Written before it was built. `demos/yard.sh` draws the job and writes the sheets; `demos/yard.py` reads them. What a row is
bought as keeps its own name, for the sheet is read back by it (call 389); its size leads the Note, and stands in the row's
name on the page.

**The made-up job.** First floor at 0 ft, 9 ft high; second at 10 ft, 8 ft high. Wall 1, 20 ft, first floor, 9 ft high, and
wall 1 of the second floor, 12 ft, 8 ft high: "Exterior wall, 2x6, lap siding". Wall 2, 44 ft, first floor: framed 2x6 at
16 in, `2 * header_length` of "Headers, two 2x10"; in it three casements 3 ft x 5 ft (where one is, Assumed), a picture
window 8 ft x 4 ft (its type Assumed), a 3 ft door hinged at the wall's first end and swung left, a 2 ft 8 in door with no
hand said, and a 2 ft 8 in pocket door, each door 6 ft 8 in high. Two framed floors on the second level: an L (0,0 20,0 20,12
9,12 9,18 0,18) with 23/32 in plywood underlayment on it, and 30 ft x 22 ft. A hip roof 24 ft x 16 ft at 6:12, its hips
priced. Copper 3/4 in: 10, 8 (first floor) and 12 ft (second); PVC drain 3 in: 6 ft (first). Round duct 6 in: 10 ft (first)
and 14 ft (second); trunk 12 x 8 in: 20 ft (first).

By hand:

- **y24, windows.** 3 at `3'-0" x 5'-0", Casement`, Assumed (one of the three), 1 of 3 to verify; 1 at `8'-0" x 4'-0",
  Picture`, Assumed (its size), 1 of 1 to verify. No row of 4 windows.
- **y25, doors.** 1 at `3'-0" x 6'-8"` with its hand as call 485 prints it (hinges at the first end, swung left: the yard's
  left hand; one wall closes round nothing, so which side is outdoors is not told, and it is Assumed); 1 at `2'-8" x 6'-8",
  hand not said`, Assumed (y41); 1 at `2'-8" x 6'-8", a pocket door`, with no hand.
- **y26, lumber.** Studs: the 12 ft wall has one at each end and one on each 16 in from 1.33 to 10.67 ft: 2 + 8 = 10, with
  10 % 11, at `8'-0" wall`; the 20 ft wall 2 + 14 = 16, 17.6, so 18 at `9'-0" wall`; 29 as before. Plates: 3 x 20 x 1.1 / 16 =
  4.125, 5 pieces; 3 x 12 x 1.1 / 16 = 2.475, 3 pieces; 8 of 16 ft. Headers, jack to jack 3 in over each opening, two plies:
  2 x (3 x 3.25 + 3.25 + 2 x 2.9167) = 37.6667 LF, written 37.67, 12 cuts from 8 ft, the longest 3'-3"; 2 x 8.25 = 16.5 LF, 2 pieces from 10 ft;
  54.1667 LF as before. Joists the short way: the L has 17 (7 of 18 ft, 9 of 12 ft, 1 of 6 ft, bought at 8 ft); the 22 ft
  floor 2 + 22 = 24, over 20 ft; 41 as before. Rafters every 2 ft at 6:12 (x 1.1180): each long side 6 of 6.71 ft or under
  (8 ft) and 5 of 8.94 ft (10 ft), each hip end 6 and 1; 24 of 8 ft and 12 of 10 ft; 36 as before. Hips: the root of
  8 x 8 + 8 x 8 + 4 x 4 is 12 ft, 4 pieces, 48 LF. The treated sill plate, 20 LF of wall, is its own row, by the foot. Rim 40 + 60 = 100 LF, by the foot, its size not said: Unknown.
- **y27, sheets.** Wall sheathing (20 x 9 + 12 x 8) x 1.05 / 32 = 9.0563, 10 sheets, 4x8, thickness not said, Unknown.
  Subfloor: the L is 20 x 12 + 9 x 6 = 294 SF, with 660 SF 954 x 1.05 / 32 = 31.3031, 32 sheets, the same. Underlayment
  294 / 32 = 9.1875, 10 sheets, 4x8, 23/32 in in its name, Known.
- **y28, the subs' rows.** A row a thing as before, for a bid is read back by it; its level and a run's size, as the trade writes
  it (`3/4" pipe, copper, type L`; `6" round duct, material not said`), stand in the last two columns, Level and Size, so that a bid already held is set against the job as it was. Under them each size's feet: copper 18 on the first floor and 12 on the second, 30 in all; drain 6; round duct 10 and
  14, 24; trunk 20. The page folds a run's rows by size and level with that level's feet, four rows under Plumbing and three
  under HVAC, and "Base and trim" under finish carpentry, apart from the framing.
- **y29, y30, on this job, the sample and the assembled sample.** No row of 0. The rows of each thing bought add up, before a
  whole number is taken, to the estimate's own lines of it, within half a hundredth a row since y43 (a ten-thousandth before); each scope of a sub's sheet to the estimate's
  within the same half a hundredth a row, or, where it is counted or sold whole, over it by less than one a row and never under
  (contract 501F; to a hundredth in all before). The CSV, the
  workbook and the page have the same rows, the samples' one electrical line under division 15, off its page since contract 499P, being under Electrical since 488F2.
- **y31, the money.** The job's own price written on every row of the assembled sample's sheet and brought in: the job cost
  is what it was, to the cent.

Red first, on the program as it was (base dd192515): 30 points of y24 to y30 fail. y29 and the sums of y30 pass on it too,
which is what holds them: the sums are the same before and after.

**Expectations moved** (old, then new; no quantity of a thing bought, no price and no total among them):

- `yard.sh` y12a, y20a, y22d: 65 rows, now 73: the 2x6 studs 3 rows (10 + 195 + 184 = 389), the 2x4 2 (68 + 68 = 136), the
  2x8 rafters 6 (24 + 8 + 8 + 8 + 8 + 12 = 68): 2 + 1 + 5 = 8 more.
- y13, y14, y17a, y17b, y18, y21d, y22a, y22c, y22e: the Note says the size first: `8'-0" wall`, `16 ft`, `8 ft`, `over 20 ft: ask
  the yard; longest 28'-0"`, `4x8, thickness not said`; y13's first stud row is 10, was 389. The Header's Note, empty before,
  is `size not said, 8 ft; 52 pieces`. y18's gypsum board is Unknown, was Assumed: its thickness is not said.
- The same moves where other scripts and tests read this sheet: `drywall`, `gable`, `shingle`, `taper`, `samplejob` s13 and s14,
  `namesout` n6 and n7, `doorhand` 2 and 5; `unitprice` u1, and u2 to u29 read the sheet with its split rows added up on one
  row, as a yard was sent it before, so each of their figures stands; u18a is asked of the wall sheathing (87 sheets) and not
  of the studs. `bids` b1 and `lists` read two columns more, Level and Size.

## A yard prices each size, and the job hears it (contract 469Y2; call 495, ruling 7)

Written before it was built, and changed by call 533 (contract 533D): each size keeps the price the yard gave it, and no
average is stored. A size left empty is said and takes no other size's price. (Until then the job kept one price a material, the
average by its own quantities, and only where every size was quoted: the figures it had are in the hand-back of 533D.) y24's
small job has no price in it; the assembled sample has $6.85 on its studs.

By hand:

- **y32, two stud sizes at two prices.** On the small job, 11 studs at `8'-0" wall` at $6.85 and 18 at `9'-0" wall` at
  $7.14: 75.35 + 128.52 = **$203.87**, and those are the estimate's two lines. The reply: `Stud, 2x6: 2 prices by size: 8'-0"
  wall $6.85, 9'-0" wall $7.14`. Nothing else of the job is priced, so the job cost is $203.87. The price list written out has
  a row a size, and 7.03 (203.87 / 29) is on none.
- **y33, three sizes on the assembled sample.** 10 at 8 ft at $6.85, 195 at 9 ft at $7.60, 184 at 10 ft at $8.45: 68.50 +
  1,482.00 + 1,554.80 = **$3,105.30**, to the cent. The job cost moves by 3,105.30 - 2,664.65 = $440.65, $355,347.19 to
  **$355,787.84**. Brought in under a yard's name, the job's $6.85 stands, the job cost is as it was, and the yard's quote is
  its three prices.
- **y34, one size blank.** The small job's 8 ft studs at $6.85 and the 9 ft left empty: `Stud, 2x6: 1 price by size: 8'-0"
  wall $6.85; no price for 9'-0" wall`; 11 x 6.85 = **$75.35** on the 8 ft wall and no figure on the 9 ft. Not $6.85 on all 29.
- **y35, one price on both.** $7.00 on each row: said once, `Stud, 2x6: $7.00/EA`, `set: 2` (the rows; `set: 1` before call 538), nothing `the same`; 29 x 7.00 =
  **$203.00**.
- **y36, a quantity changed on one size.** y32's sheet with 12 typed for the 11 at 8 ft: `Stud, 2x6, 8'-0" wall: asked 11,
  quoted on 12 EA: the quantity is the job's; the price is taken`, once. Still $203.87, by the job's 11.
- **y37, the job changed after the sheet went out.** The second floor's wall measured at 10 ft, then y32's sheet: `Stud, 2x6,
  8'-0" wall: the job has none of that size`, and the 10 ft studs the sheet never asked for: `Stud, 2x6: 1 price by size: 9'-0"
  wall $7.14; no price for 10'-0" wall`.
- **y38, a sheet sent before contract 469Y.** One row of 29 studs, its Note `includes 10 % waste`, at $7.00; windows `3' 0" ×
  5' 0"` (3, at $300) and `8' 0" × 4' 0"` (1, at $420); doors `3' 0" × 6' 8"` (1, at $310) and `2' 8" × 6' 8"` (2, at $240: the
  one with no hand said and the pocket door, two rows now). 900 + 420 + 310 + 480 = **$2,110.00**, no quantity said to have
  changed. Since call 538 the studs' row is not used: it says no size, and the job asks an 8 ft wall's and a 9 ft wall's (it was
  taken before, 203 + 2,110 = $2,313.00).

Then what two judges found at the yard's counter (`record/research/judgment-four-1226.md` piece 4,
`judgment-parties-1226.md` 7, 9 and 13), on the assembled sample's sheet:

- **y39, one size priced.** $9.00 on the ten 8 ft studs alone, brought in as North Yard's: `Stud, 2x6 from North Yard: 1 price
  by size: 8'-0" wall $9.00; no price for 9'-0" wall and 10'-0" wall`, `set: 1`, no word of an earlier price. It is that yard's
  quote on the 8 ft studs and nothing rides on the others (389 x 9.00 = $3,501.00 did at first).
- **y40, headers are cuts.** 17 windows and 9 doors, two plies each: **52 cuts**, the longest a 5'-0" window and 1 1/2 in at
  each end, **5'-3"**: `size not said, 8 ft; 52 cuts from 8 ft, the longest 5'-3"`. The feet are the cuts' own: widths 69 +
  23.68 = 92.68, and 26 x 0.25 = 6.5 are 99.18, twice is **198.36 LF**. 52 eight-footers would be 416 LF, and the sheet no
  longer reads so. How many sticks is not said: the job has the cuts' lengths and no cutting list. A cut over half its stick
  takes a stick, so the ridge board's `12 ft; 1 piece` stands.
- **y41, not Known, and no working notes.** The five rows that say `to verify on site` or `hand not said` (the entry door, its
  hardware, the casing at the doors and the two interior doors) read Assumed. `say which way these run`, `less 6.3 ft behind 2
  things`, `a count is whole` and `not in this count` are on no row; the estimate has them as it did.
- **y42, windows by size beside the builder's price.** The builder has $1,080.00 on each of 17 windows; the yard types $1,200, $1,000,
  $800, $900, $850 and $1,150 on its six sizes of 4, 4, 4, 2, 2 and 1: six prices, each at its size, kept as that
  yard's quote. The job cost is as it was, $354,993.83. One size alone is
  no quote for the rest, and is said as in y39.

- **y43, a counter's quantities.** 2,053.6852 SF of hardwood, 17.4251 lb of screws, 510.352 lb of bar and 2,085.039 SF of siding are
  written 2053.69, 17.43, 510.35 and 2085.04; no row has more than two places. The estimate's own figures are as they were, so
  a row is within half a hundredth of its lines.
- **y44, a row's total typed on one size.** $68.50 on the ten 8 ft studs, $7.60 and $8.45 on the others: taken as typed, each at its size;
  68.50 is over 3 times 7.60 (22.80), so one line asks: `Stud, 2x6, 8'-0" wall at $68.50/EA is over
  3 times 9'-0" wall at $7.60/EA: was a row's total typed?`

Red: on 3f651a29 y39 to y44 fail, all six.

**Expectations moved by these** (no quantity and no price): y13 and y22c's Header, `52 pieces`, now `52 cuts from 8 ft, the
longest 5'-3"`; y26's headers, `12 pieces`, now `12 cuts from 8 ft, the longest 3'-3"`; y18's Base and trim loses `bath: less 6.3
ft ...`; y22e as said there; y25's door with no hand said, Known, now Assumed; y20 and y22c's hardwood 2053.6852, tile 176.0173 and screws 17.4251, now
2053.69, 176.02 and 17.43; y18's hardwood 1219.292 and base 342.675, now 1219.29 and 342.68; y26's 37.6667, now 37.67; y30's sums
hold to half a hundredth a row, where they held to a ten-thousandth (`samplejob` s13's screws and `call411d` with them).

Red first: on the program as it was (3f651a29) y32 to y38 fail, 8 points: `rows 5 and 6 of this list give it two prices ...;
neither was used`, $6.85 taken for all 29 with the 9 ft blank, and the old doors' and windows' rows `the job has none of that size`.

## Retaken for contract 488F2 (the sample's mistakes, and the starter's rows say their size)

The house is `demos/samplejob.md`'s as it now is; each figure is the sum of its lines, to four places.

- **Sizes** (y13, y17, y18, y21d, y22a, y22c, y26, y27, y40). `thickness not said` and `size not said`, Unknown, are now the starter's own
  size, **Assumed**: wall and roof sheathing `4x8, 7/16 in`, subfloor `4x8, 23/32 in`, gypsum board `4x8, 1/2 in`, header and rim joist `2x10`.
- **Quantities.** Gravel 13.8272 to 1,154.25 / 81 = **14.25 CY**, 15 to buy (14); slab concrete 14.5185 to **14.9625 CY**, 15; vapor barrier
  0.381 to 1,154.25 / 2,940 = **0.3926 roll**, 1; subfloor 36.75 to **37.8738 sheets**, 38 (37); the joists' longest 28'-0" to **28'-6"**. The
  doors being 6 ft 8 in and 2 ft 8 in: header 2 x (69 + 23.6667 + 6.5) = **198.33 LF** (198.36); board 221.8487 to **221.8599**, compound
  13.4815 to **13.4822**, tape 9.5514 to **9.5518**, paint 32.2692 to **32.2707**; siding 2085.04 to **2085.05 SF**. y18: board 195.6322 to
  195.6434, the south wall's part 11.1715 to 11.1719 (325 x 1.10 / 32), paint 28.4559 to 28.4574, base 342.68 to 342.69.
- **y21a, y22d, bought whole**, 545.03 to **$484.95** on 17: gravel 0.75 x 38 = 28.50 (6.57); slab concrete 0.0375 x 165 = 6.19 (79.45); vapor
  barrier 206.51 (210.46); subfloor 0.1262 x 36.50 = 4.61 (9.13); board 1.99 (2.15); compound 11.26 (11.28); primer 17.91 (17.94); paint
  33.55 (33.62); the other nine as they were. The recap is `samplejob.md`'s.
- **y33a.** 355,347.19 + 3,105.32 - 2,664.65 = **$355,787.86** ($355,537.89). Since call 533 each size is to the cent at its own price and it is $355,787.84, as worked at y33a above.

## How much is in a roll, a pail and a bag (call 542)

The Note begins with it where the job holds it, from the material's own "ordered by"; nothing else on these rows moves.
- y13: Weather barrier `900 SF roll; includes 10 % waste; 2.8006 roll worked out`; Underlayment `1000 SF roll; ...`;
  Vapor barrier `2940 SF roll; 0.3926 roll worked out`. y14, y17: Weather barrier `900 SF roll; ...`.
- y22b: Underlayment paper `500 SF roll; 3.9117 roll worked out`. y22f: `250 ft roll; 9.5518 roll worked out` and
  `4.5 gal pail; 13.4822 pail worked out`.
- y19: Stock is ordered at 250 SF to the one: `250 SF box; ` (bx), `250 SF carton; ` (carton), `250 SF roll; ` (rl, rls)
  before `3.4 <unit> worked out`. The others' words are as before.
