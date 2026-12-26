# roofw: a roof priced once, and a roof drawn with its eaves (calls 100 and 487)

A window demonstration: the real program, a real pointer and keyboard, made-up jobs.

    tools/window-run.sh roofw

## 1. A roof priced once (call 100)

As `demos/roofw.sh` says in its first part: a hip roof 40 ft by 26 ft made at the command line, an
assembly given to one plane, a price and a rate typed once. The roof is made by the command line's
`roof`, which takes the eave line itself, so no figure of this part moves by call 487.

The rate (call 489): the starter's laying row brings 27 SF/hr to every plane, so the 2 hr/SQ typed on
plane 1 goes to the other three because they "had the same rate", not because they had none; the
hours are as before, 380.25 SF x 0.02 = 7.6050 hr and 183.0833 x 0.02 = 3.6617 hr.

The price (contract 452B2; worked by hand, the window not run): the starter's shingles by the plane are bought by the bundle, 3 to the
square, with 15 % waste. The step types 105/SQ, as a roofer prices them: it is taken, and works to $35.00 a bundle. 3.8025 SQ is
13.1187 bundles, $459.15 ($399.26 before); 1.8308 SQ is 6.3162 bundles, $221.07 ($192.23).

## 2. A roof drawn on walls (call 487 point 2, contract 487R)

Written before it is built. The job, made at the command line: one level, 8 ft high; four 6 in walls
on center lines 40 ft by 26 ft, so 40.5 by 26.5 to their outside faces.

In the window: the Roof tool, "6:12, 8 ft" typed and the third field, Overhang, left as the tool offers
it, 1 ft; each corner of the walls clicked and the first again; 3D; saved.

| | By hand | Before call 487 |
|---|---|---|
| eave line on plan | (40.5 + 2) by (26.5 + 2) = 42.5 by 28.5 | 40 by 26 |
| area | 1,211.25 x 1.118034 = 1,354.22 SF | 1,162.76 SF |
| eaves | 2 x (42.5 + 28.5) = 142 LF | 132 LF |
| ridge | 42.5 - 28.5 = 14 LF | 14 LF |
| hips | 4 x 14.25 x 1.5 = 85.5 LF | 78 LF |
| overhang at each eave (`trim`) | 1 ft | none: the edge 0.25 ft inside the face |

- **e1** The bar has a field "Overhang", and it reads 1 ft with nothing typed in it.
- **e2** The window says "overhang 1 ft".
- **e3** The saved job's roof is the table's, and is the same, figure for figure, as the roof the
  command line's `roof` makes at the corners worked by hand, (-1.25, -1.25) to (41.25, 27.25).
- **e4** `trim` reads 1 ft of overhang on each of the four eaves, off the wall under it.
- **e5** The outline is Assumed and says "overhang 1 ft from the walls' outside face, the tool's
  starting figure".
- **e6** The picture in 3D, read by a person: the roofing goes past the walls on every side, its edge
  runs along each eave, and no wall top shows above it. (Measured, not looked at, in the window
  crate's `no_wall_top_stands_above_the_roofing`: 6 in under at the outside face.)
