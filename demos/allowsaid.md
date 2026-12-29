# allowsaid: an allowance never puts a wrong figure in a price unsaid (call 480)

Written before it was built. Every job, name and price is made up.

    demos/allowsaid.sh

## By hand

**The walls.** 9 ft high: wall 1, 20 ft, 180 SF; wall 2, 10 ft, 90 SF. Wall 1 at $24.00/SF is
$4,320.00. Wall 2 with Cladding at $6.00 is $540.00. Together $4,860.00. Overhead 10 and profit
10 make the price 1.21 times the cost: $540.00 is $653.40.

**The box.** Walls 6 in thick, 36 ft by 24 ft on their center lines. The floor by its corners on
those lines: 864 SF. The room inside them, Den: 35.5 x 23.5 = 834.25 SF.
Oak at $9.00: 864 x 9 = $7,776.00 on the floor, 834.25 x 9 = $7,508.25 on Den, $15,284.25 both.
The floor's allowance at $12.00: $10,368.00. Den's at $30.00: $25,027.50.

**The roof.** 40 ft by 24 ft at 6:12, slope factor 1.118034, 1,073.3126 SF, 10.73 SQ. Two long
planes of 336 SF on plan, 375.6594 on the slope: $3,756.59 each at $10.00. Two end planes of
144 and 160.9969: $1,609.97 each. The four: $10,733.12. With edge 3 (a long side) a gable the
end planes run on to it. On plan each end plane is 280 SF and the plane of edge 1 the rest, 400, 960 in all; on
the slope 313.0495, 313.0495 and 447.2136: $4,472.14 + 2 x $3,130.50 =
$10,733.14. Back to 6:12 with nothing on the new plane: $3,756.59 + 2 x $1,609.97 = $6,976.53.
A line of 10.73 at $450.00: $4,828.50, and with the planes $15,561.62.

## The points (call 480's numbers)

- **a1** Oak on the floor and on Den: counted twice, with both figures, in the reply, on the
  estimate and on the price. The floor at its allowance and Den by its line; the floor by its line
  and Den at its allowance; both at allowances: each named, and nothing taken out.
- **a2** Wall 1 at its allowance, then to demolish: the job cost is wall 2's $540.00, the reply says
  $4,320.00 is in no total, the estimate lists it as left out, the proposal has neither it nor an
  allowance. Existing to remain, the same. With a line under it and `--keep`: "kept, in no total".
  New again: $4,860.00 again.
- **a3** The same roof again: refused in a floor's words; from another corner, and the other way
  round, the same. At another eave height it is over the same 960 SF and refused for that, and taken with
  `--over` (call 542, contract 542A; before it, taken without). One moved onto another is refused.
- **a4** Hip to gable and back, $10.00 on each plane: the plane, its $3,756.59, the job cost before
  and after, and on the way back the new plane as not priced and the job cost's fall.
- **a5** The planes at $10.00 and Roofing typed 10.73 at $450.00: named, with both figures. A gutter by the
  eaves, 128 x 9.00 = $1,152.00, the same. The planes by their own lines and a gutter: not said.
- **a6** For a1 and a5: the reply that causes it, the CSV, the workbook, the PM's sheet; `proposal`,
  `export owner` and `export page --for owner` say it to the builder and not on the page.
- **a7** The floor at its allowance (with its Oak under it, in no total) and Den by its line:
  $10,368.00 + $7,508.25 = $17,876.25. The workbook out, back and compared: the same total and no
  difference. The CSV the same. In the workbook the allowance is
  864 x 12.00; at 13.00 it is $11,232.00 and the job cost $18,740.25.
- **a8** Wall 1 with Siding of a material at $6.00, Yard A $5.00, Yard B $5.50, under its allowance:
  $1,080.00, $900.00 and $990.00 under "not in the price", on the estimate and in the workbook.
- **a9** `show` says which carries wall 1, both ways; `price`'s allowances are the estimate's, and
  what is not carried is named with its dollars.
- **a10** Three pendants at an allowance of $450.00 each: 3 x 450 = $1,350.00, Assumed, under
  Allowances on the estimate and on the owner's page as pendant lights. An allowance per SF on one
  is refused.
- **a11** The smaller ones: the certainty mark; "nothing prices it now" only where nothing does; no
  "($0.00)" counted twice; an assembly changed says what came in; the only priced thing carried by
  no line is said; the refusal of a labor line advises what is taken, and what it advises works;
  a line switched off is not "no line under it".
