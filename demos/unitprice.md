# unitprice: a price on the yard's sheet says per what, and a row's total typed for it is said (call 410 point 4, contract 410Y)

Written before it is built. A command-line demonstration (`demos/unitprice.sh`): it drives
`buildos` from the sample whole house priced from the starter (`buildos sixteen <file>
--assembled`), then the yard's sheet (`export supplier`). Every name and price is made up.

The sample as it stands (call 410 point 1): Material $123,336.42, job cost $356,685.21 (as contract 410B left it: the finish trades' labor in, the ceilings as board and paint; $127,243.50 and $337,007.53 before it).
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
  `What to quote|Quantity|Unit|Lines|How sure|Note|Work|Unit price`, once; every other column
  where it was; 51 rows under it, the last column empty on each. The same in `quote.xlsx`.
- **u2, a row's total typed as the price.** On the sheet the counter man types the stud row's
  total: 389 x $6.85 = $2,664.65, typed `2664.65`. Brought in:
  - the row is taken, as before: `Stud, 2x6: $6.85/EA becomes $2,664.65/EA`; set: 1, not
    used: 0;
  - a note, once: `Stud, 2x6: $2,664.65/EA is 389 times $6.85: it reads like the row's total;
    a unit price was wanted`;
  - the Material row moves by 389 x ($2,664.65 - $6.85) = 389 x $2,657.80 = **$1,033,884.20**,
    to $123,336.42 + $1,033,884.20 = **$1,157,220.62**: exactly what the program as it was
    moved it by (the row is taken; no price lands differently).
  The same sheet brought in as Cedar Flats Lumber's (`--supplier "Cedar Flats Lumber (made
  up)" --status Assumed --source "made-up quote"`): the price it replaces is Cedar Flats' own
  earlier quote, $6.85/EA: the same note; the estimator's $6.85/EA stands, and the Material
  row does not move.
- **u3, a row typed at a tenth, and at ten times.** Underlayment typed `9.50` (a tenth of
  $95.00): taken, `Underlayment: $95.00/roll becomes $9.50/roll`, and a note:
  `Underlayment: $9.50/roll was $95.00/roll: a tenth of it or less; check the unit`. Its lines:
  0.4528 x 9.50 = 4.3016, $4.30; 0.2516 x 9.50 = 2.3902, $2.39; $4.30 + $2.39 + $4.30 +
  $2.39 = $13.38; the Material row moves by $13.38 - $133.84 = **-$120.46**, to
  **$123,215.96**. Paint typed `460` on the same sheet: taken, and the note `Paint: $460.00/gal
  was $46.00/gal: ten times it or more; check the unit`. Beside them stands only the count of the rows left empty. 1.4088 x $95.00 = $133.84, not $9.50, so
  the underlayment's note is not the row's total's.
- **u4, a true new unit price is not said.** Wall sheathing typed `22.00`: taken, `Wall
  sheathing: $21.40/sheet becomes $22.00/sheet`, and no note but the one the sheet always gives of the rows left empty (`51 rows have no price: nothing is set for them`); the Material row
  moves by 84 x $0.60 = **$50.40**, to **$123,386.82**.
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
  figure $31,388.30 in the column of the others, and after it `on cost and overhead`; that is ($356,685.21 + $35,668.52) x 8 % = $392,353.73 x 0.08 =
  $31,388.30.

Red first: on the program as it was, u1 fails (the heading reads "Price"), and with it u2's
note, u3's notes, u6 (it says 2 rows) and u7 (`$4.25/SF or $180/EA`; `Profit at 8.00 %`
alone). u2's taking and its $1,033,884.20, u3's and u4's figures and u5 hold on it already:
they are what must not move.
