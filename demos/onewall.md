# onewall: one wall, one figure; a room's clear size; the builder; a name in use (contract 488F, piece 1; call 505)

A command-line demonstration on a made-up job. Written before it is built. A roof and its walls are in `demos/roofmeets.md`.

    demos/onewall.sh

The job: one level, four 6 in walls laid by their outside face, 24 ft by 16 ft, 9 ft high; a 4 in partition across at
12 ft; a 3 ft by 7 ft door, 21 SF, in the south wall; a room each side.

## 1. One wall, one length and one area (point 8)

An outside wall is read at its outside face, corner to corner; a partition by its length and one face.

| | Before (center lines) | By hand now |
|---|---|---|
| outside walls | 2 x (23.5 + 15.5) = 78 LF | 2 x (24 + 16) = 80 LF |
| partition | 15 LF | 16 less two 6 in walls = 15 LF |
| walls | 93 LF | 95 LF |
| face, gross | 93 x 9 = 837 SF | 95 x 9 = 855 SF |
| face, net | 837 - 21 = 816 SF | 855 - 21 = 834 SF |

- **w1** The takeoff's three wall rows are the right-hand column, and say which face.
- **w2** By type: 4 walls, 80 LF, 720 SF, net 699 SF, outside face; 1 wall, 15 LF, 135 SF, 135 SF, one face.
- **w3** The south wall's own rows: outside length 24 LF, outside net area 24 x 9 - 21 = 195 SF. Its center-line figures
  stay (23.5 LF, 211.50 SF, 190.50 SF) and say they are on its center line.
- **w4** No line's quantity moves: 2 x face_area on the south wall is still 423 SF, and says which face it reads.

## 2. A room's clear size (point 5)

- **w5** 24 ft less two 6 in walls and a 4 in partition is 22 ft 8 in, half of it 11 ft 4 in; 16 ft less 1 ft is 15 ft:
  each room is 11 ft 4 in x 15 ft clear, 170 SF, its floor area. Width is east to west, depth north to south.
- **w6** A room round the corner of an L has no clear size and says so. It is not a value to verify.

## 3. The builder (point 4)

- **w7** None said: nothing prints a place for it, and the job is written as it was.
- **w8** Said, it is on the proposal, the homeowner's page, a bid request and the PM's sheet, and a copy carries it.

## 4. A name in use (point 7)

- **w9** A roof called "roof" where a level is: `"roof" is the job's level (level-0002): rename one of them`, one line, and the
  job is untouched.

## 5. An item's size once (point 6)

- **w10** An item 30 x 25 x 36 in, Assumed, set down once: before, its width, depth and height and the placed one's size were
  4 flagged rows; now 1, the item's size. (The placed one's size follows its item.)

## 6. A job from before

- **w11** A job written by the program before this opens and is written back byte for byte
  (`crates/world/tests/data/house-before-488f1.json`).

## 7. In the window (`demos/onewallw.sh`)

The job of section 6: 24 ft by 16 ft outside, a roof at 6:12 with its eave at 9 ft and an overhang of 1 ft, so 6 in over its 9 ft walls.

- **w12** The roof's panel says "Roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft", an overhang of 1 ft and a height
  above plate of 0 in, Assumed. 6 in typed there is Known, and the roof meets its walls: the sentence goes. The overhang takes 1 ft 2 in.
- **w13** The job's menu takes the builder's name.
- **w14** On a plan the outside walls are dimensioned 24' 0" and 16' 0", as the takeoff has them (23' 6" and 15' 6" on their center lines
  before), the partition 15' 0"; each room has its clear size, 11 ft 4 in × 15 ft; the south wall picked is 195 SF, outside face, 24 LF.
