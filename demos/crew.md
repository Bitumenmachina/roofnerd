# One rate a crew, and how fast the starter's crews go (contract 464L)

Written before it was built. Every job, name and dollar here is made up. Script: `demos/crew.sh`.
The tests on the same figures: `crates/cli/tests/call464l.rs`.

A labor line in hours has a **trade**: its division's, unless the line names another. The job holds a table of
**crew rates**, one a trade: what one hour of one worker of that trade costs. A rate entered there prices every
labor line of the trade. A rate on the line itself stands over it, and the line says so. A crew with no rate entered
prices nothing, and its lines wait as they did.

## The starter's production rates

Each is Assumed, and says "starter, to be confirmed" and the guide and page it was worked from. A guide gives
man-hours to so many; the row gives what one worker does in an hour, to a round figure. The two guides:

- **FM**: US Army FM 5-412, Project Management, June 1994, <https://archive.org/details/fm-5-412-project-management-1994>
- **USDA**: Farmers Home Administration, Guide for Estimating Construction Costs, July 1955,
  <https://archive.org/details/CAT10507897>

| Starter row | Guide | Worked | Rate |
|---|---|---|---|
| Frame the floor and lay the subfloor | FM table 9-1, p. 9-3: joists 25 to 1,000 bd ft; table 9-6, p. 9-6: subfloor 16 to 1,000 SF | 2x10 at 16 in is 1.25 bd ft/SF: 0.03125 + 0.016 = 0.04725 hr/SF, 21.2 | 21 SF/hr |
| Frame and sheathe the wall (2x6) | FM table 9-1, p. 9-3: wall frames and plates 45 to 1,000 bd ft; table 9-2, p. 9-3: plywood 16 to 1,000 SF | 2x6 at 16 in and three plates on 8 ft is 1.125 bd ft/SF: 0.050625 + 0.016 = 0.066625, 15.0 | 15 SF/hr |
| Frame the partition, 2x4 | FM table 9-1, p. 9-3 | 0.75 bd ft/SF: 0.03375, 29.6 | 30 SF/hr |
| Frame the partition, 2x6 | FM table 9-1, p. 9-3 | 1.125 bd ft/SF: 0.050625, 19.8 | 20 SF/hr |
| Frame the ceiling | FM table 9-1, p. 9-3: ceiling joists 25 to 1,000 bd ft | 2x8 at 16 in is 1 bd ft/SF: 0.025, 40 | 40 SF/hr |
| Sheathe the roof | FM table 9-2, p. 9-3: plywood roof decking 20 to 1,000 SF | 50 | 50 SF/hr |
| Hang the siding | FM table 9-2, p. 9-3: narrow bevel siding 48 to 1,000 SF | 20.8 | 21 SF/hr |
| Insulate the wall | FM table 9-3, p. 9-4: batts 12 to 1,000 SF | 83.3 | 83 SF/hr |
| Blow the attic | FM table 9-3, p. 9-4: loose rock wool 16 to 1,000 SF | 62.5 | 62 SF/hr |
| Hang and finish the board | FM table 9-4, p. 9-4: plasterboard with tape, walls 48 to 1,000 SF | 20.8 | 21 SF/hr |
| Hang and finish the ceiling | FM table 9-4, p. 9-4: ceilings 64 to 1,000 SF | 15.6 | 16 SF/hr |
| Install base and trim | FM table 9-4, p. 9-4: two-member baseboard 72 to 1,000 LF | 13.9 | 14 LF/hr |
| Paint the inside face, both sides, the ceiling | FM table 9-8, p. 9-7: roller on plasterboard 5 to 1,000 SF a coat | a primer and two coats: 15, 66.7 | 67 SF/hr |
| Lay the flooring, hardwood | FM table 9-6, p. 9-6: 32 to 1,000 SF | 31.25 | 31 SF/hr |
| Lay the flooring, tile | FM table 10-3, p. 10-3: paper-backed floor tile 160 to 1,000 SF | 6.25 | 6 SF/hr |
| Lay underlayment and shingles; Lay the roof | FM table 11-3, p. 11-3: asphalt shingles 30 to 1,000 SF; table 11-2, p. 11-2: felt 7 | 37: 27.0 SF, 0.27 SQ | 27 SF/hr; 0.27 SQ/hr |
| Set the window | USDA p. 38: 2.5 each, with frame, sash, trim and hardware | | 2.5 hr/EA |
| Hang the door, entry; interior | USDA p. 38: exterior 5.5 each, interior 4 each, with frame, trim and hardware | | 5.5 hr/EA; 4 hr/EA |
| Set the post | USDA p. 39: a plain porch post 1 each | | 1 EA/hr |
| Place the footing concrete | FM table 8-1, p. 8-3: placed direct into forms 0.40 to the CY | 2.5 | 2.5 CY/hr |
| Place the wall concrete (call 483: the wall's forms are the one subcontract line) | FM table 8-1, p. 8-3: placed direct into the forms 0.40 man-hour to the CY | the strip footing's | 2.5 CY/hr |
| Place the pad concrete (call 483: the pad's forms are the one subcontract line) | FM table 8-1, p. 8-3: placed direct into the forms 0.40 man-hour to the CY | the strip footing's | 2.5 CY/hr |

**Not found, and left Unknown** ("no production rate entered"): Shore the floor above; Set the cabinets and tops (the
guide goes by the cabinet, the row is a whole kitchen); Set the beam (the guide goes by the board foot, and the row does
not say the beam's size); Lay the insulation and membrane (a single-ply sheet is in neither guide); Set in place (any
piece of equipment).

By hand: 61 labor rows, 5 of them Unknown, 56 with a rate.

## c1. The partition he worked by hand: wall 4

A wall 23 ft 5 1/2 in long and 8 ft high is 187.67 SF (23.458333 x 8 = 187.666667). As the starter's 2x4 partition its
framing goes at 30 SF/hr: 6.2556 hr. The carpenters' rate is entered once, $55 an hour: 6.255556 x 55 = **$344.06**.
Before the rate is entered the line has its 6.2556 hr and no dollars.

## c2. A small house priced by three entries

30 ft by 20 ft, 8 ft walls, drawn on their lines. Outside walls: "Exterior wall, 2x6, stucco". One 20 ft partition
across it: "Interior partition, 2x4". One window 3 ft by 5 ft in the south wall; one interior door 3 ft by 7 ft in the
partition. A framed floor, 600 SF. A gable roof at 6:12 with no overhang, two planes of 30 x 10 x 1.118034 = 335.41 SF
each: "Asphalt shingle roof". The window's and the door's labor is given to the carpenters (trade "6 Wood and
Plastics"); every other line's trade is its division's. Then three rates: carpenters (6) $55, division 7 $48,
finishes (9) $52. All made up.

| Line | Quantity | Rate | Hours | Dollars |
|---|---|---|---|---|
| Frame and sheathe, south and north (outside face, 30.5 LF) | 244 SF each | 15 | 16.2667 each | 894.67 each |
| Frame and sheathe, east and west (outside face, 20.5 LF) | 164 SF each | 15 | 10.9333 each | 601.33 each |
| Frame the partition | 160 SF | 30 | 5.3333 | 293.33 |
| Frame the floor | 600 SF | 21 | 28.5714 | 1,571.43 |
| Sheathe the roof, two planes | 335.41 SF each | 50 | 6.7082 each | 368.95 each |
| Set the window | 1 | 2.5 hr | 2.5 | 137.50 |
| Hang the door | 1 | 4 hr | 4 | 220.00 |
| **6 Wood and Plastics** | | | 108.2211 | **5,952.16** |
| Insulate, south (244 - 15) | 229 SF | 83 | 2.7590 | 132.43 |
| Insulate, north | 244 SF | 83 | 2.9398 | 141.11 |
| Insulate, east and west | 164 SF each | 83 | 1.9759 each | 94.84 each |
| Underlayment and shingles, two planes | 335.41 SF each | 27 | 12.4226 each | 596.28 each |
| **7 Thermal and Moisture Protection** | | | 34.4958 | **1,655.78** |
| Board, south; north; east and west (inside faces) | 218; 233; 156 each | 21 | 10.3810; 11.0952; 7.4286 each | 539.81; 576.95; 386.29 each |
| Paint, south; north; east and west | 218; 233; 156 each | 67 | 3.2537; 3.4776; 2.3284 each | 169.19; 180.84; 121.08 each |
| Board, the partition (2 x (156 - 21)) | 270 SF | 21 | 12.8571 | 668.57 |
| Paint, the partition | 270 SF | 67 | 4.0299 | 209.55 |
| **9 Finishes** | | | 64.6085 | **3,359.65** |

Since call 464 the board and paint are measured on the faces indoors. South and north: 30 - 0.5 (the corners) - 0.375
(the partition's tee) = 29.125 LF x 8 = 233 SF, the south less its 15 SF window: 218. East and west: 19.5 x 8 = 156.
The partition: two faces 19.5 x 8 = 156 each, each less the 21 SF door: 270. (Before it: 225, 240, 160 and 278 SF;
Finishes 3,457.21, all the labor 10,997.25.)

Since call 521 an outside wall's frame, sheathing and batts are by the SF to its outside face (call 525): the walls are
drawn on their center lines and are 6 in thick, so south and north are 30.5 LF, 244 SF, and east and west 20.5 LF,
164 SF. (Before it: 240 and 160 SF; division 6 by the carpenters 5,893.50, division 7 1,646.54, all the labor
10,899.69.) The partition's frame is on its own line as it was.

Lines of labor: 16 on the outside walls (four each), 3 on the partition, 1 on the floor, 4 on the roof, the window's and
the door's: 26, 10 of them the carpenters', 6 division 7's and 10 the finishers'. Before the first rate, 26 with hours and
no dollars. (Hours are added at the four places each line shows.)

All the labor: **$10,967.59**, with no labor line left without a price. (The materials have no price: none was entered.)

## c3. A rate on the line stands over the crew's

$70 an hour typed on the floor's framing: 28.571429 x 70 = **$2,000.00**, and the line says its own rate stands over the
crew's $55.00/hr. The rate marked unknown on the line again: back to $1,571.43.

## c4. A price list's row by the hour that names a trade

A list with "Finishes", hr, $54 and "Stud, 2x4", EA, $4: the first sets that crew's rate, 9 Finishes from $52 to $54:
each line's hours x 54, to the cent, come to **$3,488.83**; the second is a price as before. A row "Helper", hr, names no
trade and is refused, and is told how a trade is named.

Board 11.0952 x 54 = 599.14, 10.3810 x 54 = 560.57, 7.4286 x 54 = 401.14 twice; paint 3.4776 x 54 = 187.79,
3.2537 x 54 = 175.70, 2.3284 x 54 = 125.73 twice; partition 12.8571 x 54 = 694.28, 4.0299 x 54 = 217.61. The sum:
599.14 + 560.57 + 802.28 + 187.79 + 175.70 + 251.46 + 694.28 + 217.61 = 3,488.83.

## c5. The table out and back

Written as a CSV it has a row for each of the sixteen divisions' trades; brought into a second copy of the job with no
rate, every dollar is the same and the CSV written again is the same file. The database workbook has it as the tab
"Crew rates", and gives it back the same way.

## c6. An older job

A job saved with no crew rates has nothing of them in it, opens, prices as it did, and is saved without them. The made-up
whole house (`buildos sixteen`) and its printed estimate keep their checksums.
