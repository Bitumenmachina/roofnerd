# unitprice: a price on the yard's sheet says per what, and a row's total typed for it is said (call 410 point 4, contract 410Y)

Written before it is built. A command-line demonstration (`demos/unitprice.sh`): it drives
`buildos` from the sample whole house priced from the starter (`buildos sixteen <file>
--assembled`), then the yard's sheet (`export supplier`). Every name and price is made up.

The sample as it stands (call 410 point 1): Material $125,204.19, job cost $358,552.98 (as contract 410C left it: the ridge and the hips in wood, waste on hardwood, tile and the slab, and what a finisher buys beside the board; $123,336.42 and $356,685.21 before it, as 410B left it, and each figure of this page that holds the whole of Material or of the job cost moved by the same $2,200.01).
On the yard's sheet, and in the estimate:

| row | quantity | the price it replaces | the lines |
| Stud, 2x6 | 389 EA | $6.85/EA, the estimator's (Cedar Flats Lumber's, made up), and Cedar Flats' own quote | 10 lines: 57 + 39 + 50 + 38 + 10 + 58 + 39 + 50 + 38 + 10 = 389 EA |
| Underlayment | 1.4088 roll | $95.00/roll, the estimator's; no yard has quoted it | 4 lines: 0.4528, 0.2516, 0.4528, 0.2516 roll; $43.02 + $23.90 + $43.02 + $23.90 = $133.84 |
| Paint | 33.0479 gal | $46.00/gal, the estimator's; no yard has quoted it | 26 lines |
| Wall sheathing | 84 sheet | $21.40/sheet, the estimator's (Cedar Flats') | 8 lines: 13 + 9 + 13 + 9 + 12 + 8 + 12 + 8 = 84 sheets |

Each sheet is brought in as the job's own prices: `import prices <job> <sheet> --status Known
--source "a yard's prices on our sheet (made up)"`, as `samplejob` s5 does, unless a point
says otherwise.

- **u1, the column says per what.** `export supplier <job> quote.csv`: the row of headings is
  `What to quote|Quantity|Unit|How sure|Note|Unit price` (call 411: it was `What to quote|Quantity|Unit|Lines|How sure|Note|Work|Unit price`), once; every other column
  where it was; 59 rows under it, the last column empty on each. The same in `quote.xlsx`.
- **u2, a row's total typed as the price.** On the sheet the counter man types the stud row's
  total: 389 x $6.85 = $2,664.65, typed `2664.65`. Brought in:
  - the row is taken, as before: `Stud, 2x6: $6.85/EA becomes $2,664.65/EA`; set: 1, not
    used: 0;
  - a note, once: `Stud, 2x6: $2,664.65/EA is 389 times $6.85: it reads like the row's total;
    a unit price was wanted`;
  - the Material row moves by 389 x ($2,664.65 - $6.85) = 389 x $2,657.80 = **$1,033,884.20**,
    to $125,204.19 + $1,033,884.20 = **$1,159,088.39**: exactly what the program as it was
    moved it by (the row is taken; no price lands differently).
  The same sheet brought in as Cedar Flats Lumber's (`--supplier "Cedar Flats Lumber (made
  up)" --status Assumed --source "made-up quote"`): the price it replaces is Cedar Flats' own
  earlier quote, $6.85/EA: the same note; the estimator's $6.85/EA stands, and the Material
  row does not move.
- **u3, a row typed at a tenth, and at ten times.** Underlayment typed `9.50` (a tenth of
  $95.00): taken, `Underlayment: $95.00/roll becomes $9.50/roll`, and a note:
  `Underlayment: $9.50/roll was $95.00/roll: half of it or less; check the unit` (contract 410Y2 point 2; it read "a tenth of it or less"). Its lines:
  0.4528 x 9.50 = 4.3016, $4.30; 0.2516 x 9.50 = 2.3902, $2.39; $4.30 + $2.39 + $4.30 +
  $2.39 = $13.38; the Material row moves by $13.38 - $133.84 = **-$120.46**, to
  **$125,083.73**. Paint typed `460` on the same sheet: taken, and the note `Paint: $460.00/gal
  was $46.00/gal: twice it or more; check the unit` (it read "ten times it or more"). Beside them stands only the count of the rows left empty. 1.4088 x $95.00 = $133.84, not $9.50, so
  the underlayment's note is not the row's total's.
- **u4, a true new unit price is not said.** Wall sheathing typed `22.00`: taken, `Wall
  sheathing: $21.40/sheet becomes $22.00/sheet`, and no note but the one the sheet always gives of the rows left empty (`58 rows have no price: nothing is set for them`); the Material row
  moves by 80.75 x $0.60, line by line, = **$48.44**, to **$125,252.63**.
- **u5, "Price" and "Unit price" land the same.** The sheet of u2, u3 and u4 together (studs
  2664.65, underlayment 9.50, paint 460, sheathing 22.00), and the same sheet with its last
  heading written "Price": each into a fresh copy of the job. The two replies are the same
  word for word, and the two estimates are the same.
- **u6, the rows above the headings are counted.** The yard's sheet has three rows above its
  headings (the title, the line that says none of our prices are in it, and a blank row): the
  reply says `not read: 3 rows above the headings`.
