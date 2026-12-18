# Judgment of the five mends of call 386 (M4, M5, M6+M13, M7, M10), 2026-12-17

Judge 2, on the built program, command line only. Made-up job: one level 9 ft, two walls 20 ft,
"Outside, 6 in" priced as "Exterior wall, 2x6, lap siding", starter assemblies, Wall sheathing
$18.40/sheet, Lap siding $4.25/SF. By hand: sheathing 180 SF / 32 = 5.625 -> 6 sheets x $18.40 =
$110.40 a wall ($220.80); siding 180 x 4.25 = $765.00 a wall ($1,530.00); job cost $1,750.80.
(Figures in the program agree.) Work folder: scratchpad m5/judge2/.

## What held (written as I go; findings follow below)
- M4: a price in the material's unit ($20/sheet) says only "this price is the line's own; it no
  longer follows ..." with no unit claim; a price in another unit ($1.10/SF on a sheet line) is
  refused ("a price does not carry from one unit to another"); "order" alone, both together, a second
  price after the first, a Known price, and a Labor $/hr all say nothing false about unit.
- M5: after price + order typed on wall-0100's sheathing, then `made_of "Wall sheathing" --line
  "Wall sheathing"`: `estimate` identical to before (diff empty) and the job file identical (cmp);
  a second `made_of` says nothing is dropped (does not claim a drop).
- M6/M13 refusals: a 5-line by 54-material matrix on wall-0100 (studs EA, plates LF, sheathing SF,
  lap siding SF, gypsum SF, each tried against every material of the starter, all priced $10/unit):
  270 tries, 91 taken, 179 refused; every refusal left the job file byte-for-byte (cmp); every taken
  one came out with a figure (none left out for unit: e.g. lap siding made of "Asphalt shingles"
  1.80 SQ x $10 = $18.00 by hand 180/100 x 10 = 18.00). No unit-meeting material refused that I
  found (EA line vs EA, LF vs LF, SF vs SF/sheet/roll/SQ/CY-with-SF-order all taken). Refusals are
  one line each and name unit, material and what is missing.
- M7 (Labor): "wall-0101 cost line "Hang the siding" is a Labor line; only a Material line is made
  of a material" (see N5 for the other cost types).
- M5 (more): advice appears for a price list change by `set "<material>" price` and by `import prices`;
  with two kept lines it names both (joined by "; " in one long line); following it for both walls gives
  sheathing 6 x $25 = $150.00 each, job cost $1,830.00 (by hand 1,530 + 300). Typing $20 on a line, then
  `made_of`, then comparing: `estimate` identical, file identical (cmp); `unit_cost unknown` on the
  line then `made_of` also returns to the byte.
- M6 (more): "ordered at" given to the material by its path then makes the refused `made_of` work:
  Test sheet 48 SF/sheet, $10/sheet: 180/48 = 3.75 -> 4 sheets x $10 = $40.00 (program: ~4.00 sheet
  $40.00; job cost $1,680.40 = 1,530 + 40 + 110.40). Material order changed to 40 SF/sheet: 4.5 -> 5
  sheets, $50.00, job cost $1,690.40. A material order that would leave a line with no figure
  ("8 LF/sheet" under an SF line) is refused and the file is unchanged.
- M7: Subcontract: "is a Subcontract line; only a Material line is made of a material"; General
  conditions, Fabrication, Supervision, Labor the same, each its own name. There is no cost type
  "Equipment" in this program ("equipment is not a cost type"), so that case cannot be made.
  A Material line that is made of the element's material says: "is made of the thing's own material;
  it is not made of "Lap siding" as well".
- M10: 8 tables of rows (one price changed in one row, in two rows, in all four sheathing rows, one
  "ordered at" changed in one row, the table as written, a new material at two prices, at two "ordered
  at", at the same price in three assemblies, a new material in a row with no price, a row in
  lower case or with spaces around the name, a row in another unit, a row marked Known): every count
  adds up to the rows of the table (checked: 202 = 152 + 50; 202 = 165 + 36 + 1; 202 = 198 + 4;
  202 = 202; 209 = 189 + 18 + 2 added rows; 204 = 189 + 15), no row counted twice, a new material
  in three assemblies is added once ("1 material ... added"), the job file is byte-for-byte after every
  reply that took nothing (cmp), and two rows the same as each other and the job's are taken.
- Round trip: the job above (every material priced $10 a unit, sheathing $18.40, siding $4.25 and
  North Yard $4.60 Known) written out as assemblies CSV, price list CSV and database workbook. Into an
  empty job: `import assemblies` then `export assemblies` is the same file to the byte; `import prices`
  (no flags) then `export prices` the same file, with the supplier row taken as North Yard's, Known,
  "yard quote"; `import database` of the workbook, then `export database`: every part of the workbook
  identical except docProps/core.xml (its time); `export prices` and `export assemblies` of that job
  the same to the byte. Two walls drawn in each (empty job + table, empty job + workbook, and a
  starter job priced by hand): `estimate` the same in all three, Job cost $13,150.80. A made-of line
  made of another material (lap siding made of "Asphalt shingles") leaves the assemblies table
  unchanged (the table is the assembly's, not the wall's). Saving again: the same price, the same
  `made_of`, importing the job's own tables and workbook, and `check` each leave the file the same.

## Findings

### N1. M6+M13: the refusal says how to give the material an "ordered at" and the command it gives does not work
Against M6/M13 ("the refusal says what to do, and doing it then works").
    $P new j.json "x"; import assemblies j.json starter; $P material j.json "Test sheet" sheet
    $P set j.json wall-0100 made_of "Test sheet" --line "Wall sheathing"
Said (exit 1, file unchanged): `... "Test sheet" is bought by the sheet; give it an "ordered at"
first: set <job> "Test sheet" order "<how many> SF/sheet"`
Doing exactly that:
    $P set j.json "Test sheet" order "48 SF/sheet" --status Assumed --source made-up
Said: `plumbline: no element Test sheet` / `a thing is given by its path, like wall-0004; ...` exit 1.
Same for a starter material: `set j.json "Wall sheathing" order "40 SF/sheet" ...` -> "no element
Wall sheathing". What works is the material's path: `set j.json material-0104 order "48 SF/sheet"
--status Assumed --source made-up` ("set material-0104 order = 48 SF/sheet (Assumed) / no measure
changed"), which a person finds in `price list`. (Price by name works; order by name does not.)
Then `made_of` takes (4 sheets = 180/48 = 3.75 whole). The job file did not change on the failed
advice. The test only checks the words of the advice, not that it runs. Also says "<job>" for the
file, and the command needs --status/--source which the advice leaves out.
Grade: CONFUSES (the advice is wrong as written).

### N2. M4: a price typed alone (or an "ordered at" typed alone) takes both from the material; the reply names only one
Against M4 (the reply must be true and whole).
    cp base.json c.json   # wall-0100/-0101 sheathing made of "Wall sheathing", $18.40/sheet, 32 SF/sheet
    $P set c.json wall-0100 order "48 SF/sheet" --line "Wall sheathing" --status Assumed --source made-up
Said: `set wall-0100 order = 48 SF/sheet, whole ones (Assumed)` / `this "ordered at" is the line's own; it
no longer follows "Wall sheathing" in the price list`. True, but the line also took the PRICE as its own
($18.40/sheet, frozen). Then `set c.json "Wall sheathing" price '$30/sheet'` says the line "keeps its own
$18.40/sheet (the list says $30.00/sheet)" and the line stays at 4 sheets x $18.40 = $73.60 while the
other wall's follows ($180.00 at 6 sheets x $30). Typing the price alone has the mirror: the line keeps
32 SF/sheet when the material's order later changes to 48 (wall 1 6 sheets x $20 = $120.00, wall 2 4
sheets x $18.40 = $73.60 after `set material-0016 order "48 SF/sheet"`); that reply says only "this
price is the line's own". An estimator who types an "ordered at" thinks only that figure left the list.
Job file: changed as typed, no other change. Grade: CONFUSES (minor; the later advice does say how to
follow again).

### N3. M10: a row that differs from the job only in how sure it is, or where from, is counted "the same"
Against M10 ("anything counted as the same that is not").
    # a0.csv = `export assemblies` of the job (Wall sheathing $18.4/sheet, Assumed, made-up)
    # row 21 only: "Unit cost: how sure" = Known, "Unit cost: where from" = yard quote
    $P import assemblies r.json a_sure.csv
Said: "set: 0 / the same as the job already has: 202 / not used: 0", no NOTE. Same when every sheathing
row's "Ordered at: how sure" is changed to Assumed (job: Known, a 4 ft by 8 ft sheet). The job stands
(file unchanged, which is the rule of call 385 point 4), but the estimator who marked a price Known in
his table is told nothing; his rows are counted as the same as the job's. The rows that differ in the
price or the "ordered at" are named in a NOTE; those that differ in how sure are not.
Expected: counted with the 4 rows "say otherwise" and named. Job file: unchanged. Grade: CONFUSES (minor).

### N4. M10: the hint says "a material's price is changed in the price list" when the rows disagree on the "ordered at" only
    # a0.csv with row 34's "Ordered at" 40 SF/sheet instead of 32 (prices all $18.4/sheet)
    $P import assemblies r.json a_order2.csv
Said: rows 21 and 34 named correctly ("$18.4/sheet, ordered at 32 SF/sheet, whole ones in row 21 and
$18.4/sheet, ordered at 40 SF/sheet, whole ones in row 34") and then: `NOTE: a material's price is
changed in the price list, not in an assembly's rows: set <job> "Wall sheathing" price ..., or import
prices`. The price is not what the rows disagree on; the "ordered at" is, and (N1) the way to change
it is by the material's path, not named. Expected: say "ordered at" (and how) when that is what
differs. Job file unchanged. Grade: CONFUSES (minor).

### Note (not a finding). M7: the other cost types
Not a defect in the mend: "Equipment" is not a cost type of this program; Subcontract, General
conditions, Labor, Fabrication and Supervision were each tried and each is named by its own name.
Said so the lead does not look for a missing case.

## Words (noted, not mended now)
- "no measure changed" after `set material-NNNN order ...` (the one place that sets a material's order):
  a programmer's phrase; nothing says what the order did reach.
- `Mark its unit cost unknown first (set unit_cost unknown)`: a field name of the program in an
  estimator's sentence (order refusal on a line when the unit would change).
- One thing, three words for it: "ordered at" (screens, replies), "order factor" (`show`, the order
  refusal: "An order factor turns what a line measures into what is bought"), "order conversion"
  (assemblies table refusal: "its order conversion does not say how sure it is").
- The refusal of a material's order that would leave a line with no figure (`set material-0102 order
  "8 LF/sheet"`) is one long paragraph of about 90 words with a second explaining sentence; one short
  line was asked for.
- The advice to follow the price list again starts "set <job> wall-0100 made_of ..." (the file name left
  as "<job>"), and with two lines kept is two such sentences joined by ";" in one line.
- `"" does not say what it is for: a price in a library is dollars for a unit, like $4.25/SF` for a blank
  price cell: "what it is for" is not what the cell lacks (the unit); a blank price is not said to be
  blank.
- "is made of the thing's own material; it is not made of "Lap siding" as well": "the thing's".
- An assembly refused whole prints a line "nothing wrong with this row; it is left out with the rest of
  its assembly, which is refused whole because of row 21" for each of its other rows: 46 such lines in
  one reply to one edited price.
- `made_of unknown --line "<line>"` says the price list has no material called "unknown"; there is no
  way said to take a line off a material without typing a price on it.
