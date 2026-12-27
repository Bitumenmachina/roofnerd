# A wall drawn inside the house is a partition (contract 475W, call 475 point 4)

`demos/partitionw.sh`, in the window, from a job that has no file yet. A house 24 ft by 16 ft
outside, 6 in walls, 9 ft high, its four outside corners clicked and its lengths typed (the Wall
tool opens on Face: call 487), each wall priced as the card offers it. Every name, figure and price
is made up.

Before this, a wall drawn across the inside was taken off as "Exterior wall, 2x6, lap siding":
batts, and lines for sheathing, weather barrier, siding and corner boards, on a wall with a room on
each side.

1. The Wall card, the pointer off the house: **Exterior wall, 2x6, lap siding**, as before.
2. The pointer inside, nothing clicked: the card reads **Interior partition, 2x6** (6 in has room
   for a 2x6's 5 1/2 in) and Centerline is lit.
3. Clicked at 12 ft on the south wall and on the north: wall 5 is priced as "Interior partition,
   2x6", and the message says so. The job is saved here (the first estimate).
4. The pointer east of the house: the card reads the exterior wall again.
5. "Exterior wall, 2x6, lap siding" picked on the card by hand, wall 6 drawn across at 6 ft: it is
   kept, and the message says it.
6. The tool put away and taken again: inside, the card reads the partition again. A wall run out
   from the east wall, 6 ft, is wall 7, priced as an exterior wall, as offered before.

## The first estimate, by hand

Center lines: 24 less 6 in is 23.5 ft, 16 less 6 in is 15.5 ft; the partition runs from the middle of
the south wall to the middle of the north, 15.5 ft. A wall's finish is on its face (contract 464F):
outside faces run corner to corner, 24 ft and 16 ft; inside faces 23 ft and 15 ft, and the south and
north walls each lose the partition's 6 in, 22.5 ft; the partition's two faces are 15 ft each.

| | walls 1 to 4 | wall 5 |
|---|---|---|
| center line | 2 x 23.5 + 2 x 15.5 = 78 LF | 15.5 LF |
| outside face | 2 x 216 + 2 x 144 = 720 SF | none |
| inside face | 2 x 202.5 + 2 x 135 = 675 SF | 2 x 135 = 270 SF |
| Lap siding | 720 SF | none |
| Batt insulation (outside face x 9 ft, call 511; 702 SF by the center line) | 2 x 216 + 2 x 144 = 720 SF | none |
| Wall sheathing, Weather barrier, Corner boards | on each | none |
| lines | 20 each | 13 |

Three prices are set at the command line, all made up: lap siding $5.00 a SF
(10 % waste), batts $1.00 a SF (none), gypsum board $16.00 a sheet of 32 SF (10 % waste). Each line is worked to four places and its dollars to the cent.

- Siding: 720 x 1.10 = 792 SF, 792 x 5 = **3,960.00**.
- Board on the outside walls: 202.5 x 1.1 / 32 = 6.9609 sheets, $111.37, twice; 135 x 1.1 / 32 =
  4.6406, $74.25, twice: **371.24**.
- Board on the partition, both faces: 270 x 1.1 / 32 = 9.2813 sheets: **148.50**.
- Batts: 720 x 1 = **720.00** (702.00 before call 511).
- The estimate: **$5,199.74**. Taken off as an exterior wall, wall 5 has 15.5 x 9 = 139.50 SF of batts
  and $139.50 more: $5,339.24. Its siding and sheathing were already 0 since contract 464F, a wall
  inside having no outside face; the lines stood there at nothing.

## A wall keeps the face it was drawn by (call 476)

On the first saved job, at the command line: each of the four outside walls holds its outside face;
the partition, by its center line, holds none. A floor laid by the walls to their outside face is
24 x 16 = **384 SF**. The outside walls' type is then found to be 8 in thick: the south wall's center
line goes from 3 in to 4 in inside the line it was drawn on, 0.25 ft to **0.3333 ft**, so it grew
inward, and the floor is still **384 SF**.
