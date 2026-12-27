# Drawn as it is priced (contract 496D)

`demos/drawnw.sh`, in the window. Two made-up jobs, walls 6 in thick on center lines, 9 ft high, each roof 6 in 12
with its eave 1 ft outside the center lines at 9 ft (two jobs, for the window draws one roof of a job):

| Job | Center lines (ft) | Roof | Priced on its planes |
|---|---|---|---|
| House | 0,0 to 28,20 | hip | south, east and north: "Self-adhered membrane" and then "Laminated shingles, charcoal", by the area; west: "Standing seam panels", of the plane's material, "Copper, 16 oz" |
| Garage | 0,0 to 16,14 | gable, ridge east and west | "Three-tab shingles, brown", by the area |

A 3 by 5 ft window centered 6 ft along the house's south wall, sill 2 ft 6 in; a 3 by 7 ft door centered 14 ft along
it. A water closet in the house, its back to the north.

## The rule for a roof's finish

What a line is, is its own words and then the material it is made of (the plane's, where the line is "of the
material"; the one of the price list it names, where it names one). Where its words name a roofing and no color, the
color is its material's; where it has no material of its own, the plane's material's, then its assembly's, if that
names the same roofing. A line whose words are for something else (a flashing, a drip edge) is still not a roofing,
whatever it is made of.

Where two lines of one plane name two finishes, the surface is, in this order:

1. what is laid over the plane, before a strip along an edge of it (a line worked from an eave, a rake, a valley, a
   hip, a ridge or a wall's length, and from no area);
2. a roofing before a membrane: a membrane under shingles, slate, tile or metal is the layer under them, and is the
   surface only where nothing else is priced;
3. a line that buys or lays the thing before one that is labor alone;
4. the one entered first.

The others are said, "also priced on it and not drawn". A plane with nothing on it but strips along its edges takes its
roof's; a plane with a roofing of its own, a membrane among them, keeps it, as before. A roof
with nothing priced on it is bare, as before.

## Worked by hand

- The west plane: standing seam, copper (183, 115, 59): red over blue by 124. In gray it was (92, 97, 102): blue over red.
- House: shingles, though the membrane is entered first.
- The exposure: a laminated shingle 5 5/8 in, a three-tab 5 in, each Assumed, from its maker's sheet (GAF, Timberline
  HDZ, 5 5/8 in; GAF, Royal Sovereign, 5 in). A line that says its own ("7 in exposure", "5 in to the weather") is
  drawn at that. On the slope 6 in 12 is 1.118: the garage's 8 ft from eave to ridge on plan is 8.94 ft on the slope,
  107.3 in, 21 courses and a part. Course lines lie level, the first at the eave.
- The window on plan, centered 6 ft along: jambs at 4 ft 6 in and 7 ft 6 in. In the plan's heavy pen, 2 lines, the
  jambs, across the wall. In the fine pen, 5: the wall's two faces across the opening, the glass between them, and the
  inner edge of the frame at each jamb, 1 1/4 in in. The wall's heavy outline stops at the jambs. So a cut across the
  wall at the window's middle meets three thin lines with paper between them; through the wall beside it, two heavy.

## What the script checks

1. `buildos finishes`: the words for the roofs, the exposures and where they are from.
2. The color under a patch of the copper plane.
3. Courses, on the house's south and east planes and the garage's south and north: the picture is read at places of the plane, an
   inch apart, along the eave and up the slope. The mean of each row along the eave is taken, and the mean of each
   column up the slope: rows must differ from each other at least 1.5 times as much as columns do, and near by the
   rows' strongest repeat must be the exposure, within 6 %.
4. The plan, cut across the wall in the window: three lines, each with 0.8 or less of the ink of the wall's own two
   beside it (before, three as heavy as the wall's); and near, cut along the wall, four lines, a jamb and its frame at
   each side (before, two).
   The fine pen is 2.2 dots, the wall's 3: at 1.6 this check failed near by, the glass and one face faded to nothing.

## What each picture must show, read by eye

- house/01 the house from the southwest: copper on one plane, shingles in level courses on the next, none of it speckle
  or streaks up the slope. 02 its south plane near; 03 its east hip plane; 04 the copper near, its seams up the slope.
- house/05 the plan; 06 the window and the door near on plan: a window is not a bar and not a door.
- house/07 the water closet: its tank stands on the shelf at the back of its bowl, and the bowl comes back to the tank, with
  no floor seen between them. By hand, 28 in deep and 30 high: the tank 28 x 180/650 = 7.75 in deep, its foot at the rim, 15 in
  up; the bowl 20.25 in, front to tank (`crates/world/tests/forms_496d.rs`).
- garage/01 the garage whole; 02 its south plane; 03 its north plane.
- The roofer's, the plumber's, the finish carpenter's and the homeowner's seats.
