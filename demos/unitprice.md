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
  price as dollars, like $4.25/gal`. The recap of `estimate` reads `Profit at 8.00 %`, its
  figure $31,552.66 in the column of the others, and after it `on cost and overhead`; that is ($358,552.98 + $35,855.30) x 8 % = $394,408.28 x 0.08 =
  $31,552.66.

Red first: on the program as it was, u1 fails (the heading reads "Price"), and with it u2's
note, u3's notes, u6 (it says 2 rows) and u7 (`$4.25/SF or $180/EA`; `Profit at 8.00 %`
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
  `Interior door, prehung: $312.00/EA`; a note, `1 price had none before it: nothing to check it against`; the reply ends
  `  the job cost was $356,072.98 (8 lines left out of it) and is now $358,568.98` ($356,072.98 + 8 x $312.00 =
  $358,568.98) and `  most of it: Interior door, prehung +$2,496.00`.
- **u18, the quantity the yard changed.** The studs' row typed 400 in its Quantity and 7.00 in its price: one note,
  `Stud, 2x6: the sheet says 400 EA; the job has 389 EA: the quantity is the job's; the price is taken`; the price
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
  earlier price; it stands` (it read `11 of them`; one alone still reads `1 of them has`, as `demos/yard.sh` y8 holds it). `7.00 ea`, with no stroke, stays refused, as `$0.27 SF` of u7
  is: a figure and a word with a space between is not read as a price.

Expectations that move: u12a's last line (now the "most of it" line; the job-cost line is the one before it), and
the same in `crates/cli/tests/call410.rs` u12; u11a's count of rows with no price is unmoved (its sheet has no "Price").
