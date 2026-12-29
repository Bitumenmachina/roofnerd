# A moved wall takes the walls that end on it (contract 542B, call 542)

`demos/teefollows.sh`, from an empty job. The house and every price are made up.

## The house

An L by its outside faces: 0,0 34,0 34,18 22,18 22,28 0,28, walls 6 in thick and 9 ft high. A partition 4 1/2 in thick runs
north and south at 14 ft (wall 7), and one east from it at 14 ft north to the east wall's outside face, 34 ft (wall 8, 20 ft).
Living is west of wall 7; Kitchen is south of wall 8, Bed 1 north of it. A slab to the outside face of the walls; a hip roof,
6 in 12, 1 ft past them. The east wall is wall 2; its inside face is at 33 ft 6 in.

Half a partition is 2 1/4 in, 0.1875 ft. Clear of the walls:

| | as drawn | the east wall 4 ft east |
| Living | 13.3125 x 27 = 359.4375 SF | the same |
| Kitchen, a rectangle | 19.3125 x 13.3125 = 257.0977 SF | 23.3125 x 13.3125 = 310.3477 SF |
| Bed 1, an L | 19.3125 x 3.3125 + 7.3125 x 10 = 137.0977 SF | 23.3125 x 3.3125 + 73.125 = 150.3477 SF |

(The contract calls each room a rectangle. In the judge's house Bed 1 goes on into the L's north leg, so it is not one.)

## The price, by hand

| | rate | as drawn | 4 ft east |
| outside walls, their outside faces, 9 ft high | $12.00/SF | 124 LF, 1,116 SF, $13,392.00 | 132 LF, 1,188 SF, $14,256.00 |
| partitions, one face | $7.00/SF | 48 LF, 432 SF, $3,024.00 | 52 LF, 468 SF, $3,276.00 |
| Living's floor | $8.00/SF | $2,875.50 | $2,875.50 |
| Kitchen's floor | $8.00/SF | $2,056.78 | $2,482.78 |
| Bed 1's floor | $8.00/SF | $1,096.78 | $1,202.78 |
| the slab | $6.00/SF | 832 SF, $4,992.00 | 904 SF, $5,424.00 |
| the roof, plan area x 1.118034 | $4.00/SF | 960 SF, 1,073.31 SF, $4,293.25 | 1,040 SF, 1,162.76 SF, $4,651.02 |
| job cost | | $31,730.31 | $34,168.08 |
| overhead 10%, then profit 8% | | $3,173.03, $2,792.27 | $3,416.81, $3,006.79 |
| **price** | | **$37,695.61** | **$40,591.68** |

The change is 864.00 + 252.00 + 426.00 + 106.00 + 432.00 + 357.77 = $2,437.77 of cost, times 1.188 = $2,896.07.

## What is done

| | done | what holds |
| b1 | the house priced | $37,695.61, nothing left out |
| b2 | the east wall 4 ft east | "wall 8 followed: 4 ft longer, 24 ft, was 20 ft"; the rooms, the lines and the price of the second column, each Known, and the reply says both prices; `check` has nothing to say |
| b3 | 4 ft west again | every figure as in the first column; the job file the same but for each value's "where from" |
| b4 | the same house by the program's own assemblies, all 65 materials priced | the price after the move is, to the cent, the price of the house drawn 4 ft longer from the start, with as many lines in it; west again, the price before |
| d1 | a door 2 ft 8 in wide in wall 8, 3 ft from its east end (17 ft from its west), the wall 4 ft east | the door 17 ft along still |
| d2 | the wall 1 ft 6 in west: its inside face is 18 ft along wall 8, the door's jamb 18 ft 4 in | refused, naming wall 8 and the door, 4 in; the job as it was byte for byte |
| d3 | the wall 2 ft west: wall 8 would be 18 ft long | refused, naming wall 8 and the door; as it was |
| t1 | a wall from 24,4 to the east wall at 34,9, the wall 4 ft east | refused: it ends on wall 2 at a slant; as it was |
| t2 | a 3 ft stub off the east wall, the wall 3 ft west | refused: it would shrink to nothing; as it was |
| f1 | a field's sheet: the west wall as drawn, the south wall 38 ft on its outside face | the east wall goes 4 ft east, wall 8 follows, 24 ft; Kitchen and Bed 1 as in the second column |
| c1 | a copy whose east wall went 4 ft east, that wall alone taken | wall 8 is 24 ft here, $40,591.68 |
| g1 | the house drawn with wall 8 to 30 ft: 33 ft 6 in less 30 ft | `check` and `takeoff`: "wall 8 stops 3 ft 6 in short of wall 2" |
| g2 | a wing wall off wall 7 to 24 ft, 9 ft 6 in from the east wall | nothing said |
| s1 | the samples | `sample`, `house` and `sixteen` save as before, and none has a wall named |
