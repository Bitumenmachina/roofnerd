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
$355,347.19 ($355,097.22 before contract 488F2, $354,993.83 before call 511's first ruling, $353,959.81 before contract 452B2, $358,570.88 before call 483 point 1). Division 3 has 44 of them: 27 Material, 9 Subcontract, 8 Labor,
$16,121.00.

- **b1, the request.** `export subcontractor <sample> r.csv --division 3`:
  44 rows, whatever the cost type. The labor line "Place the wall concrete"
  of basement wall 1 is 3.9506 CY (160 SF x 8 in) and reads 3.9506 CY, not its
  2.6337 hours; no row's Unit is `hr`. No cell but a quantity is a unit cost
  of ours in that division, no quantity is its own line's unit cost, and
  there is no dollar sign. Every Unit price and Amount is empty. Under the
  rows: `Total`, `Includes`, `Excludes`, `Bid by`, `Date`, `Good until` and
  (call 542) `Alternate`, each with an empty cell after it. Then the line that counts the rest:
  830 - 44 = 786. The workbook has the same cells, no formula, and is not
  locked. On the small job a line added to wall 1 leaves every `Ref` as it
  was.
- **b2, every row priced.** Bay Interiors, on the small job's Division 9:
  board 180 SF at 0.60 = $108.00 and 90 SF at 0.60 = $54.00; hanging $300.00
  and $150.00 as amounts; paint 180 SF at $1.25 = $225.00; tile 12 EA at 35 =
  $420.00. 108 + 300 + 225 + 54 + 150 + 420 = $1,257.00, which is
  1,257 - 1,053 = $204.00 over the Estimate. On the sample: $500.00 on 43
  rows and 4.50 a CY on wall 1's 3.9506 CY ($17.78): 43 x 500 + 17.78 =
  $21,517.78, which is $5,396.78 over $16,121.00.
- **b3, one Total.** North Drywall writes `$1,000.00` and prices no row: his
  Total. No row is priced by itself: six Not priced, so it is not like for
  like and is not set against the Estimate (call 449).
- **b4, some rows.** Cove Finishes writes $100, $260 and $400 on wall 1's
  board and hanging and on the tile: $760.00; for those three the Estimate is
  90 + 240 + 360 = $690.00, $70.00 under his; three Not
  priced, named: wall 1's paint, wall 2's board and hanging.
- **b5, a Total and rows that fall short of it.** Dell Finishes prices the
  rows as Bay did ($1,257.00) and writes a Total of 1,507.00: the Total
  stands, `$250.00 of their Total is on no row`; his six rows are $204.00 over.
- **b6, refused, the job as it was byte for byte:** no `--from`; a sheet with
  no `Ref` (the yard's); nothing filled in; words
  for a figure (`by hand`; `tbd` until call 499); `-5`; the
  tile at 35 a piece with an amount of 400 (12 x 35 = $420.00).
- **b7, the job edited in between.** The request is out; wall 1's paint is
  taken off, the tile goes from 12 to 14, and a skim coat with no price goes
  on wall 1. Bay's sheet of b2 comes back: $1,257.00 still; the paint row's
  line is gone and is said with its $225.00; `the job has 14 EA; their
  sheet says 12 EA`; one line of the job is not on his sheet. The Estimate is
  now 1,053 - 198 + 2 x 30 = $915.00, six lines, the skim coat not in that
  figure; his bid
  is not like for like: his five rows the job still has are 1,257 - 225 =
  $1,032.00 against $915.00 for the same rows, $117.00 over.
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
  (ea720735ebadb007 (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before call 505, 945f47204b9a39b0 before call 464)). `check` passes on the job with bids: it saves back to
  the same bytes.
- **b11, not cut.** The sample's 202 lines classed Subcontract, in today's
  order, each with its `Ref` and two empty cells; the small job's three
  (paint, receptacles, tile).

## The six mends (call 449, contract 440S1b)

A bid is **not like for like** where a row is Not priced, a quantity or unit is
not the job's, dollars are on rows of his own, his Total is not the sum of his
rows, a row is at no charge, or anything is excluded. The list says the words
and the reasons, sets no whole against the Estimate, and sets his priced rows
against the Estimate for those same rows. Each point below starts from the
small job with no bid, or the assembled sample with none.

- **m1, another job's sheet.** The sample's Division 3 request, filled, into
  the small job: refused, no row names a line of this job.
- **m2, the scope row.** The small job's Division 9 sheet with its scope row
  made Division 16: 6 of its 6 rows are not in it, three named, refused.
  Made Division 4, or system Nope: the job has no line there, refused.
- **m3, half the rows gone.** The sample's Division 9 has 241 rows. 120 taken
  out, 121 at $100.00 = $12,100.00: 241 - 121 = 120 Not priced.
- **m4, ten rows of 241.** $150.00 on each of the first ten: $1,500.00, 231
  Not priced. The Estimate for those ten: 158.64 + 14.77 + 2.31 + 5.27 +
  29.72 + 74.75 + 606.66 + 169.00 + 116.78 + 10.87 = $1,188.77. His ten rows
  are 1,500.00 - 1,188.77 = $311.23 over; no figure stands for the whole.
- **m5, every quantity made 1**, $100.00 a row: $600.00, six rows not at the
  job's quantity: `the job has 180 SF; their sheet says 1 SF`.
- **m6, a row of his own.** Bay's rows ($1,257.00) and `Scaffold` at $300.00:
  he asks $1,557.00 (call 542; $1,257.00 until then), $300.00 of it on 1 row
  of his own, both kept. His six rows
  stay $204.00 over.
- **m7, his Total.** Six rows, so six cents: 1,257.06 is no mismatch and reads
  plainly, $204.06 over; 1,257.07 is one, and both figures are given.
- **m8, no charge.** Paint `incl.`, wall 2's hanging `NC`, wall 1's board a
  typed 0. The rest: 300 + 54 + 420 = $774.00 on 3 rows; 3 at no charge; 0
  Not priced. The Estimate for the three priced: 240 + 45 + 360 = $645.00:
  $129.00 over.
- **m9, left out.** Paint `NIC`, tile `N/A`: 108 + 300 + 54 + 150 = $612.00 on
  4 rows, 2 Not priced, the paint named with what he excludes. For those four
  90 + 240 + 45 + 120 = $495.00: $117.00 over.
- **m10, `Lump sum` $5,000.00** is his Total. With a Total of $4,000.00 beside
  it: refused, both figures said.
- **m11, a column added at the left** of the whole sheet, each row numbered: $1,257.00, as b2.
- **m12, the empty request.** Division 4 of the small job has no line: one
  line says so and no file is written.
- **m13, a bid with none of these marks** (Bay's six rows, nothing excluded)
  has the list's line of today, `+$204.00; Submitted`, and none of the new
  words in the saved job.
- **m14, one Total and nothing on any row** (call 450), with `None.` written
  under Excludes: a lump sum for the whole request. It stands whole against
  the Estimate as b3 does: $1,000.00 against $1,053.00, $53.00 under, and is
  not marked.
- **m15, the same Total with `tile border` under Excludes**: not like for
  like, the exclusion named, and no "under" for the whole.

## Nothing unread in silence (call 451, contract 440S1c)

A Total stands whole for the request only where the reading saw every row of
it on his sheet, at the job's quantity, with nothing written on any row, no row
of his own, nothing excluded and nothing unread; the bid keeps that. What his
sheet has that the reading has no place for is kept in his words and marks the
bid. Each point starts from the small job with no bid; its Division 9 is six
rows, $1,053.00.

- **n1, one Total and half the rows gone.** Three of six rows taken out, a
  Total of $1,000.00: marked. No row is priced: 6 rows Not priced, 3 lines of
  the job not on his sheet, no "under".
- **n2, one Total and `N/A` on the tile.** Marked: 6 rows Not priced.
- **n3, one Total, every row there and untouched.** $1,000.00 stands whole:
  1,000 - 1,053 = -$53.00, not marked, and the saved bid says it is whole.
- **n4, `Total` $1,000.00 and `Grand Total` 1,200.00.** The Total stands as
  his Total, the other is kept as written, marked, and the list gives both.
- **n5, `Sales tax` 82.50 and `Deduct, paint by owner` -150.00** under Bay's
  six rows: $1,257.00, two things not read, both named; his rows stay
  1,257 - 1,053 = $204.00 over.
- **n6, `Exclusions: painting`** in a row of its own under Bay's rows: one
  thing not read, said by `bids` and by `show`.
- **n7, a Total of 0 alone**: nothing is filled in, refused, the job byte for
  byte.
- **n8, saved and opened again.** The job of n3 saves back to the same bytes
  and its bid still stands whole. The tile then goes from 12 to 14: marked,
  the job has 14 EA, his sheet says 12 EA.

## His sheet is the request, cell for cell (call 454, contract 440S1d)

The request is laid out again from the job when his sheet is read, and his
sheet is set against it. The cells he fills are each row's Unit price and
Amount, Total, and what stands beside Includes, Excludes, Bid by, Date and
Good until. Any other cell that is not the request's own is kept in his words
with where it stands, and marks the bid. Each point starts from the small job
with no bid; its Division 9 is six rows, $1,053.00, and 7 - 6 = 1 line is not
in the list. One Total of $1,000.00 is 1,053 - 1,000 = $53.00 under, and no
marked bid says so.

- **c1, `NOT INCLUDED` over wall 1's Where**, a Total of $1,000.00: marked,
  `wall 1, Gypsum board, Where: NOT INCLUDED`.
- **c2, `by others` over How sure** on the tile: marked,
  `wall 2, Tile border, How sure: by others`.
- **c3, the count line rewritten**: `7 other lines, painting excluded, are not
  in this list` for `1 other line, in other divisions, is not in this list`:
  marked, one thing not read, in his words.
- **c4, a second Bid by row**: `Dana Cole` is kept; `price is labor only`
  marks the bid, `Bid by: price is labor only`.
- **c5, Good until `price subject to material escalation`**: no date, marked.
  `January 30` is a date and does not mark: it is said under the bid.
- **c6, Includes `labor only`**: his own words, which the program cannot
  weigh. The bid stands whole, -$53.00, and `bids` prints `includes: labor
  only` under it.
- **c7, a workbook whose second tab says `Excludes painting`**: marked,
  `tab Exclusions: Excludes painting`, on show or hidden; an empty second tab
  marks nothing. The reply says once that comments on cells, page footers and
  a tab's name are not read.
- **c8, `show` says what `bids` says.** Three marked bids: Cove's of b4 (3 rows
  Not priced; $70.00 over on three rows); every quantity made 1 (6 rows not at
  the job's quantity); Bay's rows with `Scaffold` $300.00, a Total of $1,500.00
  that is neither 1,257 nor 1,557, `trim` excluded and a sales tax row. Every
  line under each in `bids` is in its `show`.
- **c9, the guard.** The request written out and brought straight back with
  only prices filled, as CSV and as the workbook itself: Bay's six rows are
  $1,257.00, +$204.00; one Total of $1,000.00 is -$53.00 and whole. Nothing is
  unread, nothing is marked.

## Every row of ours that has a figure (call 462 A9, finding F6)

A bid is set against every line of ours in its scope that has a figure, in
the price or not: a line under a standing allowance has a real one. A row he
prices that has nothing of ours beside it is counted and named, and the bid is
not like for like. Twice the Estimate, or half, is said only of like for like.

- **p1.** The two walls, 180 SF and 90 SF, wall 1 at an allowance of
  $24.00/SF. Board, Subcontract, Division 9, at $3.00: 540 + 270 = $810.00.
  Paint on wall 1 has no price. Bay writes 500 and 260 on the board and 900 on
  the paint: $1,660.00. On what we have priced he is 500 + 260 = $760.00
  against $810.00, $50.00 under; 1 of his rows has nothing of ours. No "over"
  for the whole, and nothing said of twice.
- **p2, one Total of $1,660.00** on the same request: it covers the paint too,
  so it is marked for that row, and no "over" stands against $810.00.

## What is still through, by kind (call 468, contract 440S1e)

The judge's small job: a level 9 ft high; wall 1 24 ft (216 SF), wall 2 13 ft
(117 SF). Division 9: board at $0.62/SF on both (133.92 and 72.54), hang and
tape on wall 1 at $64/hr and 40 SF/hr (216 / 40 = 5.4 hr, $345.60), two coats
of paint at $1.15/SF ($248.40), a tile border of 14 EA at $31 ($434.00):
133.92 + 345.60 + 248.40 + 72.54 + 434.00 = $1,234.46, five lines. Division 16
is 5 receptacles at $92, $460.00; the job cost is $1,694.46.

His sheets: the honest one by the row (0.70, 1.75, 1.20, 0.70, 33): 151.20 +
378.00 + 259.20 + 81.90 + 462.00 = $1,332.30, $97.84 over. The lump: one Total
of $1,100.00 and Bid by, $134.46 under. A workbook is the program's own, filled
with openpyxl; a text box is written into its drawing part.

- **a1.** The wall is marked to come down, existing or temporary, before the
  sheet comes in and after it: the same list both ways, not like for like,
  `Work: their sheet new work, the job ...`. **a1q**: the paint typed in at 250 SF,
  Known: the job has 250 SF and his sheet 216; a lump sum is
  not every row Not priced. **a1o**: a line added, a line removed, a quantity
  changed and the job renamed, each before and after, by the row and by one
  Total: the same answer.
- **a2, a3.** A text box on the request's tab, and after LibreOffice saves it;
  a tab holding only a picture, only a comment, only a chart; a comment on a
  cell. Each is named by its kind and tab and the bid is not like for like. An
  empty second tab is none of these.
- **a4.** The paint row struck through or hidden: named, and not counted:
  1,332.30 - 259.20 = $1,073.10 over four rows.
- **a5.** A Total shown with words or in another currency stops; dollar and
  accounting formats are whole.
- **k1** (words where a name goes). More than five words, or a word of scope,
  marks; `Olney Taxiarch, Birch LLC` does not. **k2**: paint and tile at a
  cent: $0.01 against ~$248.40 and ~$434.00, said under his row. **k3**: $600.00
  is under half of 1,234.46 and $2,500.00 over twice it, said in `bids` and
  `show`; `1.100` stops. **k4**: `show` names all of seven things.
- **h1.** A Division 16 line added: the honest sheets stand. **h2.** The paint
  and wall 1 measured after: the same sheet, 1,332.30 - 1,234.46 = +$97.84,
  like for like. How sure a row is, and what is to verify on it, are the
  program's words and not his scope (contract 482E, as ruled); before it each of
  wall 1's three rows was said to differ, `How sure: their sheet Assumed, the job
  Known`, as a row is as sure as the worse of its quantity and its thing (call
  469 point 1). **a1q** is measured the same way, and says the quantity alone.
  **h3.** `30
  days`, `end of January`, a date with a time; `none noted`. **h4.** A job named
  with a semicolon. **h5.** The request begins with the UTF-8 mark; Windows text
  is read. **h6.** A letterhead row `Ref:`; a cover tab. **h8.** `.70 per SF`,
  `Unit Price ($)`, `sq ft`, an Amount of $82.00 for $81.90, said: 151.20 +
  378.00 + 151.20 + 82.00 + 462.00 = $1,224.40. **h9.** A lump sum is said
  once. **h10.** An .ods says to save it as a workbook or CSV.
- **old.** A bid saved before reads as it did and says it was compared once.
- **g4, g4t, g7, g7m, g7s**: what the judge found held. Five side by side:
  Birch +97.84; Clover (0.65, 1.70, 1.15, 0.65, 32 = $1,280.05) +45.59; Elm
  three rows, $611.10 against ~$552.06; Dogwood, words in Bid by, and Fern,
  painting and tile excluded, marked.

Points that read differently since: b1's CSV carries the mark at its head; b3's
reply says one Total for the whole; n1 counts the three rows not on his sheet;
c1 and c2 say what his sheet and the job each have; c7's limit line no longer
names comments, which are read.

## A real sub's sheet is read, or he is told what to write (call 481, contract 440S1f)

The judge's job: wall 1 24 ft, wall 2 13 ft, 9 ft high. Division 9 is 216 SF board ($133.92), 216 SF hang and tape
($345.60), 216 SF paint ($248.40), 117 SF board ($72.54), 14 EA tile border ($434.00): $1,234.46. His honest unit
prices 0.70, 1.75, 1.20, 0.70, 33 come to 151.20 + 378.00 + 259.20 + 81.90 + 462.00 = $1,332.30, $97.84 over.

- r1: a tab "Exclusions" with EXCLUSIONS, Painting and primer, Tile border, Permit fees: every row is named, and the
  bid of one Total $1,100 is not like for like and says they are left out.
- r2: "Lee Dogwood, no paint", "... - w/o paint", "..., less tile", "Lee, board not ours": each marked. "Dana Birch
  LLC", "Birch Drywall Co, Inc", "Dana Birch & Sons": each whole ($890.00, $344.46 under).
- r3: paint at Unit SY, $9.00: 216 SF is 24 SY, $9.00 a SY is $1.00 a SF, the row is $216.00 and the bid
  1,332.30 - 259.20 + 216.00 = $1,289.10. At $10.80 a SY: $1.20 a SF, $1,332.30. SQ $100 on board: $1.00 a SF,
  $216.00. LF on the paint row: not priced and said: 1,332.30 - 259.20 = $1,073.10. LF with an Amount of 250:
  his Amount stands, 1,073.10 + 250 = $1,323.10.
- r4: the request filled, its tab copied to "Revised" at 0.50 1.50 1.00 0.50 30: 108.00 + 324.00 + 216.00 + 58.50 +
  420.00 = $1,126.50. Brought in with no tab named: $1,332.30, not like for like, "Revised" and $1,126.50 and
  `--tab` said. With `--tab Revised`: $1,126.50, like for like. With `--tab Scope`: $1,332.30, like for like.
- r5: each form. "w/ above" under Unit price, Quantity, Amount, "incl w/ above", "w/ hang": the board row no charge.
  "by GC", "by others", "NIC", "N/A": the tile border left out, 1,332.30 - 462.00 = $870.30. "1.20 SF", "$1.20 SF",
  "1.20 sq. ft.", "1.20 psf", "@ 1.20" on paint and "33 each", "33 ea." on the border: $1,332.30, whole. "Total,
  1100, plus tax" and "labor only": $1,100.00, marked, the words said.
- r6: a row "Alternate 1: delete tile border, deduct", -434: outside his bid, $1,332.30, listed. A row "Discount",
  -50: in his total, 1,332.30 - 50 = $1,282.30, named.
- r7: "Total Price", "Grand Total", "Bid Total" with 1100: $1,100.00. "Qty" for Quantity: $1,332.30 whole. Our CSV
  as a Macintosh saves it (lines end with CR, Mac Roman letters): $1,332.30 whole.

Words that move, old to new: another tab was "tab X: first words (and N more rows)" and is a line a row (point 1);
rows of a tab named for exclusions were "not read" and are "excludes:" (point 1).

## The follow-up: what a sheet shows, and what a name may carry (contract 440S1g)

Same job; honest unit prices come to $1,332.30, $97.84 over $1,234.46. One Total of $890.00 is $344.46 under.

- s1: beside the name, only a word of leaving out or limiting, or a number, marks: no, not, w/o, without, less,
  excl, except, only, labor, material, NIC, by others, plus, add, deduct (and tax, by GC, by owner, call 468).
  "Dana Birch, Birch Finishes" is said and stays whole.
- s2: "LS 400", "400 LS", "400/LS" as the tile's Unit price are his Amount for the row:
  1,332.30 - 462.00 + 400.00 = $1,270.30, $35.84 over. With an Amount of 462 beside it: keep one.
- s3: "Our price", "Lump Sum Bid" with 1100: $1,100.00.
- s4: Total 1000 and Grand Total 1,200: taken at $1,000.00, both said.
- s5: the CSV as a Macintosh's letters with our line ends: $1,332.30 whole, said. A Windows file with a long dash
  closed up against its words stays Windows text.
- s6: the Unit price column hidden: $1,332.30, said and marked.
- s7: the tile's price in white text: not counted, 1,332.30 - 462.00 = $870.30. White on a dark fill: whole.
- s8: a price partly struck through is refused; words partly struck through are said and mark.

Moved by s1 (ruled 2026-12-25): "Dana Lee Ann May Oak Elm" (six words, nothing left out) was marked; now whole, and said.

## The sixth judgment's nine (call 499, contract 499B)

Same job; honest unit prices come to 151.20 + 378.00 + 259.20 + 81.90 + 462.00 = $1,332.30, $97.84 over $1,234.46.

- t1, "w/ above" is in the row above only where that row is priced. On the first row: Not priced, his words said,
  1,332.30 - 151.20 = $1,181.10. On wall 2's board under a paint row NIC: 1,332.30 - 259.20 - 81.90 = $991.20, 2 Not
  priced. On all five: no figure, 5 Not priced. A second "w/ above" under one that is in a priced row is in that row too.
- t2, a sum of his own rows is his arithmetic: "Subtotal" under Unit price, in Scope, or no word at all, with 1,332.30;
  a sum after each wall, 151.20 + 378.00 + 259.20 = $788.40 and 81.90 + 462.00 = $543.90; the same in a workbook
  worked out by LibreOffice. All stand whole, +$97.84. "Subtotal" 1,300: +$97.84 still, both figures said once.
- t3, the sample's Division 7: `south wall`, Lap siding, is 250.239 SF on the first floor and 321.2 SF on the second.
  The second-floor row taken out: "south wall, second floor: Lap siding" is Not priced. No name comes twice without its level said (two west windows on one floor share theirs; the level cannot part those).
- t4, only the paint priced, by LS 260 or RL 120: taken with no figure, "priced per another unit". Unit price headed
  Price, Rate or Unit cost: read, $1,332.30, and said. Headed Birch: stopped, and the heading is named. Amount headed
  Total, Extended or Price with 200 for 151.20: 200 + 378 + 259.20 + 81.90 + 462 = $1,381.10, both figures said, marked.
- t5, 10.80 a SY is 10.80 / 9 = $1.20 a SF; 1,337.77 a SQ is 1,337.77 / 100 = $13.3777 a SF.
- t6, `1200/SQ`, `$1,200/sq`, `1200 per square`, `1200 a square` print the list the Unit SQ and 1200 print; `10.80/SY`
  and `10.80 SY` the one SY and 10.80 print. `1.20 USD` and `US$1.20`: $1,332.30. `(1.20)`: 216 x 1.20 = $259.20 off,
  and the row not priced: 1,332.30 - 259.20 - 259.20 = $813.90. "see note", "TBD", "furnished by owner", "OFCI", "by
  others", "excl", "excluded": 1,332.30 - 259.20 = $1,073.10, the row Not priced, his words said.
- t7, beside the name only a company's ending goes by. "paint omitted", "we skip paint", "paint by painter", "walls but
  never ceilings" mark; Inc., LLC, Co., Corp, Ltd., and Sons do not: 890.00 - 1,234.46 = -$344.46.
- t8, "Total Bid Price", "Total (materials and labor)", "Quote", "Our bid", "Contract price" with 1100: 1,100.00 -
  1,234.46 = -$134.46. A Unit emptied: said as no unit. A Total of 1332: said once. `216 SF` for a quantity: 216. Five
  rows at a cent: five lines. Curled quotes in a Ref: whole. No rows above the headings: Division 9 by its rows.
- t9, `award --beside` and `decline`, with how sure and where from; `bids` and `show` say it, and no figure of the estimate
  moves: one line at its head says the award is not in the price. An award without `--beside` is in the price since call 538 (`demos/awardcarried.md`).

Moved by call 499: b6d's word was `tbd` (stopped; now Not priced); r5a's five forms stood on the first row, which has
nothing above it (now on the paint, under a priced row); g7s stopped `(33)`, `TBD` and `33/SY` (now read, t6); s1 had
"Dana Birch, Birch Finishes" and "Dana Birch, estimator" whole and said (now marked, call 481 point 2 as written).

## The request itself (contract 501F)

The sample (`sixteen --assembled`), and the sixth judgment's walls with a line that has "½" and "×" in it.

- u1, a fixture is priced on one request. Cold water runs to the water heater, two lavatories, two closets, two tubs and the
  kitchen sink: 8. Hot runs to 6 of them, Sanitary to 7. The three requests had 40, 32 and 36 rows; they have 40, 32 - 6 = 26 and
  36 - 7 = 29, and name the 6 and the 7 under "Priced on the request for Cold water, not here:". Every row at $10.00: $400.00,
  $260.00 and $290.00, like for like, the kitchen sink's $10.00 in one of them.
- u2, no Note has a clash's sentence, "still to verify", "Measure" or "its quantity:". A row on a thing in the list to verify
  says "verify on site"; a receptacle or a switch how high it is ("bottom 18 in AFF"). The count under the rows is as it was.
- u3, wall 1's concrete 3.9506 CY is 3.95; underlayment on one slope 0.4981 roll is 1 roll. Whole: what is counted, and a roll, a
  sheet, a box, a gallon, rounded up once for the row by the yard's own rule. To two places: feet, square feet, yards of concrete.
  Every row is within 0.005 of its line, or under one whole unit over it.
- u4, a Ref is `No. 4: Backer board 1/2 in x 3 ft`: it opens with a word, has no quotes and no letter a spreadsheet lacks. In
  small letters, spaced, and as a request had it before (`4 "Gypsum board"`), with those quotes curled, doubled or gone:
  216 + 216 + 117 = $549.00 at $1.00 a foot, each time.
- u5, the hip roof's 13 lines: its four slopes south, east, north and west, four eaves, four hips by their corner, and the
  ridge. 6:12 pitch, over second floor.
- u6, "There is no Corner bead on wall 1, so it has no row to price."
- u7, saved by a Macintosh, "Backer board ? in ? 3 ft": 216 x 2.00 = 432.00, and 0.70 x (216 + 117) = 151.20 + 81.90:
  $665.10 whole, and "changed in transit" said. The same with the Ref as it was before.

Moved by contract 501F: every quantity past two places (b1's 3.9506 CY is 3.95); b1's second row, which explains the Ref; b1r's,
the tabs' and t8's reading of a Ref by its quotes, now by "No. ". b11's 202 rows are matched to the estimate's lines by line and unit, by quantity
to two places (452.8038 SF is 452.8), and by place but for the four slopes, which the estimate calls plane 1 to plane 4.