- **u7, two small ones.** Paint typed `$0.27 SF` is refused by its row, the job as it was, and
  the example is in the row's own unit: `Paint: its price, "$0.27 SF", is not a figure; write a
  price as dollars, like $4.25/gal`. The recap of `estimate` reads `Profit at 8%`, its
  figure $31,552.66 in the column of the others, and after it `on cost and overhead`; that is ($358,552.98 + $35,855.30) x 8 % = $394,408.28 x 0.08 =
  $31,552.66.

Red first: on the program as it was, u1 fails (the heading reads "Price"), and with it u2's
note, u3's notes, u6 (it says 2 rows) and u7 (`$4.25/SF or $180/EA`; `Profit at 8%`
alone). u2's taking and its $1,033,884.20, u3's and u4's figures and u5 hold on it already:
they are what must not move.

## Contract 410Y2: the far-price notes are widened (2026-12-19)

What a judge broke at the yard's counter (findings C1 to C6, `record/research/judgment-unitprice-1219.md` once filed).
Written before it is built. The same sample and the same yard's sheet; each sheet into a fresh copy, `--status Known`,
as above, unless a point says otherwise. On the yard's sheet: Interior door, prehung, 8 EA (8 lines of 1 EA), at
$310.00/EA, the estimator's.

The rules, as the lead ruled them: a row's total is said where the row's quantity is not 1, the price brought in is
within $1.00 of the quantity times the price it replaces, and is not within $1.00 of the price it replaces. Otherwise a
price twice the one it replaces or more, or half of it or less, is said. One note a material; the price is taken.

- **u8, a row's total, rounded.** The counter man types the doors' total rounded to his habit: 8 x $310.00 = $2,480.00,
  typed `2500`. $2,500.00 is $20.00 from $2,480.00: not within $1.00, so it is not read as the row's total; it is
  2,500 / 310 = 8.06 times the old price, twice it or more:
  `Interior door, prehung: $2,500.00/EA was $310.00/EA: twice it or more; check the unit`, once. Taken, as before:
  `Interior door, prehung: $310.00/EA becomes $2,500.00/EA`; Material moves by 8 x ($2,500.00 - $310.00) = 8 x
  $2,190.00 = **$17,520.00**, to **$142,724.19**, as it moves on the program as it was (silent there: C1).
  The studs typed `2664.00`, their total 389 x $6.85 = $2,664.65 cut to the dollar: $0.65 from it, within $1.00:
  `Stud, 2x6: $2,664.00/EA is about 389 times $6.85: it reads like the row's total; a unit price was wanted`, once, and no
  other note of the studs. Material moves by 389 x ($2,664.00 - $6.85) = 389 x $2,657.15 = **$1,033,631.35**, to
  **$1,158,835.54** (each stud line is a whole count, so each line is to the cent and the sum is exact).
- **u9, twice and half, and between.** Studs typed `67.82` (9.9 times; C2): `Stud, 2x6: $67.82/EA was $6.85/EA: twice
  it or more; check the unit`; Material + 389 x $60.97 = **+$23,717.33**, to **$148,921.52**. Studs typed `0.69` (a
  tenth, rounded up a cent; C3): `Stud, 2x6: $0.69/EA was $6.85/EA: half of it or less; check the unit`; Material + 389
  x (-$6.16) = **-$2,396.24**, to **$122,807.95**. Studs typed `13.00` (13.00 / 6.85 = 1.90 times: under twice, $13.70)
  and, on its own sheet, `3.77` (3.77 / 6.85 = 0.55 times: over half, $3.425): taken, no note but the rows left empty;
  Material + 389 x $6.15 = **+$2,392.35**, to **$125,396.53**, and + 389 x (-$3.08) = **-$1,198.12**, to
  **$121,806.06**.
- **u10, a sheet with both columns.** The yard's sheet with one more column, headed "Price", beside "Unit price": "Unit
  price" holds studs 6.50 and wall sheathing 22.00, "Price" holds the rows' totals, 389 x 6.50 = 2528.50 and 84 x 22.00
  = 1848.00. "Unit price" is read: `Stud, 2x6: $6.85/EA becomes $6.50/EA`, `Wall sheathing: $21.40/sheet becomes
  $22.00/sheet`, set: 2, no note of either (6.50 / 6.85 = 0.95; 22.00 / 21.40 = 1.03); `not read: the column "Price"`,
  and no line says "Unit price" was not read. Material + 389 x (-$0.35) + 80.75 x $0.60 (line by line) = -$136.15 + $48.44 =
  **-$87.71**, to **$125,116.48**. On the program as it was, "Price" was read and the studs went to $2,528.50 (C5).
