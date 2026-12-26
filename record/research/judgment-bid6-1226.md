# A bid comes back, judged the sixth time (cloud judge, 2026-12-26)

Built from 11250c6 (`cargo build -p buildos`; `--offline` failed for a missing crate, so without it). Command line
only, invented job and names. Seats: a plumber, an electrician, a roofer, and the estimator who gets the bid back.

## Setup

    B=target/debug/buildos; A=(--status Assumed --source made-up); J=small.json
    $B new $J "Two made-up walls (not a real job)"
    $B level $J Main --elevation "0 ft" --height "9 ft" "${A[@]}"
    $B type $J wall Six --thickness "6 in" "${A[@]}"
    $B wall $J level-0002 type-0003 --points "0,0 24,0" --height "9 ft" "${A[@]}"
    $B wall $J level-0002 type-0003 --points "0,30 13,30" --height "9 ft" "${A[@]}"
    # for each line: line <wall> <words> <quantity> --division N; set <wall> order <rate> --line <words> (labor);
    #                set <wall> unit_cost <price> --line <words>; cost-type <wall> <kind> --line <words>
    # wall-0004, Division 9: "Gypsum board" net_area $0.62/SF material; "Hang and tape" net_area $64/hr, 40 SF/hr, labor;
    #   "Paint, two coats" net_area $1.15/SF subcontract.  wall-0005: "Gypsum board" as above; "Tile border" 14 $31/EA sub.
    # wall-0004, Division 16: "Receptacles, set" 5 $92/EA sub.
    $B export subcontractor $J r9.csv --division 9      # and r9.xlsx.  Estimate ~$1,234.46, 5 lines
    # every import: cp small.json w.json; $B import bid w.json <sheet> --from Birch; $B bids w.json

"honest" below is r9.csv with Unit price 0.70, 1.75, 1.20, 0.70, 33 down the five rows and Bid by "Dana Birch":
151.20 + 378.00 + 259.20 + 81.90 + 462.00 = $1,332.30. Row 1 = wall 1 board ... row 5 = wall 2 tile border.
Sample house: `$B sixteen s.json --assembled`, then `export subcontractor s.json d7.csv --division 7` (15, 16 too).

## Part 1. The fifth judgment's eleven, tried again

| # | now | what was run; what was printed |
|---|---|---|
| 1 other tab cut to one row | **mended** | lump $1,100 as xlsx + tab "Exclusions" of 5 rows: `excludes: tab Exclusions: Painting and primer; ... Permit fees; ... Division 6`, not like for like |
| 2 "no paint" beside Bid by | **mended for the four**, other words still through (finding 7) | `Lee Dogwood, no paint` / `w/o paint` / `less tile` / `board not ours`: `Bid by holds more than a name: ...` |
| 3 unit changed | **mended** | paint `SY` 10.80: `$1,332.30`, `his $10.80 per SY is $1.2000000000000002 per SF` (finding 5). `LF`: not priced, `$1,073.10`. A changed unit with his Amount still says "quantity" (finding 12) |
| 4 "Revised" tab | **mended** | `tab Revised has prices too, $1,126.50: tab Scope was read; pick one with --tab "Scope" or --tab "Revised"`; `--tab Revised` gives $1,126.50 |
| 5a "w/ above" | **mended**, but see finding 1 | `he wrote "w/ above": in the row above` |
| 5b "Total,1100,plus tax" | **mended** | `1 thing on his sheet not read: Total: plus tax`, $1,100.00 |
| 6 deduct among rows | **mended** | "Alternate 1 ... deduct" -434: `alternate, not in his bid`, $1,332.30; "Discount" -50: $1,282.30 |
| 7 price words | **mended** for `1.20 SF`, `psf`, `@ 1.20`, `33 each`, `by GC`, `by owner`, `included above`, `no bid`; **not** for `excl` | `"excl" is not a figure: write the number alone, or incl, or NIC` |
| 8 lump under another name | **mended** for Total Price, Grand Total, Bid Total, Total bid, Our price, Lump Sum Bid; **not** for `Total Bid Price`, `Total (materials and labor)`, `Quote`, `Our bid`, `Contract price`, or a heading `Price`/`Unit cost`/`Rate` | `nothing is filled in: ...; not read: wall 1, Gypsum board, Price: 0.70; ...` (finding 4) |
| 9 Macintosh CSV | **changed** | `ñ` and dashes read; a line name with `½` or `×` still loses its row (finding 10) |
| 10 "Qty" | **mended** | `Qty`, `Qty.`, `QTY`: $1,332.30 whole |
| 11 record the decision | **not mended** (ruled owed, 481 point 8) | `set w.json bid-0006 status Accepted ...` -> `"status" is not a field that can be set on bid-0006; an element takes pitch, height, eave_height, ...` (program words, to the estimator) |

