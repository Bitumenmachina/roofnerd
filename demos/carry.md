# carry: an allowance is carried in the price by choice (call 462, part A)

Written before it was built. Made-up walls and rooms drawn from an empty job at the
command line; every name and price is made up.

    demos/carry.sh

A thing with an allowance is in the price at its allowance until the estimator says its
lines carry it (`set <thing> carry lines`). The program never changes which. Each reply
that adds, prices, switches or removes a line under it says what is carried, what the
lines come to so far, how many are still to price, and the difference.

## By hand

Overhead 10 % and profit 10 %: a price is the job cost x 1.21.
Wall 1 is 20 ft by 9 ft, 180 SF; its allowance is $24.00/SF: 180 x 24 = $4,320.00.

    wall 1   Siding   180 SF at $6.00   1,080.00
             Wrap     180 SF at $0.50      90.00    1,170.00
             Hang     180 SF at $1.50     270.00    1,440.00   (labor)

## The points

- **c1** (F5; the difference by hand) the job cost is $4,320.00 at every step:
  Siding added, no price: 1 line to price, none priced so far. Priced: $1,080.00,
  3,240.00 under. Wrap added: 1 to price, $1,080.00 so far. Priced: 1,170.00, 3,150.00
  under. Hang added and priced: 1,440.00, 2,880.00 under. Labor off: 1,170.00. On:
  1,440.00. Wrap removed: 1,350.00, 2,970.00 under, and the $90.00 it came to was in no
  total. Every line removed: the allowance stands with no line under it.
- **c2** Wrap back: carried by its lines the job cost is $1,440.00, the price 1,440.00 x
  1.21 = $1,742.40; the reply says 4,320.00 was and 1,440.00 is, and the estimate says
  $2,880.00 under its allowance of $4,320.00. A line added with no price: still
  $1,440.00, marked Assumed (~) as any total that leaves a line out is, and 1 line to
  price is said. Back to the allowance: $4,320.00. To its lines
  again is refused, naming the line with no figure, and the job is as it was.
- **c3** (F1) wall 1 at its allowance, wall 2 (10 ft by 9 ft, 90 SF) with Siding at
  $6.00, 540.00: 4,860.00, price $5,880.60. Stucco on wall 1, 180 x 11 = $1,980.00, with
  no cost type: still 4,860.00 and $5,880.60 (it was 540.00 and $653.40). Its lines
  cannot carry it: Stucco has no cost type. Given one, they do: 540.00 + 1,980.00 =
  $2,520.00, price $3,049.20.
- **c4** (F2) Siding, Wrap and Hang above, 1,440.00, and a line, New, with no price.
  The allowance marked unknown: the reply says how to take it off. Set to 0: the same.
  Taken off: the job cost is ~$1,440.00 with New named as left out, and the reply says
  what it was and is. Taken off a thing that has none: refused.
- **c5** (F14) Siding on wall 1 at $6.00, $1,080.00; then the allowance: it carries, the
  job cost is $4,320.00, and the reply says so.
- **c6** a job saved before this (`crates/world/tests/data/allowance-before-462.json`,
  written by the program as it was): wall 1 of 180 SF at $24.00 with three lines all
  priced, 1,440.00; wall 2 of 90 SF at $20.00, 1,800.00, with one of three priced. It
  was $3,240.00 and reads $3,240.00, price $3,920.40. The first change to it says once
  that wall 1 is carried by its lines, as it was priced; the second does not.
- **c7** (F4) a room called Écurie, 30 ft by 20 ft to the middle of 6 in walls: 29.5 x
  19.5 = 575.25 SF. At $50.00: $28,762.50. Tile at $9.00: $5,177.25. No reply on the way
  crashes, by its price typed or by a price list; carried by its lines the job cost is
  $5,177.25.
- **c8** (F7) wall 1 at its allowance, 4,320.00, with Siding at $3.00, 540.00, under it;
  wall 2 with Paint at $3.00, 270.00. The job cost is $4,590.00. The CSV says of each
  row whether it is in the price; brought back as a prior estimate it adds to $4,590.00
  (it was $5,130.00) and says 1 line was not in its price. Siding switched off (labor):
  the same.
