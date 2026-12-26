# roofmeets: a roof and its walls say when they do not meet (contract 487R2; calls 487 and 490)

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
