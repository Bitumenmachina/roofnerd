# allowance: an allowance stands until its lines carry it (calls 452, W1, and 462)

Written before it was built. A made-up shed drawn from an empty job at the command line;
every price is made up.

    demos/allowance.sh

An allowance is the price of its thing until the estimator says its lines carry it (call
462; `demos/carry.md` has the choice itself). It was, by call 452, until every cost line of
the thing that is on had a figure, and points a5 and a8 moved with the ruling. Until then the lines are shown with what each comes to and are in no total;
the estimate names the thing, the allowance that stands, the lines still to price and
what is priced so far.

## By hand

Wall 1 is 20 ft by 9 ft: 180 SF. Its allowance is $24.00/SF: 180 x 24 = $4,320.00.
Overhead 10 % and profit 10 %: 4,320.00 + 432.00 + 475.20 = $5,227.20.
Wall 2 is 10 ft by 9 ft: 90 SF at $20.00/SF: $1,800.00.

The assembly "Siding wall" has three lines: Lap siding (material, SF), House wrap
(material, SF), Hang siding (labor, 40 SF/hr). No prices.

    wall 1   Lap siding   180 SF at $6.00           1,080.00
             House wrap   180 SF at $0.50              90.00
             Hang siding  180 / 40 = 4.5 hr at $60    270.00
                                                    1,440.00
    wall 2   Lap siding    90 SF at $6.00             540.00
             House wrap    90 SF at $0.50              45.00

## The points

- **a1** wall 1 with its allowance alone: job cost $4,320.00, price $5,227.20.
  Written out (call 456): the workbook, the CSV and the PM's budget each come to
  $4,320.00, and the CSV has one row that is an allowance.
- **a2** given the assembly, nothing priced: the job cost is still $4,320.00; 3 lines
  still to price, none priced so far; Material and Labor "none" on the recap; no
  division has a figure; nothing says the allowance is no longer carried.
- **a3** siding and wrap priced: the job cost is still $4,320.00 and the price
  $5,227.20; 1 line still to price, 1,080.00 + 90.00 = $1,170.00 priced so far; each
  line shows its own figure and says it is in no total.
- **a4** the workbook (worked out again by `tools/workbook.py`), the CSV (its Amount
  column added up) and the PM's budget each come to $4,320.00.
- **a5** the labor priced: the job cost is still $4,320.00, and the answer says every line
  is priced, 1,170.00 + 270.00 = $1,440.00, 4,320.00 - 1,440.00 = $2,880.00 under it. Its
  lines told to carry it: the job cost is $1,440.00 and the price 1,440.00 x 1.21 =
  $1,742.40, and the answer says what it was and is; `buildos price` says the detail is 4,320.00 - 1,440.00 = $2,880.00 under it
  (66.67 %).
- **a6** wall 2, its allowance and the assembly, the siding alone priced: the job cost
  is 1,440.00 + 1,800.00 = $3,240.00: Material 1,170.00, Labor 270.00, Allowances
  1,800.00. Wall 2 alone is named: 2 lines still to price, $540.00 priced so far.
- **a7** the workbook, the CSV and the PM's budget each come to $3,240.00.
- **a8** wall 2's wrap priced and its labor switched off: every line that is on has a
  figure, 540.00 + 45.00 = $585.00, $1,215.00 under its $1,800.00, and the job cost is
  still $3,240.00. Its lines told to carry it: 1,440.00 + 585.00 = $2,025.00.
- **a9** (call 456) on a copy of the job as it was at a7, with every figure Assumed, as off
  a plan: what rides on the questions for the field is the job
  cost, 1,440.00 + 1,800.00 = $3,240.00, and on wall 2 its allowance alone, $1,800.00.
  Not $3,780.00 and $2,340.00, which have the $540.00 of siding under the allowance too.