- **u11, a formula with no figure saved.** The yard's sheet as a workbook (written with openpyxl, each row of the CSV a
  row of the workbook: the studs are its row 9), the studs' price cell the formula `=6.5*1`, which openpyxl saves with
  no figure, and wall sheathing 22 as a figure. The studs' row is not used, named: `row 9: Stud, 2x6: its price is a
  formula with no figure saved: open the workbook, save it, and bring it in again`; set: 1 (the sheathing); the rows
  left empty are 49 (51 less the two); no line says what the formula last worked out to was read; Material +$48.44, to
  **$125,252.63**, the studs at $6.85 as they were. The same workbook with the figure 6.5 saved in that cell (written
  into the file's XML beside the formula): the studs are set, `Stud, 2x6: $6.85/EA becomes $6.50/EA`, set: 2, and the
  reply says `1 cell holds a formula: what it last worked out to was read, not the formula`, as today; Material
  **-$87.71**, to **$125,116.48**.
- **u12, the job cost before and after.** The job cost of the sample is $358,552.98; a price of a material moves it by
  what it moves the Material row (`set ... price` of the studs at 7.00 moves both by 389 x $0.15 = $58.35, to
  $358,611.33). The reply of u4 (wall sheathing at 22.00) ends `  the job cost was $358,552.98 and is now $358,601.42`
  ($358,552.98 + $48.44), the words of `set ... price`, as the last line of the reply. Brought in as Cedar Flats
  Lumber's (u2's second sheet), the reply ends `  the job cost is as it was: $358,552.98`. A sheet with every row
  empty sets nothing, and its reply has no line of the job cost.

Red first: on the program as it is (3c71ca8c, built fresh), u8's door note, u9's two notes, u10, u11's first workbook
and u12 fail; u3's notes fail on their words; u8's, u9's and u10's money as the program as it was moves it, and u11's
second workbook, pass (they must not move, but u10's, whose studs land at $6.50 in place of $2,528.50: point 3 of the
contract moves it).


## Contract 410Y3: a price list's headings by rule, and where the money moved (call 416, 2026-12-19)

What the third judge broke (M1 to M6, `record/research/judgment-unitprice2-1219.md`), call 416 points 2, 3, 4, 6 and 7,
and the quantity a yard changed (call 417) and a row made of no material (call 419, N3, N5). Written before it is built.
The same sample and the same yard's sheet (59 rows); each sheet into a fresh copy, `--status Known`, as above, unless a
point says otherwise. The sample's job cost is $358,552.98 and its Material $125,204.19. On the sheet: Interior door,
prehung, 8 EA (8 lines of 1 EA) at $310.00/EA; Stud, 2x6, 389 EA at $6.85/EA; Wall sheathing, 84 sheet at
$21.40/sheet; Underlayment, 4 lines of 0.4528, 0.2516, 0.4528 and 0.2516 roll at $95.00/roll ($43.02 + $23.90 + $43.02
+ $23.90 = $133.84).

The new line, under the job-cost line wherever the job cost moved: `  most of it: ` and up to three materials, each with
its dollars to the cent and its sign, the largest move first by its size, `; ` between them. Each move is, over the
estimate's lines made of the material, the amount after less the amount before. A line made of no material is counted
by its own words (the lead to rule: call 416 names materials only, and point 7 prices such lines).

- **u13, the judge's M1.** The sheet with one more column, headed "Price", and its last column headed "Unit price ($)":
  doors 312 under "Unit price ($)" and 2496 (8 x 312, the row's total) under "Price". "Unit price ($)" is read: `Interior
  door, prehung: $310.00/EA becomes $312.00/EA`, set: 1; `not read: the column "Price"`; no note of the doors (312 / 310
  = 1.006). The job cost moves by 8 x ($312.00 - $310.00) = **+$16.00**: `  the job cost was $358,552.98 and is now
  $358,568.98`, and under it `  most of it: Interior door, prehung +$16.00`. On the program as it was "Price" was read
  and the door became $2,496.00/EA (+$17,488.00).
- **u14, a per-one heading alone.** The sheet with its last column headed "Unit price ($)", doors 312: read, the door
  at $312.00, +$16.00, as u13. The same headed "Price/EA": the same, word for word but the file's name. On the program
  as it was both were refused (`this sheet to quote has no Unit price column`).
- **u15, the judge's M6.** The sheet with "Price" beside "Unit price", "Unit price" empty on every row and "Price"
  holding doors 2496 and studs 7.00. Nothing is set (set: 0; no line of the job cost); one note: `2 rows have a figure
  under "Price" and none under "Unit price": not read; a unit price was wanted`; the rows with no price are 59 less those
  2: `57 rows have no price: nothing is set for them` (it read 59).
- **u16, four materials moved.** Doors 312, studs 6.50, wall sheathing 22.00, underlayment 100.00, by hand:
  doors 8 x $2.00 = +$16.00; studs 389 x (-$0.35) = -$136.15; sheathing 80.75 x $0.60, line by line, = +$48.44; underlayment 0.4528 x 100
  = $45.28 and 0.2516 x 100 = $25.16, twice: $140.88 less $133.84 = +$7.04. The job cost: $358,552.98 + 16.00 - 136.15
  + 48.44 + 7.04 = **$358,488.31**. The reply ends `  the job cost was $358,552.98 and is now $358,488.31` and
  `  most of it: Stud, 2x6 -$136.15; Wall sheathing +$48.44; Interior door, prehung +$16.00` (the underlayment's $7.04,
  the fourth, is not named). The same four brought in as Cedar Flats Lumber's: the job cost is as it was, and no line
  "most of it".
- **u17, a price with none before it (M2).** Doors set to no price (`set ... "Interior door, prehung" price unknown`):
  the job cost $358,552.98 - 8 x $310.00 = $356,072.98, 8 lines left out of it. Then the sheet with doors 312: taken,
  `Interior door, prehung: $312.00/EA`; a note, `1 price had none before it: nothing to check it against: Interior door, prehung`; the reply ends
  `  the job cost was $356,072.98 (8 lines left out of it) and is now $358,568.98` ($356,072.98 + 8 x $312.00 =
  $358,568.98) and `  most of it: Interior door, prehung +$2,496.00`.
- **u18, the quantity the yard changed.** The studs' row typed 400 in its Quantity and 7.00 in its price: one note,
  `Stud, 2x6: asked 389, quoted on 400 EA: the quantity is the job's; the price is taken`; the price
  lands, `Stud, 2x6: $6.85/EA becomes $7.00/EA`, and the job cost moves by 389 x $0.15 = **+$58.35**, to $358,611.33
  (not 400 x $0.15). The yard's sheet written again says 389 EA. The sheet as the program wrote it gives no such note.
