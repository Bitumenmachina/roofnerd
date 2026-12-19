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
  Brick ties and flashing 0.42; seven rows left empty. `import prices <job>
  back.csv --supplier "North Yard" --status Assumed --source "made-up quote"`:
  - 3 quotes taken, each North Yard's, Assumed, "made-up quote"; the job had
    no price for the three and takes North Yard's (call 108), and says so;
  - Paint: $0.00 is not a quote: not taken, its row named;
  - Brick ties and flashing: the job has no material of that name: its row
    named, not taken;
  - 7 rows North Yard did not quote: one line with the count. No quote of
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
  (`880d9fd3c364b5f7`). `madeof`, `pricelist`, `imports`, `lists`, `export`,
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
  (`--status Known --source "a yard's prices on our sheet (made up)"`): 3 set,
  none not used, and no note that a price reads like a row's total. The same
  three prices brought in from a list of the yard's own (Material, Bought by,
  Price) land the same: the two estimates are the same, line for line. The
  studs by hand: 389 x ($7.10 - $6.85) = $97.25 of the move.
- **y16, a roll row's total typed as its price is said.** On the sample's
  sheet, Weather barrier typed 525.00 (3 rolls x $175.00, the row's total at
  the job's price): taken, and the note `Weather barrier: $525.00/roll is 3
  times $175.00: it reads like the row's total; a unit price was wanted`,
  once. (The sheet of today says 2.5039 rolls, and 2.5039 x $175.00 is
  $438.18, not $525.00: no such note.)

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
  | Plate, 2x6 | 10 piece | `includes 5 piece on work existing to remain` |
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
  trim the same, then what it held (`; bath: less 6.3 ft behind 2 things set
  against the walls`). The places left out are parted by ", " (call 419 point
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
  have no opening, so "Header" is 0 LF and its Note is empty on either mark.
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
