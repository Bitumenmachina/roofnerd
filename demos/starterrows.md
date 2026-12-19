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
| Headers, two plies | Header | 0 LF | | |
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
| Rim joist | 40 LF | 40 LF |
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
- **r8** `sixteen` is still 880d9fd3c364b5f7 (the sample house without the flag is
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
  `net_area`. 4 x 3 = 12 rows.
- Each of the two partitions: "Hang and finish the board" and "Paint both sides", the same
  way, on `2 * net_area`, Division 9. 2 x 2 = 4 rows.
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
