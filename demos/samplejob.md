# samplejob: the sample whole house made the way a job is made (call 399, contract 399D)

Written before it is built. A command-line demonstration (`demos/samplejob.sh`): it
drives `buildos` from `sixteen <file> --assembled`, the same house as `sixteen`
priced from the starter's assemblies and a made-up price list. Every name and price
is made up; no yard, price or job here is a real one.

## How the house is priced

The starter comes in (`import assemblies ... starter`'s road), and each thing takes
the starter assembly that fits it by the verbs a person uses: a wall, floor, door or
window type `priced_as` an assembly; rooms, roof planes, eaves, ridges and hips by
their kind; the ground floor's outside walls, the bath, the kitchen, the utility
room, each run, fixture and piece of equipment by `apply` on the thing. A Material
line of the starter that names no material is made of one of its own name (the
`material` verb, then `made_of`). Three made-up yards' lists come in by `import
prices --supplier`; a yard's price is Known, sourced to its list. Every other price,
wage and production rate is the estimator's own, Assumed, "made-up price book".
Where the starter has no assembly (the elbows, the registers and grilles, and on the
job the superintendent, site clearing, driveway, sauna and elevator), the thing
keeps the line `sixteen` gives it.

The made-up prices used below (by hand, from the lists of the contract's notes):

| material | bought by | price | whose |
| Stud, 2x6 | EA | $6.85 | Cedar Flats Lumber (made up), the first list in |
| Stud, 2x4 | EA | $4.15 | Cedar Flats |
| Plate, 2x6 | piece of 16 LF | $13.60 | Cedar Flats |
| Plate, 2x4 | piece of 16 LF | $8.90 | Cedar Flats |
| Header | LF | $3.95 | Cedar Flats |
| Sill, 2x6 | LF | $0.86 | Cedar Flats |
| Wall sheathing | sheet of 32 SF | $21.40 | Cedar Flats |
| Gypsum board | sheet of 32 SF | $14.20 | Cedar Flats (Harlow quotes $13.85, North Fork $14.60, beside it) |
| Lap siding | SF | $4.35 | North Fork Millwork (made up), the only one to quote it |
| Corner board | LF | $2.85 | North Fork |
| Weather barrier | SF | $0.22 | the estimator's, Assumed |
| Batt insulation | SF | $0.95 | the estimator's, Assumed |
| Paint | SF | $0.42 | the estimator's, Assumed |

Labor (the estimator's, Assumed): Frame and sheathe the wall 40 SF/hr at $58/hr;
Hang the siding 30 SF/hr at $54/hr; Frame the partition 60 SF/hr at $58/hr.
Stone veneer wainscot, 3 ft: $95/LF on the line (Assumed).

## The east wall of the first floor (wall-0011)

28 ft long, 10 ft high (it runs up to the second floor), 2x6 at 16 in; two windows:
the front window 4 ft by 5 ft from 5 ft along, sill 2 ft 6 in; the back window 3 ft
by 4 ft from 22 ft along, sill 3 ft 6 in. Assembly "Exterior wall, 2x6, lap siding
over a stone wainscot".

- face 28 x 10 = 280 SF; openings 4 x 5 + 3 x 4 = 32 SF; net 248 SF; no gable.
- below the 3 ft wainscot: 28 x 3 = 84 SF, less the front window's 4 ft by 6 in under
  3 ft = 2 SF: 82 SF. Siding: 248 - 82 = 166 SF.
- the frame (the program's layout, `framing::frame`, laid out by hand): a stud at
  each end and on each 16 in centre: 0, then 1 ft 4 in, 2 ft 8 in ... 26 ft 8 in
  (twenty), and 27 ft 10 1/2 in: 22 places. Three fall in the front window (at 5 ft
  4 in, 6 ft 8 in, 8 ft), two in the back one (22 ft 8 in, 24 ft): each of the five
  is a cripple above the header and one below the sill, 10 cripples; 17 whole studs.
  A king and a jack each side of each window: 4 kings, 4 jacks. 17 + 10 + 4 + 4 = 35.
- plates: one bottom and two top, 3 x 28 = 84 LF. Headers, jack to jack: (4 + 2 x
  1 1/2 in) + (3 + 2 x 1 1/2 in) = 4.25 + 3.25 = 7.5 LF; two plies: 15 LF. Sills:
  4 + 3 = 7 LF.

| line | quantity | waste | ordered | price | amount |
| Studs, 2x6 at 16 in | 35 EA | 10% | 38.5, whole studs: 39 EA | $6.85 | $267.15 |
| Plates, 2x6 | 84 LF | 10% | 92.4 / 16 = 5.775: 6 pieces | $13.60 | $81.60 |
| Headers, two plies | 15 LF | | 15 LF | $3.95 | $59.25 |
| Rough sills, 2x6 | 7 LF | | 7 LF | $0.86 | $6.02 |
| Wall sheathing | 280 SF | | 280 / 32 = 8.75: 9 sheets | $21.40 | $192.60 |
| Weather barrier | 248 SF | | 248 SF | $0.22 | $54.56 |
| Batt insulation | 248 SF | | 248 SF | $0.95 | $235.60 |
| Lap siding | 166 SF | | 166 SF | $4.35 | $722.10 |
| Corner boards | see below | | | $2.85 | see below |
| Stone veneer wainscot, 3 ft | 28 LF | | | $95.00 | $2,660.00 |
| Gypsum board, hung and finished | 248 SF | 10% | 272.8 / 32 = 8.525: 9 sheets | $14.20 | $127.80 |
| Paint, two coats | 248 SF | | 248 SF | $0.42 | $104.16 |
| Frame and sheathe the wall | 280 SF | | 280 / 40 = 7 hr | $58/hr | $406.00 |
| Hang the siding | 166 SF | | 166 / 30 = 5.5333 hr | $54/hr | $298.80 |

Corner boards: the boards up the outside corners above the wainscot, 10 - 3 = 7 ft a
board; which corners are this wall's is the model's rule (call 194): the program
gives the east wall both of its ends, 2 x 7 = 14 LF, and the script reads the figure
and checks the amount as it x $2.85: 14 x 2.85 = $39.90.

The wall's total: 267.15 + 81.60 + 59.25 + 6.02 + 192.60 + 54.56 + 235.60 + 722.10 +
39.90 + 2,660.00 + 127.80 + 104.16 + 406.00 + 298.80 = $5,255.54. Its labor: 7 +
5.5333 = 12.5333 hr, $704.80.

(Written first as 38.50 EA, $263.73: the stud is bought whole, and the program orders
39. The hand figure was wrong, not the program; corrected before the script was run
green.)

## The partition at 24 on the first floor (wall-0016)

12 ft long, 9 ft high, no opening. Assembly "Interior partition, 2x4".

- face and net 12 x 9 = 108 SF; both sides 216 SF.
- the frame: a stud at 0, on eight centres (1 ft 4 in to 10 ft 8 in) and at 11 ft
  10 1/2 in: 10 studs. Plates 3 x 12 = 36 LF. No header, no sill.

| line | quantity | waste | ordered | price | amount |
| Studs, 2x4 at 16 in | 10 EA | 10% | 11 EA | $4.15 | $45.65 |
| Plates, 2x4 | 36 LF | 10% | 39.6 / 16 = 2.475: 3 pieces | $8.90 | $26.70 |
| Headers, two plies | 0 LF | | | $3.95 | comes to nothing |
| Gypsum board, both sides | 216 SF | 10% | 237.6 / 32 = 7.425: 8 sheets | $14.20 | $113.60 |
| Paint, both sides | 216 SF | | 216 SF | $0.42 | $90.72 |
| Frame the partition | 108 SF | | 108 / 60 = 1.8 hr | $58/hr | $104.40 |

The partition's total: 45.65 + 26.70 + 113.60 + 90.72 + 104.40 = $381.07.

No partition of the house has a window, so the assembly's "Rough sills, 2x4" comes to
0 LF on every one, and the yard would be asked to quote 0 LF of 2x4 sill: the sample
takes that line off each (`remove-line`), as a person would. The header line stays:
other partitions have doors.

## The yard's sheet, summed over the house (two materials)

Each line is ordered by itself and the sheet adds what each orders.

- **Wall sheathing**, the face of every outside wall over 32 SF a sheet, each wall
  rounded up: first floor (10 ft) south 400 SF 13, east 280 SF 9, north 13, west 9:
  44; second floor (9 ft) south 360 SF 11.25: 12, east 252 SF 7.875: 8, north 12,
  west 8: 40. **84 sheets.** (No other assembly here is sheathed with it.)
- **Plate, 2x6**, three plates of every outside wall plus 10%, in 16 ft pieces,
  each wall rounded up: a 40 ft wall 132 / 16 = 8.25: 9, a 28 ft wall 92.4 / 16 =
  5.775: 6; four walls a floor 9 + 6 + 9 + 6 = 30, two floors: **60 pieces**.

## Five prices typed on that sheet

The sheet goes out (`export supplier`), a yard types five prices in its Unit price column,
and it comes back as the job's own prices (`import prices` with no `--supplier`,
`--status Known --source "a yard's prices on our sheet (made up)"`): every material
of the house has a price already, and a supplier's quote never writes over the job's
price (call 108), so only the job's own prices move the total.

| material | ordered over the house | was | typed | the material total moves |
| Wall sheathing | 84 sheets | $21.40 | $20.90 | 84 x -0.50 = -$42.00 |
| Plate, 2x6 | 60 pieces | $13.60 | $13.10 | 60 x -0.50 = -$30.00 |
| Downspout | 4 EA (one an eave) | $64.00 | $70.00 | 4 x 6.00 = +$24.00 |
| Door hardware | 9 EA (5 doors downstairs, 4 up) | $145.00 | $139.00 | 9 x -6.00 = -$54.00 |
| Window unit | 17 EA (8 windows downstairs, 9 up) | $1,080.00 | $1,050.00 | 17 x -30.00 = -$510.00 |

`import prices` says "set: 5" and "not used: 0"; the recap's Material row moves by
-42.00 - 30.00 + 24.00 - 54.00 - 510.00 = **-$612.00**.

## The points the script checks

- **s1** `sixteen <file> --assembled` writes the job; the price list is not empty
  and names every material a Material line of the job is made of; no Material line
  is priced by itself (every one is made of a material).
- **s2** the recap's Labor row has hours and dollars.
- **s3** the east wall's lines and the partition's, to the figures above.
- **s4** `export supplier`: every row in the unit the material is bought by (sheet,
  piece, EA, LF, SF, CY, lb), no row of 0; Wall sheathing 84 sheets, Plate, 2x6 60
  pieces.
- **s5** the five prices typed (openpyxl, as `yard.sh` does, on the .xlsx and the
  .csv): "set: 5", "not used: 0", the Material row moves by -$612.00.
- **s6** the three yards stand side by side on Stud, 2x6 in the price list.
- **s7** `estimate` marks an Assumed amount with its mark (~, the partition's
  framing labor) and a Known one with none (an elbow's "Fitting, installed").
- **s8** `sixteen` with no flag is still ebf46c007473a1c9 (84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before call 505, 945f47204b9a39b0 before call 464), and `house` is unchanged.

Red first: on the program as it was, `sixteen <file> --assembled` is refused
("sixteen takes one file and nothing else") and the rest is not run.

## Round 2 (call 402): three mends, worked by hand before the code

**1. The kept lines are the estimator's own.** The elbows ($38), the registers and
grilles ($85), the superintendent (60 days at 8 hr/EA, $85/hr), site clearing
($6,500), the driveway ($9,800), the sauna ($9,200) and the elevator ($38,000) keep
their quantities and prices, as `sixteen` has them, and are Assumed, "made-up price
book". No dollar figure moves; each of their amounts carries the mark ~, and the
Supervision row of the recap is marked ~. The Known example of s7 is now a line a yard
quoted: the east wall's "Wall sheathing", 9 sheets at Cedar Flats' $21.40, $192.60,
no mark.

**2. The roof's framing is priced.** On the roof (the thing of kind Roof, solved from
its footprint), two lines, by `line`, `made_of` and `set ... order|unit_cost`:

- "Rafters, 2x8 at 24 in", Material, quantity `rafters`, made of "Rafter, 2x8". The
  figure is the roof's: its planes' rafters added up (derive.rs, `roof_rafters`), each
  plane's counted where a line names the rafters and their spacing ("at 24 in"): a
  rafter on each 24 in mark along the eave from the plane's first side, 3/4 in in, cut
  to the outline; a piece under 6 in is left out (`members::members_across`). The roof
  is 42 ft by 30 ft on plan (a 1 ft overhang round 40 by 28), 6:12 all round, hips at
  45 degrees on plan. South and north (eave 42 ft): marks at 0 ft 3/4 in, 2 ft 3/4
  in ... 40 ft 3/4 in from the first end, 21 marks; the first is 3/4 in from the hip's
  foot and only 3/4 in long, left out: 20 each. East and west (eave 30 ft): 15 marks,
  the first left out: 14 each. **20 + 20 + 14 + 14 = 68 rafters.**
- Who quotes it: a rafter is framing lumber, and call 399 gives the framing lumber to
  the three yards: Cedar Flats $18.40/EA (the first list in: the job's price), Harlow
  $18.95, North Fork $19.30 (all made up). No waste on the line. **68 x 18.40 =
  $1,251.20.**
- "Frame the roof", Labor, quantity `surface_area`: 42 x 30 = 1,260 SF on plan x the
  6:12 slope factor (1 + 0.25) ^ 0.5 = 1.118034: 1,408.7228 SF (the underlayment's
  figure). At 35 SF/hr: **40.2492 hr**; at $58/hr: 40.249224 x 58 = **$2,334.45**.

**3. The floor is not framed twice.** The second floor's "Framed floor" has "Floor
framing" per SF beside its joists, rim and subfloor: 1,120 SF x $0.65 = $728.00. The
sample takes the line off (`remove-line`) and makes no "Floor framing" material.

**What the recap moves by** (before, the program's figures of round 1):

| row | before | moves | after, by hand |
| Material | $128,096.67 | +1,251.20 - 728.00 = +523.20 | $128,619.87 |
| Labor | $20,815.34, 372.8092 hr | +2,334.45, +40.2492 hr | $23,149.79, 413.0584 hr |
| Supervision | $40,800.00 | 0 (now ~) | $40,800.00 |
| Subcontract | $135,964.23 | 0 | $135,964.23 |
| General conditions | $9,850.00 | 0 | $9,850.00 |
| Job cost | $335,526.24, 621 lines | +2,857.65, +2 lines - 1 | $338,383.89, 622 lines |
| Overhead at 10 % | $33,552.62 | | 338,383.89 x 0.10 = $33,838.39 |
| Profit at 8 % (on cost and overhead) | $29,526.31 | | 372,222.28 x 0.08 = $29,777.78 |
| Price | $398,605.17 | +3,394.89 | $402,000.06 |

The five typed prices of s5 still move the Material row by -$612.00 (none is the
rafter or the floor framing). The yard's sheet gains "Rafter, 2x8, 68 EA" and loses
"Floor framing".

**Points added**: **s9** the roof's two lines, 68 EA and $1,251.20, 40.2492 hr and
$2,334.45; no "Floor framing" line anywhere; the recap rows as above. **s10** every
kept line is there with `sixteen`'s quantity and price, Assumed.

## Round 3 (call 402, ruled on round 2): the roof's framing on its four planes

Lines on a roof and on its planes at once trip the program's guard ("counted twice").
The two lines go on each of the four roof planes, each on its own figures, and nothing
goes on the roof. By hand, the plane's area on plan x 1.118034 (6:12):

| plane | on plan | surface | rafters | $18.40 x | at 35 SF/hr | at $58/hr |
| south | (42 + 12) / 2 x 15 = 405 SF | 452.8038 SF | 20 | $368.00 | 12.9373 hr (12.937251) | $750.36 (750.36057) |
| north | 405 SF | 452.8038 SF | 20 | $368.00 | 12.9373 hr | $750.36 |
| east | 30 x 15 / 2 = 225 SF | 251.5576 SF | 14 | $257.60 | 7.1874 hr (7.187361) | $416.87 (416.86694) |
| west | 225 SF | 251.5576 SF | 14 | $257.60 | 7.1874 hr | $416.87 |
| the four | 1,260 SF | 1,408.7228 SF | 68 | $1,251.20 | 40.2492 hr | $2,334.45 |

The rafters come to the same $1,251.20 to the cent. The labor is the same work cut in
four. The exact sum is 40.249224 hr and $2,334.454992, as in round 2. The four amounts
as shown, each to the cent, add to 750.36 + 750.36 + 416.87 + 416.87 = $2,334.46, one
cent more. The four hours as shown add to 40.2494 hr. Whether the recap moves by that
cent depends on whether it adds the lines as held or as shown. The program says which,
and the script holds it to that:
- held: Labor $23,149.79 and 413.0584 hr, the job cost $338,383.89, the price
  $402,000.06, every row as in round 2;
- shown: Labor $23,149.80, the job cost $338,383.90, overhead $33,838.39, profit
  (338,383.90 + 33,838.39) x 0.08 = $29,777.78, the price $402,000.07.
**The program adds them as shown**: the recap's Labor is $23,149.80 and 372.8092 +
40.2494 = 413.0586 hr. The job cost is $338,383.90, overhead $33,838.39, profit
$29,777.78 and the price $402,000.07. Each is one cent, or 0.0002 hr, over round 2, and
the cent is the four planes' labor rounded plane by plane. Material, Subcontract,
Supervision and General conditions are as in round 2. s9 holds these figures and
checks that "counted twice" appears nowhere in the estimate.

## Round 4 (call 402, contract 402L): the starter's rows a yard can quote

The starter changes (`demos/starterrows.md` has the rows and the makers' pages), and
the sample follows. Worked by hand from the program's figures of round 3, before the
code.

**1. "Floor framing" is not in the starter.** The sample no longer takes it off (it is
not there). Nothing moves.

**2. The wet walls are "Interior partition, 2x6".** Two wet walls, one a floor, each
with no opening: the same layout as before, in 2x6: round 3 orders 10 studs (with the
10 % for culls) and plates in 3 pieces of 16 ft on each. Their "Rough sills, 2x6" come to 0 LF and are taken off as the 2x4 sills are.

| wet wall | studs ordered | was 2x4 | now 2x6 | plates ordered | was | now | moves |
| first floor (wall-0017) | 10 EA | $41.50 | 10 x 6.85 = $68.50 | 3 pieces | $26.70 | 3 x 13.60 = $40.80 | +27.00 + 14.10 = +41.10 |
| second floor (wall-0052) | 10 EA | $41.50 | $68.50 | 3 pieces | $26.70 | $40.80 | +41.10 |

The two: **+$82.20**. Gypsum board, paint and the framing labor are as they were.

**3. Paint by the gallon, the weather barrier, the underlayment and the vapor barrier by
the roll.** Each line is ordered by itself, whole ones. The estimator's made-up prices
(Assumed, "made-up price book"): Paint **$46.00/gal**, Weather barrier **$175.00/roll**,
Underlayment **$95.00/roll**, Vapor barrier **$340.00/roll**.

Paint, at 175 SF/gal, each wall's figure of round 3 over 175, rounded up:

| wall | first floor SF: gal | second floor SF: gal |
| south | 329.99: 1.886, 2 | 287.50: 1.643, 2 |
| east | 248.00: 1.417, 2 | 220.00: 1.257, 2 |
| north | 370.00: 2.114, 3 | 330.00: 1.886, 2 |
| west | 248.00: 1.417, 2 | 220.00: 1.257, 2 |
| hall partition | 615.41: 3.517, 4 | 535.41: 3.059, 4 |
| partition at 14 | 182.65: 1.044, 2 | 158.65: 0.907, 1 |
| partition at 24 | 216.00: 1.234, 2 | 192.00: 1.097, 2 |
| wet wall | 180.00: 1.029, 2 | 160.00: 0.914, 1 |
| the floor | 19 gal | 16 gal |

35 gal x $46.00 = $1,610.00, against round 3's sixteen amounts at $0.42/SF, $1,887.31:
**-$277.31**.

Weather barrier, at 900 SF/roll: the eight outside walls, 220 to 370 SF each, 1 roll
each: 8 x $175.00 = $1,400.00, against $495.77: **+$904.23**.

Underlayment, at 1000 SF/roll: the four planes, 452.8038 and 251.5576 SF, 1 roll each: 4
x $95.00 = $380.00, against $676.20: **-$296.20**.

Vapor barrier under the slab, at 2,940 SF/roll: 1,120 SF, 1 roll: $340.00, against
$134.40: **+$205.60**.

The east wall (wall-0011): Weather barrier 1 roll, $175.00 (was $54.56); Paint, two
coats 2 gal, $92.00 (was $104.16); its total $5,255.54 + 120.44 - 12.16 = $5,363.82.
The partition at 24 (wall-0016): Paint, both sides 2 gal, $92.00 (was $90.72); its
total $381.07 + 1.28 = $382.35.

**What the recap moves by** (before: round 3):

| row | before | moves | after, by hand |
| Material | $128,619.87, 344 lines | +82.20 - 277.31 + 904.23 - 296.20 + 205.60 = +618.52 | $129,238.39, 344 lines |
| Labor | $23,149.80, 413.0586 hr | 0 | $23,149.80, 413.0586 hr |
| Supervision, Subcontract, General conditions | as round 3 | 0 | as round 3 |
| Job cost | $338,383.90, 628 lines | +618.52 | $339,002.42, 628 lines |
| Overhead at 10 % | $33,838.39 | | 339,002.42 x 0.10 = $33,900.24 |
| Profit at 8 % (on cost and overhead) | $29,777.78 | | 372,902.66 x 0.08 = $29,832.21 |
| Price | $402,000.07 | +734.80 | $402,734.87 |

The yard's sheet now has the wet walls' plates beside the outside walls': **Plate,
2x6** 60 + 2 x 3 = **66 pieces**, and the five typed prices of s5 move the Material row
by -42.00 - 66 x 0.50 + 24.00 - 54.00 - 510.00 = **-$615.00**. (Written first as "still
60 pieces and -$612.00": the hand missed that the wet walls' plates are now Plate, 2x6;
the program's first run said 66 and -615.00, and the hand figure was corrected, not
the program.) The yard's sheet orders Paint in gal and the three others in rolls, so
s4 takes "gal" among the units a yard sells by. Each line ordered by itself buys a
roll of weather barrier for each wall, 8 rolls where the eight walls' 2,254 SF would
take 3: that is the program's rule for every line (round 1), and is said, not changed,
here.

**Points moved**: s3a (the east wall's two lines), s3c (the partition's paint), s4
(the unit gal; Plate, 2x6 66 pieces), s5 (-$615.00), s9 (the recap). **Added**: s11,
the wet walls are 2x6 (their studs, plates, no sill line), and the four materials are
bought by the gal or the roll at the estimator's price.

## Round 5 (call 408): a line carries its share of a roll or a gallon

Call 408 takes "whole ones only" off the thirteen rows of round 4: each line now carries
its share, SF over the coverage, at the same made-up prices ($46.00/gal, $175.00/roll,
$95.00/roll, $340.00/roll). Each amount is the share times the price, to the cent. By
hand, from round 4's figures, line by line:

| line | SF | share | amount | round 4 | moves |
| Paint, south (1st) | 329.99 | 1.8857 gal | $86.74 | $92.00 | -5.26 |
| Paint, east (1st) | 248.00 | 1.4171 gal | $65.19 | $92.00 | -26.81 |
| Paint, north (1st) | 370.00 | 2.1143 gal | $97.26 | $138.00 | -40.74 |
| Paint, west (1st) | 248.00 | 1.4171 gal | $65.19 | $92.00 | -26.81 |
| Paint, hall partition (1st) | 615.41 (615.4144 held) | 3.5167 gal | $161.77 | $184.00 | -22.23 |
| Paint, partition at 14 (1st) | 182.65 | 1.0437 gal | $48.01 | $92.00 | -43.99 |
| Paint, partition at 24 (1st) | 216.00 | 1.2343 gal | $56.78 | $92.00 | -35.22 |
| Paint, wet wall (1st) | 180.00 | 1.0286 gal | $47.32 | $92.00 | -44.68 |
| Paint, south (2nd) | 287.50 | 1.6429 gal | $75.57 | $92.00 | -16.43 |
| Paint, east (2nd) | 220.00 | 1.2571 gal | $57.83 | $92.00 | -34.17 |
| Paint, north (2nd) | 330.00 | 1.8857 gal | $86.74 | $92.00 | -5.26 |
| Paint, west (2nd) | 220.00 | 1.2571 gal | $57.83 | $92.00 | -34.17 |
| Paint, hall partition (2nd) | 535.41 | 3.0595 gal | $140.74 | $184.00 | -43.26 |
| Paint, partition at 14 (2nd) | 158.65 | 0.9066 gal | $41.70 | $46.00 | -4.30 |
| Paint, partition at 24 (2nd) | 192.00 | 1.0971 gal | $50.47 | $92.00 | -41.53 |
| Paint, wet wall (2nd) | 160.00 | 0.9143 gal | $42.06 | $46.00 | -3.94 |
| **Paint, the sixteen** | | 25.6778 gal | $1,181.20 | $1,610.00 | **-428.80** |
| Weather barrier, south (1st) | 329.99 | 0.3667 roll | $64.17 | $175.00 | -110.83 |
| Weather barrier, east (1st) | 248.00 | 0.2756 roll | $48.23 | $175.00 | -126.77 |
| Weather barrier, north (1st) | 370.00 | 0.4111 roll | $71.94 | $175.00 | -103.06 |
| Weather barrier, west (1st) | 248.00 | 0.2756 roll | $48.23 | $175.00 | -126.77 |
| Weather barrier, south (2nd) | 287.50 | 0.3194 roll | $55.90 | $175.00 | -119.10 |
| Weather barrier, east (2nd) | 220.00 | 0.2444 roll | $42.77 | $175.00 | -132.23 |
| Weather barrier, north (2nd) | 330.00 | 0.3667 roll | $64.17 | $175.00 | -110.83 |
| Weather barrier, west (2nd) | 220.00 | 0.2444 roll | $42.77 | $175.00 | -132.23 |
| **Weather barrier, the eight** | 2,253.49 | 2.5039 roll | $438.18 | $1,400.00 | **-961.82** |
| Underlayment, south and north planes | 452.8038 each | 0.4528 roll each | $43.02 each | $95.00 each | -51.98 each |
| Underlayment, east and west planes | 251.5576 each | 0.2516 roll each | $23.90 each | $95.00 each | -71.10 each |
| **Underlayment, the four** | 1,408.7228 | 1.4088 roll (four shares at four places) | $133.84 | $380.00 | **-246.16** |
| **Vapor barrier under the slab** | 1,120.00 | 0.3810 roll | $129.54 | $340.00 | **-210.46** |

(Written first from the share unrounded, to the cent: the wet wall's paint $47.31, five of
the weather barrier's eight a cent the other way, the vapor barrier $129.52, Material
$127,391.10. The program prices the share as it is shown, at four places, times the
price: 0.3810 x 340 = $129.54, 0.2756 x 175 = $48.23. And the hall partition's paint is
615.4144 SF held (615.41 on the sheet), 3.5167 gal, $161.77: the hand had read the
sheet's two places. The figures above are the program's reading, worked again by hand;
the hand was off, not the program.)

The east wall (wall-0011): Weather barrier 0.2756 roll, $48.23; Paint, two coats 1.4171
gal, $65.19; its total $5,363.82 - 126.77 - 26.81 = $5,210.24. The partition at 24
(wall-0016): Paint, both sides 1.2343 gal, $56.78; its total $382.35 - 35.22 = $347.13.

**The recap** (before: round 4):

| row | round 4 | moves | round 5, by hand |
| Material | $129,238.39 | -428.80 - 961.82 - 246.16 - 210.46 = -1,847.24 | $127,391.15, 344 lines |
| Labor, Supervision, Subcontract, General conditions | as round 4 | 0 | as round 4 |
| Job cost | $339,002.42 | -1,847.24 | $337,155.18, 628 lines |
| Overhead at 10 % | $33,900.24 | | $33,715.52 |
| Profit at 8 % | $29,832.21 | | 370,870.70 x 0.08 = $29,669.66 |
| Price | $402,734.87 | -2,194.51 | $400,540.36 |

**What a yard is asked for.** The yard's sheet sums the shares: Paint 25.6778 gal,
Weather barrier 2.5039 rolls, Underlayment 1.4088 rolls, Vapor barrier 0.3810 roll. The
job's total is not rounded (call 408 point 2: owed, the lead's), so the estimate is under
what would be bought by less than one of each: Paint 0.3222 gal ($14.82), Weather barrier
0.4961 roll ($86.82), Underlayment 0.5912 roll ($56.16), Vapor barrier 0.6190 roll
($210.46).

**Points moved**: s3a (the east wall's two lines), s3c (the partition's paint), s9 (the
recap), s11 (wording only). **Added to s11**: the job's weather barrier on the yard's
sheet is the sum of the eight shares, 2.50 rolls (by hand 2.5039).

## Round 6 (call 410): paint at the maker's sheet, 200 SF a gallon for two coats

The maker's data sheet (Ultra Spec 500 Interior Eggshell, T538) gives 400 to 450 SF a
gallon; the rows said 350 to 400 and 175 SF/gal for two coats. They become 200 SF/gal:
the sheet's low end, halved. On an outside wall the line is named "Paint, inside
face, two coats". Worked by hand from each wall's net area (`show`), before the
change: gallons are the SF over 200 to four places, the amount the gallons at
$46.00, to the cent.

| wall | SF painted | gal | amount | was |
| south, first floor | 329.99 | 1.6500 | $75.90 | $86.74 |
| east, first floor | 248 | 1.2400 | $57.04 | $65.19 |
| north, first floor | 370 | 1.8500 | $85.10 | $97.26 |
| west, first floor | 248 | 1.2400 | $57.04 | $65.19 |
| hall partition, first floor (both sides) | 615.4144 | 3.0771 | $141.55 | $161.77 |
| partition at 14, first floor | 182.65 | 0.9133 | $42.01 | $48.01 |
| partition at 24, first floor | 216 | 1.0800 | $49.68 | $56.78 |
| wet wall, first floor | 180 | 0.9000 | $41.40 | $47.32 |
| south, second floor | 287.5 | 1.4375 | $66.13 | $75.57 |
| east, second floor | 220 | 1.1000 | $50.60 | $57.83 |
| north, second floor | 330 | 1.6500 | $75.90 | $86.74 |
| west, second floor | 220 | 1.1000 | $50.60 | $57.83 |
| hall partition, second floor | 535.4144 | 2.6771 | $123.15 | $140.74 |
| partition at 14, second floor | 158.65 | 0.7933 | $36.49 | $41.70 |
| partition at 24, second floor | 192 | 0.9600 | $44.16 | $50.47 |
| wet wall, second floor | 160 | 0.8000 | $36.80 | $42.06 |
| the sixteen | | 22.4683 | $1,033.55 | $1,181.20 |

The sixteen move the job by **-$147.65**.

| row | before (round 5) | after, by hand |
| Material | $127,391.15 | $127,243.50 |
| Job cost | $337,155.18 | $337,007.53 |
| Overhead at 10 % | $33,715.52 | 337,007.53 x 0.10 = $33,700.75 |
| Profit at 8 % (on cost and overhead) | $29,669.66 | 370,708.28 x 0.08 = $29,656.66 |
| Price | $400,540.36 | 337,007.53 + 33,700.75 + 29,656.66 = $400,364.94 |

The price is the three rows above it added, as the recap prints them. (Written first as
$400,364.95, the cost times 1.188 unrounded: the hand's slip; the rows as printed add to .94.)

Labor, the other rows and every count of lines are as they were. **Points moved**:
s3a (the east wall's paint, $57.04, and its name), s3c (the partition's paint,
$49.68), s9 (the recap).

## Round 7 (call 410 point 5 (b), contract 410B): the finish trades' labor, and ceilings as rows

The starter's board, paint, insulation and flooring had nobody to put them up, and a
room's ceiling was one line by the SF ("Ceiling, gypsum board and paint", $2.60/SF,
made up), so a painter's gallons and a yard's sheets left every ceiling out. Worked by
hand before the code, from the program's own figures at round 6 (`show` and `estimate`
on `sixteen <file> --assembled`, commit 649db394).

**What the starter gains.** On each of the four outside walls the board row is named
"Gypsum board, inside face" (nothing else of it moves), and three Labor rows with no
production rate in them: "Insulate the wall", "Hang and finish the board", "Paint the
inside face", each on `net_area`. On each partition: "Hang and finish the board" and
"Paint both sides", on `2 * net_area`. In each of the four room assemblies that had the
ceiling line ("Room, hardwood floor", "Bath, tile floor", "Kitchen", "Laundry or utility
room"), the line is four rows on `floor_area`: "Ceiling board" (10 % waste, by the 32 SF
sheet, whole, made of Gypsum board), "Ceiling paint, two coats" (200 SF/gal, a share,
made of Paint), "Hang and finish the ceiling" and "Paint the ceiling". A ceiling is taken
as flat and as large as the room's floor. Each of the four gains "Lay the flooring" on
`floor_area`, and "Kitchen" gains "Set the cabinets and tops", 1. 33 rows: 208 to 241;
still 43 assemblies.

**The sample's made-up rates and wages** (the estimator's own, Assumed, "made-up price
book"; each wage a multiple of $4, so that no line lands on a half cent): Insulate the
wall 150 SF/hr at $48/hr; Hang and finish the board 30 SF/hr at $56/hr; Paint the inside
face and Paint both sides 100 SF/hr at $52/hr; Hang and finish the ceiling 25 SF/hr at
$56/hr; Paint the ceiling 80 SF/hr at $52/hr; Lay the flooring 25 SF/hr where the floor
is hardwood and 12 SF/hr where it is tile, at $56/hr; Set the cabinets and tops 16 hr/EA
at $56/hr. The ceilings' board and paint are priced from the prices the sample has:
Gypsum board $14.20 a sheet (Cedar Flats, the first list in), Paint $46.00 a gallon. The
material "Ceiling, gypsum board and paint" and its $2.60/SF come out.

The program works hours as the quantity at four places over the rate, written to four
places, and the amount as those hours times the wage, to the cent (a half cent up): 248 /
30 = 8.26667, written 8.2667 hr, x $56 = $462.9352, $462.94 (from the unrounded hours it
would be $462.93; the program prices what it shows, as round 5 found for a share).

**The outside walls**, each figure the wall's net area (`show`):

| wall | SF | Insulate the wall, 150 SF/hr x $48 | Hang and finish the board, 30 SF/hr x $56 | Paint the inside face, 100 SF/hr x $52 |
| south, first floor (wall-0010) | 329.99 | 2.1999 hr, $105.60 | 10.9997 hr, $615.98 | 3.2999 hr, $171.59 |
| east, first floor (wall-0011) | 248 | 1.6533 hr, $79.36 | 8.2667 hr, $462.94 | 2.4800 hr, $128.96 |
| north, first floor (wall-0012) | 370 | 2.4667 hr, $118.40 | 12.3333 hr, $690.66 | 3.7000 hr, $192.40 |
| west, first floor (wall-0013) | 248 | 1.6533 hr, $79.36 | 8.2667 hr, $462.94 | 2.4800 hr, $128.96 |
| south, second floor (wall-0045) | 287.5 | 1.9167 hr, $92.00 | 9.5833 hr, $536.66 | 2.8750 hr, $149.50 |
| east, second floor (wall-0046) | 220 | 1.4667 hr, $70.40 | 7.3333 hr, $410.66 | 2.2000 hr, $114.40 |
| north, second floor (wall-0047) | 330 | 2.2000 hr, $105.60 | 11.0000 hr, $616.00 | 3.3000 hr, $171.60 |
| west, second floor (wall-0048) | 220 | 1.4667 hr, $70.40 | 7.3333 hr, $410.66 | 2.2000 hr, $114.40 |

The eight: insulating 15.0233 hr, $721.12; painting the inside faces 22.5349 hr,
$1,171.81; the board is added up with the partitions' below.

**The partitions**, both sides (`2 * net_area`, as the board and paint rows have it):

| partition | SF, both sides | Hang and finish the board, 30 SF/hr x $56 | Paint both sides, 100 SF/hr x $52 |
| hall partition, first floor (wall-0014) | 615.4144 | 20.5138 hr, $1,148.77 | 6.1541 hr, $320.01 |
| partition at 14, first floor (wall-0015) | 182.65 | 6.0883 hr, $340.94 | 1.8265 hr, $94.98 |
| partition at 24, first floor (wall-0016) | 216 | 7.2000 hr, $403.20 | 2.1600 hr, $112.32 |
| wet wall, first floor (wall-0017) | 180 | 6.0000 hr, $336.00 | 1.8000 hr, $93.60 |
| hall partition, second floor (wall-0049) | 535.4144 | 17.8471 hr, $999.44 | 5.3541 hr, $278.41 |
| partition at 14, second floor (wall-0050) | 158.65 | 5.2883 hr, $296.14 | 1.5865 hr, $82.50 |
| partition at 24, second floor (wall-0051) | 192 | 6.4000 hr, $358.40 | 1.9200 hr, $99.84 |
| wet wall, second floor (wall-0052) | 160 | 5.3333 hr, $298.66 | 1.6000 hr, $83.20 |

Board on the sixteen walls: 149.7871 hr, $8,388.05. Paint both sides on the eight:
22.4012 hr, $1,164.86.

**The rooms**, each figure the room's floor area (`show`); the board 10 % over, in whole
sheets; the paint a share of a gallon at four places:

| room | floor SF | Ceiling board: x 1.10 / 32, whole | Ceiling paint, two coats: / 200 | Hang and finish the ceiling, 25 SF/hr x $56 | Paint the ceiling, 80 SF/hr x $52 | Lay the flooring, x $56 | the old line |
| living room (room-0039) | 614.7188 | 21.1310: 22 sheets, $312.40 | 3.0736 gal, $141.39 | 24.5888 hr, $1,376.97 | 7.6840 hr, $399.57 | 25 SF/hr: 24.5888 hr, $1,376.97 | $1,598.27 |
| kitchen (room-0040) | 156.8164 | 5.3906: 6 sheets, $85.20 | 0.7841 gal, $36.07 | 6.2727 hr, $351.27 | 1.9602 hr, $101.93 | 25 SF/hr: 6.2727 hr, $351.27 | $407.72 |
| bath, first floor (room-0041) | 53.5391 | 1.8404: 2 sheets, $28.40 | 0.2677 gal, $12.31 | 2.1416 hr, $119.93 | 0.6692 hr, $34.80 | 12 SF/hr: 4.4616 hr, $249.85 | $139.20 |
| utility (room-0042) | 52.9375 | 1.8197: 2 sheets, $28.40 | 0.2647 gal, $12.18 | 2.1175 hr, $118.58 | 0.6617 hr, $34.41 | 12 SF/hr: 4.4115 hr, $247.04 | $137.64 |
| office (room-0043) | 179.9414 | 6.1855: 7 sheets, $99.40 | 0.8997 gal, $41.39 | 7.1977 hr, $403.07 | 2.2493 hr, $116.96 | 25 SF/hr: 7.1977 hr, $403.07 | $467.85 |
| south bedrooms (room-0067) | 614.7188 | 21.1310: 22 sheets, $312.40 | 3.0736 gal, $141.39 | 24.5888 hr, $1,376.97 | 7.6840 hr, $399.57 | 25 SF/hr: 24.5888 hr, $1,376.97 | $1,598.27 |
| bedroom 3 (room-0068) | 156.8164 | 5.3906: 6 sheets, $85.20 | 0.7841 gal, $36.07 | 6.2727 hr, $351.27 | 1.9602 hr, $101.93 | 25 SF/hr: 6.2727 hr, $351.27 | $407.72 |
| bath, second floor (room-0069) | 53.5391 | 1.8404: 2 sheets, $28.40 | 0.2677 gal, $12.31 | 2.1416 hr, $119.93 | 0.6692 hr, $34.80 | 12 SF/hr: 4.4616 hr, $249.85 | $139.20 |
| hall partition, closet (room-0070) | 52.9375 | 1.8197: 2 sheets, $28.40 | 0.2647 gal, $12.18 | 2.1175 hr, $118.58 | 0.6617 hr, $34.41 | 25 SF/hr: 2.1175 hr, $118.58 | $137.64 |
| bedroom 4 (room-0071) | 179.9414 | 6.1855: 7 sheets, $99.40 | 0.8997 gal, $41.39 | 7.1977 hr, $403.07 | 2.2493 hr, $116.96 | 25 SF/hr: 7.1977 hr, $403.07 | $467.85 |

The ten ceilings: **78 sheets**, $1,107.60; **10.5796 gal**, $486.68; hanging 84.6366 hr,
$4,739.64; painting 26.4488 hr, $1,375.34. The floors laid: 91.5706 hr, $5,127.94. The
cabinets and tops in the kitchen (room-0040): 16 hr x $56 = **$896.00**. The ten old
ceiling lines come to 2,115.9064 SF and **$5,501.36**, and come out.

**The four the contract names, line by line.**

- The east wall (wall-0011), 248 SF net: "Gypsum board, inside face" 9 sheets, $127.80 (the
  row renamed, its figure as it was); Insulate the wall 248 / 150 = 1.6533 hr x $48 =
  $79.36 (79.3584); Hang and finish the board 8.2667 hr x $56 = $462.94 (462.9352); Paint
  the inside face 248 / 100 = 2.4800 hr x $52 = $128.96. The wall's total $5,202.09 at
  round 6 (round 5's $5,210.24 less the paint's 8.15) + 79.36 + 462.94 + 128.96 =
  **$5,873.35**; its labor 12.5333 + 1.6533 + 8.2667 + 2.4800 = **24.9333 hr**.
- The partition at 24 (wall-0016), 216 SF both sides: Hang and finish the board 216 / 30 =
  7.2000 hr x $56 = $403.20; Paint both sides 216 / 100 = 2.1600 hr x $52 = $112.32. Its
  total $340.03 at round 6 + 515.52 = **$855.55**.
- The living room (room-0039), hardwood, 614.7188 SF: Ceiling board 614.7188 x 1.10 =
  676.1907 SF, / 32 = 21.1310, **22 sheets** x $14.20 = $312.40; Ceiling paint, two coats
  614.7188 / 200 = 3.0736 gal x $46 = $141.39 (141.3856); Hang and finish the ceiling
  614.7188 / 25 = 24.5888 hr x $56 = $1,376.97 (1,376.9728); Paint the ceiling / 80 =
  7.6840 hr x $52 = $399.57 (399.568); Lay the flooring / 25 = 24.5888 hr x $56 =
  $1,376.97. The old ceiling line, $1,598.27, comes out.
- The bath (room-0041), tile, 53.5391 SF: Ceiling board x 1.10 = 58.8930 SF, / 32 =
  1.8404, **2 sheets**, $28.40; Ceiling paint 0.2677 gal, $12.31 (12.3142); Hang and
  finish the ceiling 2.1416 hr, $119.93 (119.9296); Paint the ceiling 0.6692 hr, $34.80
  (34.7984); Lay the flooring 53.5391 / 12 = 4.4616 hr x $56 = $249.85 (249.8496). The
  old line, $139.20, comes out.

**The yard's sheet** (each line ordered by itself and the sheet adding what each orders,
round 1; the job's total of a share not rounded, call 408 point 2 and call 411, not in
this piece):

| row | before | after, by hand |
| Gypsum board | 163 sheets, 16 lines | 163 + 78 = **241 sheets**, 26 lines |
| Paint | 22.4683 gal, 16 lines | 22.4683 + 10.5796 = **33.0479 gal**, 26 lines |
| Ceiling, gypsum board and paint | 2,115.9064 SF, 10 lines | not on the sheet |

**The recap** (before: round 6, the program's figures at 649db394):

| row | before | moves | after, by hand |
| Material | $127,243.50, 344 lines | -5,501.36 + 1,107.60 + 486.68 = -3,907.08; +20 - 10 lines | **$123,336.42**, 354 lines |
| Labor | $23,149.80, 77 lines, 413.0586 hr | +23,584.76, +71 lines, +428.4025 hr | **$46,734.56**, 148 lines, **841.4611 hr** |
| Supervision, Subcontract, General conditions | $40,800.00, $135,964.23, $9,850.00 | 0 | as before |
| Job cost | $337,007.53, 628 lines | +19,677.68, +81 lines | **$356,685.21**, 709 lines |
| Overhead at 10 % | $33,700.75 | | 356,685.21 x 0.10 = **$35,668.52** |
| Profit at 8 % (on cost and overhead) | $29,656.66 | | 392,353.73 x 0.08 = **$31,388.30** (31,388.2984) |
| Price | $400,364.94 | +23,377.09 | 356,685.21 + 35,668.52 + 31,388.30 = **$423,742.03** |

The new labor by trade: insulation 15.0233 hr, $721.12; board on the walls 149.7871 hr,
$8,388.05; board on the ceilings 84.6366 hr, $4,739.64; paint on the walls 44.9361 hr,
$2,336.67; paint on the ceilings 26.4488 hr, $1,375.34; floors 91.5706 hr, $5,127.94;
cabinets 16 hr, $896.00: 428.4025 hr, $23,584.76.

The five typed prices of s5 still move the Material row by -$615.00 (none is board or
paint). Labor's hours are added as shown, each line at four places, as round 3 found.

**Points moved**: s3a (the board row's name, "Gypsum board, inside face"), s9 (the
recap). **Added**: s12, the east wall's three new lines and its board row by its new
name; the partition's two; the living room's and the bath's five lines and no old ceiling
line anywhere; the kitchen's cabinets; the yard's sheet's Gypsum board 241 sheets and
Paint 33.0479 gal and no ceiling row; every new labor line Assumed, at the book's rate.

## Call 411 (contract 411A): the yard's sheet buys whole, once

The estimate does not move: every line, the recap and the totals are as in round 7. The
yard's sheet quotes a material sold whole as the whole number to buy, rounded up once on
the job's total, its Note beginning with what it was rounded from (`demos/yard.md`, y13).
**Points moved**: s11, the weather barrier's row reads 3 roll (by hand 2.5039, the eight
shares added, bought whole: 3), its Note beginning `2.5039 roll worked out`; s12, the
Paint row reads 34 gal (by hand 33.0479, bought whole: 34). s4's headings are the six
of call 411 point 4.

## Round 8 (call 410 point 5 (c), contract 410C): the roof's members, waste where an estimator puts it, and what a finisher buys beside the board

Worked by hand before the rows, from the program's own figures at 1a2af596 (`estimate` and `show` on `sixteen <file>
--assembled`). The rates are the survey's (`record/research/survey-roof-finish-1219.md`); the prices are the sample's
own, made up and Assumed, in the estimator's book: Ridge board, 2x10 $2.50/LF; Hip rafter, 2x10 $2.50/LF; Ice barrier
$120/roll; Joint compound $5/gal; Joint tape $0.02/LF; Board screws $6/lb; Primer $32/gal; Thinset mortar $24/bag;
Grout $22/bag; Underlayment paper $0.12/SF. A quantity is worked to four places, half up; the amount is that figure
times the price, to the cent, half up (round 5: the program prices what it shows). A room's rows are worked from its
floor area as shown, to four places (614.7188, not 614.71875: J20-3); the hand first worked the living room's tape from
the unrounded area, 227.4459 LF, and the program's 227.4460 is right by that rule (the amount is the same).

**The ridge** (ridge-0085, 12.00 LF), priced as the new "Ridge, board and cap": Ridge board, 2x10 12.00 LF x $2.50 =
**$30.00**; Ridge cap and vent 12.00 LF, $174.00, as it was. The Steel ridge beam, $456.00, comes off (it was Division
5's only line: Division 5 is then none). The ridge moves by -$426.00, its lines as many.

**The hips** (hip-0081 to hip-0084, each 22.50 LF), priced as the new "Hip, rafter and cap": Hip rafter, 2x10 22.50 LF
x $2.50 = **$56.25** each, $225.00 the four; Hip cap $288.00 each, as it was. +4 lines.

**The ice barrier at the eave** (point 3), by hand; **not built** (below): each eave's length x 3 ft, over 174.69 SF a
roll, a share.

| eave | LF | SF | roll | amount at $120 |
| eave-0077 | 42 | 126 | 0.7213 | $86.56 |
| eave-0078 | 30 | 90 | 0.5152 | $61.82 |
| eave-0079 | 42 | 126 | 0.7213 | $86.56 |
| eave-0080 | 30 | 90 | 0.5152 | $61.82 |
| the four | 144 | 432 | 2.4730 (bought whole: 3) | $296.76 |

The row is refused by the library as the contract writes it: "Ice barrier" is already a material of the starter,
ordered at 200 SF/roll, whole ones, on "Asphalt shingle roof, whole roof"; one material is bought one way, and the
import refuses both assemblies whole (tried on an empty job: `set: 43`, `not used: 19`). It is the lead's to decide;
the figures above are not in the totals below.

**Waste** (point 4). Hardwood 5 %, tile 10 %, the slab's concrete 5 %:

| room | floor SF | before | with waste | after | moves |
| living room (room-0039), hardwood | 614.7188 | $4,794.81 | 645.4547 SF | $5,034.55 | +239.74 |
| kitchen (room-0040), hardwood | 156.8164 | $1,223.17 | 164.6572 SF | $1,284.33 | +61.16 |
| bath, first floor (room-0041), tile | 53.5391 | $342.65 | 58.8930 SF | $376.92 | +34.27 |
| utility (room-0042), tile | 52.9375 | $338.80 | 58.2313 SF | $372.68 | +33.88 |
| office (room-0043), hardwood | 179.9414 | $1,403.54 | 188.9385 SF | $1,473.72 | +70.18 |
| south bedrooms (room-0067), hardwood | 614.7188 | $4,794.81 | 645.4547 SF | $5,034.55 | +239.74 |
| bedroom 3 (room-0068), hardwood | 156.8164 | $1,223.17 | 164.6572 SF | $1,284.33 | +61.16 |
| bath, second floor (room-0069), tile | 53.5391 | $342.65 | 58.8930 SF | $376.92 | +34.27 |
| hall closet (room-0070), hardwood | 52.9375 | $412.91 | 55.5844 SF | $433.56 | +20.65 |
| bedroom 4 (room-0071), hardwood | 179.9414 | $1,403.54 | 188.9385 SF | $1,473.72 | +70.18 |

The slab (floor-0009), 1,120 SF: Concrete, 4 in slab 1,120 / 81 = 13.8272, 14 CY, $2,310.00; with 5 %, 1,176 / 81 =
14.5185, **15 CY** x $165 = **$2,475.00**, +165.00. Waste moves the job by **+$1,030.23** (the floors +865.23, the slab
+165.00); hardwood on the yard's sheet 2,053.69 SF, tile 176.02 SF
(2,053.6852 and 176.0173 to two places, as a counter writes them: contract 469Y2).

**What a finisher buys beside the board** (points 5 and 6), on the board row's own quantity: compound SF x 0.0094 gal,
tape SF x 0.37 LF, screws SF x 0.0027 lb, primer SF / 350 gal. The three the contract names:

| thing | SF | Joint compound | Joint tape | Board screws | Primer, one coat | the four |
| east wall, first floor (wall-0011) | 248 | 2.3312 gal, $11.66 | 91.7600 LF, $1.84 | 0.6696 lb, $4.02 | 0.7086 gal, $22.68 | $40.20 |
| partition at 24, first floor (wall-0016), both sides | 216 | 2.0304 gal, $10.15 | 79.9200 LF, $1.60 | 0.5832 lb, $3.50 | 0.6171 gal, $19.75 | $35.00 |
| living room's ceiling (room-0039) | 614.7188 | 5.7784 gal, $28.89 | 227.4460 LF, $4.55 | 1.6597 lb, $9.96 | 1.7563 gal, $56.20 | $99.60 |

The east wall is then $5,873.35 + 40.20 = **$5,913.55**; the partition at 24 $855.55 + 35.00 = **$890.55**. On the
partitions the rows say "both sides" ("Joint compound, both sides", "Primer, both sides, one coat"), as the board and
the paint there do.

Every board row of the house (the sixteen walls and ten ceilings of round 7), each worked the same way:

| row | on the 16 walls and 10 ceilings | amount | the yard's sheet |
| Joint compound | 62.1296 gal | $310.65 | 63 gal (62.1296 gal worked out) |
| Joint tape | 2,445.5245 LF | $48.91 | 2,445.5245 LF |
| Board screws | 17.8457 lb | $107.08 | 17.8457 lb |
| Primer | 18.8844 gal | $604.34 | 19 gal (18.8844 gal worked out) |

104 lines, $1,070.98.

**Tile's setting materials and the paper under hardwood** (points 7 and 8), on the room's floor area:

| room | SF | Thinset mortar, / 85 | Grout, / 177 | Underlayment paper |
| bath, first floor (room-0041) | 53.5391 | 0.6299 bag, $15.12 | 0.3025 bag, $6.66 | |
| utility (room-0042) | 52.9375 | 0.6228 bag, $14.95 | 0.2991 bag, $6.58 | |
| bath, second floor (room-0069) | 53.5391 | 0.6299 bag, $15.12 | 0.3025 bag, $6.66 | |
| living room (room-0039) | 614.7188 | | | 614.7188 SF, $73.77 |
| kitchen (room-0040) | 156.8164 | | | 156.8164 SF, $18.82 |
| office (room-0043) | 179.9414 | | | 179.9414 SF, $21.59 |
| south bedrooms (room-0067) | 614.7188 | | | 614.7188 SF, $73.77 |
| bedroom 3 (room-0068) | 156.8164 | | | 156.8164 SF, $18.82 |
| hall closet (room-0070) | 52.9375 | | | 52.9375 SF, $6.35 |
| bedroom 4 (room-0071) | 179.9414 | | | 179.9414 SF, $21.59 |
| the yard's sheet | | 1.8826 bag: 2 bags | 0.9041 bag: 1 bag | 1,955.8907 SF |
| amount | | $45.19 | $19.90 | $234.71 |

**The recap** (before: round 7 and call 411, the program's figures at 1a2af596):

| row | before | moves | after, by hand |
| Material | $123,336.42, 354 lines | ridge -426.00; hips +225.00; waste +1,030.23; finisher and primer +1,070.98; thinset, grout and paper +299.80: **+2,200.01**; +121 lines (104 + 6 + 7 + 4; the ridge's one for one) | **$125,536.43**, 475 lines |
| Labor, Supervision, Subcontract, General conditions | | 0 | as before |
| Job cost | $356,685.21, 709 lines | +2,200.01, +121 lines | **$358,885.22**, 830 lines |
| Overhead at 10 % | $35,668.52 | | 358,885.22 x 0.10 = **$35,888.52** (35,888.522) |
| Profit at 8 % (on cost and overhead) | $31,388.30 | | 394,773.74 x 0.08 = **$31,581.90** (31,581.8992) |
| Price | $423,742.03 | +2,613.61 | 358,885.22 + 35,888.52 + 31,581.90 = **$426,355.64** |

With the ice barrier as the contract writes it, the Material row would move by $296.76 more, +2,496.77 in all, to
$125,833.19 and 479 lines, and the price would be $426,708.19.

**What the starter gains**: two assemblies ("Ridge, board and cap" on a ridge, "Hip, rafter and cap" on a hip), 43 to
45; 50 rows (2 + 2, 3 x 10 beside the board, 10 primer, 2 x 2 beside the tile, 2 of paper), 241 to 291; 9 materials
(Ridge board, 2x10; Hip rafter, 2x10; Joint compound; Joint tape; Board screws; Primer; Thinset mortar; Grout;
Underlayment paper), 54 to 63. The steel ridge and the plain "Hip cap" stay.

**Points moved**: s4 (the sheet's units include the bag: thinset and grout), s9 (the recap). **Added**: s13, the ridge's
and a hip's lines, the waste on the living room, the bath and the slab, the four rows on the east wall, the partition
at 24 and the living room's ceiling, thinset and grout in the bath and paper in the living room, and their rows on the
yard's sheet.

## Contract 411B (call 411 point 5, call 421 point 4): the recap says what buying whole adds; a line says its waste

Worked by hand in `demos/yard.md` y21 before it was built. The estimate does not move: every line, every quantity,
Material $125,536.43, the job cost $358,885.22 and the price $426,355.64 are as in round 8. Under the PRICE row of
the recap (call 424 point 2), with each of its materials under it, one row says what the yard's sheet buys above it, its eight rows
rounded once: vapor barrier $210.46, weather barrier $86.82, joint compound $4.35, primer $3.70, paint $43.80, thinset
$2.82, grout $2.11, underlayment $56.17, **$410.23**, Assumed: `Bought whole  ~+$410.23   8 materials sold whole; not in
the price`, in no total. A line whose quantity holds waste says it where "made of" is said: `made of "Hardwood
flooring", includes 5 % waste` (85 lines of the sample: 61 at 10 %, 16 at 5 %, 8 at 12.5 %). The printed estimate of the
sample moves by those 86 rows and nothing else; the plain `sixteen` house holds no line with waste and nothing to buy
whole above what was worked out, and its printed estimate keeps its fingerprint (9bb0832b8fe2768c; 1dbf7c35fc5d40ac before call 511's first ruling; 9cad1d90dcab7a82 before contract 465W3 moved its words and no figure; a725434ae45676b0 before
contract 482E, which moved its marks, says what they come to, and nothing else).
On the yard's sheet a row every counted line of which holds one waste says it after the work: the slab's "Concrete,
4 in slab" 15 CY, `includes 5 % waste`.
**Points moved**: s9 reads the Bought whole row too (by hand 410.23); s13's yard row for the slab's concrete reads
`includes 5 % waste` (it read empty).

## Contract 411D (call 423 point 3, call 429): sheets rounded once on the job; paper, tape and compound by their package; ready-mix by the whole yard

Worked by hand in `demos/yard.md` y22 before it was built. The sheet rows of the starter are worked exact on the line,
as paint is, and bought whole once on the yard's sheet; the paper is bought by the roll of 500 SF ($58 the roll, made
up), the tape by the 250 ft roll at 0.37 / 250 = 0.00148 roll/SF ($4.80 the roll), the compound by the 4.5 gal pail at
0.0094 / 4.5 = 0.002088889 pail/SF ($21.75 the pail); CY is sold whole. Material moves by the lines alone:

