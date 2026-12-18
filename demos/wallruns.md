# wallruns: a wall whose line runs on as something else's is still found

Written before the mend it shows (call 346). `research/diagnosis-wall-finder-1214.md`
has the cause: two lines were a wall's faces only where they shared six
tenths of the longer of the two joined lines, so a wall whose face lies end
to end on one line with another wall's face, a door's leaf or a line across
a bay's mouth was dropped, and without a word. This page is the made-up
sheet that shows it and what the finder owes on it. The script
(`demos/wallruns.sh`) comes with the mend and is run red first.

## The sheet (`demos/wallruns.py`; every size invented)

One page, plain stroked lines, at 1/8" = 1'-0" (9 points a foot): 23
straight lines.

- A room 16' 0" by 12' 0" outside, walls 6" thick.
- **West**: the outside line goes on north, end to end, as the west line
  of a 4" wall 20' 0" long that runs north from the room's corner.
- **South**: a bay 6' 0" wide and 2' 0" deep, 5' 0" from the west corner.
  The room's inside line runs on across the bay's mouth; the outside line
  stops at the bay.
- **East**: a doorway 4' 0" wide, 4' 0" from the south corner; a sliding
  door's leaf is drawn on the outside line across 2' 0" of it.
- **North**: plain.

The sheet is scaled from the north wall's outside line, 16 ft.

The lines, counted: west 2; the 4" wall 3 (two sides and its north end);
north 2; east 4, its two jambs and the leaf, 7; south 3; the bay 6.
2 + 3 + 2 + 7 + 3 + 6 = 23.

## What is there, by hand

Centre lines; lengths run between the centre lines of the walls they meet.
The room's walls stand 3" inside its outside corner, so a wall of the room
is 6" shorter than the room's outside size.

| Wall | Length | Thick | Opening |
|---|---|---|---|
| West | 12' 0" - 6" = 11' 6" | 6" | none |
| North | 16' 0" - 6" = 15' 6" | 6" | none |
| East | 11' 6" | 6" | 4' 0" wide, from 4' 0" - 3" = 3' 9" to 7' 9" from its south end |
| South | 15' 6" | 6" | open to the bay from 5' 0" - 3" = 4' 9" to 10' 9" from its west end |
| The 4" wall | 20' 0" drawn; 20' 3" to the north wall's centre line | 4" | none |

The south wall may be given as one wall with an opening 6' 0" wide or as
two walls of 4' 9" each; either is right, and the script says which it
found. The bay's front (6" thick; its inside line is 6' 0" - 1' 0" = 5' 0"
long, and it is 5' 6" between the centre lines of the bay's sides) is a
wall; the bay's sides are 2' 0" long, under the least length of
a wall's face, and may be left out, and where they are, the bay's front is
in doubt for meeting nothing, which is right.

## Before the mend (the program of 61b1024)

Whole sheet: 4 walls, 1 in doubt. West not found. South not found (the
bay's front only, in doubt). East found north of the doorway only (3' 9").
North and the 4" wall found. Under "not taken as walls": 10 lines "with no
line beside them", which is false of the west wall's inside line: the
outside line is 6" from it for all of its length.

In a box round the room alone: 3 walls, the west wall among them (11' 3",
its south end open).

## What the script checks

**Part 1: nothing dropped without a word.**

- w1. Every one of the 23 lines is in a wall found or under "not taken as
  walls", and the counts there add with the walls' lines to 23.
- w2. A line that lies beside another within a wall's thickness for part
  of the other's length, and is not taken as a wall's face, is counted
  under its own reason, not under "no line beside them". On the program
  before part 2, the west wall's inside line is one of them.

**Part 2: the walls are found.**

- w3. West: one wall, 11' 6", 6" thick, not in doubt.
- w4. North: 15' 6", 6" thick, not in doubt.
- w5. East: one wall of 11' 6" with an opening 4' 0" wide from 3' 9", or
  its two pieces (3' 9" and 3' 9") with a gap of 4' 0" between them; not a
  doorway 2' 0" wide.
- w6. South: 15' 6" with its opening, or its two pieces of 4' 9".
- w7. The 4" wall: 20' 0" to 20' 3", 4" thick, not in doubt.
- w8. Nothing is found twice on one stretch, and no wall is found that is
  not in the table (the bay's front and sides aside).
- w9. **The box does not change the room**: in the box from 13' 0" east,
  14' 0" north to 33' 0" east, 30' 0" north, the west, north and east walls
  are found with the lengths of w3 to w5. (The box cuts the bay and the 4"
  wall; what it cuts it says.)
- w10. **Nothing found before is lost** (call 351): against what the
  program said of this sheet before the second look
  (`demos/wallruns-before.txt`, the whole sheet and the box), every wall
  found then is found now on the same stretch, and none that was sound
  then is in doubt now.

## What does not move

The plans' tests (231) and every other demonstration of the finder
(`findwalls`, `planwalls`, `planset`, `plan`) pass with no expectation
changed. A window's glass is still not a wall.
