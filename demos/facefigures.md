# A wall's finish is measured on its face

Contract 464F, call 464 part A. `demos/facefigures.sh` checks every figure below.

## The rule, from others' pages

- Siding is figured on the outside of the house: ABTCO, "Vinyl Siding Estimating & Installation Guide", p. 3 ("A house
  is 40' x 30' x 9' ... Front is 40' x 9'") and p. 5 ("Wall surfaces: Measure the height (excluding gables). Measure the
  width.", drawn across the outside of the house), p. 9 ("Measure structure perimeter.")
  https://www.abtco.com/wp-content/uploads/2020/09/2020_ABTCO_Estimating_Install_Guide_sept21.pdf
  (ABTCO deducts no openings, as waste; this program keeps taking them off, as before.)
- Board is figured face by face, a partition on both: https://exayard.com/blog/how-much-drywall-do-i-need ("Measure both
  faces when the partition is boarded on both sides"), https://pilars.ai/trades/drywall/takeoff-guide ("Most interior
  walls have board on both sides, so multiply by 2.").

## What is a face

The outside face of a wall runs to the outside corner; an inside face runs to the inside corner, less the thickness of a
wall that comes into it. A face is out of doors or indoors by what the walls of the level enclose. A wall that encloses
nothing has out of doors the side its typed face says (call 476: typed by its outside or its inside face, laid left or
right of the points); with no face typed, its exterior side (left of the way it was drawn). Either way that is Assumed, and
the figure says which was taken (call 483 point 4). An opening comes off the face
it is in, both faces of a partition.

## By hand

**The house** (41'-3" x 23'-11" outside, walls 5 1/2 in on 40'-9 1/2" x 23'-5 1/2" center lines, 8 ft):

| figure | by hand |
|---|---|
| outside face | 2 x (41.25 + 23.9167) = 130.33 LF; x 8 = 1,042.67 SF |
| openings: ten 3x4 windows, one 118 x 56 in, two 3 ft x 6'-8" doors | 120 + 45.89 + 40 = 205.89 SF |
| outside face, net | 836.78 SF |
| inside faces | 2 x (40.3333 + 23.0) = 126.67 LF; x 8 - 205.89 = 807.44 SF |
| wall line, net (framing, insulation; unchanged) | 128.5 x 8 - 205.89 = 822.11 SF |

The starter's outside wall on it: lap siding 836.78 SF (was 822.11), sheathing 1,042.67 / 32 = 32.58 sheets (was 32.12),
weather barrier 836.78 / 900 = 0.93 roll (0.91), batts 836.78 SF (822.11 on the wall's line until call 511's first ruling: what an assembly puts on an outside wall is of its outside face), gypsum board 807.44 x 1.10 / 32 = 27.76
sheets (28.26), paint 807.44 / 200 = 4.04 gal (4.11). Since contract 452B2 the starter's siding and wrap are bought with 10 % waste
and its sheathing with 5 %: siding 836.78 x 1.10 = **920.46 SF**, sheathing 32.58 x 1.05 = **34.21 sheets**, weather barrier 0.9298 x
1.10 = **1.02 rolls** (points s1, s2, s3); a partition's paint is "Interior paint, both sides" (p2).

**A wall alone**, 20 ft, 6 in, 9 ft: each face 20 LF, 180 SF; both 360 SF.

**A corner**, 20 ft east then 10 ft south, 6 in: outside 20.25 and 10.25 LF, inside 19.75 and 9.75; 182.25 SF outside
on the first, 87.75 SF inside on the second.

**A tee**: a 4 1/2 in partition across the house at 20 ft, with a 2'-6" x 6'-8" door. Partition: 23.0 ft between inside
faces, each face; 46 LF, 368 SF; less 2 x 16.67 = 334.67 SF; none out of doors. The south and north walls each lose
4 1/2 in of inside face: the south 40.3333 - 0.375 = 39.9583 LF; all four 125.92 LF, net 801.44 SF. Outside unchanged.
Priced as the starter's partition: board 334.67 x 1.10 / 32 = 11.50 sheets (was 11.76), paint 1.67 gal (1.71).

**Which side, where nothing is enclosed** (20 ft, 6 in, a stem on the left):

| wall | outside | inside |
|---|---|---|
| drawn, no face typed: outside is the left, the stem's side | 20 LF between its own ends, whatever stands against it (19.5 before contract 488F's point 9) | 20 |
| typed by its outside face, laid to the left of the points: outside is the right | 20 LF | 19.5 |

**A gable follows the outside face** (`demos/gable.sh`): a 16 ft end wall, 6 in, under a 6-in-12 roof. On the line 40.00 SF;
the outside face runs 3 in past each end, where the roof stands 0.375 ft over the wall: 2 x 0.25 x (0.375 + 0.5) / 2 =
0.21875, 40.2188 SF. Its top points stay on the wall's line.
