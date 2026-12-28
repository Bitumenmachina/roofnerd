# starterrows: the starter's rows a yard can quote, and a floor framed once (call 402, contract 402L)

Written before it is built. A command-line demonstration (`demos/starterrows.sh`): from
an empty job, the starter comes in (`import assemblies <job> starter`) and a made-up
job is drawn and priced as the starter's assemblies, by the verbs a person uses. The
starter has no prices (Q41): what is checked is what each line orders, and in what.
Every figure here is made up; nothing is from a real job.

## What changes in the starter (`library/sixteen-divisions.csv`)

1. "Framed floor" loses its "Floor framing" line: the joists, the rim and the subfloor
   beside it are the floor's framing, and the floor was framed twice.
2. "Interior partition, 2x6" is added after "Interior partition, 2x4": the same rows
   with 2x6 studs, plates and sills, made of "Stud, 2x6", "Plate, 2x6" and "Sill, 2x6"
   (the materials the outside walls are made of). For a wet wall. The starter goes from
   42 assemblies to 43.
3. Five lines are ordered by the unit they are sold in, at a coverage read on a
   maker's own page. A line carries its share of a roll or a gallon, not a whole one
   (call 408: the model rounds on each line, and the job's whole rolls are owed as a
   rule of the job's total, not built yet). Each coverage is Assumed (the product bought decides),
   sourced to that page by maker and document:

| line | material | ordered by | at | read on |
| Paint, inside face, two coats; Paint, both sides | Paint | gal | 200 SF/gal | Benjamin Moore, Ultra Spec 500 Interior Eggshell T538, Technical Data Sheet (sheet mark T538 US 012725): spread rate 400 to 450 SF a gallon at the recommended film (3.6 to 4.0 mils wet); the low end, 400, halved for two coats. Written first from the product's earlier sheet (N538) as 350 to 400 and 175 SF/gal; call 410 |
| Weather barrier | Weather barrier | roll | 900 SF/roll | DuPont, Tyvek HomeWrap product page, standard sizes: a roll 9 ft by 100 ft |
| Underlayment (asphalt shingle roof, standing seam roof) | Underlayment | roll | 1000 SF/roll | IKO, Stormtite Technical Data Sheet: area a roll 1000 ft2, 48 in by 250 ft; its 4 in side and 6 in end laps are not taken off |
| Vapor barrier under the slab | Vapor barrier | roll | 2940 SF/roll | Stego Industries, Stego Wrap Class A Vapor Retarder (10-Mil) product page: a roll 14 ft by 210 ft, 2,940 ft2 |

Each is one material, so every row that names it gives it the same order (the library
refuses two words for one material): both paint lines are two coats.

## The job, drawn (made up)

A level "ground" at 0 ft, 9 ft high, and a level "upper" at 9 ft, 9 ft high, Assumed.

- **An outside wall** (type "Outside, 6 in", priced as "Exterior wall, 2x6, lap
  siding"): from 0,0 to 30,0, 9 ft high, one window 3 ft by 4 ft at 12 ft along, sill 3
  ft. No roof over it, so no gable.
- **A wet wall** (type "Wet wall, 6 in", priced as "Interior partition, 2x6"): from 40,0
  to 52,0, 9 ft high, no opening.
- **A framed floor** on the upper level (type "Floor, 12 in", priced as "Framed
  floor"): 0,10 to 20,10 to 20,26 to 0,26, 20 ft by 16 ft.
- **A slab** on the ground level (type "Slab, 4 in", priced as "Slab on grade, 4 in"):
  100,50 to 160,50 to 160,110 to 100,110, 60 ft by 60 ft.
- **A roof** from its footprint 100,0 to 160,0 to 160,40 to 100,40 at 6:12, eave 9 ft,
  its east and west edges set to gable: two planes, each 60 ft by 20 ft on plan. The
  roof planes take "Asphalt shingle roof" (`apply ... "roof planes"`).

## The figures, by hand

**The partition of 2x6, 12 ft by 9 ft (r3).** Face and net 12 x 9 = 108 SF; both sides
216 SF. The frame (the program's layout, as `demos/samplejob.md` lays out its 2x4
partition of the same size): a stud at 0, on the eight 16 in centres 1 ft 4 in to 10 ft
8 in, and at 11 ft 10 1/2 in: 10 studs. Plates, one bottom and two top: 3 x 12 = 36 LF.
No opening: no header, no sill.

| line | made of | quantity | waste | ordered |
| Studs, 2x6 at 16 in | Stud, 2x6 | 10 EA | 10 % | 11 EA |
| Plates, 2x6 | Plate, 2x6 | 36 LF | 10 % | 39.6 / 16 = 2.475: 3 pieces |
| Headers, two 2x10 | Header | 0 LF | | |
| Rough sills, 2x6 | Sill, 2x6 | 0 LF | | |
| Gypsum board, both sides | Gypsum board | 216 SF | 10 % | 237.6 / 32 = 7.425: 8 sheets |
| Paint, both sides | Paint | 216 SF | | 216 / 200 = 1.0800 gal |
| Frame the partition | | 108 SF | | |

(Round 1 had these whole: 2 gal, 1 roll, 2 rolls a plane, 2 rolls. Call 408 took
"whole ones only" off the thirteen rows.)

Seven lines, as the 2x4 partition has; the studs, plates and sills are 2x6.

**The framed floor, 20 ft by 16 ft (r2).** Plan area 20 x 16 = 320 SF. The joists span
the short way (16 ft), one at each 16 in along the 20 ft and one inside each edge that
runs with them: 20 / 1 1/3 = 15 spaces, 16 joists. The rim: the two 20 ft edges square
to the joists, 40 LF. Subfloor 320 / 32 = 10 sheets.

| line | before | after |
| Floor framing | 320 SF | (not there) |
| Subfloor | 320 SF, 10 sheets | 320 SF, 10 sheets |
| Floor joists, 2x10 at 16 in | 16 EA | 16 EA |
| Rim joist, 2x10 | 40 LF | 40 LF |
| Frame the floor and lay the subfloor | 320 SF | 320 SF |

Five lines before, four after.

**The outside wall's paint and weather barrier (r4).** Face 30 x 9 = 270 SF; the window
3 x 4 = 12 SF; net 258 SF; no gable. Paint, inside face, two coats: 258 SF / 200 = **1.2900
gal**. Weather barrier, net and gable: 258 + 0 = 258 SF / 900 = **0.2867 roll**.

**A roof plane's underlayment (r5).** Each plane 60 x 20 = 1,200 SF on plan; at 6:12 the
slope factor is (1 + 0.5^2) ^ 0.5 = 1.118034: 1,341.6408 SF. / 1000 = **1.3416
roll** a plane, 2.6833 on the roof.

**The slab's vapor barrier (r6).** 60 x 60 = 3,600 SF / 2,940 = **1.2245 roll**.

## The points the script checks

- **r1** `import assemblies <job> starter` says "set: 43"; the library written out
  (`export assemblies`) has "Interior partition, 2x6" after "Interior partition, 2x4",
  and its "Framed floor" has no "Floor framing" row.
- **r2** the framed floor's lines: no "Floor framing"; Subfloor 10 sheets, joists 16 EA,
  rim 40 LF, the labor 320 SF.
- **r3** the 2x6 partition's lines, to the table above.
- **r4** the outside wall's paint 1.2900 gal and weather barrier 0.2867 roll.
- **r5** each roof plane's underlayment 1.3416 roll.
- **r6** the slab's vapor barrier 1.2245 roll.
- **r7** each of the four materials is ordered at its figure, Assumed, from the maker's
  document named above.
- **r8** `sixteen` is still ea720735ebadb007 (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before call 505, 945f47204b9a39b0 before call 464) (the sample house without the flag is
  priced line by line and takes nothing of the starter).

Red first: on the starter as it was, r1 reads "set: 42", r2 finds "Floor framing", r3
is refused (no such assembly), and r4 to r7 find the lines priced by the SF.

## Round 2 (call 410 point 5 (b), contract 410B): the finish trades' labor, and ceilings as rows

Written before the rows. The sample house's figures for these rows are worked by hand in
`demos/samplejob.md`, round 7; here the rows themselves.

- Each of the four outside walls: "Gypsum board, hung and finished" is named "Gypsum
  board, inside face", nothing else of it moved; three Labor rows by the hour at `unknown
  SF/hr`, Unknown, "no production rate entered", `$?/hr`: "Insulate the wall" (Division
  7), "Hang and finish the board" and "Paint the inside face" (Division 9), on
  `net_area` (since call 464 the board and the paint on `inside_net_area`; insulation stays on `net_area`). 4 x 3 = 12 rows. (Since contract 464L a labor row carries a production rate, Assumed, from a page of a
  guide it names, here and below: 83, 21 and 67 SF/hr; the board and paint of a partition the same; a ceiling 16 and
  67; hardwood laid 31, tile 6. `demos/crew.md` has the table.)
- Each of the two partitions: "Hang and finish the board" and "Paint both sides", the same
  way, on `both_faces_net_area` (`2 * net_area` before call 464), Division 9. 2 x 2 = 4 rows.
- The four rooms that had "Ceiling, gypsum board and paint" ("Room, hardwood floor", "Bath,
  tile floor", "Kitchen", "Laundry or utility room"): that row is four, on `floor_area`,
  Division 9: "Ceiling board" (Material, 10 % waste, by the 32 SF sheet, whole, Known, made
  of Gypsum board), "Ceiling paint, two coats" (Material, 200 SF/gal, a share, Assumed,
  the walls' paint's source, made of Paint), "Hang and finish the ceiling" and "Paint the
  ceiling" (Labor). 4 x 3 = 12 rows more. The table has no column that says what a
  quantity rests on: that a ceiling is taken as flat and as large as the floor is said
  here and in the sample's round, not on the row.
- The same four each gain "Lay the flooring", Labor on `floor_area`, in the flooring's
  division (9 on all four): 4 rows. "Kitchen" gains "Set the cabinets and tops", Labor, 1,
  `unknown hr/EA`, Division 6: 1 row.

208 + 12 + 4 + 12 + 4 + 1 = **241 rows**; still 43 assemblies and 54 materials (the new
rows are made of Gypsum board and Paint, which the starter has; the old ceiling row named
none).

**Points moved**: r3 (the wet wall's lines end "Frame the partition;Hang and finish the
board;Paint both sides"). **Added**: **r9**, the 241 rows and each row above, by its cells;
no "Ceiling, gypsum board and paint" and no "Gypsum board, hung and finished" row left.
Red first: on the starter as it was, r3 and r9 fail.

## Round 3 (call 410 point 5 (c), contract 410C): the roof's members, waste, and what a finisher buys beside the board

Written before the rows. The sample house's figures are worked by hand in `demos/samplejob.md`, round 8; here the rows,
and what they order on this job. Each rate is from `record/research/survey-roof-finish-1219.md`, Assumed, its page named
on the row.

- Two assemblies: "Ridge, board and cap" (goes on a ridge): "Ridge board, 2x10", Material, `true_length`, `$?/LF`,
  Division 6, made of "Ridge board, 2x10", and "Ridge cap and vent" as "Ridge, steel beam and cap" has it; "Hip, rafter
  and cap" (goes on a hip): "Hip rafter, 2x10", the same way, made of "Hip rafter, 2x10", and "Hip cap" as the assembly
  "Hip cap" has it. 4 rows; 43 assemblies to 45. The 2x10 is Assumed (IRC R802.3, an extract: a ridge board, and a hip
  rafter, not less in depth than the cut end of the rafter); the table has no column that says how sure a size in a
  name is, so it is said here and on the divisions page, not on the row.
- Waste, on rows that had none: "Hardwood flooring" 5 % (AHF's solid strip instructions), "Tile flooring" 10 % (a tile
  maker's guidance read from a search extract, not opened: the row says so), "Concrete, 4 in slab" 5 % (NRMCA CIP 31, as
  "Slab concrete" has it). Each Assumed. No row is added.
- Beside each of the ten rows of board (four outside walls, two partitions, four rooms' ceilings), on the board row's
  quantity, Division 9, Assumed, sourced to USG's fastener, compound and tape table: "Joint compound" by the gal at
  `0.0094 gal/SF`, "Joint tape" by the LF at `0.37 LF/SF`, "Board screws" by the lb at `0.0027 lb/SF`, none whole. On
  a partition each says "both sides". 30 rows.
- Before each of the ten paint rows, on its quantity: "Primer, one coat" ("Primer, both sides, one coat" on a
  partition), by the gal at 350 SF/gal, not whole, Assumed (Benjamin Moore N534), made of "Primer", Division 9. 10 rows.
- After each "Tile flooring" row, on `floor_area`: "Thinset mortar" by the bag at 85 SF/bag and "Grout" by the bag at
  177 SF/bag, not whole, Assumed (Custom Building Products' sheet and card). 4 rows.
- After each "Hardwood flooring" row: "Underlayment paper", `floor_area`, by the SF, `$?/SF` (the NWFA's guide names the
  paper; no roll size was found: the row is by the SF). 2 rows.
- The eave's ice barrier of the contract's point 3 is not in: "Ice barrier" is ordered at 200 SF/roll, whole ones, on
  "Asphalt shingle roof, whole roof", and a second row ordering it at 174.69 SF/roll is refused, with both assemblies
  whole (one material is bought one way). The lead's.

241 + 4 + 30 + 10 + 4 + 2 = **291 rows**; 45 assemblies; 54 + 9 = **63 materials**.

**On this job.** The outside wall, 258 SF net: Joint compound 258 x 0.0094 = **2.4252 gal**; Joint tape 258 x 0.37 =
**95.46 LF**; Board screws 258 x 0.0027 = **0.6966 lb**; Primer, one coat 258 / 350 = 0.73714, **0.7371 gal**. The wet
wall, 216 SF both sides: **2.0304 gal**, **79.92 LF**, **0.5832 lb**, 216 / 350 = 0.61714, **0.6171 gal**. The slab,
3,600 SF: Concrete, 4 in slab 3,600 / 81 = 44.4444, 45 CY before; with 5 %, 3,780 / 81 = 46.6667, **47 CY**.

**Points moved**: r1 (`set: 45`), r3 (the wet wall's lines: "Gypsum board, both sides" is followed by its three
finisher rows, and "Primer, both sides, one coat" comes before "Paint, both sides"), r9 (291 rows). **Added**: **r10**,
each new row by its cells, the three waste rows, and what the outside wall, the wet wall and the slab order. Red first:
on the starter as it is, r1, r3, r9 and r10 fail.

## Contract 411D (call 423 point 3, call 429): what moved here

The starter's sheet rows are "Whole ones only" no; tape by the 250 ft roll at 0.00148 roll/SF, compound by the 4.5 gal
pail at 0.002088889 pail/SF (USG's rate over USG's package, both named where they are from). The wet wall's board 216 x
1.10 / 32 = 7.425 sheet, printed at two places 7.42 (was 8.00); the outside wall's 258 SF: 0.5389 pail, 0.3818 roll (was
2.4252 gal, 95.46 LF); the wet wall's 216 SF: 0.4512 pail, 0.3197 roll (was 2.0304 gal, 79.92 LF). Points moved: r3, r9
(the board's and the ceiling's rows read "no"), r10.

## Round 4 (contract 410D): the ceiling under the roof, the roofer's rows, the slab's yards and a plane's sheathing

Written before the rows. The sample's figures are in `demos/samplejob.md`, round 9; here the rows and what they order on
this job.

- "Ceiling under a roof" (goes on a floor), 4 rows: "Ceiling joists, 2x8 at 16 in", Material, `joists`, `$?/EA`,
  Division 6, made of "Joist, 2x8"; "Attic insulation, blown, R-49", Material, `plan_area`, by the bag at 39.9 SF/bag, not
  whole, Assumed (Owens Corning's AttiCat PINK page, its coverage chart at R-49), Division 7, made of "Attic insulation,
  blown"; "Frame the ceiling" (Division 6) and "Blow the attic" (Division 7), Labor, `plan_area`, hr, `unknown SF/hr`
  (40 and 62 SF/hr since contract 464L).
  No subfloor, no rim.
- "Roof edges and flashing" (goes on a whole roof), 3 rows: "Drip edge" and "Ice barrier, eaves and valleys" cell for
  cell as "Asphalt shingle roof, whole roof" has them (one material is bought one way: the drip edge by the 9.8333 LF
  piece, whole; the ice barrier by the 200 SF roll, whole, its two figures 3 ft); "Pipe boots", Material, `boots`,
  `$?/EA`, made of "Pipe boot", its figure `boots = unknown EA`, Unknown, "how many is the job's to say: give the count".
- "Slab on grade, 4 in": "Gravel base, 4 in" and "Concrete, 4 in slab" whole ones only **no**.
- "Asphalt shingle roof" and "Standing seam roof": "Roof sheathing" takes **10 %**, Assumed, "cuts at the hips and
  valleys: the estimator's allowance; no standard sets it".

291 + 4 + 3 = **298 rows**; 45 + 2 = **47 assemblies**; 63 + 2 = **65 materials**.

**On this job.** The slab, 3,600 SF: its concrete 3,780 / 81 = **46.6667 CY** on the line (it read 47.00, whole); read from `show`, at four places (the sheet of a job with no price prints two, 46.67). Drawn
beside the rest, on a level "attic" at 18 ft, a floor 24 ft by 16 ft (0,30 to 24,46) priced as "Ceiling under a roof":
the joists run the short way, 24 / (16 / 12) = 18 spaces, **19 joists of 16 ft**, 304 LF; 384 SF; 384 / 39.9 = **9.6241
bag**; the two labor lines have no rate and no hours. A porch roof 30 ft by 12 ft (200,0 to 230,12), 6:12, gables at
its two short ends, priced as "Roof edges and flashing": eaves 2 x 30 = 60 LF; each of four rakes on the slope
sqrt(6^2 + 3^2) = 6.7082, 26.8328 LF; drip edge (60 + 26.8328) / 9.8333 = 8.8305, **9 pieces** whole on the line (the row buys it whole, as the whole shingle roof does; the hand first wrote 8.8305 and the run said 9: a slip of the hand, the row is "whole ones only" yes); ice barrier 60 x 3 = 180 SF
/ 200 = 0.9, **1.00 roll** whole; pipe boots no quantity, Unknown. Its planes are priced as nothing, so no "counted
twice" is said.

**Points moved**: r1 (`set: 47`), r9 (298 rows), r10 (the slab's 46.6667 CY). **Added**: **r11**, the new rows by their
cells, the four rows changed, and what the ceiling and the porch roof order. Red first: on the starter as it is, r1,
r9, r10 and r11 fail.

## Round 5 (contract 452B2, call 452): the waste the books carry, and two names for two rows

No row is added or taken out: 298 rows, 47 assemblies, 65 materials. The waste is Assumed on each row and names where it
is from (`record/research/survey-practice-1224.md`, section 3): lap siding 10 % (2 rows), weather barrier 10 % (4), wall
sheathing 5 % (4), subfloor 5 % (1), underlayment 10 % (2). Roof sheathing keeps the 10 % it had. The shingles of
"Asphalt shingle roof" are bought as the whole roof's are, 15 %, 3 bundles to the square; the row's quantity is `squares`,
the plane's own area in squares, so that a bundle to the square can be read against it. A plane's line is its share, and
whole bundles are bought once for the job, as its sheathing's sheets are, not plane by plane. A price typed by the
square is taken: at 3 bundles to the square $105.00 is $35.00 a bundle, and so is $1.05 by the SF
(100 SF to the square), $9.45 by the SY or $1,050.00 by the MSF; by a unit that is not an area it is refused, and those
it takes are named.
On each partition the paint is "Interior paint, both sides" and its labor "Paint the partition" (they were "Paint, both
sides" and "Paint both sides", one name to the program).

**On this job.** Subfloor 320 / 32 x 1.05 = **10.50 sheet** (10.00). Weather barrier 258 / 900 x 1.10 = 0.31533, **0.3153
roll** (0.2867). Underlayment, each plane 1,341.6408 / 1000 x 1.10 = 1.47580, **1.4758 roll** (1.3416). Shingles, each plane
13.4164 SQ x 1.15 = 15.4289, x 3 = **46.2867 bundles**; the two 92.5734, **93 bundles** bought.

**Points moved**: r2, r4, r5, and the two names in r3 and r9. **Added**: **r12**, every row of those kinds by its waste, the
plane's shingles beside the whole roof's, the paint's names,
the 93 bundles the yard is asked for and the price by the square. Red first: on the starter as it was, r12 fails.
