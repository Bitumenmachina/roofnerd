# Judgment of M5a (made-of lines priced from the price list), 2026-12-17

Judge: did not build it. Program judged: the frozen build `scratchpad/m5/new/plumbline`;
compared with `scratchpad/m2wb/lead2/plumbline` (before call 384). Every name, price
and quantity below is made up. Work folder: `scratchpad/m5/judge/` (`$P` = new, `$O` = old).
Seats: (1) estimator, (2) builder, (3) supplier's counter man, (4) last year's job.

## Findings

(Setup used below, `h.json`: `new`; `import assemblies h.json starter`; level Main 8 ft; wall type
"Lap 6" priced_as "Exterior wall, 2x6, lap siding"; floor type "Slab 4" priced_as "Slab on grade, 4 in";
`wall ... --points "0,0 24,0 24,16 0,16" --closed --height "8 ft"`; `floor --walls`; `roof "Main roof"
--points (same) --pitch 6:12 --eave-height "8 ft"`; `set h.json roofs priced_as "Asphalt shingle roof,
whole roof"`; a 3 ft x 6 ft 8 in door in wall 1 at 6 ft. Then `set h.json "<material>" price ...`
for Wall sheathing $21.50/sheet, Gypsum board $13.20/sheet, "Plate, 2x6" $9.85/piece, Lap siding
$3.95/SF, Roof sheathing $24.10/sheet, "Concrete, 4 in slab" $165/CY.)

## What held

- Hand figures, all to the cent (by hand / program / agree):
  wall 1 (24 ft, door) lap siding 192-20=172 SF x 3.95 = $679.40 / $679.40 / yes;
  wall 1 gypsum 172 x 1.10 = 189.2 SF / 32 = 5.91 -> 6 sheets x 13.20 = $79.20 / $79.20 / yes;
  wall 3 (24 ft, no opening) gypsum 192 x 1.10 = 211.2 / 32 = 6.6 -> 7 sheets = $92.40 / (in the
  $1,029.05 of wall 3, reply total) / yes;
  wall 2 (16 ft) plates 48 LF x 1.10 = 52.8 / 16 = 3.3 -> 4 pieces x 9.85 = $39.40 / $39.40 / yes;
  wall 2 sheathing 128 / 32 = 4 sheets x 21.50 = $86.00 / $86.00 / yes;
  slab 384 SF / 81 = 4.74 -> 5 CY x 165 = $825.00 / $825.00 / yes;
  hip roof 384 x 1.1180 = 429.3 SF, +10% = 472.3 / 32 = 14.8 -> 15 sheets x 24.10 = $361.50 / $361.50 / yes.
- Material recap $4,546.40 over 18 lines = the sum of the 18 lines by hand; Division 6 $968.80 over
  9 lines = by hand; each `set ... price` reply's before/after job cost moved by exactly the lines it named.
- One price on "Wall sheathing" reached all 4 walls' lines and said "4 lines on 4 things".
- `yard.csv` (Material, Bought by, Price): a name in another case with spaces ("  lap SIDING  ") is
  matched to Lap siding; a row in SF for a material bought by the sheet, a negative price, a
  non-figure, an empty price and a name the job lacks are each refused and named by row; with and
  without `--supplier` alike. The suppliers-side-by-side table says for each supplier "26 of 60" /
  "16 of 60" lines in its total and names each line left out.

### M1. A supplier's $0 row becomes the estimator's price and the recap says nothing (seat 3, seat 2)
    cp h0.json hs.json
    printf 'Material,Bought by,Price\nPaint,SF,0\n' > zero.csv     # (yard.csv's row 5 is this row)
    $P import prices hs.json yard.csv --supplier "East Yard" --status Assumed --source made-up
    $P price hs.json list ; $P estimate hs.json