- **u19, a row made of no material (N3).** A small job: a new job, the starter's assemblies, one level, four outside
  walls round 20 ft by 12 ft ("Exterior wall, 2x6, lap siding"), a partition at 10 ft ("Interior partition, 2x4"), a
  floor and two rooms, Den and Office ("Room, hardwood floor"); no prices. Its yard's sheet has 21 rows; "Base and trim,
  84.3334 LF" is made of no material (its two lines, one a room, read "the line has no price"). Every row filled (made
  up) and brought back: none refused (not used: 0); `Base and trim: no material of that name; set on its 2 lines`; `21
  prices had none before them: nothing to check them against`. The job cost was no figure and is now the rows' own
  sums, each the row's lines (the sheet's quantity, or its "worked out" where rounded) times its price:

  | row | quantity | price | sum |
  | Stud, 2x6 | 58 EA | 7.00 | 406.00 |
  | Plate, 2x6 | 16 piece | 9.00 | 144.00 |
  | Header; Sill, 2x6; Sill, 2x4 | 0 LF | 4.00; 1.00; 1.00 | 0.00 |
  | Wall sheathing | 18 sheet | 22.00 | 396.00 |
  | Weather barrier | 0.64 roll worked out | 150.00 | 96.00 |
  | Batt insulation | 576 SF | 1.00 | 576.00 |
  | Lap siding | 576 SF | 3.00 | 1,728.00 |
  | Corner board | 72 LF | 2.00 | 144.00 |
  | Gypsum board | 34.8018 sheet worked out | 14.00 | 487.2252; by its lines 487.25 |
  | Joint compound | 2.1148 pail worked out | 10.00 | 21.148; by its lines 21.15 |
  | Joint tape | 1.4983 roll worked out | 0.05 | 0.074915; by its lines 0.08 |
  | Board screws | 2.7336 lb | 8.00 | 21.8688 |
  | Primer | 2.8927 gal worked out | 20.00 | 57.854 |
  | Paint | 5.062 gal worked out | 40.00 | 202.48 |
  | Stud, 2x4 | 11 EA | 4.00 | 44.00 |
  | Plate, 2x4 | 3 piece | 6.00 | 18.00 |
  | Hardwood flooring | 231.4374 SF: two lines, each a room's 110.2083 SF and 5 % waste, 115.7188 SF | 5.00 | 1,157.187; by its lines 578.59 + 578.59 = 1,157.18 |
  | Underlayment paper | 0.4408 roll worked out | 0.10 | 0.04408; by its lines 0.04 |
  | Base and trim | 84.3334 LF | 3.00 | 253.0002 |

  The sum: **$5,752.91** by the lines (5,752.8822 by the rows); each line comes to the cent, and the program holds each line's quantity past the
  sheet's four places, so a cent either way is said. `most of it: Lap siding +$1,728.00; Hardwood flooring +$1,157.18;
  Batt insulation +$576.00`: the hardwood by its two lines (worked first by the row, as $1,157.19: corrected when the
  program's line showed the two lines, each to the cent). On the program as it was "Base and trim" was refused (`the job has no material called "Base
  and trim"`).
  Only a list of the job's own prices: brought in as a yard's (`--supplier`), such a row is refused as before (`demos/
  yard` and `crates/*/tests/call389.rs` hold it so: a line has nowhere to hold one yard's quote), and with `--add` (as
  the window brings a list) the row adds the material and the lines named as it take its price, as before (call 104).
- **u20, the low ones.** A material bought by "Gal." (`material <job> "Sealer (made up)" Gal.`, priced 12.50): the
  price list the program writes (`export prices`) comes back with that row the same, not refused (it read `priced by the
  Gal; the job buys Sealer (made up) by the Gal.`). The studs typed `7.00/ea`: read, $7.00/EA (it was already).
  The four of u16 brought in as Cedar Flats': Cedar Flats has quoted 14 materials, 13 of them rows of the sheet (not
  "Sill, 2x4", which no line buys), the studs and the sheathing among them, so 11 rows not quoted hold its earlier price: `11 materials among them have Cedar Flats Lumber (made up)'s
  earlier price; it stands` (it read `11 of them`; one alone still reads `1 of them has`, as `demos/yard.sh` y8 holds it). `7.00 ea`, with no stroke, is $7.00/EA since
  contract 461S point 3 (it was refused until then); `$0.27 SF` of u7, on a row by the gallon, stays refused: the word is
  not the row's unit, nor another size of its measure.

Expectations that move: u12a's last line (now the "most of it" line; the job-cost line is the one before it), and
the same in `crates/cli/tests/call410.rs` u12; u11a's count of rows with no price is unmoved (its sheet has no "Price").

## Contract 410Y4: a price that lands far off is held, not taken (call 425, 2026-12-20)

What the fourth judge broke (P1, P2, `record/research/judgment-unitprice3-1219.md`), ruled in call 425. Written before it
is built. The same sample and the same yard's sheet (59 rows); each sheet into a fresh copy, `--status Known`, as above,
unless a point says otherwise. The sample's job cost is $358,552.98 (as contract 411D left it; written below as the job cost before, and each
figure after it as that and a move, so that a change to the sample moves them by one constant). Far is as it was: twice
the price compared with or more, or half of it or less (contract 410Y2 point 2).

