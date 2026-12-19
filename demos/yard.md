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
  410), empty on all 12 rows; every column that was there is where it was. Its second line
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