Said: "Paint from East Yard: $0.00/SF ... the job had no price for it and takes East Yard's". The
estimator's own price for Paint is now $0.00, sourced "East Yard's price list"; the 4 paint lines
leave the "left out" list and are counted in the Material recap as priced (26 lines, where 22 have a
dollar figure). Each paint line carries "! its price is $0.00 as entered", and the import gives one
NOTE, but THE RECAP, the job cost and the price say nothing of lines at $0. A counter man who writes
0 for "we do not stock it" has priced the job's paint at nothing for every wall, and the builder's
one number is short by it. With call 384 this one row now reaches every line made of the material
(105 starter lines can be reached this way). Should: a supplier's $0 not become the estimator's
price where he had none (or be refused as "no price", like the empty cell of row 11), and the recap
should count and name lines at $0. Grade: LOSES OR HIDES SOMETHING (near WRONG MONEY).

### M2. Two rows of one list at two prices: the first is taken (seat 3)
Same command; `yard.csv` rows 7 and 8: "Batt insulation,SF,0.85" and "...,0.95". Said: "row 8: ... row 7
of this list already prices it, at $0.85/SF; this row says $0.95/SF, and was not used". Row 7's
$0.85 is set and, with `--supplier`, also becomes the estimator's price. Call 384 point 2 refuses both
rows of an assemblies table that disagree; the price list takes whichever came first. Which of two
quoted prices is right is not the program's to guess. Should: neither taken, both rows named (as
the assemblies table does). Grade: CONFUSES (the money can be wrong by the order of the rows).