## Part 2. Findings, worst first

### 1. "w/ above" with nothing priced above it is read as covered (wrong quantity priced; misleading). Seat: estimator.
- honest, row 1 (the first row) Unit price `w/ above`: `rows priced: 4; at no charge: 1; Not priced: 0` and
  `wall 1: Gypsum board: he wrote "w/ above": in the row above`. There is no row above.
- Row 1 `w/ above`, nothing else filled: `his bid: $0.00, 1 row at no charge`. All five `w/ above`: `$0.00, 5 rows at no charge`.
- Row 3 `NIC`, row 4 `w/ above`: row 4 is `at no charge ... in the row above`, though the row above is left out.
Right: with no priced row above, the row is Not priced and the words are said.

### 2. A subtotal under his figures stops the sheet or marks it (refusal of an honest bid). Seat: all three subs.
- r9.xlsx, Amounts as `=D*H`, then in the row above Total: `Subtotal` in the Unit price column and `=SUM(...)` in Amount
  (recalculated by LibreOffice): `row 10: : its Unit price, "Subtotal" is not a figure: write the number alone, or incl, or NIC`.
  Nothing comes in. Note the empty name, `row 10: :`.
- The bare `=SUM()` under the Amount column: `not like for like: $1,332.30 on 1 row of his own: a row with no words`.
- A row `Subtotal` / `Subtotal wall 1` in Scope with the sum in Amount: `not like for like: $1,332.30 on 1 row of his own: Subtotal`.
A sum of the rows above is not a row of his. It is the first thing anyone does in a spreadsheet.

### 3. The messages drop the Level, so two rows have one name (misleading). Seat: estimator.
d7.csv of the sample: `south wall | Lap siding` is two rows, first floor 250.239 SF and second floor 321.2 SF (the same
for 4 walls x 5 lines and the windows). Price every row 1.00, delete the second-floor row, import:

    rows priced: 81; Not priced: 1 (south wall: Lap siding)
    1 line of the job is not on his sheet: south wall: Lap siding

Delete both: `Not priced: 2 (south wall: Lap siding; south wall: Lap siding)`. `next to nothing` and `show <bid>` print
`south wall: Weather barrier` twice with different figures and no floor. The sheet carries Level (469Y); nothing
said back does.

### 4. "nothing is filled in" about a sheet that is filled in (false). Seat: sub and estimator.
a. Only the paint priced, Unit changed to `LS`, Unit price 260 (or Unit `RL`, 120):
   `nothing is filled in: no row is priced and there is no Total: write a Unit price on a row, or one figure beside Total`.
   With other rows priced the same cell is said rightly (`priced per another unit`). On the sample: a roofer pricing only
   the weather barrier with Unit `RL`, or the downspouts with `LS` 256, gets the same.
b. Every price typed under a heading he renamed (`Price`, `Rate`, `Unit cost`; or amounts under `Total`): the same
   opening words, then `not read:` each cell. The message does not say the heading is the trouble.
c. Amount renamed `Total`, with his own extended figures differing from unit x quantity (200 typed on row 1 for 151.20):
   `his bid: $1,332.30, the sum of 5 rows` and `5 things on his sheet not read: wall 1, Gypsum board, Total: 200; ...`.
   His column adds to $1,381.10. Marked, but the figure shown as "his bid" is one he did not write.
   `Extended` and `Price` as the Amount heading do the same.

### 5. A price prints with fourteen decimals (a word; untrustworthy). Seat: estimator.
Paint `SY` 10.80: `his $10.80 per SY is $1.2000000000000002 per SF`, in the reply and in `bids`. Sample, standing seam
`SQ` 1337.77: `is $13.377699999999999 per SF`.

### 6. The same per-unit price is taken in one place and refused in another (refusal). Seat: roofer.
- Unit column changed to `SQ`, price 1200: taken, `his $1,200.00 per SQ is $12.00 per SF`.
- Unit left `SF`, price `1200/SQ` or `$1,200/sq`: the **whole sheet** is stopped: `is a price per SQ, and this is priced
  per SF; a price does not carry from one unit to another`. The program carries it in the line above.
- `10.80/SY` likewise. `1200 per square`, `1200 a square`, `10.80 SY`: `is not a figure: write the number alone ...`,
  which, followed, would put $1,200 a SF on the roof.
Also stopped, whole sheet: `1.20 USD`, `US$1.20`, `(1.20)`, `see note`, `TBD`, `furnished by owner`, `OFCI`.

### 7. Words of leaving out still pass beside Bid by (a wrong comparison). Seat: estimator.
Total 890, Bid by `Lee Dogwood, paint omitted` / `we skip paint` / `paint by painter` / `walls but never ceilings`:
`Birch (bid-0006)  ~$890.00  -$344.46; Submitted`, with no mark. Call 481 point 2 ruled "anything beside the name but a
company's ending"; 440S1g narrowed it to a word list. This is what gets past the list.