The rule: a far price is **held**: not set, and said under `  held: N`, one row a line,
`Stud, 2x6: $6,500.00/EA is 949 times the job's $6.85/EA` (or, where it is less, `half of`, `1/8 of`, `1/12 of` where one over
it is a whole number, else a percent to the whole, `40% of`; the ratio to the nearest whole number, to one place under 10:
the lead's ruling on the round-two hand-back), with `; it reads like the row's total (389 x $7.54)` where the price over the quantity
the job's yard's sheet writes is within a tenth of the price compared with, to the cent; under the rows, once,
`a held price is not taken: if it is right, set it, or bring the list again with --take-far`. It is compared with the
job's own price; brought in as a yard's, with that yard's earlier quote ("its earlier"), else the job's; where neither is
there, with the middle of the yards' quotes the job holds ("the yards'"). The job-cost line is written where a price was
set or held, and under it `moved most:` (it read `most of it:`) wherever a material moved, the job cost as it was or not.

The sample's rows, the sheet's quantity and the job's price, as `export supplier` and `export prices` write them: every
one of the 59 has a price of the job's. Seven have a quantity of 1: Vapor barrier (1 roll; 0.381 worked out), Entry door,
prehung, Kitchen appliances, Cabinets, Countertops, Laundry appliances (1 EA each), Grout (1 bag; 0.9041 worked out).
Every other row has 2 or more.

- **u21, a sheet of row totals under "Price" (P1).** The yard's sheet with its last column headed "Price", each row typed
  at its row's total at a tenth over the job's price: the price for one is the job's price and a tenth, to the cent
  ($6.85 x 1.1 = $7.535, typed 7.54), times the sheet's quantity, to the cent (389 x 7.54 = 2933.06), as the judge's
  `xxi.csv` was made. A row of quantity 1 is its price for one, a tenth over: it is not far (1.1 times), and it cannot be
  told from a total. So: **set: 7** (the seven of quantity 1), **held: 52** (59 less 7; every row of 2 or more is 2.2
  times or more), not used 0. By hand, three held rows:
  - `Stud, 2x6: $2,933.06/EA is 428 times the job's $6.85/EA; it reads like the row's total (389 x $7.54)`: 2933.06 /
    6.85 = 428.19; 2933.06 / 389 = 7.54, $0.69 over $6.85, within $0.685 and a cent.
  - `Wall sheathing: $1,906.74/sheet is 89 times the job's $21.40/sheet; it reads like the row's total (81 x $23.54)`:
    21.40 x 1.1 = 23.54; the sheet's 81 sheets (80.75 worked out, contract 411D) x 23.54 = 1906.74; 1906.74 / 21.40 =
    89.10. (It was 84 sheets, $1,977.36 and 92 times before 411D.)
  - `Weather barrier: $577.50/roll is 3.3 times the job's $175.00/roll; it reads like the row's total (3 x $192.50)`:
    175 x 1.1 = 192.50, 3 rolls; 577.50 / 175 = 3.30, under 10, to one place.
  Every held row reads like its total (each is its quantity times a tenth over). The seven set, each line at a tenth
  more: Vapor barrier 0.381 x $374.00 = $142.49 less $129.54 = +$12.95; Entry door +$215.00; Kitchen appliances
  +$820.00; Cabinets +$1,480.00; Countertops +$460.00; Laundry appliances +$230.00; Grout, three lines of $6.66, $6.58
  and $6.66 at $24.20 in place of $22.00, about +$0.66 each, +$1.98 (a cent either way by the lines' own rounding). In
  all **+$3,219.93**: `  the job cost was $358,552.98 and is now $361,772.91` (the job cost before and +$3,219.93; the seven rows are
  as they were before 411D, and so is the move), and
  `  moved most: Cabinets +$1,480.00; Kitchen appliances +$820.00; Countertops +$460.00`. On the program as it was, all
  59 were taken and the job cost went to millions.
- **u22, a heading that prices by more than one.** The last column headed "Price/M", the studs typed 7000 (seven dollars
  each, by the thousand): refused, the job as it was: `the column "Price/M": priced by more than one; a price for one is
  wanted`. The same column beside "Unit price" (studs 7.00 under "Unit price", 7000 under "Price/M"): "Unit price" read,
  `Stud, 2x6: $6.85/EA becomes $7.00/EA`, `  not read: the column "Price/M": priced by more than one`, the job cost
  +389 x $0.15 = **+$58.35**. A heading that names a unit, "Price/LF", studs 7.00 and Header 4.00: the header is read,
  `Header: $3.95/LF becomes $4.00/LF`; the studs' row is refused, `Stud, 2x6: it is bought by the EA and priced by the
  LF`. On the program as it was "Price/M" was read as a price for one (the studs at $7,000.00/EA) and "Price/LF" took the
  studs.
- **u23, `--take-far`.** u21's sheet with `--take-far`: set: 59, held: none; one note a far row, 52 of them, each in the
  words a far price had before: `twice it or more` (`Stud, 2x6: $2,933.06/EA was $6.85/EA: twice it or more; check the
  unit`). Before contract 411D one of the 52 was the joint tape's `it reads like the row's total` (2,445.5245 LF at
  $0.02, its total $48.91 within a dollar of the quantity times the price); the tape is bought by the roll now, 10 rolls
  at $4.80 typed 52.80, which is $4.80 more than 10 x $4.80, and no row of the sample's is within a dollar of its total:
  all 52 read `twice it or more`. The job cost is what the program as it was (b4ffbd40, contract 411D) made of the same
  sheet, taken whole: $358,552.98 to $64,324,737.63, a move of **+$63,966,184.65** (it was +$64,710,516.86 on
  88274d18's sample), the sum of 59 rows' moves too long to work here by hand; its three largest, by hand from the
  estimate's lines and unmoved by 411D: Hardwood flooring, $7.80/SF to $17,620.62/SF, +$36,171,187.75 (2,053.6852 SF x
  ($17,620.62 - $7.80) = $36,171,187.76, the lines each to the cent); Lap siding, $4.35 to $8,926.12, +$16,625,629.17;
  Batt insulation, $0.95 to $2,366.16, +$5,329,977.08 (the program as it was named these three, `most of it:`;
  `--take-far` names them `moved most:`).
