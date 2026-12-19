# samplejob: the sample whole house made the way a job is made (call 399, contract 399D)

Written before it is built. A command-line demonstration (`demos/samplejob.sh`): it
drives `plumbline` from `sixteen <file> --assembled`, the same house as `sixteen`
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

The sheet goes out (`export supplier`), a yard types five prices in its Price column,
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
- **s8** `sixteen` with no flag is still 880d9fd3c364b5f7, and `house` is unchanged.

Red first: on the program as it was, `sixteen <file> --assembled` is refused
("sixteen takes one file and nothing else") and the rest is not run.