### M3. "generic" in the suppliers table is the estimator's price (seat 1, seat 2)
`$P estimate hs.json`, SUPPLIERS, SIDE BY SIDE: columns "generic" and "East Yard"; under it "? generic
leaves out ...". The price list calls the same column "estimator". One thing, two words; "generic"
is not what an estimator calls his own price. Grade: WORDING.
- A price typed on wall 1's made-of sheathing line (`set ht.json wall-0101 unit_cost '$24' --line
  "Wall sheathing"`): the line $144.00 (6 x $24, by hand the same), the other 3 walls keep $21.50,
  the price list's riding drops to 3 lines, $301.00 (by hand 129+86+86); `made_of` ties it back and
  says "$24.00/sheet and ordered at 32 SF/sheet are dropped". A price in SF on a sheet line is
  refused. An "ordered at" of 48 SF/sheet on wall 3: 192/48 = 4 sheets, $86.00, by hand the same.
  A later material price ($23) moves the 3 tied lines by exactly $21.00 (by hand 1.50 x 14 sheets)
  and names wall 3 as keeping its own $21.50.

### M4. The reply to a price typed on a made-of line ends in mid-word (seat 1)
    cp h0.json ht.json
    $P set ht.json wall-0101 unit_cost '$24' --line "Wall sheathing" --status Assumed --source made-up
    $P set ht.json wall-0103 order "48 SF/sheet" --line "Wall sheathing" --status Assumed --source made-up
Both say: "it is now priced in $/sheet; it was priced in " and stop. The line was priced in $/sheet
before too (by its material), so the line should not be said at all, or say "$/sheet, as before".
Grade: CONFUSES.

### M5. After a material's price changes, the advice for a line that kept its own is the wrong way (seat 1)
    (after M4's two commands, and `set ht.json wall-0101 made_of "Wall sheathing" --line "Wall sheathing"`)
    $P set ht.json "Wall sheathing" price '$23/sheet' --status Assumed --source made-up
Said: "1 cost line named as an item on the list had a price and keeps it: "Wall sheathing" on wall 3
keeps $21.50/sheet (the list says $23.00/sheet). To take the list's, type it on the line". Typing
$23 on the line keeps the line its own (it still will not follow the next price); the way to follow
the list is `made_of`. "named as an item on the list" is also not what happened: the line left its
material when its "ordered at" was typed. Should: "to follow the price list again: set ... made_of
"Wall sheathing"". Grade: CONFUSES.

### M6. `made_of` takes a material in a unit the line cannot be priced in, and says it is priced (seat 1)
    cp ht.json hu.json
    $P set hu.json wall-0102 made_of "Lap siding" --line "Studs, 2x6 at 16 in"
Said: "made of "Lap siding", priced from the price list", exit 0. The estimate then: 15.00 EA at
$3.95/SF, no figure, "? its material ... is priced in $/SF, and this line comes out in EA". Nothing is
silently priced (the line is left out and said), but the reply said it was priced. A price typed in
the wrong unit is refused; this should be refused the same way, or say it now has no figure.
Grade: CONFUSES.

### M7. Refusal of made_of on a Labor line reads backwards (wording)
    $P set hu.json wall-0102 made_of "Lap siding" --line "Hang the siding"
Said: ""Hang the siding": is made of "Lap siding", so its cost type is Material" (refused, exit 1).
Should read like: "Hang the siding is a Labor line; only a Material line is made of a material".
Grade: WORDING.
- Assemblies table out of the priced job, into a new empty job (`export assemblies h0.json a0.csv`;
  `new e1.json`; `import assemblies e1.json a0.csv`): `export prices` of both the same, line for
  line (price, unit, ordered at, how sure, where from); `export assemblies` of both the same to the byte.
- `export prices hs.json ps.csv` into a fresh starter job with `import prices`: the Supplier column
  is honoured (East Yard's rows land as East Yard's), 12 set, 46 the same, none lost.

### M8. The price sheet sent to a yard comes back with the estimator's own prices as the yard's quotes (seat 3, seat 2)
    $P export prices h0.json send.csv          # the sheet to send: it carries our own prices
    # the counter man fills Price on 7 empty rows and leaves the rest as he found them (back.csv)
    cp h0.json hw.json
    $P import prices hw.json back.csv --supplier "West Yard" --status Assumed --source made-up
    $P estimate hw.json        # SUPPLIERS, SIDE BY SIDE
Said: "Lap siding from West Yard: $3.95/SF, which West Yard had not quoted", the same for Concrete
$165, "Plate, 2x6" $9.85, Roof sheathing $24.10, and (where he overwrote them) Wall sheathing and
Gypsum board. West Yard never quoted Lap siding, Concrete, Plates or Roof sheathing: those are the
estimator's figures on the sheet he sent out, now shown as West Yard's quote beside his own, equal to
it, and counted in West Yard's total. The sheet as written out has no way to say which prices are
the yard's. Two ways round it fail: `export supplier` (M9) cannot be brought back, and the price
list is the only sheet that does. Should: a sheet to send a yard that carries none of our prices
and comes back (or, on import with --supplier, a row whose price is the estimator's own, unchanged,
is not taken as the supplier's and is counted). Grade: WRONG MONEY (the side by side compares the
estimator against himself and a yard's total is made of prices it did not give).

### M9. The "materials to quote" sheet cannot be brought back with prices filled in (seat 3)
    $P export supplier h0.json sup.csv          # header row: What to quote,Quantity,Unit,Lines,How sure,Note,Work
    # a Price column added and two rows filled (supback.csv)
    $P import prices hx.json supback.csv --supplier "West Yard" --status Assumed --source made-up
Said: "this is not a price list this program can read: within its first rows it has no row of
headings with a column for what is priced (Material, Item or Description) and one for the price".
The sheet the program writes for a yard to quote ("What to quote") is not one its own import reads.
Grade: CANNOT DO THE WORK.

### M10. One price edited in the assemblies sheet refuses four whole assemblies, and the counts contradict (seat 1)
    $P export assemblies h0.json a0.csv
    # row 21 only ("Exterior wall, 2x6, lap siding", Wall sheathing): Unit cost $21.5/sheet -> $25/sheet (a1edit.csv)
    cp h0.json hv.json; $P import assemblies hv.json a1edit.csv
Exit 0. "set: 0 ... not used: 50": four whole assemblies (lap siding, stone wainscot, brick veneer,
stucco) refused, 46 rows of them each said "nothing wrong with this row". The job keeps what it had,
so no money moves, but the estimator's natural edit does nothing and he is told "one material is
bought and priced one way", which does not say where to change it (the price list). With every
sheathing row changed alike (a2edit.csv): "the same as the job already has: 202" and then "NOTE: 4
rows say a material otherwise than the job has it, and the job's price list stands": 202 the same
and 4 not the same in one reply. Should: one line saying the price of a material is changed in the
price list (`set "<material>" price` or `import prices`), and the 4 rows not counted as the same.
Grade: CONFUSES.

### M11. Prices are written out as "$21.5/sheet", "21.5", "3.6" (wording)
`export assemblies` Unit cost "$21.5/sheet"; `export prices` Price "21.5", "3.6", "0". Trades write
$21.50. Grade: WORDING. (`export supplier` also writes "Main roof ()" for a line with no name, "Pipe
boot ... 1 of its lines has no quantity: Main roof ()".)
- With `--supplier` a row's "Ordered at" (48 SF/sheet typed for Gypsum board) is not read and is said
  so in a NOTE, by row. Held.
- `export database` (workbook and folder) into a new empty job: prices and assemblies the same to the
  byte. A material renamed alike in both tabs comes in under its new name, priced; renamed only in
  the Assemblies tab's "Made of", a material of the new name is made from the row's cells, priced
  the same, and said. Two rows of the Prices tab at two prices: the whole workbook refused, the job
  as it was. Into a job that already has the assemblies, a changed tab is refused whole and said.

## The old job (seat 4)
Made with the program as it was (`$O`): `new old.json`; starter; the same box of 4 walls, slab and
roof; `set <each wall> unit_cost '$21.50' --line "Wall sheathing"`, `'$13.20' --line "Gypsum board,
hung and finished"`; wall 1 `'$3.95' --line "Lap siding"`.
- Held: `$P estimate old.json` is the same as `$O estimate old.json` to the byte (job cost $1,505.20
  over 9 lines, by hand 129+758.40+92.40+86+66+129+92.40+86+66 = $1,505.20). The same price set again
  by `$P` saves the same file (timestamp aside), and `check` says "saving it back writes the same file".

