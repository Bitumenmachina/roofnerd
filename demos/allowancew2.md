# allowancew2: an allowance in the window (call 480, contract 464M)

Written before it was built. Two made-up jobs; every name and price is made up.

    tools/window-run.sh allowancew2

## By hand

**The house.** Wall 1 stands by itself, 20 ft by 9 ft, 180 SF: at $24.00/SF its allowance is
$4,320.00. Its lines: Siding 180 x 6.00 = $1,080.00, Wrap 180 x 0.50 = $90.00, Hang with no
price. Four walls 6 in thick, 36 ft by 24 ft on their center lines, with floor 1 on those lines,
864 SF, and Den inside them, 35.5 x 23.5 = 834.25 SF. Oak on floor 1 at $9.00: $7,776.00. Oak on
Den, no price. South of the house a water closet, a pendant light, a range and a base cabinet.

    as opened          7,776.00 + 4,320.00                         12,096.00
    each at 450        + 450.00, four times    12,546  12,996  13,446  13,896.00
    Hang at 1.50       180 x 1.50 = 270.00, under the allowance    13,896.00
    carry lines        1,440.00 for 4,320.00: 2,880.00 under       11,016.00
    carry allowance                                                13,896.00
    to demolish        4,320.00 is in no total                      9,576.00
    Oak on Den, 9.00   834.25 x 9.00 = 7,508.25                    17,084.25

**The roof.** 40 ft by 24 ft at 6:12, each plane at $10.00/SF. The plane on a 40 ft eave is 336 SF
on plan x 1.118034 = 375.6594 SF, $3,756.59; the one on a 24 ft eave 144 x 1.118034 = 160.9969,
$1,609.97. The four: $10,733.12. The south side made a gable: 447.2136 + 2 x 313.0495 SF,
$4,472.14 + 2 x $3,130.50 = $10,733.14.

## The points (the contract's numbers)

- **w1** Each of the four things picked and given B, 450: the field reads "Dollars each, like 450",
  the job cost moves by $450.00 each time, and the thing's panel reads Allowance, $450.00, each.
  The control on the panel is "Allowance, $/EA"; a wall's is still "Allowance, $/SF".
- **w2** Wall 1's panel says which carries it, in the estimate's sentence, with what each comes to and the
  difference, and has one control, "Carry lines". Pressed with Hang not priced it is refused, naming Hang,
  and nothing moves. Hang priced and pressed: $2,880.00 less, in the words of `set <wall 1> carry lines`.
  The control is then "Carry allowance", and pressed it puts back the $2,880.00 in the command line's words.
- **w3** Wall 1 marked To demolish, its lines kept: $4,320.00 less, and the panel says why. The price's
  sheet, its list of what is not priced and the whole estimate alike, lists the allowance as left out in the
  estimate's own two lines.
- **w4** The plane on the south side made a gable: the message names plane 1's allowance, $3,756.59, and
  the job cost before and after. One Undo puts back $10,733.12.
- **w5** Oak on Den priced: the message says "counted twice" with the estimate's sentence, and so do the
  list of what is not priced and the whole estimate.
  Beside the price, "1 counted twice" (contract 495N, point 2). In the whole estimate the heading over wall 1's three lines, which
  are in no total, has what they come to in brackets, as each of them has: 180 SF x 6.00 + 180 x 0.50 + 180 x 1.50 =
  1,080.00 + 90.00 + 270.00 = ($1,440.00), "3 lines under an allowance, in no total" (point 6; it read "Unknown").