- **u24, the yards' middle (P2).** The studs and the wall sheathing set to no price of the estimator's (`set ... price
  unknown`): the job cost before less 389 x $6.85 = $2,664.65 and the sheathing's 8 lines at $21.40 (12.50, 8.75, 12.50, 8.75,
  11.25, 7.875, 11.25 and 7.875 sheets, 80.75 in all since 411D: $267.50 + $187.25 + $267.50 + $187.25 + $240.75 + $168.53
  + $240.75 + $168.53 = $1,728.06): $358,552.98 - $4,392.71 = **$354,160.27**, 18 lines left out. The job holds three yards' quotes of each: studs $6.85, $7.10, $7.25 (the middle
  $7.10), sheathing $21.40, $22.10, $22.75 (the middle $22.10). The sheet: studs 2933.06, the row's total; sheathing
  22.00. The studs are held: `Stud, 2x6: $2,933.06/EA is 413 times the yards' $7.10/EA; it reads like the row's total
  (389 x $7.54)` (2933.06 / 7.10 = 413.11; 7.54 is $0.44 over $7.10). The sheathing is set: `Wall sheathing:
  $22.00/sheet`, and no note that it had nothing before it (22.00 / 22.10 = 0.995; it was there to be checked). The job
  cost: the same 8 lines at $22.00, $275.00 + $192.50 + $275.00 + $192.50 + $247.50 + $173.25 + $247.50 + $173.25 =
  $1,776.50: $354,160.27 + $1,776.50 = **$355,936.77**, 10 lines left out; `moved most: Wall sheathing +$1,776.50`.
  (Before 411D: 84 sheets, $1,797.60 out and $1,848.00 back.) On the program as it was the studs were taken at $2,933.06 with `1 price had none before it`
  (in this sheet 2 prices).
- **u25, a row priced on its lines (P1, P2).** The plain sample (`sixteen` with no `--assembled`): every line carries its
  own price; its job cost is **$393,981.66**. Door hardware: 9 lines of 1 EA, each $185.00. Paint, two coats: 8 lines,
  each $1.10/SF.
  - Door hardware typed 1665 (9 x $185.00, the row's total): held, `Door hardware: $1,665.00/EA is 9 times the job's
    $185.00/EA; it reads like the row's total (9 x $185.00)`; set: 0; `  the job cost is as it was: $393,981.66`.
  - Door hardware typed 195: set, `Door hardware: no material of that name; set on its 9 lines`; 9 x $10.00 = **+$90.00**,
    to $394,071.66; `moved most: Door hardware +$90.00`.
  - One wall's paint line set by hand to $2.75/SF (`set ... "unit cost" 2.75 --line "Paint, two coats"`), then the row
    typed 1.15: not used, `Paint, two coats: its 8 lines hold 2 prices ($1.10/SF, $2.75/SF): not set; price each line`;
    the $2.75 stands, and the job cost is that of the job before the sheet. On the program as it was, all three were set
    on the lines, the total with no word and the $2.75 written over.
- **u26, "Unit cost" beside "Price" (P2).** The last column headed "Unit cost", a column "Price" after it, doors 312 and
  2496: refused, `two columns could be the price: "Unit cost" and "Price": keep one`; the job as it was. The doors at
  312 under "Unit cost" alone, "Cost" alone and "Price" alone: each read, `Interior door, prehung: $310.00/EA becomes
  $312.00/EA`, 8 x $2.00 = +$16.00. "Unit price" beside "Unit cost" reads "Unit price" (as u13). On the program as it
  was "Unit cost" was read and "Price" not.
- **u27, `moved most:`.** u16's four: `  moved most: Stud, 2x6 -$136.15; Wall sheathing +$48.44; Interior door, prehung
  +$16.00` (the words were `most of it:`). The entry door typed 2134 (1 x -$16.00) and the interior doors 312 (8 x
  +$2.00 = +$16.00): `  the job cost is as it was: $358,552.98` and under it `  moved most: Entry door, prehung -$16.00;
  Interior door, prehung +$16.00` (equal moves, by name). On the program as it was no such line was written there.
- **u28, the same sheet twice.** u21's sheet brought into the copy that u21 left: set: 0; the same as the job already
  has: 7; held: 52, the same rows (each is far from the job's price as it was, which the first left as it was);
  `  the job cost is as it was: $361,772.91`; no line `moved most:`.
- **u29, a price far under (the lead's words).** On one sheet: the studs typed 2.74, the wall sheathing 2.68, the
  underlayment 9.50, the paint 23.00. Held, each by hand: `Stud, 2x6: $2.74/EA is 40% of the job's $6.85/EA` (6.85 /
  2.74 = 2.5, not whole: 2.74 / 6.85 = 0.40); `Wall sheathing: $2.68/sheet is 1/8 of the job's $21.40/sheet` (21.40 /
  2.68 = 7.985, to one place 8.0); `Underlayment: $9.50/roll is 1/10 of the job's $95.00/roll` (10); `Paint: $23.00/gal
  is half of the job's $46.00/gal` (2). None reads like a row's total (2.74 over 389 is less than a cent). Set: 0, held: 4,
  and the job cost is as it was, $358,552.98.

Red first: on the program as it is (88274d18; again on b4ffbd40 for the figures of 411D), every one of u21 to u29 fails but u26's "each alone" (it must not move);
u22's "Unit price" beside "Price/M" sets the same price there, and fails on the words of the column not read. Expectations that move: u2, u3, u5, u8 and u9 (and their tests in
`crates/world/tests/call410.rs`) take a far price, which is now held: each is brought in with `--take-far` and holds its
figures and notes as before, and u21 and u23 show the rest; u12a's last line reads `moved most:`, and the same in
`crates/cli/tests/call410.rs` u12.