### M12. Last year's job cannot take the new starter: 174 rows refused, no way forward said (seat 4)
    cp old.json old2.json; $P import assemblies old2.json starter
Exit 0. "set: 0, the same as the job already has: 28, not used: 174", each of the 174 "the job already
has an assembly called ... and it is not the same: it was left as it is". The job is unchanged and its
price list stays empty ("no line of this job is made of a material"), so a yard's list reaches none of
last year's lines. The reply does not say what differs (the "Made of" of the new starter) nor how to
take it. The only road found is a line at a time (M13). Should: say once that these assemblies differ
only by what their lines are made of, and offer the way to take the new ones (a verb, or a flag), with
the lines on things that follow. Grade: CANNOT DO THE WORK.

### M13. Tying an old line to a material drops its "ordered at" and the line falls out of the job cost (seat 4)
    cp old.json old3.json
    $P material old3.json "Wall sheathing" sheet
    $P set old3.json "Wall sheathing" price '$22/sheet' --status Assumed --source made-up
    $P set old3.json wall-0047 made_of "Wall sheathing" --line "Wall sheathing"
Said: "made of "Wall sheathing", priced from the price list; the line's own $21.50/sheet and ordered
at 32 SF/sheet are dropped", exit 0. The line is now 192.00 SF at $22.00/sheet, no figure ("? ... is
priced in $/sheet, and this line comes out in SF"); the job cost falls from $1,505.20 to $1,376.20.
It is named among the lines left out, so it is not silent, but the reply says the opposite of what
happened ("priced"). The material made by `material` has no "ordered at", and nothing said to give it
one. Should: refuse, or carry the line's "ordered at" to a material that has none, or at least say the
line now has no figure and what to set (`set "<material>" order "32 SF/sheet"`). Also, `set "Wall
sheathing" price` before it said "To take the list's, type it on the line" (M5). Grade: CONFUSES (the
money drops by a whole line, said only in the estimate).
- Unknown: `set hk.json "Lap siding" price unknown --status Unknown --source "yard to call back"`: the
  4 lines leave the job cost ($4,546.40 -> $2,097.40, by hand 4,546.40 - 2,449.00), each named under
  its division with its reason. A price on "Pipe boot" whose line has no quantity: "1 of them still
  has no figure". Held.
