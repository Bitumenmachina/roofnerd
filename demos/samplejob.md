# samplejob: the sample whole house, made the way a job is made

A command-line demonstration (`demos/samplejob.sh`). It drives `buildos` from
`sixteen <file> --assembled`: the house `sixteen` draws, priced from the starter's
assemblies and a made-up price list. Every name and price is made up; no yard, price
or job here is a real one. (Calls 399, 402, 408, 410, 411, 452, 464, 483, 505, 511;
the house as contract 488F2 leaves it. What each round before this one moved is in
this file's history.)

## The house

Two floors, 40 ft by 28 ft on its outside walls' center lines, 2x6 walls 6 in thick,
so 40 ft 6 in by 28 ft 6 in to their outside faces. First floor 10 ft floor to floor,
second floor walls 9 ft. A hip roof, 6:12, a poured foundation 4 ft deep.

- **Both floors go to the outside face of the outside walls** (calls 455 and 488):
  40.5 x 28.5 = **1,154.25 SF**, 2 x (40.5 + 28.5) = **138 LF** round. The slab is laid
  by its walls; the second floor too, its line said.
- **Doors are 6 ft 8 in** and are called so: 3 ft, 2 ft 8 in and 2 ft 6 in wide. The
  first floor's south wall has the 3 ft door, 20 SF, and two 5 ft by 5 ft windows, 50.
- The attic trunk, its riser and its branches run at 18 ft 9 in, under the roof
  and not through it.
- Every fixture stands at the pipe that serves it, and touches none it is not joined to.
- The kitchen sink's rim is at 3 ft, the counter's height.

## How it is priced

The starter comes in (`import assemblies ... starter`'s road), and each thing takes the
starter assembly that fits it by the verbs a person uses: a wall, floor, door or window
type `priced_as`; rooms, roof planes, eaves, ridges and hips by their kind; the ground
floor's outside walls, the wet walls, the bath, the kitchen, the utility room, each run,
fixture and piece of equipment by `apply`. Three made-up yards' lists come in; a yard's
price is Known, sourced to its list. Every other price, wage and rate is the estimator's
own, Assumed, "made-up price book". Where the starter has no assembly (the elbows, the
registers and grilles, the superintendent, site clearing, driveway, sauna and elevator)
the thing keeps the line `sixteen` gives it, Assumed.

A quantity is worked to four places, half up; an amount is that figure times the price,
to the cent, half up.

## Ten lines by hand, across six divisions

| division | on | line | quantity, by hand | price | amount |
|---|---|---|---|---|---|
| 2 | first floor's floor | Excavation and grading | 40.5 x 28.5 = 1,154.25 SF | $1.85/SF | $2,135.36 |
| 2 | first floor's floor | Gravel base, 4 in | 1,154.25 / 81 = 14.25 CY | $38/CY | $541.50 |
| 3 | first floor's floor | Concrete, 4 in slab | 1,154.25 x 1.05 / 81 = 14.9625 CY | $165/CY | $2,468.81 |
| 3 | first floor's floor | Place and finish concrete | 1,154.25 SF | $2.40/SF | $2,770.20 |
| 6 | second floor's floor | Subfloor | 1,154.25 x 1.05 / 32 = 37.8738 sheets | $36.50 | $1,382.39 |
| 6 | second floor's floor | Floor joists, 2x10 at 16 in | 40.5 ft / 16 in = 30.4 spaces: 31 on the marks and one at the end, 32 EA | $24.80 | $793.60 |
| 9 | first floor's south wall | Gypsum board, inside face | (39.5 x 10 - 70) x 1.10 / 32 = 11.1719 sheets | $14.20 | $158.64 |
| 9 | first floor's east wall | Gypsum board, inside face | 239.25 x 1.10 / 32 = 8.2242 sheets | $14.20 | $116.78 |
| 15 | riser to the attic, piece 2 | Ductwork, installed | 26.2 - 14 = 12.20 LF | $18/LF | $219.60 |
| 16 | service entrance, elbow 1 | Fitting, installed | 1 EA, a conduit's elbow, so Division 16 | $38 | $38.00 |

(27 CF to the CY and 4 in thick is 81 SF to the CY. The east wall's inside face is
27.125 ft by 10, less its two windows' 32 SF. Its frame is laid out in point s3.)

## What the whole comes to

| row | by hand |
|---|---|
| Material | $126,499.31, 475 lines |
| Labor | $41,993.79, 148 lines, 756.0469 hr |
| Supervision, Subcontract, General conditions | $40,800.00, $136,204.09, $9,850.00 |
| Job cost | $355,347.19, 830 lines |
| Overhead at 10 % | 355,347.19 x 0.10 = $35,534.72 |
| Profit at 8 % on cost and overhead | 390,881.91 x 0.08 = $31,270.55 |
| PRICE | $422,152.46 |
| Bought whole (in no total) | +$484.95, 17 materials |

What contract 488F2 moved, from $355,097.22:

| what | by hand | moves |
|---|---|---|
| the slab, 34.25 SF more | excavation 63.36, gravel 16.07, vapor barrier 3.94, wire 9.59, concrete 73.26, finishing 82.20 | +$248.42 |
| the second floor, 34.25 SF more | subfloor 41.01, one joist 24.80, 1 LF of rim 2.95, labor 0.7611 hr 44.14 | +$112.90 |
| the attic's ducts, 15 in lower | 5 risers' 1.25 LF, 6.25 LF x $18 | -$112.50 |
| the doors, 6 ft 8 in for 6.67 ft and 2 ft 8 in for 2.67 ft | board, paint and their labor beside them | +$1.15 |
| the service entrance's elbow | $38.00 from Division 15 to 16 | $0.00 |

## What a yard is asked

Each row that had no size had it from nobody. The starter now says one, and the row
reads **Assumed**: a header two 2x10, a rim joist 2x10, wall and roof sheathing 7/16 in,
subfloor 23/32 in, gypsum board 1/2 in, all sheets 4x8. The drawings decide.
A lumber's species and grade, a batt's R value, concrete's strength and a trim's section
are not on the sheet: the job has no place that holds one with where it came from.

## The clashes that are left, and the mistake each one is

`buildos clashes` lists five hard clashes, each two drawings that put two things in one
place. `crates/world/tests/call488f2.rs` holds them by name.

| clash | where | the drawing's mistake |
|---|---|---|
| first-floor trunk, west, piece 2, and the soil stack | wet wall, 8 ft 5 in up | The HVAC plan runs the trunk along the wall the plumbing plan puts the stack in. The trunk moves out of the wall. |
| riser to the attic, piece 2, and the vent through the roof | attic, over the wet wall | The attic duct crosses the wet wall where the vent goes up. One of them offsets. |
| return grille, first floor, and the cold main to the baths | utility room, 8 in up | The grille is on the wall face the main is run on. The main drops into the wall or the grille moves. |
| water service, piece 4, and the kitchen sink's waste | kitchen's north wall, 8 in up | Two of the plumber's own systems at one height. The service goes over the waste. |
| waste from tub 2, piece 1, and the first-floor lights' cable | under the second-floor bath | The electrician's cable is drawn through the joists where the tub's trap drops. The cable goes one bay over. |

A water closet in its own soil stack, a water heater in its own supply, a lavatory's hot
branch lying in the hot main: these were the sample's own mistakes, and are gone.

## The points the script checks

- **s1** the job is written; no Material line is priced by itself, and the price list has
  every material a line is made of.
- **s2** the recap's Labor row has hours and dollars.
- **s3** the first floor's east wall and its partition at 24, line by line. The wall is
  28 ft on its center line, 28 ft 6 in outside, 27 ft 1 1/2 in inside; two windows, 32 SF.
  Studs: 22 places at 16 in, 5 of them in the windows, a cripple over and one under each:
  17 + 10 + 4 kings + 4 jacks = 35, x 1.10 = 39 whole, $267.15. Plates 84 LF x 1.10 / 16
  = 6, $81.60. Headers (4.25 + 3.25) x 2 = 15 LF, $59.25. Sills 7 LF, $6.02. Sheathing
  285 x 1.05 / 32 = 9.3516 sheets, $200.12. Weather barrier 253 x 1.10 / 900 = 0.3092
  roll, $54.11. Batts 253 SF, $240.35. Siding (253 - 83.5) x 1.10 = 186.45 SF, $811.06.
  Stone 28.5 LF, $2,707.50. Corner boards 2 x 7 = 14 LF, $39.90. Framing 285 / 40 =
  7.125 hr, siding 169.5 / 30 = 5.65 hr. The partition: 10 studs, 11 bought, $45.65; 3
  plates, $26.70; board 203.625 x 1.10 / 32, $99.39; paint $46.83; 1.8 hr, $104.40.
- **s4** the yard's sheet: each row in the unit it is sold by, no row of 0; Wall
  sheathing 87 sheets (2,622 x 1.05 / 32 = 86.0346), Plate, 2x6 66 EA.
- **s5** five prices typed on that sheet, brought back as CSV and as a workbook: Material
  moves by -43.02 (sheathing, -$0.50) - 33.00 (66 plates) + 24.00 (4 downspouts) - 54.00
  (9 doors' hardware) - 510.00 (17 windows) = -$616.02.
- **s6** three yards side by side on Stud, 2x6.
- **s7** an Assumed amount is marked ~ and a Known one is not.
- **s8** the plain house, `house` and `sample` by their checksums.
- **s9** the roof's framing: 20 + 14 + 20 + 14 rafters at $18.40; the planes' 452.8038
  and 251.5576 SF at 35 SF/hr; nothing priced twice; the recap above.
- **s10** the lines kept from `sixteen` have its quantity and price, Assumed.
- **s11** the wet walls are 2x6 (10 studs $68.50, 3 plates $40.80); paint by the gallon,
  wrap, underlayment and vapor barrier by the roll; the wrap 2.546 x 1.10 = 2.8006, 3 rolls. Its Note says the roll first, `900 SF roll` (call 542);
  so do s13's tape, compound, thinset, grout and paper on the yard's sheet.
- **s12** the finish trades' labor on the east wall, the partition, the living room, the
  bath and the kitchen; 71 such lines, each Assumed; the yard's board 222 sheets
  (221.8599) and paint 33 gal (32.2707).
- **s13** the ridge, the hips, the flooring's waste (614.7188 x 1.05 = 645.4547 SF; tile
  53.5391 x 1.10 = 58.8930), what a finisher buys beside the board, and their rows.
- **s14** the slab's gravel and concrete exact on the line; each roof plane's sheathing
  with 10 % (15.5651 and 8.6473 sheets); what buying whole adds; Division 2 $19,860.86,
  3 $16,121.00, 6 $30,314.51.
- **s15** the ten lines above and the five hard clashes, by name.