## Since call 464 part D: windows and doors by size

The yard's sheet asks for a window or a door by its size, and leaves out what the job has none of. The sample's 17 window
units are six sizes (4 + 4 + 4 + 2 + 2 + 1) and its 8 interior doors two (4 + 4), so its sheet has 59 - 2 + 6 + 2 = **65**
rows where the points above say 59, and these follow:

- **u8a** the doors are two rows of 4 EA; both at $2,500.00 is one price for them, as before.
- **u11a, u15** the rows with no price: 65 - 2 = **63**; and 65 - 3 = **62** (the doors' two rows and the studs), 3 rows
  with a figure under "Price".
- **u19a** the shed has no openings, so its header, sill and corner board come to 0 and are not asked for: 21 - 3 = **18**.
- **u21, u28** the eighth row of 1 is the one window of its size, $1,080.00 to $1,188.00: set **8**, held 65 - 8 = **57**, the
  job cost +$3,219.93 + $108.00 = **+$3,327.93**. The three that moved most are the same three.
- **u23** a row's total is its size's: windows (16 + 16 + 16 + 4 + 4 + 1) x $1,188.00 where it was 17 x 17 x $1,188.00,
  -$275,616.00; doors (16 + 16) x $341.00 where it was 8 x 8 x $341.00, -$10,912.00: $63,974,925.83 becomes
  **$63,688,397.83**. Set: 57 + 6 window sizes + the doors once = **64**; far notes 50 + 5 + 1 = **56**.

## Retaken for call 483 point 1 (forms are priced once)

The assembled sample's four poured walls are no longer formed twice: their labor places the concrete by the CY (`net_area * thickness`, 1.5 CY/hr, $50/hr, made up) where it was "Form and place the wall" by both faces at 12 SF/hr, $55/hr. Two walls 26.6667 hr $1,466.67 > 2.6337 hr $131.69; two 18.6667 hr $1,026.67 > 1.8436 hr $92.18; together -$4,538.94. Labor $46,734.56 > $42,195.62, hours 841.4611 > 759.7489, Division 3 $20,490.95 > $15,952.01, job cost $358,570.88 > $354,031.94, overhead $35,857.09 > $35,403.19, profit $31,554.24 > $31,154.81, price $425,982.21 > $420,589.94. Every other figure above that is built on these moves by the same $4,538.94; the figures above are as they were first worked.

## Retaken for call 464 (a wall's finish is measured on its face)

The sample's job cost moves -72.13 ($354,031.94 > $353,959.81: material +35.16, labor -314.09, subcontract +206.80); Material $125,222.09 > $125,257.25 and every Material figure above by the same +35.16. u4's sheathing is 81.9376 sheets where it was 80.75, so +48.44 reads +49.18 (u11a, u12a, u16a). u16a: -136.15 + 49.18 + 16.00 + 7.04 = -63.93, to $353,895.88 and Material $125,193.32. u19b: the shed's lap siding is on the outside faces, 594 SF (20.5 and 12.5 LF x 9, two of each) where it was 576: +54.00, with sheathing +12.36, weather barrier +3.00 and the board and paint inside -25.79: $5,752.91 > $5,796.48. u23: the rows' totals move with their quantities and are taken for unit prices, so each moves by the square: lap siding +576,037.33, sheathing +4,167.84, weather barrier +16.95, the other rows -43,211.37: $63,688,397.83 > $64,225,408.58.

## Contract 452B2 (call 452): what moved here

The starter's waste on five materials puts +$1,034.02 on Material and on the job cost (`samplejob.md`, round 10): Material
$125,257.25 is **$126,291.27**, the job cost $353,959.81 is **$354,993.83**. Every figure here that carries either whole moves by
the same $1,034.02 (u2a, u8a, u8b, u9a, u9b, u12b, u13, u16b, u17, u18a, u21c, u27b, u29). These move otherwise, by hand:

- u4, u11, u12a, u27a: the sheathing at $22.00, 86.0346 x $0.60 line by line **+51.62** (was 81.9376 sheets, +49.18): Material
  $126,342.89, job cost $355,045.45. u10, u11b: -136.15 + 51.62 = **-84.53** (-86.97), $126,206.74.
- u3c: the underlayment at $9.50, 14.72 - 147.22 = **-132.50** (-120.46), $126,158.77.
- u16a: -136.15 + 51.62 + 16.00 + 7.74 = **-60.79** (-63.93): $354,933.04; Material $126,230.48. The 7.74 is 1.5496 rolls at $100.00,
  $154.96 by the lines, less $147.22.
- u7b: (354,993.83 + 35,499.38) x 8 % = **$31,239.46** ($31,148.46).
- u19b, the shed: siding 594 x 1.10 x 3.00 = 1,960.20 (+178.20); sheathing 6.0539 and 3.6914 sheets, twice each, x 22.00, line by
  line 428.80 (+20.44); wrap 0.2255 and 0.1375 roll, twice each, x 150.00 = 108.92 (+9.92): 5,796.48 + 208.56 = **$6,005.04**.
- u21b: the sheathing's row is 87 sheets x $23.54 = $2,047.98, 2,047.98 / 21.40 = 95.7, **96 times** ($1,930.28, 82, 90 times).
- u23: **+$67,862,163.51** (+$67,862,077.33 until contract 469Y2 wrote the sheet's feet and pounds to two places; +$64,225,408.58): each of the five at its row's total on its own order, worked in
  `crates/world/tests/call410y4.rs` v7.
- u24: 2,664.65 + 1,841.14 = **4,505.79** left out (4,418.09); the sheathing back at $22.00, 86.0346 sheets, line by line
  **+1,892.76** (+1,802.62).

## Contract 469Y2 (call 495, ruling 7): the sheet as it is written now

The studs stand on three rows since contract 469Y: 10 at an 8 ft wall, 195 at 9 ft, 184 at 10 ft, 389 as before. `demos/unitprice.sh`
types on that sheet as it is written, one price on each of the three, and every figure above stands: u9, u10, u16, u20, u22b,
u22c, u27, u29. The points that ask of a row's total (389 x a price) or count the rows still read the sheet a yard had before
(`before.csv`): u2, u5, u8a, u11, u15, u21, u23, u24, u28.

- **u18c, the quantity changed on one of the three.** 12 typed for the 10 at 8 ft, $7.00 on all three: one note, `Stud, 2x6,
  8'-0" wall: asked 10, quoted on 12 EA: the quantity is the job's; the price is taken`; the price said once,
  `Stud, 2x6: $6.85/EA becomes $7.00/EA`; the job cost moves by 389 x $0.15 = +$58.35, to **$355,052.18**.
- One price on sizes of different quantities is no row's total: $67.82 on all three (u9) is `twice it or more`, though 10 x
  $6.85 is within a dollar of it.
- Prices that differ by size are worked in `demos/yard.md`, y32 on.

## Contract 488F2a (call 511, ruling 1): framing and batts on the outside face

- The sample's job cost is **$355,097.22** ($354,993.83 before: +103.39, by hand in `demos/samplejob.md`, round 11), and every job
  cost above that starts from it moves by the same: the sheathing typed at 22.00 to **$355,148.84**, u18c's to **$355,155.57**.
  Material **$126,327.38**; the profit's own figure (355,097.22 + 35,509.72) x 8 % = **$31,248.56**.
- u19b, the shed: the batts are 594 SF (20.5 and 12.5 LF x 9, twice each) for 576, at 1.00: 6,005.04 + 18.00 = **$6,023.04**.
- u2: Material after it is 126,327.38 + 1,033,884.20 = **$1,160,211.58**.
- u23: **+$68,043,471.93** (+181,308.42, the batts), worked in `crates/world/tests/call410y4.rs` v7.

## Contract 488F2: the sample's mistakes, and the second floor by its walls' outside faces

- The sample's job cost is **$355,347.19** ($355,097.22: +249.97, by hand in `demos/samplejob.md`), and every job cost above that starts from it
  moves by the same: $355,398.81 with the sheathing at 22.00, $355,405.54 (u18c), $355,363.19 (u13, u17, from $352,867.19), $355,286.40 (u16a).
- Material is **$126,499.31** ($126,327.38: +171.93), and with it u2's **$1,160,383.51**, u3c's $126,366.81, u4's $126,550.93, u10's
  $126,414.78 and u16a's $126,438.52. The profit: (355,347.19 + 35,534.72) x 8 % = **$31,270.55**.
- u21c: **+$3,328.33** (+$3,327.93), and u23: **+$68,075,301.44** (+$68,043,471.93): both material by material in
  `crates/world/tests/call410y4.rs`.

## Contract 538C (call 538): a row with no size is not used where the job asks by size

The studs and the rafters of the sheet a yard had before (`before.csv`) are on one row each that says no size, and the job asks the
2x6 at three, the 2x4 at two and the 2x8 rafters at six. Those rows are not used now, and the reply says the sizes. The points that
asked of a row's total on the studs ask it of the floor joists, one row still: `Joist, 2x10`, 32 EA at $24.80. `set:` counts rows, as
the line above it does.

- u2: 32 x $24.80 = $793.60 typed for one: `$793.60/EA is 32 times $24.80`; 32 x (793.60 - 24.80) = 32 x 768.80 = **+$24,601.60**, to
  **$151,100.91**. u8b: typed 793.00, `about 32 times`; 32 x 768.20 = **+$24,582.40**, to **$151,081.71**. u5: the joists for the studs.
- u11: the joists' price the formula `=24.5*1`, on row 54; saved, 32 x (24.50 - 24.80) + 51.62 = -9.60 + 51.62 = **+$42.02**.
- u21, u28: held 57 less the three rows = **54**, not used **3**. The joists' total at a tenth over: 24.80 x 1.1 = 27.28, x 32 = 872.96,
  / 24.80 = 35.2: `35 times the job's $24.80/EA; it reads like the row's total (32 x $27.28)`.
- u23: set 64 - 3 = **61**, far notes 56 - 3 = **53**; the three rows taken whole were 389 x (2,933.06 - 6.85) + 136 x (621.52 - 4.15)
  + 68 x (1,376.32 - 18.40) = 1,138,295.69 + 83,962.32 + 92,338.56 = 1,314,596.57, and 68,075,301.44 less it is **+$66,760,704.87**.
- u24: the joists and the sheathing cleared: 793.60 + 1,841.14 = **2,634.74** left out, on 1 + 8 = 9 lines; the yards' middle for the
  joists is $25.60 (24.80, 25.60, 26.10): 872.96 / 25.60 = 34.1, `34 times the yards' $25.60/EA`; 1 line is left out after.
- `set:` and `held:` by rows, the studs' three where it said one material: u10 2 to **4**, u16a 4 to **6**, u18c and u22b 1 to **3**,
  u29 held 4 to **6**.
