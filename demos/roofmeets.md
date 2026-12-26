# roofmeets: a roof and its walls say when they do not meet (contracts 487R2 and 499R; calls 487, 490 and 499)

A command-line demonstration on a made-up job. Written before it is built.

    demos/roofmeets.sh

The job: one level at 0 ft; four 6 in walls laid by their outside face, 24 ft by 16 ft outside to
outside, 9 ft high, Known; a partition across the middle, 9 ft high, Known.

## 1. The command line's roof takes an overhang

`buildos roof <file> "Main roof" --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "9 ft"
--overhang "1 ft"`: with an overhang said the points are the walls' corners, clicked anywhere in the
walls' thickness in the window, and the eave line goes out from the walls' outside face. With none said
the points are the eave line itself, as they were: no figure of any job made before moves.

At 6:12 a foot on plan is the root of 1.25, 1.118034 ft, up the slope; a hip runs 1.5 ft for each foot
of its run on plan (the root of 1 + 1 + 0.25).

| | By hand |
|---|---|
| eave line on plan | (24 + 2) by (16 + 2) = 26 by 18, (-1, -1) to (25, 17) |
| area on plan | 26 x 18 = 468 SF |
| area on the slope | 468 x 1.118034 = 523.24 SF |
| eaves | 2 x (26 + 18) = 88 LF |
| ridge | 26 - 18 = 8 LF |
| hips | 4 x (9 x 1.5) = 54 LF |
| overhang at each eave (`trim`) | 1 ft |

- **m1** The roof is the table's, and its outline says "overhang 1 ft from the walls' outside face, typed".
- **m2** The same corners taken on the walls' center lines, (0.25, 0.25) to (23.75, 15.75), and the same
  taken the other way round, make the same roof.
- **m3** `--points` at the eave line worked by hand and no `--overhang` make the same figures.
- **m4** The outline is no surer than the walls it is worked from: on Assumed walls a roof entered as
  Known has an Assumed outline.
- **m5** A bare number, a length below zero and a corner given twice are refused, and the file is untouched.

## 2. A roof whose eave is not at its walls' tops says so

Priced: board on the south wall's net face, $2.00/SF; board on the partition at the same price;
underlayment on the south plane, $0.50/SF. All made up.

| | By hand |
|---|---|
| south wall, on its center line | 23.5 ft x 9 ft = 211.50 SF, $423.00 |
| south plane | (26 + 8) / 2 x 9 = 153 SF on plan, x 1.118034 = 171.0592 SF, $85.53 |
| the roof and the walls between them | $423.00 + $85.53 = $508.53, 2 lines |

The partition is under no eave: its board rides on nothing here.

- **m6** Eave 9 ft, walls 9 ft: nothing is said.
- **m7** The eave set 10 ft 2 in, Assumed: 10 ft 2 in less 9 ft is 1 ft 2 in. The list to verify has a row
  "~eave 1 ft 2 in above the walls' top" with $508.53 on it, 2 lines, beside the roof's own row.
- **m8** The eave measured 10 ft 2 in, Known: the same row, no longer marked ~, since both figures are Known.
- **m9** The eave 8 ft: "eave 1 ft below the walls' top".
- **m10** Nothing is moved: the walls are 9 ft and the eave is what was typed.
- **m11** The east wall made 10 ft 2 in high, the eave at 10 ft 2 in: it meets that wall and not the other
  three: "eave 1 ft 2 in above the top of wall 1, wall 3, wall 4".
- **m12** The list written out for the field has the row in the same words, with "eave height 10 ft 2 in;
  walls' top 9 ft" as drawn.

## 3. One reach (contract 499R, point 1)

A wall goes with an eave within 4 ft of its outside face, or within the overhang the roof was drawn with where
that is more. The walls are section 1's; the eave is 12 ft over 9 ft walls, 3 ft above them.

| Overhang | Eave line on plan | `trim`, each eave | `check` | The list |
|---|---|---|---|---|
| 3 ft 10 in | 24 + 2 x 3.8333 = 31.67 by 23.67 | 3 ft 10 in = 3.8333 ft | nothing | eave 3 ft above the walls' top |
| 5 ft | 34 by 26 | 5 ft | nothing | eave 3 ft above the walls' top |
| none said, the line 5 ft out | 34 by 26 | no figure: no wall within 4 ft | reaches 5 ft past each wall | nothing: no wall goes with it |

- **n1** The first two rows. **n2** The third: 5 ft from the face, not the 5 ft 3 in from the wall's center line.

## 4. An L (point 2)

Outside corners (0,0) (40,0) (40,20) (20,20) (20,34) (0,34), 18 in of overhang. The eave over the wall at y = 20 is
at 21.5, 18 in out. The far wing's edge at y = 35.5 is 15 ft 6 in from it and is not that wall's eave.

- **n3** `check` has no word of the roof, and `trim` has 1.5 ft at each of the six eaves.

## 5. A house and a garage (point 3)

The house of section 1 with a garage 16 ft by 16 ft on its east side: three 6 in walls, 8 ft high, (24,0) to (40,0)
to (40,16) to (24,16). A roof each, 1 ft of overhang, the eaves at 9 ft and 8 ft.

- **n4** `check` has no "no longer reaches": no garage wall was under the house's roof, nor the other way.
- **n5** The list has nothing: the garage's eave is 1 ft below the house's east wall and that wall carries the
  house's roof. With the garage's eave at 8 ft 6 in it is 6 in above its own three walls: "eave 6 in above the walls' top".

## 6. No wall under a side (point 4)

- **n6** The points 1 ft outside the walls, or no walls at all: "no wall under any side (south, east, north, west)".
- **n7** One corner a foot off, (24,17) for (24,16): the north side runs atan(1/24) = 2.4 degrees off its wall:
  "no wall under 1 side (north), worked from the line given".

## 7. A tape, and the field's sheet (point 5)

- **n8** The eave at 9 ft 1/4 in is not asked; at 9 ft 3/8 in it is, "eave 3/8 in above the walls' top".
- **n9** The eave at 10 ft 2 in, Known: the field sheet has 1 row, "Eave height, Main roof: ____ (drawn 1 ft 2 in above
  the walls' top)". 9 ft written As found is refused without `--anyway`, since the job's figure is Known; with it the
  eave is 9 ft and nothing is left to verify.
