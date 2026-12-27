# Face over a drawn plan (contract 452C, calls 190, 452 and 455)

`demos/facew.sh`, in the window. A made-up plan drawn in lines, 40 ft by 26 ft outside, 6 in
walls, one 6 in partition whose west face is 15 ft 6 in from the outside of the west wall. The
sheet is made by the script, laid under the level and given its scale at the command line; every
wall, room and the slab is drawn with the pointer.

Before this, with Face chosen, a wall traced over a drawn plan was laid on its center line, on
the outside line of the plan: the house came out 40 ft 6 in by 26 ft 6 in.

## The steps

1. Wall, 6 in and 9 ft. The card reads Face (call 487; it opened on Centerline before).
2. Face pressed, a choice made for the job: the card reads Face.
3. The four outside corners and the first again. Each wall's outside face is on the line clicked.
4. The partition, up its west line from the inside line of the south wall to the inside line of
   the north wall. Each end is on the face of the wall it meets.
5. The slab, one click; two rooms.
6. Wall again, Face, a click in the middle of a room, where the plan has no wall: the card reads
   Centerline, the window says "Face is off: no wall of the plan lies under this point." and no
   wall is laid.

## The figures, by hand

| | |
|---|---|
| center lines of the outside walls | 3 in inside the corners clicked: 0.25,0.25 to 39.75,25.75 |
| their lengths | 39.5, 25.5, 39.5, 25.5 = 130 LF |
| outside to outside | 39.5 + 0.5 = 40 ft by 25.5 + 0.5 = 26 ft |
| the partition's center line | 15.5 + 0.25 = 15.75 ft east, from 0.5 to 25.5 ft north, 25 LF |
| the west room | 0.5 to 15.5 by 0.5 to 25.5: 15 x 25 = 375 SF |
| the east room | 16 to 39.5 by 0.5 to 25.5: 23.5 x 25 = 587.5 SF |
| the slab | 40 x 26 = 1,040 SF, 2 x (40 + 26) = 132 LF round |
| the face each outside wall holds in the saved job | outside face |
| what the outside walls wear on the plan (contract 495L) | 40' 0" and 26' 0", outside the house; before, 39.5 and 25.5 (39' 6", 25' 6") |
| what the partition wears | 25' 0", from the south wall's inside face to the north wall's |
| walls after step 6 | 5, as before it |

Places are given in feet on the plan and the program says where each is on the screen.
