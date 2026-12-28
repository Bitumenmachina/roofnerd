# cornersstand: corners, rooms and floors say what is so (contract 538E, call 538)

Command line, on made-up jobs. Written with its figures before the program was built to it.

    demos/cornersstand.sh

## 1. A corner that did not change keeps its corner boards

The sample house (`sixteen`): 40 ft by 28 ft on the walls' lines, first-floor walls 6 in and 10 ft high, a stone wainscot 3 ft high
that turns each corner. A board stands on each wall's face at each corner, from the stone up: 10 - 3 = 7 LF. Two boards to a corner,
14 LF; two corners to a wall, 14 LF a wall; 56 LF on the first floor at $6.25/LF.

A wall 6 ft long is drawn on from the southeast corner, on the south wall's line. The south wall's outside face now runs straight on
into the new one, and the east wall's outside face stops at its back: there is no outside corner at the southeast any more.

| Wall | Its corners | Boards | Before |
|---|---|---|---|
| south | southwest | 7 LF | 14 LF |
| east | northeast | 7 LF | 14 LF |
| north | northeast, northwest | 14 LF | 14 LF |
| west | northwest, southwest | 14 LF | 14 LF |

- **c1** Those four, none of them Unknown.
- **c2** The job cost moves by what the southeast corner was, and by nothing else. The boards there, 14 LF at $6.25: $87.50. The two
  walls' faces are shorter by the corner they no longer turn, the south 3 in and the east 6 in (call 505):

  | | South, 0.25 LF, 2.50 SF, 1.75 SF of siding | East, 0.50 LF, 5.00 SF, 3.50 SF of siding |
  |---|---|---|
  | framing at $4.20 | $10.50 | $21.00 |
  | sheathing at $2.10 | $5.25 | $10.50 |
  | batts at $1.60 | $4.00 | $8.00 |
  | siding at $9.50 | $16.62 | $33.25 |
  | veneer at $95.00/LF | $23.75 | $47.50 |
  | | $60.12 | $120.25 |

  $394,705.37 - $87.50 - $60.12 - $120.25 = **$394,437.50** (it was $394,175.00, with 56 LF gone).
- **c3** A box 24 ft by 16 ft with its east wall taken out does not close, so which way its corners point is not known. Its south
  wall's "Corner boards" line says "outside corners not known", why ("wall 1 ends free"), and how to give it ("type the LF as the
  line's quantity"). The wall is a row of the list to verify, with "outside corners" to check.
- **c4** Given 18 LF at $5.00/LF, the line is $90.00 and the row is gone.

## 2. No part of a closed house is in no room without a word

A house 20 ft by 12 ft to its outside faces, walls 6 in; a 4 1/2 in partition at x = 8 and another from it to the east wall at y = 6.
West room: 8 - 0.1875 - 0.5 = 7.3125 ft by 11 ft, 80.44 SF. The two east rooms: 11.3125 by 5.3125, 60.10 SF each. 200.64 SF in all.

- **r1** A room line at y = 6 goes through the west room's own point, 3,6. The room keeps one side, 7.3125 x 5.5 = 40.22 SF, and the
  answer says so; the other 40.22 SF is in no room and is asked for, with a point in it.
- **r2** `check` says it: 40.22 SF on L1 in no room. The takeoff's rooms are 160.42 SF.
- **r3** A room at that point is taken. The four rooms: 40.22 + 40.22 + 60.10 + 60.10 = **200.64 SF**, and `check` says no more of it.

## 3. A wall is missing only where one is

A house 36 ft by 28 ft to its outside faces, 9 ft walls.

- **m1** A partition drawn from 14,14 to 36,14 ends at the outside face of the east wall. The floor is 1,008 SF and nothing is said to
  run past it, nor to be missing. What was taken for the floor is said so that it can be settled:
  `set <file> "floor 1" edge outside`, or `center`.
- **m2** One wing wall 6 ft long off the southeast corner runs on past the floor and stops: it is said to, and no wall is missing.
- **m3** The house with its east wall and no floor yet to the south: a room 14 ft by 28 ft closed, and the south and the north wall both
  running on past it. There a wall is missing, and it is said.

## 4. A partition is never outside face

Six outside walls round an L: 36 by 28 ft with 12 by 8 ft out of its northeast corner, 128 LF at 9 ft, 1,152 SF. Two outside doors of
20 SF and three windows of 12 SF: 1,076 SF net. Two partitions, x = 14 the whole depth and y = 14 from it to the east wall, with one
door of 20 SF.

The east wall (20 ft, with one window) is taken out.

- The south wall ends free at its line's end, 3 in short; the wall north of the opening, 3 in short: 128 - 20 - 0.25 - 0.25 = 107.5 LF,
  967.5 SF, less two doors and two windows (64 SF) = **903.50 SF** of outside face.
- The partitions between the faces they butt: 28 - 0.5 - 0.5 = 27 ft, and 22 - 0.1875 = 21.8125 ft: 48.8125 LF, 439.31 SF, less the
  door = **419.31 SF**.
- **o1** The takeoff's outside face is 903.50 SF. The partitions are listed apart, 419.31 SF, one face.
- **o2** What came off the outside face is on the inside faces with the rest, which had 1,052.19: + 419.31 = 1,471.50 SF. (The backs of
  the walls round the open part are out of doors until it is closed, and are in neither.)
- **o3** Taking the wall out says the house is open there: "The house is open where wall 2 was, 20 ft".

## 5. A thing with nothing priced on it is named, and a row's dollars can be opened

- **n1** On the sample with the 6 ft wall the estimate says what is priced at nothing by name: "wall 1", with its number.
- **n2** `vif <file> --row 1` lists the lines the first row's dollars are, and `--row 4` the fourth's (a door, three lines). They add to
  the row's figure, and there are as many as the row says. A row is opened by its name too. A row that is not there is refused with how many there are.
