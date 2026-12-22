# bids: a bid request goes out and a bid comes back (call 440, contract 440S1)

Written before it is built. A command-line demonstration (`demos/bids.sh`).
Every name and price is made up. A bid is kept on the job and moves no
number: b10 holds that byte for byte.

**The small job.** One level 9 ft high, two walls 6 in thick, no opening:
wall 1 is 20 ft (20 x 9 = 180 SF), wall 2 is 10 ft (10 x 9 = 90 SF).

| line | cost type | division | quantity | at | comes to |
|---|---|---|---|---|---|
| wall 1: Gypsum board | Material | 9 | 180 SF | $0.50/SF | $90.00 |
| wall 1: Hang board | Labor, 45 SF/hr | 9 | 180 / 45 = 4 hr | $60/hr | $240.00 |
| wall 1: Paint, two coats | Subcontract | 9 | 180 SF | $1.10/SF | $198.00 |
| wall 1: Receptacles, set | Subcontract | 16 | 3 EA | $85/EA | $255.00 |
| wall 2: Gypsum board | Material | 9 | 90 SF | $0.50/SF | $45.00 |
| wall 2: Hang board | Labor, 45 SF/hr | 9 | 90 / 45 = 2 hr | $60/hr | $120.00 |
| wall 2: Tile border | Subcontract | 9 | 12 EA | $30/EA | $360.00 |

Division 9 is six lines: 90 + 240 + 198 + 45 + 120 + 360 = $1,053.00.
Division 16 is one line, $255.00. The job cost is $1,308.00.

**The assembled sample** (`sixteen --assembled`): 830 lines, job cost
$358,570.88. Division 3 has 44 of them: 27 Material, 9 Subcontract, 8 Labor,
$20,490.95.

- **b1, the request.** `export subcontractor <sample> r.csv --division 3`:
  44 rows, whatever the cost type. The labor line "Form and place the wall"
  of basement wall 1 is 40 ft x 8 ft = 320 SF and reads 320 SF, not its
  26.6667 hours; no row's Unit is `hr`. No cell but a quantity is a unit cost
  of ours in that division, no quantity is its own line's unit cost, and
  there is no dollar sign. Every Unit price and Amount is empty. Under the
  rows: `Total`, `Includes`, `Excludes`, `Bid by`, `Date`, `Good until`,
  each with an empty cell after it. Then the line that counts the rest:
  830 - 44 = 786. The workbook has the same cells, no formula, and is not
  locked. On the small job a line added to wall 1 leaves every `Ref` as it
  was.
- **b2, every row priced.** Bay Interiors, on the small job's Division 9:
  board 180 SF at 0.60 = $108.00 and 90 SF at 0.60 = $54.00; hanging $300.00
  and $150.00 as amounts; paint 180 SF at $1.25 = $225.00; tile 12 EA at 35 =
  $420.00. 108 + 300 + 225 + 54 + 150 + 420 = $1,257.00, which is
  1,257 - 1,053 = $204.00 over the Estimate. On the sample: $500.00 on 43
  rows and 4.50 a SF on wall 1's 320 SF ($1,440.00): 43 x 500 + 1,440 =
  $22,940.00, which is $2,449.05 over $20,490.95.
- **b3, one Total.** North Drywall writes `$1,000.00` and prices no row: his
  Total, $53.00 under. No row is priced by itself: six Not priced.
- **b4, some rows.** Cove Finishes writes $100, $260 and $400 on wall 1's
  board and hanging and on the tile: $760.00, $293.00 under; three Not
  priced, named: wall 1's paint, wall 2's board and hanging.
- **b5, a Total and rows that fall short of it.** Dell Finishes prices the
  rows as Bay did ($1,257.00) and writes a Total of 1,507.00: the Total
  stands, `$250.00 of his Total is on no row`, $454.00 over.
- **b6, refused, the job as it was byte for byte:** no `--from`; a sheet with
  no `Ref` (the yard's); nothing filled in; `tbd` for a figure; `-5`; the
  tile at 35 a piece with an amount of 400 (12 x 35 = $420.00).
- **b7, the job edited in between.** The request is out; wall 1's paint is
  taken off, the tile goes from 12 to 14, and a skim coat with no price goes
  on wall 1. Bay's sheet of b2 comes back: $1,257.00 still; the paint row's
  line is gone and is said with its $225.00; `the job now has 14 EA; the
  request said 12`; one line of the job is not on his sheet. The Estimate is
  now 1,053 - 198 + 2 x 30 = $915.00, six lines, the skim coat not in that
  figure; his bid
  is 1,257 - 915 = $342.00 over.
- **b8, the same name again.** Bay writes one Total, $1,200.00: it takes the
  place of his $1,257.00, which is said. Bay, North, Cove and Dell stand
  under one Estimate, four bids.
- **b9, two scopes.** Volt Electric bids Division 16 at 95 each: 3 x 95 =
  $285.00, $30.00 over $255.00. Ohm Electric writes $600.00: twice the
  Estimate or more (2 x 255 = $510.00), taken and said. `bids` shows both
  divisions, `--division 16` the one; `show` of a bid prints its rows.
- **b10, nothing else moved.** With the bids on the job and without:
  `estimate`, `export estimate` (CSV), `export supplier`, `export pm`, `vif`
  are the same bytes. The plain sample house saves as it did
  (880d9fd3c364b5f7). `check` passes on the job with bids: it saves back to
  the same bytes.
- **b11, not cut.** The sample's 202 lines classed Subcontract, in today's
  order, each with its `Ref` and two empty cells; the small job's three
  (paint, receptacles, tile).
