# Walls drawn as solid bands are found as the walls they are (call 358)

Written before the mend. The script is `demos/bandwalls.sh`; the sheet is drawn by
`demos/bandwalls.py`. Every size is invented.

## Why

Many architects' sheets draw a new wall as a solid grey band: a filled shape, cut at
every door and window, mitred or run through at a corner. A person sees the bands
first and knows the walls at a glance. The finder as it is throws that away: the
reader keeps a filled shape's edges as loose lines, and the finder looks for pairs of
lines that lie alongside. A band cut at an opening and mitred at a corner pairs
badly; a shelf's two long lines pair well. On a real sheet drawn this way the walls
found looked nothing like the walls drawn.

## The made-up sheet

A page 1224 pt by 792 pt at 1/4" = 1'-0" (18 pt to the foot, so 68 ft by 44 ft). Places
below are in feet, east and north of the building's south-west outside corner, which
is at page point (180, 150). Outside walls are 6 in thick, partitions 4 in. Every new
wall is a shape filled 50 % grey and stroked black; nothing else on the sheet is
filled grey.

The building is 30 ft by 14 ft outside.

| Wall | Drawn as | Area of fill |
|---|---|---|
| West, x 0 to 0.5 | two bands: y 0.5 to 5, and y 9 up to a mitre at the north-west corner (13.5 on its inside line, 14 on its outside); the 4 ft between is a window, two thin lines across the gap | 2.25 + 2.375 = 4.625 SF |
| North, y 13.5 to 14, west part | one band from the mitre (x 0 at its outside line, 0.5 at its inside) to x 4 | 1.875 SF |
| North, east part, and East | **one shape, an L**: y 13.5 to 14 from x 7 to 30, turning down x 29.5 to 30 to y 0.5. The 3 ft between x 4 and 7 is a door, its leaf and swing drawn as a thin line and an arc | 11.5 + 6.5 = 18.0 SF |
| South, y 0 to 0.5 | two bands, run through at both corners: x 0 to 7 and x 13 to 30. The 6 ft between is a bay's mouth | 3.5 + 8.5 = 12.0 SF |
| Bay, 2 ft out to the south | front y -2 to -1.5, as two bands x 7 to 8.5 and x 11.5 to 13 with a 3 ft window between; returns x 7 to 7.5 and x 12.5 to 13, y -1.5 to 0 | 4 × 0.75 = 3.0 SF |
| Partition, x 20 to 20 ft 4 in | two bands: y 0.5 to 3 and y 5.5 to 13.5; the 2 ft 6 in between is a door | 0.8333 + 2.6667 = 3.5 SF |
| Partition, y 8 to 8 ft 4 in | one band, x 20 ft 4 in to 29.5 | 3.0556 SF |

**Drawn as new wall: 46.06 SF** (4.625 + 1.875 + 18.0 + 12.0 + 3.0 + 3.5 + 3.0556).

Also on the sheet, and not new walls:

- **A shelf**: two thin black lines 10 in apart and 8 ft long, inside the big room
  under the north wall (y 12.4 and y 13 ft 2 4/5 in, x 9 to 17).
- **A counter's back**: two thin lines 4 in apart and 5 ft long in the south-east
  room against the east wall (x 28.9 and x 29 ft 2 4/5 in, y 2 to 7).
- **The standing house**, east of the building: two walls drawn as two thin lines
  8 in apart with light diagonal hatching between them, an L from (30, 14) 12 ft east
  and then 10 ft south.
- **A wall to come down**: two dashed lines 6 in apart, 8 ft long, in the big room.
- Dimension lines with ticks, 2 ft and 3 ft outside the bay's front and the west
  wall, and the room names as lettering.

## What a person counts

Ten new walls: west, north, east, south-west piece, south-east piece, the bay's
front and its two returns, and the two partitions. Four openings: the west window
(4 ft), the north door (3 ft), the bay's window (3 ft), the partition's door
(2 ft 6 in). The bay's mouth is not an opening: walls turn off at both its ends.

## The lines of the check

- **b0, red first.** On the finder as it is (the programs frozen before the mend),
  the same sheet and the same checks: the script is run and its reply kept as
  `demos/bandwalls-before.txt`. It must fail b1 or b3; if it passes both, the sheet
  is not drawn the way the fault is and is made harder (door leaves and arcs at
  every gap, casework, dimension ticks) until it does, with what was added said
  here. (As run: red at b1, b2, b3 with 93.1 % covered, and b6; nothing was added.)
- **b1, the bands are the walls.** Ten sound walls on the bands, no more: each
  band or run of bands above has one wall on it, its thickness within 1 in (6 in
  outside, 4 in partitions), its two faces within 1 in of the band's long sides,
  its length within a wall's thickness of the run as drawn (west 14, north 30,
  east 14, south-west 7, south-east 17, bay front 6, returns 2 each, partitions
  13 and 9 ft 2 in).
- **b2, an opening is in one wall.** The west, north, bay-front and N-S partition
  walls are each one wall, not two, and each says its opening: where along the wall
  and how wide, within 1 in (4 ft, 3 ft, 3 ft, 2 ft 6 in). The bay's mouth is said
  as no opening.
- **b3, the two shares.** Worked on a 1 in grid over the sheet: of the 46.06 SF
  drawn as new wall, the found sound walls' bodies cover at least 95 %; of the found
  sound walls' area west of x 30, at most 5 % lies on no band.
- **b4, what is not a wall is not sound.** The shelf and the counter's back are
  each either not found or found in doubt, and the reply says why in plain words.
  The dashed pair is not found, as today.
- **b5, the standing house as it was.** The two hatched walls east of the building
  are found at the same places and thicknesses as before the mend
  (`bandwalls-before.txt`), and none of them is less sure than it was (call 359:
  the east one was in doubt as meeting no wall and is sound now that it meets the
  north one at their corner).
- **b6, every value Assumed and sourced.** Each found wall's thickness and place
  says Assumed, from the sheet, and that it was read from a filled band.
- **b7, a sheet with no bands is found as before.** `demos/wallruns.sh`,
  `demos/findwalls.sh` and `demos/planwalls.sh` pass unchanged, and the plans'
  tests pass with no expectation moved.
- **b8, the picture.** `demos/captured/bandwalls/found.png`: the sheet's bands in
  grey, the found walls drawn over them (sound in one colour, in doubt in another,
  openings marked). Read by a person: the found walls look like the walls drawn.
