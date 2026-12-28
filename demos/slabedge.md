# A slab to the outside face of the walls (contract 452C, calls 452 and 455)

`demos/slabedge.sh`, at the command line, from an empty job. The house, the walls and the
prices are made up.

A slab on grade laid out from its walls (`buildos floor ... --walls`, one click with the Floor
tool) is measured to the outside face of the outside walls as drawn, the wall's whole
thickness. Before this it was measured to their center lines, and everything bought by its area
or its edge was short.

## What a slab on grade is here

* What its type is called, or is priced as, says "slab" or "on grade"; or
* it says neither slab nor frame and is on the lowest level (call 470), and its line is Assumed.

What says "joists", "beams", "framed" or "wood floor" is a framed floor. A framed floor laid out
from walls is measured to the same outside face (call 488 ruling 1; to their center lines before), and its line is Assumed
(call 466 point 4).

## The figures, by hand

**The rectangle.** 6 in walls on center lines 32 ft by 24 ft; half a wall, 3 in, is outside the
center line on each side.

| | to the outside face | to the center lines (before) |
|---|---|---|
| length and width | 32.5 by 24.5 | 32 by 24 |
| area | 796.25 SF | 768 SF |
| edge, 2 x (32.5 + 24.5) | 114 LF | 112 LF |
| excavation, mesh, finishing | 796.25 SF | 768 SF |
| edge forms, 4 in high, 114 / 3 | 38 SF | 37.33 SF |
| gravel, 4 in, 796.25 / 81 | 9.8302 CY | 9.4815 CY |
| vapor retarder with 10% | 875.875 SF | 844.8 SF |
| concrete, 4 in, 796.25 / 3 / 27 | 9.8302 CY | 9.4815 CY |
| concrete with its 5%, 9.8302 x 1.05 | 10.3217 CY | 9.9556 CY |

A quantity is kept to four places before its waste is added (`docs/SPEC.md`: each step stays
visible), so the concrete is 9.8302 x 1.05 = 10.32171, not 9.83025 x 1.05 = 10.32176.

Its rooms, a 6 in partition 12 ft from the west wall, stay inside the faces of the walls:
11.5 by 23.5 = 270.25 SF and 19.5 by 23.5 = 458.25 SF, before and after.

**The L.** Center lines 0,0 36,0 36,16 20,16 20,28 0,28. Outside: 36.5 by 16.5, and above it
20.5 by 12: 602.25 + 246 = 848.25 SF (816 to the center lines). Its edge is that of the box
round it, 2 x (36.5 + 28.5) = 130 LF (128).

**By its corners.** 0,0 32,0 32,24 0,24 is 768 SF and 112 LF, as drawn.

**A framed floor** on the level above, from the same walls: 796.25 SF (768 before call 488 ruling 1), Assumed: its line is
taken from a word (call 466 point 4).

**The BIM file.** The slab's outline in the file, by its own corners: 796.25 SF.