| row | was | is | by hand |
| Gypsum board | 241 sheets, $3,422.20 | 227.2027 sheets worked out, $3,226.30 | the 26 lines' SF x 1.10 / 32 at $14.20, each to the cent |
| Wall sheathing | 84 sheets, $1,797.60 | 80.75, $1,728.06 | 2,584 SF / 32 at $21.40 |
| Roof sheathing | 46 sheets, $1,085.60 | 44.0226, $1,038.92 | 1,408.7228 SF / 32 at $23.60 |
| Underlayment paper | 1,955.8907 SF, $234.71 | 3.9117 rolls, $226.88 | the seven lines / 500 at $58 |
| Joint compound | 62.1296 gal, $310.65 | 13.8066 pails, $300.33 | 6,609.5252 SF x 0.002088889 at $21.75 |
| Joint tape | 2,445.5245 LF, $48.91 | 9.7819 rolls, $46.94 | 6,609.5252 SF x 0.00148 at $4.80 |

Material $125,536.43 - $332.24 = **$125,204.19**; the job cost **$358,552.98**; overhead 10 % **$35,855.30**; profit 8 %
on cost and overhead 394,408.28 x 0.08 = **$31,552.66**; PRICE **$425,960.94**. Bought whole **~+$506.31**, 14 materials
(y22d). The east wall's board 248 x 1.10 / 32 = 8.525 sheet, $121.06 (was $127.80); the living room's ceiling 21.1310
sheet, $300.06 (was 22, $312.40); the bath's 1.8404, $26.13 (was 2, $28.40); the living room's paper 1.2294 roll,
$71.31 (was $73.77); the east wall's compound 248 x 0.002088889 = 0.518 pail $11.27 and tape 0.367 roll $1.76; the
partition at 24 0.4512 pail $9.81 and 0.3197 roll $1.53; the living room's ceiling 1.2841 pail $27.93 and 0.9098 roll
$4.37. Screws stay by the lb: no maker's own page sells their box by weight.
**Points moved**: s9 (the recap and Bought whole), s12 (the board's dollars on the east wall, the living room and the
bath; the living room's 21.1310 sheet; the yard's Gypsum board 228), s13 (paper, compound and tape on their lines; the
east wall's to order; the yard's rows of compound, tape and paper).

