# roofmeets: a roof and its walls say when they do not meet (contracts 487R2, 499R and 488F; calls 487, 490, 499 and 505)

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

## 2. A roof that does not meet its walls says so

A roof meets a wall where its plane, at the wall's outside face, stands at the wall's top and the height above plate (call 505;
none said is 0 ft, Assumed), within a tape's 1/4 in. The eave's edge is lower than that by the overhang times the pitch: 1 ft at
6:12 is 6 in. The walls are Known; the outline and the pitch are Assumed but in m8.

Priced: board on the south wall's net face, $2.00/SF; board on the partition at the same price;
underlayment on the south plane, $0.50/SF. All made up.

| | By hand |
|---|---|
| south wall, at its outside face since call 511 (23.5 ft on its center line before) | 24 ft x 9 ft = 216 SF, $432.00 |
| south plane | (26 + 8) / 2 x 9 = 153 SF on plan, x 1.118034 = 171.0592 SF, $85.53 |
| the roof and the walls between them | $432.00 + $85.53 = $517.53, 2 lines |

The partition is under no eave: its board rides on nothing here.

- **m6** Eave 8 ft 6 in, walls 9 ft: 8 ft 6 in and 6 in is 9 ft. Nothing is said. (Before call 505 the eave was held to the
  walls' top, and 9 ft met them.)
- **m7** The eave set 10 ft 2 in, Assumed: 10 ft 8 in at the face, less 9 ft, is 1 ft 8 in. The list to verify has a row
  "~roof 1 ft 8 in above the walls' top: 10 ft 8 in at the outside face, top at 9 ft" with $517.53 on it, 2 lines, beside
  the roof's own row.
- **m8** The eave measured 10 ft 2 in, Known: still ~, as the outline and the pitch are. A roof whose outline, pitch and eave are
  all Known is ~ too, since no height above plate is said and that 0 ft is Assumed. Said 0 in, Known: no longer marked ~.
- **m9** The eave 8 ft: "roof 6 in below the walls' top: 8 ft 6 in at the outside face, top at 9 ft".
- **m10** Nothing is moved: the walls are 9 ft and the eave is what was typed.
- **m11** The east wall made 10 ft 8 in high, the eave at 10 ft 2 in: it meets that wall and not the other
  three: "roof 1 ft 8 in above the top of wall 1, wall 3, wall 4".
- **m12** The list written out for the field has the row in the same words, with "eave height 10 ft 2 in; at the walls' outside
  face 10 ft 8 in; walls' top 9 ft" as drawn.

## 3. One reach (contract 499R, point 1)

A wall goes with an eave within 4 ft of its outside face, or within the overhang the roof was drawn with where
that is more. The walls are section 1's; the eave is 12 ft over 9 ft walls: at the walls' outside face the roof is 12 ft and half the overhang.

| Overhang | Eave line on plan | `trim`, each eave | `check` | The list |
|---|---|---|---|---|
| 3 ft 10 in | 24 + 2 x 3.8333 = 31.67 by 23.67 | 3 ft 10 in = 3.8333 ft | nothing | roof 4 ft 11 in above the walls' top |
| 5 ft | 34 by 26 | 5 ft | nothing | roof 5 ft 6 in above the walls' top |
| none said, the line 5 ft out | 34 by 26 | no figure: no wall within 4 ft | reaches 5 ft past each wall | nothing: no wall goes with it |

- **n1** The first two rows. **n2** The third: 5 ft from the face, not the 5 ft 3 in from the wall's center line.

## 4. An L (point 2)

Outside corners (0,0) (40,0) (40,20) (20,20) (20,34) (0,34), 18 in of overhang. The eave over the wall at y = 20 is
at 21.5, 18 in out. The far wing's edge at y = 35.5 is 15 ft 6 in from it and is not that wall's eave.

- **n3** `check` has no word of the roof, and `trim` has 1.5 ft at each of the six eaves.

## 5. A house and a garage (point 3)

The house of section 1 with a garage 16 ft by 16 ft on its east side: three 6 in walls, 8 ft high, (24,0) to (40,0)
to (40,16) to (24,16). A roof each, 1 ft of overhang, the eaves at 8 ft 6 in and 7 ft 6 in: each meets its walls.

- **n4** `check` has no "no longer reaches": no garage wall was under the house's roof, nor the other way.
- **n5** The list has nothing: the garage's roof is 1 ft below the top of the house's east wall and that wall carries the
  house's roof. With the garage's eave at 8 ft its roof is 6 in above its own three walls: "roof 6 in above the walls' top".

## 6. No wall under a side (point 4)

- **n6** The points 1 ft outside the walls, or no walls at all: "no wall under any side (south, east, north, west)".
- **n7** One corner a foot off, (24,17) for (24,16): the north side runs atan(1/24) = 2.4 degrees off its wall:
  "no wall under 1 side (north), worked from the line given".

## 7. A tape, and the field's sheet (point 5)

- **n8** The eave at 8 ft 6 1/4 in is not asked; at 8 ft 6 3/8 in it is, "roof 3/8 in above the walls' top: 9 ft 3/8 in at the
  outside face, top at 9 ft".
- **n9** The eave at 10 ft 2 in, Known: the field sheet has 1 row, "Eave height, Main roof: ____ (drawn 1 ft 8 in above
  the walls' top: 10 ft 8 in at the outside face, top at 9 ft)". 8 ft 6 in written As found is refused without `--anyway`, since
  the job's figure is Known; with it the eave is 8 ft 6 in and nothing is left to verify.

## 8. Height above plate (contract 488F, point 2)

- **p1** The eave at 9 ft, 9 ft walls: 9 ft 6 in at the face, 6 in above. Height above plate 6 in: it meets, and the eave is still 9 ft.
- **p2** Height above plate 2 in: "roof 4 in above the walls' top plus 2 in above plate: 9 ft 6 in at the outside face, top at 9 ft".
- **p3** The file holds the overhang and the height above plate as values of their own, and neither where neither was said.

## 9. The sample's roof (point 3)

The sample's walls are 40 ft by 28 ft on their center lines, 6 in thick: 40 ft 6 in by 28 ft 6 in outside. Its eave line is 42 ft
by 30 ft. Its second floor's walls top out at 9 ft 6 in + 9 ft 6 in = 19 ft.

| | By hand |
|---|---|
| eave past the outside face | (42 - 40.5) / 2 = 0.75 ft |
| rise in that, at 6:12 | 0.75 x 6 / 12 = 0.375 ft, 4 1/2 in |
| the eave, for the roof to meet its walls | 19 - 0.375 = 18.625 ft, 18 ft 7 1/2 in (it was 19 ft) |

- **s1** The roof's row is off its list to verify. **s2** Its eave height reads 18.625 ft.
- **s3** What is priced does not move: the outline, the pitch and so every plane, eave, hip and ridge are as they were, and a hip
  roof has no gable. In the saved job
  five values move and nothing else: the eave height of the roof and of its four planes, 19.0 to 18.625 (10 bytes more). The
  estimate, the list to verify and the clashes of `house` and of `sixteen` are word for word what they were. Trim and siding stay:
  both are worked from the walls' tops and the outline. The 3D view and the BIM file have the roof 4 1/2 in lower.
