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
| Form and place the wall (both faces) | FM table 8-5, p. 8-5: wall forms 4 to 8 ft 10.5 to 100 SF; table 8-1, p. 8-3 | an 8 in wall: 0.105 + 0.0123 CY x 0.40 = 0.110, 9.1 | 9 SF/hr |
| Form, place and strip (a pad) | FM table 8-2, p. 8-3: a 5 ft x 5 ft x 18 in footing's forms 8.5 to 100 SF; table 8-1, p. 8-3 | 30 SF and 1.389 CY: (2.55 + 0.556) / 1.389 = 2.236 hr/CY, 0.447 | 0.45 CY/hr |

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
| Frame and sheathe, south and north | 240 SF each | 15 | 16 each | 880.00 each |
| Frame and sheathe, east and west | 160 SF each | 15 | 10.6667 each | 586.67 each |
| Frame the partition | 160 SF | 30 | 5.3333 | 293.33 |
| Frame the floor | 600 SF | 21 | 28.5714 | 1,571.43 |
| Sheathe the roof, two planes | 335.41 SF each | 50 | 6.7082 each | 368.95 each |
| Set the window | 1 | 2.5 hr | 2.5 | 137.50 |
| Hang the door | 1 | 4 hr | 4 | 220.00 |
| **6 Wood and Plastics** | | | 107.1545 | **5,893.50** |
| Insulate, south (240 - 15) | 225 SF | 83 | 2.7108 | 130.12 |
| Insulate, north | 240 SF | 83 | 2.8916 | 138.80 |
| Insulate, east and west | 160 SF each | 83 | 1.9277 each | 92.53 each |
| Underlayment and shingles, two planes | 335.41 SF each | 27 | 12.4226 each | 596.28 each |
| **7 Thermal and Moisture Protection** | | | 34.3030 | **1,646.54** |
| Board, south; north; east and west | 225; 240; 160 each | 21 | 10.7143; 11.4286; 7.6190 each | 557.14; 594.29; 396.19 each |
| Paint, south; north; east and west | 225; 240; 160 each | 67 | 3.3582; 3.5821; 2.3881 each | 174.63; 186.27; 124.18 each |
| Board, the partition (2 x (160 - 21)) | 278 SF | 21 | 13.2381 | 688.38 |
| Paint, the partition | 278 SF | 67 | 4.1493 | 215.76 |
| **9 Finishes** | | | 66.4848 | **3,457.21** |

Lines of labor: 16 on the outside walls (four each), 3 on the partition, 1 on the floor, 4 on the roof, the window's and
the door's: 26, 10 of them the carpenters', 6 division 7's and 10 the finishers'. Before the first rate, 26 with hours and
no dollars. (Hours are added at the four places each line shows.)

All the labor: **$10,997.25**, with no labor line left without a price. (The materials have no price: none was entered.)

## c3. A rate on the line stands over the crew's

$70 an hour typed on the floor's framing: 28.571429 x 70 = **$2,000.00**, and the line says its own rate stands over the
crew's $55.00/hr. The rate marked unknown on the line again: back to $1,571.43.

## c4. A price list's row by the hour that names a trade

A list with "Finishes", hr, $54 and "Stud, 2x4", EA, $4: the first sets that crew's rate, 9 Finishes from $52 to $54:
each line's hours x 54, to the cent, come to **$3,590.18**; the second is a price as before. A row "Helper", hr, names no
trade and is refused, and is told how a trade is named.

Board 11.428571 x 54 = 617.14, 10.714286 x 54 = 578.57, 7.619048 x 54 = 411.43 twice; paint 3.582090 x 54 = 193.43,
3.358209 x 54 = 181.34, 2.388060 x 54 = 128.96 twice; partition 13.238095 x 54 = 714.86, 4.149254 x 54 = 224.06. The sum:
617.14 + 578.57 + 822.86 + 193.43 + 181.34 + 257.92 + 714.86 + 224.06 = 3,590.18.

## c5. The table out and back

Written as a CSV it has a row for each of the sixteen divisions' trades; brought into a second copy of the job with no
rate, every dollar is the same and the CSV written again is the same file. The database workbook has it as the tab
"Crew rates", and gives it back the same way.

## c6. An older job

A job saved with no crew rates has nothing of them in it, opens, prices as it did, and is saved without them. The made-up
whole house (`buildos sixteen`) and its printed estimate keep their checksums.
