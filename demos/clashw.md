# Clashes in the window (`demos/clashw.sh`)

The script has two parts. The first (fittings, a joint made with one click, the
Clashes tab on a small job) is described at its head. This page is the second:
**a clash is seen where it is** (DECISIONS.md call 490, contract 490C).

The job is the made-up whole house (`buildos sixteen`). Eleven are in the same
space, 5 findings and 6 to verify; that count does not move.

## The eleven, by hand

A room's outline is its walls' faces: the outside walls are 6 in on their lines
(0 and 40 east, 0 and 28 north), the partitions at 14 and 24 east and at 16
north 4 1/2 in, the wet wall at 22 north 6 in. So the SW corners are: bath
(14.1875, 16.1875), utility and hall closet (14.1875, 22.25), kitchen (0.25,
16.1875). The first floor is at 0, the second at 10 and 9 ft high. Each place
less its room's corner, to the inch, up from its level's floor:

| Place (ft E, N, up) | Level and room | Off the SW corner | The two things |
|---|---|---|---|
| 18.5, 22, 8.4 | first floor, in the wall of bath | 4' 4" E, 5' 10" N, 8' 5" up | 16 x 8 supply duct and 3 in waste stack |
| 18.5, 22, 20 | second floor, above bath | 4' 4" E, 5' 10" N, 10' 0" up | 12 x 8 supply duct and 2 in vent |
| 21.2, 22.4, 0.7 | first floor, utility | 7' 0" E, 0' 2" N, 0' 8" up | Return grille, 20 × 20 and 3/4 in cold water |
| 15.25, 27.479, 0.7 | first floor, utility | 1' 1" E, 5' 3" N, 0' 8" up | Water heater, 50 gal and 1 in cold water |
| 15.5, 26.5, 0.7 | first floor, utility | 1' 4" E, 4' 3" N, 0' 8" up | Water heater, 50 gal and 3/4 in cold water |
| 15.5, 27.484, 2.85 | first floor, utility | 1' 4" E, 5' 3" N, 2' 10" up | Water heater, 50 gal and 3/4 in cold water |
| 18.5, 21.8875, 1.2 | first floor, in the wall of bath | 4' 4" E, 5' 8" N, 1' 2" up | Water closet and 3 in waste stack |
| 18.5, 21.8875, 10.75 | second floor, in the wall of bath | 4' 4" E, 5' 8" N, 0' 9" up | Water closet and 3 in waste stack |
| 11, 27.529, 0.7 | first floor, kitchen | 10' 9" E, 11' 4" N, 0' 8" up | 1 in cold water and 2 in waste |
| 16.3, 22.7, 1.5 | first floor, utility | 2' 1" E, 0' 5" N, 1' 6" up | 3/4 in hot water and 1/2 in hot water |
| 22.6, 20.5, 9.5 | second floor, under bath | 8' 5" E, 4' 4" N, 0' 6" down | 2 in waste and lighting cable, size not known |

(`crates/world/tests/call490c.rs` holds the model to this table.) The first
stands in the middle of the wet wall, as near bath as utility: of two rooms as
near, the first in the job. The riser is drawn from the first floor and meets
the vent 1 ft over the second floor's 19: it is said by the level it is at.

## The lines the script checks

- **h1** See through is off as the job opens, on when Clashes is switched on,
  and off again when it is switched off.
- **h2** The sheet's Clashes tab does the same: on there, off when it is left.
- **h3** With the house seen through (X) before Clashes, it stays so after.
- **h4** It is said each time it is switched, and not where the house was seen
  through already. Two lines are kept: the switch's and the Clashes tab's. The VIF
  list says the same words straight after, and the same line twice is kept once.
- **h5** The marks stand for all eleven: the marks of one and the counts of the
  others add to 11, so none is hidden under another and none is in two; at least
  one is a mark with a count.
- **h6** Each mark of one clash says its level and room.
- **h7** A press on the count opens it to as many rows as it says; a second
  press shuts it.
- **h8** A row says both things by their size, and the dollars riding on it.
- **h9** A double-click flies to them: nearer, the marks part.
- **h10** Each of the list's eleven rows says level and room, and under it the
  place off the SW corner.
- **h11** "outside any room" is on neither window.
- **h12** No word on the list is cut at a side.
- **h13** The VIF list marks them as well: the house is seen through there, the
  marks stand for all eleven, and it is off when the list is left. (A job with no
  clash is not seen through for its VIF list: nothing is marked.)
