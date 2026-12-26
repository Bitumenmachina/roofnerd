# A picked thing shows its figures (contract 472F)

`demos/picked.py` reads the map of the screen that a window demonstration keeps. What it is asked, by demonstration, and the figures
worked by hand:

| Where | What is picked | By hand |
| `foundw` 04 | a strip footing 40 ft long, 20 in by 10 in | 40 x 20/12 x 10/12 = 55.56 cu ft, over 27: 2.06 CY; Width 1' 8", Depth 10" |
| `foundw` 07 | a foundation wall 4 ft high, 8 in thick | Height 4' 0", Thickness 8" |
| `foundw` 07 | the pointer on each control of the wall's panel that has a key | the label says "Key ..." and its box crosses no control's box |
| `shinglew` 02 | a hip roof, 42 ft by 30 ft, 6:12 | 1,260 x 1.118034 = 1,408.72 SF: 14.09 SQ; ridge 42 - 30 = 12; hips 4 x 22.5 = 90; eave 2 x 72 = 144; no valley, no rake |
| `clashw` 06 | a 1 in cold water pipe from 1 ft to 15 ft north, through a 6 in duct | 14 LF; Size 1 in; System Cold water; a Clash line; its name off the pipe (3.96 to 4.04 ft east); the clash's mark off the crossing at (4, 2) |
| `turnw` 02 to 04 | a panelboard | 15 × 4 × 30 in, then 20 × 4 × 30 in; never 0.42 or 0.56 SF; once turned it stands 23.33 to 23.67 ft east, 7.375 to 8.625 ft north, and its name is off that |
| `cabinetsw` 03, 05 | the wall the run is on | the wall the message names is numbered on the plan |
| `cabinetsw` 05 and at larger lettering; `planw` 07 and made-up/03 | nothing | every room named; no name, size or box's code lies on another |

Not asked: a room's clear width and depth on a plan (point 6). The model gives a room's floor area and its perimeter, and neither
its width nor its depth.

`lightw` 04 asks point 9 itself: on the first plan of a session the cold water, the refrigerant and the wire are in their own colors.
