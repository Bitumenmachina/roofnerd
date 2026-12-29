# roofonce: one roof over a house, and a slab's reach from the outside face (contract 542A, call 542)

Written before it was built. Every job, name and price is made up.

    demos/roofonce.sh

## By hand

**The house.** An L to its outside faces, 0,0 34,0 34,18 22,18 22,28 0,28: 34 x 18 = 612 and
22 x 10 = 220, **832 SF**. 6 in walls, 9 ft high.

**Main roof.** 6:12, a 1 ft overhang. Its eave line is 36 x 20 = 720 and 24 x 10 = 240, 960 SF
on plan; the slope factor is 1.118034, so 1,073.3126 SF, and at an allowance of $10.00/SF
$10,733.13. Less its own overhang it covers the 832 SF inside the walls' outside faces.

**R2, over it.** The same corners with no overhang: its outline is the 832 SF, all of it under
Main roof too: 832 SF under both. On the slope 930.2043 SF, at $10.00 $9,302.04; the two
together $20,035.17. With the 1 ft overhang and the eave at 9 ft 1 in: its overhang comes off
as Main roof's does, 832 SF again.

**Other ground.**
- A wing, 40,0 50,0 50,10 40,10: none of it is the house's.
- A garage on the house's east side, 34,0 54,0 54,18 34,18, 1 ft overhang. The two roofs meet on
  the house's east wall. Main roof goes to that wall's outside face, x = 34; the garage's, drawn
  from the other side, to its other face, x = 33.5. What they share is the wall, 0.5 x 18 = 9 SF,
  and the overhangs lap past it. A wall two roofs come to is no roof over a roof: taken.
- A porch, 0,-8 34,-8 34,0 0,0, drawn by its eave line, no overhang said. It meets the house along
  y = 0 and lies under 1 ft of Main roof's overhang: taken.

**The assembled sample.** Walls on lines 0,0 to 40,28; its roof's eave line -1,-1 to 41,29, no
overhang said, so what is past its walls' outside faces comes off. The architect's roof,
0,0 40,0 40,28 0,28, lies whole inside: 40 x 28 = **1,120 SF** under both. The job cost is
$355,347.19 before and after.

**The slab.** 6 in walls on centers 0,0 to 40,28: the south wall's outside face is y = -0.25. The
slab's edge from 10,-6.25 to 20,-6.25 is 6.25 ft from the wall's line and **6 ft** past its
face. The slab is 40.5 x 28.5 = 1,154.25 and 10 x 6 = 60, 1,214.25 SF; its edge
2 x (40.5 + 28.5) + 2 x 6 = 150 LF.

## The points

- **r1** R2 with no overhang: refused, naming Main roof and the 832 SF, and what to do: change
  Main roof, remove it, or `--over`. The file is as it was, byte for byte; the job cost
  $10,733.13.
- **r2** R2 at the eave 1 in higher: refused, the same.
- **r3** With `--over`: taken. The reply says 832 SF is roofed twice. `check` and `takeoff` name
  the two, the 832 SF, and that both are counted; with R2 at $10.00/SF as well, that both are
  priced, and the job cost is $20,035.17. Main roof removed, nothing is said. The very same
  outline at the very same eave is refused as before, `--over` or not.
- **r4** The wing, the garage and the porch: each taken with no word, and none in `check`.
- **r5** The assembled sample with the architect's roof: refused, 1,120 SF; $355,347.19 stays.
- **r6** Two roofs sent in a BIM file: both come in, and `check` names them and the 832 SF.
- **r7** The slab reads 6 ft in `check`, 1,214.25 SF and 150 LF, and the same out of a BIM file.
- **r8** `sixteen` and `sample` save byte for byte as `demos/samplejob.sh` holds them.
