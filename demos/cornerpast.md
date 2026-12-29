# cornerpast: corners where a wall runs on past one (contract 542C, call 542)

Command line, on made-up jobs. Written with its figures before the program was built to it.

    demos/cornerpast.sh

## 1. Four walls, the south one 4 ft past its corner

Walls 6 in thick and 9 ft high, each drawn by itself: `0,0 44,0`, `40,0 40,28`, `40,28 0,28`, `0,28 0,0`. "Corner boards" on each at
$5.00/LF. A board stands on each wall's face at each outside corner, 9 LF. At 40,0 the south wall's outside face runs straight on and
the east wall stops at its back: no outside corner. The south wall's end at 44,0 is an end, not a corner of the house.

| Wall | Its outside corners | Boards | At $5.00 | Before |
|---|---|---|---|---|
| 1, south | southwest | 9 LF | $45.00 | Unknown |
| 2, east | northeast | 9 LF | $45.00 | Unknown |
| 3, north | northeast, northwest | 18 LF | $90.00 | Unknown |
| 4, west | northwest, southwest | 18 LF | $90.00 | Unknown |
| | six boards | 54 LF | **$270.00** | $0.00 |

- **p1** Those four, none Unknown, and the six boards drawn: 54 LF of 54.
- **p2** The same with the 4 ft a wall of its own (`0,0 40,0` and `40,0 44,0`), as contract 538E has it.
- **p3** Drawn closed and plain, 40 by 28: two corners a wall, 4 x 18 = 72 LF, **$360.00**.

## 2. The sample house, its south wall made 44 ft in the BIM file and taken

`sixteen`, the first floor's walls 10 ft high with 3 ft of stone: a board is 7 LF, 14 LF a wall at $6.25/LF.

- **s1** North and west 14 LF, south and east 7 LF: 42 LF, $262.50. (Before, all 56 LF were out of the price.)
- **s2** The reply names the two walls at that corner and no other: "south wall: 1 outside corner, was 2: it runs on 4 ft past east
  wall" and "east wall: 1 outside corner, was 2: it ends on south wall's side, 4 ft from its east end". No corner board is left out of
  the job cost, and nothing is said to end free.
- **s3** The job cost. A foot of the south wall outside is 10 SF at 4.20 + 2.10 + 1.60 (framing, sheathing, batts), $79.00; 7 SF of
  siding at $9.50, $66.50; 1 LF of veneer at $95.00: $240.50.

  | | |
  |---|---|
  | it was | $394,705.37 |
  | south wall outside: 40.5 ft to 44.25 ft (its corner at the southwest, its own end at 44), 3.75 x $240.50 | + $901.88 |
  | east wall outside, 0.5 ft less at the corner it stops at (demos/cornersstand.md) | - $120.25 |
  | boards, 14 LF at $6.25 | - $87.50 |

## 3. A wall that ends in the open

`0,0 44,0`, `40,0 40,28` and `40,28 10,28`: no west wall, and the north wall stops at 10,28.

- **f1** Which way the northeast corner points is not known. The north wall's line says "outside corners not known (wall 3 ends free)"
  and "type the LF as the line's quantity".
- **f2** The east wall's says "wall 2 ends on wall 1's side, 4 ft from its east end; wall 3 ends free". It is never said to end free.
- **f3** 9 LF typed on the east wall's line at $5.00 is $45.00.