## Round 9 (contract 410D, call 421 points 1 and 2, call 420, call 433 point 3): the ceiling under the roof, a joist too long to buy, the roofer's rows, the slab's yards and the roof's sheathing

Worked by hand before the rows, from the program's own figures at b57f392d (`sixteen <file> --assembled`, `estimate`,
`show`, `vif`, `clashes`, `export supplier`): Material $125,204.19 on 475 lines, Labor $46,734.56 on 148 lines
(841.4611 hr), job cost $358,552.98 on 830 lines, overhead $35,855.30, profit $31,552.66, PRICE $425,960.94, `Bought
whole ~+$506.31` on 14 materials; the yard's sheet 59 rows to quote; the VIF list 89 questions, ~$17,316.62; through a
wall or a floor 47 holes (27 findings, 20 to verify). A quantity is held to four places, half up; an amount is that
times the price, to the cent, half up.

**The second floor's joists (point 1), as they are.** floor-0044, 40 ft by 28 ft, 2x10 at 16 in the short way (not
said: Assumed): 40 / (16 / 12) = 30 spaces, **31 joists** of **28 ft**, 868 LF, rim 80 LF; the line `Floor joists, 2x10
at 16 in ~31.00 EA $24.80/EA ~$768.80`, its note `joists usually span the short way: say which way these run; blocking,
hangers and doubled members are not in this count`; the yard's row `Joist, 2x10|31|EA|Assumed`. Point 1 would put `28 ft
is longer than lumber is stocked: say where these bear` at the head of that note, on the line, on the yard's row and on
the rim's line, and leave every figure and dollar as it is.
**Not built: stopped.** The bearing's own tests hold a floor of this very size, its joists said the short way and
nothing said of bearing, as Known: `crates/world/tests/call428.rs` b1 (line 45, 31 / 868 / 28 / 80, Known), and with a
bearing named that cuts no joist, 28 ft pieces Known (lines 77, 92, 198), the band Known beside 28 ft pieces (line 187);
`demos/bearing.sh` step 1 reads `= joist longest 28 ft` with no mark (line 43; and 90, 116). Point 1 makes each of those
Assumed. The brief says to stop there (DECISIONS.md call 428 point 6 kept this question for a floor that names nothing;
the bearing's tests were written with no such floor in mind). Two more things found: (i) the sample's rafters are
16.7705 ft and 15.7224 ft, so no plane of it would be marked; (ii) an Assumed line is not on the VIF list by being
Assumed: the second floor's joists are Assumed today and floor-0044 is not on the list, since the list asks of a thing
only a value of it that is not Known (vif.rs), and a floor's figures are not such a value. "It stands on the
verify-in-field list as any Assumed line does" is not so today, and making it so is the list's, not the figure's.

**The ceiling under the roof (points 2 and 3).** The rows: `Ceiling joists, 2x8 at 16 in` (`joists`, EA, "Joist, 2x8",
Division 6); `Attic insulation, blown, R-49` (`plan_area`, by the bag at **39.9 SF/bag**, not whole, Assumed: Owens
Corning's AttiCat PINK page, its chart at R-49: 25 bags to 1,000 SF, 17 in settled, 39.9 SF the most a bag covers;
Division 7); `Frame the ceiling` and `Blow the attic`, Labor, `plan_area`, hr, no rate. On the sample, by hand, a floor
on the upper walls' outline (0,0 to 40,28) at their top, 10 + 9 = 19 ft: 31 joists of 28 ft, 868 LF; 1,120 SF; 1,120 /
39.9 = **28.0702 bag** (29 to buy).
**Not built in the sample: stopped.** A floor at 19 ft on the second floor's outline cannot be a second floor of the
second floor (the program refuses one outline twice on one level, and faults two floors of one level over the same
ground), so it is a level of its own, "attic" at 19 ft. Tried on a copy of the sample at the command line (`level`,
`type floor`, `floor --points`, 8 in thick): the clash list moves, **47 holes to 55** (27 findings to 28, 20 to verify to
27), the ceiling cut by the riser to the attic (duct-0117), the four branches to the bedrooms (duct-0123, -0127, -0131,
-0135), the vent through the roof (pipe-0254, a finding) and two second-floor light runs (cable-0277, -0280); 193 things
tested to 194. The contract says to stop on that. Prices for "Joist, 2x8" and "Attic insulation, blown" are not added:
nothing of the sample is made of them.

**The roofer's rows (point 4).** "Roof edges and flashing" (goes on a whole roof): `Drip edge` and `Ice barrier, eaves
and valleys` copied cell for cell from "Asphalt shingle roof, whole roof" (the drip edge by the 9.8333 LF piece, whole,
as that row buys it: "Drip edge" is a material of the starter already, and one material is bought one way, call 420;
the contract's "10 ft piece, whole ones no" would have the import refuse both assemblies whole); `Pipe boots`, `boots =
unknown EA`, Unknown, "how many is the job's to say: give the count", made of "Pipe boot". On the sample, by hand: eaves
42 + 30 + 42 + 30 = 144 LF, rakes 0, so 144 / 9.8333 = 14.6441, 15 pieces whole on the line (the row buys it whole); the ice barrier 144 x 3 = 432 SF / 200 = 2.16, 3
rolls whole; 3 boots.
**Not built in the sample: stopped.** A line on the whole roof with its planes priced makes the estimate say `! counted
twice: roof is priced whole, and plane 1, plane 2 and 2 more are priced on their own as well: what both carry (its
sheathing, its shingles) is in the price twice; take one of the two off` (tried on a copy: one line on roof-0072). The
roof's edges carry nothing the planes carry, but the program's guard counts the roof's lines as the planes', and s9
holds it at none. The contract says to stop on that.

**The slab's yards exact on the line (point 5).** "Gravel base, 4 in" and "Concrete, 4 in slab" are not whole on the
line; the yard's sheet buys each whole once:

| line | was | is | moves | bought whole |
| Gravel base, 4 in, 1,120 / 81 | 14.00 CY, $532.00 | **13.8272 CY**, 13.8272 x $38 = **$525.43** | -6.57 | (14 - 13.8272) x $38 = $6.57 |
| Concrete, 4 in slab, 1,176 / 81 | 15.00 CY, $2,475.00 | **14.5185 CY**, 14.5185 x $165 = **$2,395.55** | -79.45 | (15 - 14.5185) x $165 = $79.45 |

The yard's sheet: `Gravel base, 4 in|14|CY|13.8272 CY worked out`, `Concrete, 4 in slab|15|CY|includes 5 % waste; 14.5185
CY worked out`.

**A roof plane's sheathing takes 10 % (point 6),** Assumed, "cuts at the hips and valleys: the estimator's allowance; no
standard sets it", on each "Roof sheathing" of "Standing seam roof" (and "Asphalt shingle roof"):

| plane | SF | was | with 10 % | is, at $23.60 (Cedar Flats, the yard's) |
| plane 1 and plane 3 (plane-0073, -0075) | 452.8038 | 14.1501 sheet, $333.94 | 498.0842 / 32 = **15.5651 sheet** | **$367.34** |
| plane 2 and plane 4 (plane-0074, -0076) | 251.5576 | 7.8612 sheet, $185.52 | 276.7134 / 32 = **8.6473 sheet** | **$204.08** |
| the four | 1,408.7228 | 44.0226, $1,038.92 | **48.4248** | **$1,142.84**, +103.92 |

Each line now reads Assumed (its waste is) and says `includes 10 % waste`. The yard's sheet: `Roof sheathing|49|sheet|
includes 10 % waste; 48.4248 sheet worked out`; what buying whole adds, (49 - 48.4248) x $23.60 = $13.57 (was $23.07).

**The recap, before and after** (points 5 and 6 alone move it; nothing is added to the sample):

| row | before | moves | after, by hand |
| Material | $125,204.19, 475 lines | -6.57 - 79.45 + 103.92 = **+17.90**; no line added | **$125,222.09**, 475 lines |
| of it resting on something assumed | $111,107.52 | the four sheathing lines were Known, now Assumed: +1,142.84; -6.57 - 79.45 | **$112,164.34** |
| Labor | $46,734.56, 148 lines, 841.4611 hr | 0 | as before |
| Job cost | $358,552.98, 830 lines | +17.90 | **$358,570.88**, 830 lines |
| Overhead at 10 % | $35,855.30 | | 358,570.88 x 0.10 = **$35,857.09** (35,857.088) |
| Profit at 8 % on cost and overhead | $31,552.66 | | 394,427.97 x 0.08 = **$31,554.24** (31,554.2376) |
| PRICE | $425,960.94 | +21.27 | 358,570.88 + 35,857.09 + 31,554.24 = **$425,982.21** |
| Bought whole | ~+$506.31, 14 materials | roof sheathing 23.07 to 13.57; gravel +6.57; slab concrete +79.45 | **~+$582.83**, 16 materials |

By division: 2 Site Construction $19,788.00 to **$19,781.43**; 3 Concrete $20,570.40 to **$20,490.95**; 6 Wood and
Plastics $29,865.61 to **$29,969.53**. The yard's sheet: 59 rows to quote, as before (both slab rows and the sheathing
were rows already); rows bought whole 14 to 16. The VIF list: 89 questions, ~$17,316.62, as before (neither the slab nor
a plane nor the roof is on it, and no clash's dollars are on their lines). The clashes: as before.

**What the starter gains**: two assemblies, 45 to **47**; 7 rows, 291 to **298**; 2 materials ("Joist, 2x8", "Attic
insulation, blown"), 63 to **65** ("Drip edge", "Ice barrier" and "Pipe boot" were the starter's already).

**Points moved**: s9 (the recap and Bought whole, by the table above); s13 (the slab's concrete 14.5185 CY, $2,395.55).
**Added**: s14, the slab's two lines, the four planes' sheathing with their waste, and the three rows of the yard's
sheet. Red first: on the program as it is, s9, s13 and s14 fail.

## Retaken for call 483 point 1 (forms are priced once)

The assembled sample's four poured walls are no longer formed twice: their labor places the concrete by the CY (`net_area * thickness`, 1.5 CY/hr, $50/hr, made up) where it was "Form and place the wall" by both faces at 12 SF/hr, $55/hr. Two walls 26.6667 hr $1,466.67 > 2.6337 hr $131.69; two 18.6667 hr $1,026.67 > 1.8436 hr $92.18; together -$4,538.94. Labor $46,734.56 > $42,195.62, hours 841.4611 > 759.7489, Division 3 $20,490.95 > $15,952.01, job cost $358,570.88 > $354,031.94, overhead $35,857.09 > $35,403.19, profit $31,554.24 > $31,154.81, price $425,982.21 > $420,589.94. Every other figure above that is built on these moves by the same $4,538.94; the figures above are as they were first worked.

## Retaken for call 464 (a wall's finish is measured on its face)

Line by line on the assembled sample: labor, hang and finish the board 149.787 > 144.595 hr (-$290.72), hang the siding +1.067 hr (+$57.60), paint both sides -0.892 hr (-$46.40), paint the inside face -0.665 hr (-$34.57): -5.682 hr and -$314.09, so $42,195.62 > $41,881.53 and 759.7489 > 754.0668 hr. Material +$35.16 ($125,222.09 > $125,257.25), subcontract +$206.80 (stone 133 > 135 LF, dampproofing 408 > 416 SF). Job cost $354,031.94 > $353,959.81, overhead $35,403.19 > $35,395.98, profit $31,154.81 > $31,148.46, price $420,589.94 > $420,504.25. Division 6 $29,969.53 > $29,994.91.

Bought whole $582.83 > $574.51, seven materials: wall sheathing 5.35 > 1.34 (82 - 81.9376 sheets), weather barrier 86.82 > 79.45 (3 - 2.546 rolls), gypsum board 11.32 > 2.15 (222 - 221.8487), joint compound 4.21 > 11.28 (14 - 13.4815), joint tape 1.05 > 2.15 (10 - 9.5514), primer 3.70 > 17.94 (19 - 18.4394), paint 43.80 > 33.62 (33 - 32.2692).

## Round 10 (contract 452B2, call 452): the waste the books carry

Five of the starter's rows on the sample take a waste, Assumed. No line is added; labor is not wasted.

| row | quantity | before | after, by hand | moves |
| Lap siding, 10 % | 1,895.49 SF | 1,895.49 SF, $8,245.41 | 2,085.039 SF at $4.35, **$9,069.92** | +824.51 |
| Wall sheathing, 5 % | 2,622 SF | 81.9376 sheets, $1,753.44 | 86.0346 sheets at $21.40, **$1,841.14** | +87.70 |
| Subfloor, 5 % | 1,120 SF | 35 sheets, $1,277.50 | 36.75 sheets at $36.50, **$1,341.38** | +63.88 |
| Weather barrier, 10 % | 2,291.49 SF | 2.546 rolls, $445.56 | 2.8006 rolls at $175.00, **$490.11** | +44.55 |
| Underlayment, 10 % | 1,408.72 SF | 1.4088 rolls, $133.84 | 1.5496 rolls at $95.00, **$147.22** | +13.38 |

Each is the sum of its lines, each line to the cent. Material +1,034.02.

The east wall (wall-0011): on its outside face (call 464) sheathing 285 x 1.05 / 32 = 9.3516 sheets, **$200.12** (was $190.59); weather barrier 253 x 1.10 / 900
= 0.3092 roll, **$54.11** (was $49.19); siding 169.50 x 1.10 = 186.45 SF, **$811.06** (was $737.33).

| row | before | after, by hand |
| Material | $125,257.25, 475 lines | **$126,291.27**, 475 lines |
| Labor | $41,881.53, 754.0668 hr | as before |
| Job cost | $353,959.81, 830 lines | **$354,993.83**, 830 lines |
| Overhead at 10 % | $35,395.98 | 354,993.83 x 0.10 = **$35,499.38** |
| Profit at 8 % on cost and overhead | $31,148.46 | 390,493.21 x 0.08 = **$31,239.46** |
| PRICE | $420,504.25 | **$421,732.67** |
| Bought whole | ~+$574.51, 16 materials | **~+$545.03**, 17 materials: sheathing 1.34 to 20.66, wrap 79.45 to 34.90, underlayment 56.17 to 42.79, subfloor 9.13 (37 sheets, 36.75 worked out) |

By division: 6 Wood and Plastics $29,994.91 to **$30,146.49** (the sheathing and the subfloor); 7 Thermal and Moisture Protection
$35,728.53 to **$36,610.97**.

**Points moved**: s3a; s4 (87 sheets); s5 (-616.02: the sheathing 86.0346 sheets at -$0.50, line by line -$43.02, was -$40.94); s9
(the recap); s11 (the Note `includes 10 % waste; 2.8006 roll worked out`); s14 (Division 6, 17 materials). s7's Known line was the
sheathing, whose amount is Assumed now that its waste is: the Known line read is the header stock, a yard's $3.95 on 15 LF,
$59.25, and the sheathing is read beside it, the yard's price unmarked and the amount marked.

## Round 11 (contract 488F2a, calls 511 and 521): an outside wall's framing and batts are of its outside face

The starter's lines that named the wall's own line name its outside face on the sample's 8 outside walls over the ground (20.5 and
28.5 ft for 20 and 28; 40.5 for 40). A foundation wall's concrete, forms and bars stay on its center line (call 521, ruling 2): the
outside dimensions would count each corner twice. A partition's lines are as they were. No line is added.

| on | more, by hand | moves |
| Batt insulation | 4 x 5.0 + 4 x 4.5 = 38 SF at $0.95, each line to the cent | Material +36.11 |
| Frame and sheathe the wall, 40 SF/hr | 4 x 0.125 + 4 x 0.1125 = 0.95 hr at $58.00 | Labor +55.12 |
| Insulate the wall, 150 SF/hr | 0.2533 hr at $48.00 | Labor +12.16 |

| row | before | after |
| Material | $126,291.27 | **$126,327.38** |
| Labor | $41,881.53, 754.0668 hr | **$41,948.81**, 755.2703 hr |
| Job cost | $354,993.83 | **$355,097.22** (+103.39) |
| Overhead; profit | $35,499.38; $31,239.46 | **$35,509.72**; **$31,248.56** |
| PRICE | $421,732.67 | **$421,855.50** |

By division: 6 Wood and Plastics $30,146.49 to **$30,201.61**; 7 Thermal and Moisture Protection $36,610.97 to **$36,659.24**. 3
Concrete is as it was, $15,952.01, and so are Subcontract, $136,171.03, and "Bought whole", ~+$545.03.

**Points moved**: s3a, s3b (the east wall's batts $240.35 and framing 7.125 hr, $413.25); s9; s12 (insulating it 253 / 150 = 1.6867 hr, $80.96); s14.