- **c9** (F8) wall 1 at its allowance alone, removed: $4,320.00 is out. Two walls 20 ft
  by 9 ft, each with a 3 ft by 7 ft door: 180 - 21 = 159 SF x 24 = 3,816.00, and a
  lockset on the door at $85.00: 3,901.00 each, $7,802.00. The first removed: $3,901.00
  is out, and the job cost is $3,901.00.
- **c10** (loop 2) three walls. Wall 1 with Siding, Wrap and Hang, carried by its lines,
  has no allowance: 1,440.00. Wall 2, 90 SF at $20.00, 1,800.00, with a Paint line for a
  subcontractor in division 9, no price. The job cost is $3,240.00: 3 lines and 1
  allowance. On the PM's sheet the cost types and an Allowances row add to it, his lines
  have a row for the allowance and their amounts add to it, and Subcontract and 9
  Finishes say 1 line is under an allowance.

Added for contract 464M2 (calls 462, 480 and 481), written before it was built: a kind at once, and the
differences in one line.

- **c11** four walls. Wall 1 (180 SF) at $24.00, 4,320.00, with Siding, Wrap and
  Hang, 1,440.00. Wall 2 (10 ft by 9 ft, 90 SF) at $20.00, 1,800.00, with Siding at $6.00,
  540.00. Wall 3 (5 ft by 9 ft, 45 SF) at $30.00, 1,350.00, with no line. Wall 4 (45 SF) with
  Paint at $2.00, 90.00, and no allowance. The job cost is 4,320 + 1,800 + 1,350 + 90 =
  $7,560.00. `walls carry lines`: 1,440 + 540 + 1,350 + 90 = $3,420.00. Walls 1 and 2 are each
  said in the words the one-thing verb says; 2 left as they were: wall 3 has no line that is on, 1 with no
  allowance. The saved job is, byte for byte, the one wall 1 and wall 2 carried one at a time
  give. Again: no wall changed, 2 already so. `walls carry allowance`: $7,560.00 again, and the
  job as it was before, byte for byte; wall 3 was already so. With a line on wall 2 not priced:
  refused, naming wall 2 and the line, wall 1 not changed either. Floors where there are none,
  and doors, which take no allowance: refused.
- **c12** the same walls carried by their lines, in one line under the two: allowances 4,320.00
  + 1,800.00 = $6,120.00, lines 1,440.00 + 540.00 = $1,980.00, $4,140.00 under. Wall 3 stands at
  its allowance and is in neither. A line added to wall 2 with no price: wall 2 is not counted,
  and is named with why: $4,320.00, $1,440.00, $2,880.00 under. Priced at $1.00, 90.00: lines 2,070.00,
  4,050.00 under. The allowances at $1.00: 180.00 + 90.00 = $270.00, 1,800.00 over. The same line
  is on the estimate, on the estimate by item, in the workbook and on the PM's sheet.
- **c13** (contract 499O) two walls refused at once: the sentence once, then a line a wall with what its lines have not:
  `wall 1: "Trim" has no price`, `wall 2: "Trim" has no price`. The trouble is a price, so it is a price that is said.
  `walls allowance 24` says an allowance is put on one wall at a time, with the words that put it on wall 1; `walls carry`
  with nothing after it says what is missing, in one line. The job is not changed by any of the three.
- **c14** (contract 499O) two rooms, Den and Study, each 19.5 x 9.5 = 185.25 SF at $10.00: $1,852.50 each, $3,705.00. A wall
  round Den is to come down: Den has no floor area and its allowance no figure. The recap says 1 thing priced by an
  allowance, $1,852.50, and leaves out 1 allowance by its room's name: "no walls close round it, so it has no floor area".
  Overhead 10 % 185.25, profit 10 % of 2,037.75, 203.78 (203.775): price $2,241.53; each is written ~, as a total that leaves something out is. The estimate, the workbook and the PM's
  sheet count one, and none of them says `room-` or `floor_area` of it.
