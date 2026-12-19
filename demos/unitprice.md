# unitprice: a price on the yard's sheet says per what, and a row's total typed for it is said (call 410 point 4, contract 410Y)

Written before it is built. A command-line demonstration (`demos/unitprice.sh`): it drives
`buildos` from the sample whole house priced from the starter (`buildos sixteen <file>
--assembled`), then the yard's sheet (`export supplier`). Every name and price is made up.

The sample as it stands (call 410 point 1): Material $125,536.43, job cost $358,885.22 (as contract 410C left it: the ridge and the hips in wood, waste on hardwood, tile and the slab, and what a finisher buys beside the board; $123,336.42 and $356,685.21 before it, as 410B left it, and each figure of this page that holds the whole of Material or of the job cost moved by the same $2,200.01).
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
    to $125,536.43 + $1,033,884.20 = **$1,159,420.63**: exactly what the program as it was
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
  **$125,415.97**. Paint typed `460` on the same sheet: taken, and the note `Paint: $460.00/gal
  was $46.00/gal: twice it or more; check the unit` (it read "ten times it or more"). Beside them stands only the count of the rows left empty. 1.4088 x $95.00 = $133.84, not $9.50, so
  the underlayment's note is not the row's total's.
- **u4, a true new unit price is not said.** Wall sheathing typed `22.00`: taken, `Wall
  sheathing: $21.40/sheet becomes $22.00/sheet`, and no note but the one the sheet always gives of the rows left empty (`58 rows have no price: nothing is set for them`); the Material row
  moves by 84 x $0.60 = **$50.40**, to **$125,586.83**.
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
  figure $31,581.90 in the column of the others, and after it `on cost and overhead`; that is ($358,885.22 + $35,888.52) x 8 % = $394,773.74 x 0.08 =
  $31,581.90.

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
  $2,190.00 = **$17,520.00**, to **$143,056.43**, as it moves on the program as it was (silent there: C1).
  The studs typed `2664.00`, their total 389 x $6.85 = $2,664.65 cut to the dollar: $0.65 from it, within $1.00:
  `Stud, 2x6: $2,664.00/EA is about 389 times $6.85: it reads like the row's total; a unit price was wanted`, once, and no
  other note of the studs. Material moves by 389 x ($2,664.00 - $6.85) = 389 x $2,657.15 = **$1,033,631.35**, to
  **$1,159,167.78** (each stud line is a whole count, so each line is to the cent and the sum is exact).
- **u9, twice and half, and between.** Studs typed `67.82` (9.9 times; C2): `Stud, 2x6: $67.82/EA was $6.85/EA: twice
  it or more; check the unit`; Material + 389 x $60.97 = **+$23,717.33**, to **$149,253.76**. Studs typed `0.69` (a
  tenth, rounded up a cent; C3): `Stud, 2x6: $0.69/EA was $6.85/EA: half of it or less; check the unit`; Material + 389
  x (-$6.16) = **-$2,396.24**, to **$123,140.19**. Studs typed `13.00` (13.00 / 6.85 = 1.90 times: under twice, $13.70)
  and, on its own sheet, `3.77` (3.77 / 6.85 = 0.55 times: over half, $3.425): taken, no note but the rows left empty;
  Material + 389 x $6.15 = **+$2,392.35**, to **$125,728.77**, and + 389 x (-$3.08) = **-$1,198.12**, to
  **$122,138.30**.
- **u10, a sheet with both columns.** The yard's sheet with one more column, headed "Price", beside "Unit price": "Unit
  price" holds studs 6.50 and wall sheathing 22.00, "Price" holds the rows' totals, 389 x 6.50 = 2528.50 and 84 x 22.00
  = 1848.00. "Unit price" is read: `Stud, 2x6: $6.85/EA becomes $6.50/EA`, `Wall sheathing: $21.40/sheet becomes
  $22.00/sheet`, set: 2, no note of either (6.50 / 6.85 = 0.95; 22.00 / 21.40 = 1.03); `not read: the column "Price"`,
  and no line says "Unit price" was not read. Material + 389 x (-$0.35) + 84 x $0.60 = -$136.15 + $50.40 =
  **-$85.75**, to **$125,450.68**. On the program as it was, "Price" was read and the studs went to $2,528.50 (C5).
- **u11, a formula with no figure saved.** The yard's sheet as a workbook (written with openpyxl, each row of the CSV a
  row of the workbook: the studs are its row 9), the studs' price cell the formula `=6.5*1`, which openpyxl saves with
  no figure, and wall sheathing 22 as a figure. The studs' row is not used, named: `row 9: Stud, 2x6: its price is a
  formula with no figure saved: open the workbook, save it, and bring it in again`; set: 1 (the sheathing); the rows
  left empty are 49 (51 less the two); no line says what the formula last worked out to was read; Material +$50.40, to
  **$125,586.83**, the studs at $6.85 as they were. The same workbook with the figure 6.5 saved in that cell (written
  into the file's XML beside the formula): the studs are set, `Stud, 2x6: $6.85/EA becomes $6.50/EA`, set: 2, and the
  reply says `1 cell holds a formula: what it last worked out to was read, not the formula`, as today; Material
  **-$85.75**, to **$125,450.68**.
- **u12, the job cost before and after.** The job cost of the sample is $358,885.22; a price of a material moves it by
  what it moves the Material row (`set ... price` of the studs at 7.00 moves both by 389 x $0.15 = $58.35, to
  $358,943.57). The reply of u4 (wall sheathing at 22.00) ends `  the job cost was $358,885.22 and is now $358,935.62`
  ($358,885.22 + $50.40), the words of `set ... price`, as the last line of the reply. Brought in as Cedar Flats
  Lumber's (u2's second sheet), the reply ends `  the job cost is as it was: $358,885.22`. A sheet with every row
  empty sets nothing, and its reply has no line of the job cost.

Red first: on the program as it is (3c71ca8c, built fresh), u8's door note, u9's two notes, u10, u11's first workbook
and u12 fail; u3's notes fail on their words; u8's, u9's and u10's money as the program as it was moves it, and u11's
second workbook, pass (they must not move, but u10's, whose studs land at $6.50 in place of $2,528.50: point 3 of the
contract moves it).