- Waste typed on a made-of line (15% on wall 1's gypsum) stays the line's and the line still follows
  the material: 172 x 1.15 = 197.8 / 32 -> 7 sheets x $14.00 = $98.00, the program the same.
- Assemblies table rows: a made-of row with no unit, a row made of a material and of the element's
  material, a Labor row made of a material, and two rows of one material in two units are each
  refused by row; a row marked Known makes a Known material ("Stock D $2.10/SF (yard quote)", no
  mark); a "Made of" naming an assembly ("Gutter") is refused.
- `export estimate` CSV: 18 lines with an amount summing to $4,546.40, the estimate's job cost.

### M14. In the estimate written out, a $0 line loses its mark, and the material's one price is a value on each line (seat 2, seat 1)
    $P export estimate hs.json ests.csv ; $P export estimate hs.json ests.xlsx
CSV: `wall 1,"Paint, two coats",Material,172,SF,0,0.00,Assumed,"made of ""Paint"""`: the screen's "! its
price is $0.00 as entered: nothing is charged for it" is not in the Note (M1 again, in the file a
builder forwards). Workbook: each made-of line's unit cost is a typed 21.5 on its own row; there is
no Prices sheet a line's cell points to, so in the workbook "one price, every line" is gone: the
sheathing price is changed in four cells. Grade: LOSES OR HIDES SOMETHING (the $0 mark); the second
half CONFUSES.

## Wording (briefly)
- W1. `set ... price '-$1/SF'`: "its price, "-$1/SF", is not a figure"; the list import says the
  same thing better: "is less than nothing".
- W2. `set ... price unknown` on a priced material: "4 of them still have no figure": they had one.
- W3. `set "Lap siding" price '$395/SQ'` (bought by the SF): "it is bought by the SF and priced by the
  SQ" and refused; a square is 100 SF by definition, so the program could take it, or say "write it
  per SF".
- W4. "1 cost line named as an item on the list had a price and keeps it" (M5): the line is not
  named as an item.
- W5. `import assemblies` of a "Made of" that is an assembly's name: "two things in one place cannot
  go by one name" ("in one job").
- W6. `estimate by-item`: "Job cost, as `plumbline estimate` has it": a command on a builder's screen.
- W7. `import prices` into a job whose assemblies are in but nothing drawn: "54 of this list's items
  price nothing on the job yet (no cost line is named as one, and nothing is made of one)": the
  assemblies' lines are made of them; "nothing drawn yet is made of one" is what is meant.
- W8. A blank row of a price list (",,") is not counted in "10 rows under its headings" and not said.
- Out of this piece, seen in passing: `plumbline priced h0.json` answers "h0.json is already there; a
  made-up job is not written over a file" (the verb writes a made-up job, though its usage line reads
  like a report of a job).

## Not got to
- A price list as XLSX (only CSV); `--sheet`.
- The window: nothing of the window was run (no window runs on this machine by brief).
- Items (`price-item`, an item named on a line) beside made-of materials; a line made of the
  element's material and a made-of line pricing one material on one thing.
- Whether M8 and M1 were already so in the program as it was for a line made of the element's
  material (likely; with call 384 they now reach 105 starter lines).
- More than one supplier at once (three side by side), and `--add`.
- Rooms, partitions, openings priced from the starter (the ceiling lines stay priced on the line by
  call 385 point 2; not checked on a drawn room).