### 8. The request tells a plumber and an electrician too little to price (misleading). Seats: plumber, electrician.
- d16: `Cable, pulled ... Size: Cable 0.4 in round, assumed`, and by size `Cable 0.4 in round`. An electrician prices
  12/2 or 14/2, copper, NM or MC; none of that is there. `Device, set and connected` / `receptacle, kitchen`: no amperage,
  GFCI or not. `meter`, `panel`: no amperage.
- d15: `Piping, installed`, `Pipe 3 in round`: no material (PVC, copper, PEX). `Fixture, set and connected`: no fixture.
  A trade says 3 in pipe, not "3 in round".
- `--system "Sanitary"`, `"Vent"`, `"Hot water"` carry no fixtures; all seven sit under `Cold water`. A plumber needs four
  requests and can give no one price (482 item 10 owes the split).

### 9. The request carries the builder's working notes and program names (a word). Seats: all three subs.
- Note column: `With north wall, floor, north wall: one passes through the other: a hole to cut. Where is still to
  verify.`; `With door: in the door's way: in front of it, 9 3/4 in off the wall, across 1 ft of its 2 ft 6 in width.
  Measure either one. With water service, piece 4 of 4: ...`. 482 item 6 ruled that no party reads the builder's working
  notes.
- Ref column: `4 "Gypsum board"`, `10 "Weather barrier"`. Unexplained to a sub, and if a sub tidies the quotes
  (`“Gypsum board”`): `its Ref ... is not one this program wrote`, whole sheet.
- Roofer: `Underlayment 0.4981 roll`, `Weather barrier 0.4094 roll` (four decimals of a roll, per plane and per wall);
  `plane 1`, `hip 1-2`; no pitch anywhere, and Level and Size blank on every roof row.
- A line at 0: `Not in this list: none on the job: wall 1: Corner bead`. It does not read as English.

### 10. A line name with `½` or `×`, re-saved by a Macintosh, loses its row (silent in part). Seat: sub. Simulated.
A job named `Peña cottage – 2½ story (made up)` with lines `Backer board ½ in × 3 ft` and `Gypsum board`; price 2 and
0.70; re-encode the CSV to Mac Roman (no `½` there, written `?`):

    1 row the job no longer asks for: wall-0004 "Backer board ? in ? 3 ft"
    wall 1: Backer board ? in ? 3 ft: the job no longer has this line; $432.00 of his bid is on it

The job has the line. With that as the only row: `no row of it names a line of this job: it is not this job's bid
request`. No real Excel for Mac here: what it writes for `½` is not verified.

### 11. "next to nothing" is one line of 2,000 characters and more (untidy). Seat: estimator.
d7, every row at 1.00: `next to nothing:` then 34 items run together by semicolons, in the reply, in `bids` and in `show`.

### 12. Smaller.
- Unit cell emptied: `not at the job's quantity: ... the job has 216 SF; his sheet says 216 ` (ends in a space, no unit).
  Unit `LS` with his Amount: `... his sheet says 216 LS`. The quantity is the job's; the unit differs.
- Honest rows and a Total rounded to the dollar (1332 on 1,332.30): `not like for like: his Total is $1,332.00; his rows
  come to $1,332.30` and again below as `his rows come to $0.30 more than his Total`. The allowance is call 449's (a cent
  a row); it will mark many honest bids, and it says the same thing twice.
- `Quantity` typed `216 SF`: `its Quantity, "216 SF" is not a figure`, with nothing on what to write.
- A sheet with the title rows deleted: `write the request again (export subcontractor) and send that one`; said to an
  estimator holding a priced bid, with no way to bring this one in.

## What held

Columns moved or reversed; rows sorted; a request without Level and Size (as before 469Y), by the row and by one
Total; a row deleted (said, not like for like); a row doubled (`keep one`); an added row or column (said); Level or Size
changed (said); formulas recalculated by LibreOffice (read, said); an uncached formula (stopped, says to save it); an
error cell (said); LibreOffice CSV to XLSX and back; .xls (stopped, says what to save); UTF-16, semicolons, tabs,
Windows letters (read or said); comma decimals (stopped, says why); the estimate's CSV and an unfilled request
(stopped); an empty job; a line with no price (no "over" given); a bid under another `--from` kept beside the first;
`--from` empty (stopped); the estimate's CSV byte for byte the same with a bid on the job; `check` passes.

## Not run

No real Excel or Excel for Mac. No window, `cargo test`, gates by hand, `check.sh` or `demos/bids.sh` (read only). Text
boxes, pictures, comments, hidden rows and columns, white or struck text: the fifth and earlier judgments and 440S1g
have them; not retried. The Mac encodings are simulated in Python. No helper agent.
