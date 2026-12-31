# A line changed on the sheet (call 543, contract 543L)

Worked by hand. Every name, quantity and price is made up. The house is the
sample priced from its assemblies (`buildos sixteen a.json --assembled`); its
south wall is `wall-0010`. The second job is a shed drawn from empty.

## l1. A line taken off is that line and no other

The south wall's studs are 57 EA at $6.85: $390.45, made of 51.8 and 10 % waste
bought whole. Its plates are $122.40, its headers $108.63, its sills $8.60:
$239.63 together, which with the studs is $630.08, what the job cost fell before.

- `remove-line` says **57 EA, $390.45**, and the job cost falls **$390.45**.
- Plates, headers and sills are as they were.
- Each other line of the wall, taken off alone: the job cost falls by that
  line's own amount and by nothing else, and every other line of the estimate
  is as it was.
- The line put back as it was (made of the same material, the same waste and
  "ordered at"): the job cost is to the cent what it was.

## l2. A wall's allowance and its lines, on one area

A shed 20 ft by 10 ft to the outside, walls 6 in thick and 8 ft high. The short
wall is 10 ft on its outside face and 9 ft 6 in on its center line: 80 SF, and
76 SF.

- An allowance of $50 a SF is **80 x 50 = $4,000.00**, not $3,800.00.
- One line on it of $400.00 is **400 / 80 = $5.00** a SF. Both rates say "of its
  outside net area".
- The owner's page has 80 SF for it.
- A porch 12 ft by 8 ft, 96 SF, on an allowance of $30: $2,880.00. The two are
  $6,880.00, and `estimate` has a row for each by name with its area and rate.

## l3. Hours

"Hang the siding" on the south wall is 227.5 SF at 30 SF an hour: 7.5833 hr, at
the crew's $54.00.

- `quantity 24` is refused in one line: "24 SF of work, or 24 hr".
- `quantity "24 hr"` is **24 x 54 = $1,296.00**. The reply says the 7.5833 hr
  and the 30 SF/hr it was, and that the production rate no longer works them.
- `quantity "24 SF"` is 24 / 30 = 0.8 hr, **$43.20**.

## l4. A formula the program changes

The south wall is 335 SF at its outside face. `net_area` typed on it, by `set`
and by `line`: "net_area on an outside wall is its outside face:
outside_net_area, 335 SF". `outside_net_area` typed is not remarked on.

## l5. A price typed on a line

A pipe's line of 10 LF at $9.50 is $95.00 on the shed, with no overhead or
profit: with the allowances above, $6,975.00 (the panels are under theirs).

- `unit_cost "9,500"` is 1,000 times $9.50: held, the job as it was, and the
  way to take it is said.
- `unit_cost "9.75"`: 10 x 0.25 = $2.50 more, $6,975.00 to **$6,977.50**.
- `"9,500" --take-far` is taken: 10 x 9,500 = 95,000, and 6,880: $101,880.00.

## l6. Refusals that say what to do

- `cost-type ... subcontract` on a labor line with a production rate: take it off
  and put it on as his. The two commands it gives are run as printed, and taken.
- `labor off` on a material line: `remove-line`, as printed.
- `$100/LF` as the short wall's allowance: 10 ft is $1,000.00, on 80 SF $12.50.
- A price list whose rows say no size: the column headed Size.

## l7. The workbook

The formulas that changed: each line's Amount and each allowance's (empty where
its quantity or its price is), the recap's Hours (a formula now), and a new last
column of the recap, "Lines with no price".

The south wall's plates are $122.40. With their price emptied on the sheet and
the workbook worked again (by LibreOffice, and by `tools/workbook.py`'s reader):
their Amount is empty, Material falls by $122.40, and the recap has 1 beside
Material and beside Job cost, where it had 0. With "Hang the siding" set to
8.5833 hr, Labor's hours are 1 more.

## l8. The samples

`sixteen` and `sixteen --assembled` save the bytes they did (sha256 begins
3c22b2aa849db36e and bcaef06fc879dcbf); their job costs are $394,705.37 and
$355,347.19.
