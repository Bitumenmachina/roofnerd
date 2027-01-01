# riding: the verify list carries the right dollars (call 462, part C)

Written before it was built, from the recipes of the judge of the verify loop
(`record/research/judgment-loop-1225.md`, findings 1, 5, 11, 12 and 13). Every job is
drawn from an empty one at the command line; every name and price is made up.

    demos/riding.sh

## r1. An allowance rides on what its quantity rests on (finding 1)

* **The wall.** One wall, all Known, 20 ft long, from a ground level (0 ft, 9 ft high,
  Assumed) to an upper one (9 ft, Assumed). Its allowance is $24.00/SF:
  20 x 9 = 180 SF, 180 x 24 = $4,320.00. It rides on the ground level and on the upper
  level, one line, counted once: the ground level's row gives it and the upper level's says "with ground" (call 490 point 5). Measured 10 ft: 20 x 10 x 24 = $4,800.00.
* **The door type.** A wall 20 ft by 9 ft at an allowance of $10.00/SF with a door in it
  whose type, 3 ft by 7 ft, is Assumed: (180 - 21) x 10 = $1,590.00 rides on the type. (The door's hand is not said and moves no wall: its own row
  carries nothing, call 564. Before, the type's row read "with door 1".)
  Measured 4 ft wide: (180 - 28) x 10 = $1,520.00.
* **The roof.** A hip roof on 30 ft by 20 ft at 6:12, traced, an allowance of $2.00/SF on
  each of its four planes. The slope factor is the root of 1.25, 1.118034. Two planes of
  (30 + 10) / 2 x 10 = 200 SF on plan: 223.6068 SF, $447.21 each. Two of
  20 x 10 / 2 = 100 SF: 111.8034 SF, $223.61 each. In all $1,341.64, 4 lines, on the roof.
* **Beside lines.** House A (below), with an allowance of $20.00/SF on wall 2 and a line
  on it with no price: 10.25 x 9 x 20 = $1,845.00 (on its outside net
  area since call 543; on its center line, 10 x 9, it was $1,800.00). On the ground level: wall 1's siding
  967.50 + 1,845.00 = $2,812.50, and it is the first question of the list.

## r2. No dollars on a value that can move none (finding 11)

House A, everything drawn Assumed, prices Known. Wall 1 is 20 ft by 9 ft with a 3 ft by
7 ft door in it; wall 2 is 10 ft by 9 ft. They turn at a corner, so out of doors is the side
away from it (call 515) and a line typed on them is of the outside face (call 511), 3 in
longer each: 20.25 and 10.25 ft. (So is an allowance, since call 543.)

    wall 1   Siding, its net area   182.25 - 21 = 161.25 SF at $6.00   967.50
             Plate, its length                  20.25 LF at $2.00    40.50
    wall 2   Siding, its net area               92.25 SF at $6.00   553.50
    door 1   Casing, 2 x 7 + 3 =                17 LF at $3.00    51.00
                                                               1,612.50

The ground level's elevation and height are measured as drawn. Then:

* **upper**: only its own level height is left, and no wall stands on it: no dollars.
  Measured 10 ft in place of 8, the job cost stays $1,612.50.
* **wall 1**: its siding and its plate, 967.50 + 40.50 = $1,008.00, 2 lines. (The door's
  casing is moved by nothing asked of the wall.)
* **door 1**: on the check of its type, the siding round it and its casing:
  967.50 + 51.00 = $1,018.50. On its center and its sill, none: the center moved 4 ft
  and the sill 1 in leave the job cost at $1,612.50.
* **entry**, the door's type: width and height each move both, $1,018.50.
* On the field sheet each row has the dollars of its own value: the type's row
  $1,018.50, the center's and the sill's "no dollars".
* The door's type found as drawn: door 1 is still on the list. Its hand is not said (call 485). The door has no line in Doors and
  Windows, so every line on it rides on the hand: its casing, $51.00, 1 line. The siding round it does not (call 564: it was
  $1,018.50, 2 lines). With its hinge and swing said, no dollars are on it.

## r3. The sheets say their rows share lines (finding 12)

House A as it is after r2's two measurements. The rows of the verify sheets add to more
than the job; what rides on them, each line counted once, is the four lines, $1,612.50.
The PM's sheet, the verify sheet and the field sheet each say so, as CSV and as a
workbook. The figure is Assumed and the sentence says so.

## r4. A confirmed clash stays in front of the PM (finding 5)

A duct 12 in by 8 in, 20 ft long, its center at 8 ft Assumed, $12.00/LF: $240.00. A pipe
of 2 in crossing it, 12 ft long, at 8 ft, Known, $5.00/LF: $60.00. They are in each
other, to verify, and 240.00 + 60.00 = $300.00 rides on it (~ since contract 482E, while the duct is Assumed). The duct's height is measured
8 ft: the clash is a finding. Nothing is left to verify, and $300.00 sits on 1 finding:
`vif`, the PM's sheet and the verify sheet each say it, with the two things' names.

A second duct like the first is then drawn on the upper level, Assumed and clear of all:
$240.00 rides on the one question, $300.00 sits on the finding, and neither is in the other.

## r5. A Known value shows who measured it, how and when (finding 13)

House A. The ground's level height measured 8 ft 10 in by "JM with the laser" on
2026-12-20; the upper level's floor follows it. Saved and opened, `show` of the ground
level has the name, the laser and the day on that value. Measured with no `--on`, the day
is the day it was done. A day that is no day is refused. A job saved before days were
kept (the key taken out of the file) still says who, and says no day was kept where the
source says it was found on site. Measured again by another man on another day, his name
and his day are said and the first day is not.
