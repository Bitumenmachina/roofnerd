# pastcorner: a wall is as long as it is, and a room that loses its size says so (contract 533B, call 533)

Command line, on made-up jobs. Written with its figures before the program was built to it.

    demos/pastcorner.sh

Walls are 6 in and 9 ft high, laid on their center lines.

## 1. A wall that runs on past its corner

A house 40 ft by 28 ft. Its south wall is drawn from the southwest corner and runs on past the southeast one. An outside wall is
its own line, and half a wall (3 in) at each end where it makes a corner with another outside wall's end. A wall that meets it
along its length adds nothing and takes nothing. An end of it that butts the side of another wall stops at that wall's near face:
half that wall's thickness comes off there. An end that butts nothing and turns no corner is the line's end.

| Wall | Line | Its ends | Outside length | Area at 9 ft |
|---|---|---|---|---|
| south, to 44 ft | 44 ft | a corner at the west; free at the east | 44.25 LF | 398.25 SF |
| south, to 41 ft | 41 ft | the same | 41.25 LF | 371.25 SF |
| south, to 60 ft | 60 ft | the same | 60.25 LF | 542.25 SF |
| east | 28 ft | butts the south wall's side, 0.25 off; a corner at the north, 0.25 on | 28.00 LF | 252.00 SF |
| north | 40 ft | two corners | 40.50 LF | 364.50 SF |
| west | 28 ft | two corners | 28.50 LF | 256.50 SF |

- **p1** At 44 ft the south wall reads 44.25 LF and 398.25 SF (it read 48 LF and 432 SF). The level's walls are 44.25 + 28.00 +
  40.5 + 28.5 = 141.25 LF, and 1,271.25 SF.
- **p2** At 41 ft: 41.25 LF, 371.25 SF; all four 138.25 LF.
- **p3** At 60 ft: 60.25 LF, 542.25 SF (it read 80 LF and 720 SF); all four 157.25 LF, 1,415.25 SF, and the outside face's net is
  that same 1,415.25.
- **p4** The same house with no wall past its corner: 40.5, 28.5, 40.5 and 28.5 is 138.00 LF, as call 511 has it.
- **p11** A wing off a house of 8 in walls, 40 ft by 28 ft: a 6 in wall 12 ft long from the middle of the east wall's side, and a 4 in
  return 6 ft long from its end. The wing is 12 ft less 4 in at the house and 2 in more at its corner: 11.8333 LF, 106.50 SF. The return
  is 6 ft and 3 in: 6.25 LF, 56.25 SF. The house's east wall is 28 ft and 4 in at each corner, as it was without the wing: 28.6667 LF,
  258 SF.

## 2. A second room in a space

- **p5** Bed 1 is in the house of p4. A second room, Bed 2, in the same space is refused: "Bed 1 is already in this space".

## 3. A partition taken out

The house parted at 20 ft: two rooms, each 19.5 by 27.5 = 536.25 SF, carpet at $2.00/SF, $1,072.50 each. The rooms' places are Assumed, so the list to verify asks of them.

- **p6** The partition removed: "Bed 2 has no size now: it is one space with Bed 1. Its 1 cost line, $1,072.50, is out of the job
  cost." Bed 1 has both: 39.5 x 27.5 = 1,086.25 SF, $2,172.50.
- **p7** Bed 2 says "no clear size, another room has its space". It said no walls close round it, and they do.
- **p8** On the list to verify Bed 2's line has "no quantity: the room has no size". It said the line had no price yet: its price is
  $2.00/SF.

## 4. Where a door is

- **p9** A door 5 ft along the south wall of a house laid by its outside face: "its center 5 ft along the wall from its first
  point; 5 ft 3 in from the outside corner". The wall's line starts 3 in inside the corner.
- **p10** On a wall laid by its center line, "its center 5 ft along the wall from its first point", and no more. The usage line says
  the same of `--offset`.
