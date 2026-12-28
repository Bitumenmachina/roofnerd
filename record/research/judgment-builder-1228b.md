# Judgment, not ruled: the money path, from the builder's seat (1228b)

Seat: a general contractor's estimator, thirty years of takeoffs, no software
background. Commit judged: `a0682a87`. Built with `cargo build -p buildos`
(the `--offline` build failed: the crates were not on the machine). Command
line only: the window was not started and `tools/check.sh` was not run. Every
name, size and price below is made up.

## Setup for the short reproductions

    B=$PWD/target/debug/buildos
    S='--status Assumed --source sketch'
    mk(){ $B new $1 t; $B level $1 L1 --elevation "0 ft" --height "9 ft" $S
          $B type $1 wall E --thickness "6 in" $S; }
    BOX='--points "0,0 36,0 36,28 0,28" --closed --face outside --height "9 ft"'

## Findings, worst first

### 1. An outside wall's true taped length makes the quantity and price wrong (wrong money and quantity)

CLAUDE.md says an outside wall is read at its outside face. Drawing does that
("wall 1: 36 ft on its outside face, 35 ft 9 in on its center line").
`measure` and the field sheet compare the reading with the center line.

Open run:

    mk m1.json
    $B wall m1.json L1 E --points "0,0 36,0 36,28" --face outside --side left --height "9 ft" $S
    $B line m1.json "wall 1" Siding "100 SF" --cost-type material $S
    $B set m1.json "wall 1" quantity "outside_length * height" --line Siding $S
    $B set m1.json "wall 1" unit_cost '$10/SF' --line Siding $S
    $B set m1.json job-0001 overhead 0 $S; $B set m1.json job-0001 profit 0 $S
    $B measure m1.json "wall 1" "wall line" "36 ft" --source tape

It said: "wall 1: wall line is 36' 0" long, measured (it was 35' 9" ...)", "its
west end, which no wall meets, moved 3 in", "the price was $3,240.00 and is
$3,262.50". `takeoff`: "walls 2 64.25 LF".

Right: 36 ft outside is exactly what was drawn. Nothing should move; $3,240.00
(36 x 9 x $10). The wall is now 36' 3" outside and is marked as measured. With
a starter assembly and a made-up price list on the same shape, taping both
drawn figures (36 ft, 28 ft) moved the price from $124,808.31 to $125,252.38.

Closed house:

    mk m2.json
    $B wall m2.json L1 E --points "0,0 36,0 36,28 0,28" --closed --face outside --height "9 ft" $S
    $B measure m2.json "wall 1" "wall line" "36 ft" --source tape

It said: `wall 1 reads 36' 0" and is drawn 35' 6", and is met at both ends ...
Move wall 4, 6 in west, or wall 2, 6 in east`. Right: the reading agrees with
the drawing. A man who does what it says makes the house 6 in too long. The
same through `import field-sheet`, where the one refusal throws out the whole
sheet. Typing "35 ft 6 in", a figure no tape can read on an outside wall, is
accepted. The field sheet's "The job has" shows the center line ("south wall,
35 ft 6 in") and asks for "its length as taped".

Seats: builder, field man.

### 2. A plain number typed as a quantity takes the line's money out, and the price change is not said (wrong money)

    mk m3.json
    $B wall m3.json L1 E --points "0,0 36,0 36,28 0,28" --closed --face outside --height "9 ft" $S
    $B import assemblies m3.json starter
    $B set m3.json E priced_as "Exterior wall, 2x6, lap siding"
    $B set m3.json "Lap siding" price '$2.85' --status Known --source "yard quote 114"
    $B set m3.json job-0001 overhead 0 $S; $B set m3.json job-0001 profit 0 $S
    $B set m3.json "wall 1" quantity 500 --line "Lap siding" $S

It said only: "set wall-0004 quantity = 500 / the line now comes out in EA; it
came out in SF". `estimate`: price $3,611.52 before, $2,595.78 after; the line
reads "~550.00 EA $2.85/SF Unknown".

Right: an estimator overriding an SF line with 500 means 500 SF (550 with
waste, $1,567.50; `"500 SF"` does give that). Keep the line's unit or refuse.
Other verbs say "the price was X and is Y"; this one did not, while $1,015.74
left. `estimate` does name the line as left out.

Seat: builder.

### 3. Sending the program's own price list back strips Known (silent loss of certainty)

Continuing m3.json:

    $B export prices m3.json k.csv        # Lap siding,SF,2.85,,Known,yard quote 114
    $B import prices m3.json k.csv --status Assumed --source roundtrip
    $B export prices m3.json k2.csv       # Lap siding,SF,2.85,,Assumed,roundtrip

The import refuses to run without `--status`, then stamps every row with it
and ignores the file's own "How sure" and "Where from" columns (a NOTE says
so). Nothing was changed in the file, yet the quote's number is gone. With
`--status Known` the reverse follows: every Assumed price in the list reads
Known. Right: a row that carries its own certainty and source keeps them.
CLAUDE.md: CSV round-trips without loss. Seat: builder.

### 4. The field sheet asks for an opening's place without saying from where (wrong quantity)

On a house with a door 20 ft along wall 1 (the message when drawn: "its center
20 ft along the wall from its first point; 20 ft 3 in from the outside
corner"), `export field-sheet` asks: "Measure its center, along the wall, with
its unit", the job has "20 ft". No end, no corner, no face. A man hooks the
outside corner, reads 20' 3" (the door exactly as drawn), and
`measure ... "door 1" "center, along the wall" "20 ft 3 in"` moves the door 3 in,
marks it measured and moved the price of my priced house from $417,704.02 to
$415,318.28. Seats: builder, field man.

On d.json of finding 5 the same tape reading is refused instead:
`$B measure d.json "door 1" "center, along the wall" "34 ft 3 in" --source tape`
-> "door-0009 ends 35 ft 9 in along a wall 35 ft 6 in long". That is the figure
the program itself printed as "from the outside corner".

### 5. A door is taken with its jamb inside the cross wall (quantity, field impossible)

    mk d.json
    $B wall d.json L1 E --points "0,0 36,0 36,28 0,28" --closed --face outside --height "9 ft" $S
    $B type d.json door d --width "3 ft" --height "7 ft" $S
    $B door d.json "wall 1" d --offset "34 ft" --sill "0 ft" $S

Accepted: "34 ft 3 in from the outside corner". The door runs to 35' 9" from
that corner; the inside face of the return wall is at 35' 6". The limit held
is the return wall's center line (the refusal at 34.25 ft says "wall 35 ft 6
in long"). Seat: builder, framer.

### 6. A partition drawn to the outside dimension raises a false "a wall is missing" (misleading)

    mk m4.json
    $B type m4.json wall I --thickness "4.5 in" $S
    $B type m4.json floor S --thickness "4 in" $S
    $B wall m4.json L1 E --points "0,0 36,0 36,28 0,28" --closed --face outside --height "9 ft" $S
    $B wall m4.json L1 I --points "14,14 36,14" --height "9 ft" $S
    $B floor m4.json L1 S --walls $S

It said: "wall 5 runs on 22 ft past the floor ... a wall is missing there".
Wall 5 is 22 ft long and all of it is over the floor; its end is at the
outside face. At 35.75 or 35.5 no note. The floor (1,008 SF) is right.
It comes back after removals and floor changes. Seat: builder.

Under it: "NOTE: Assumed: the line of the walls is taken from what it is called
or its level; say it with set <floor> edge outside". I cannot tell what that
is telling me.

### 7. With an outside wall removed, partitions are listed as outside face (quantity, misleading)

On a house of six outside walls and two partitions (x=14 full depth; y=14
from x=14 to the east wall), `remove house.json "wall 2"` (an east wall).
`takeoff` then reads "outside face, net 1,322.81 SF" and "of them Int 2x4: 2
walls, 48.81 LF ... net 419.31 SF, outside face". 903.50 of that is outside
wall; the rest is partition. The removal lists many changes and not this one.
The house is open at that point and it warns about the floor. A sider reading
"outside face" would order for partitions. Seat: builder.

### 8. The job cannot be named by what the program calls it (a word, a refusal with no way out)

`estimate` heads the job's lines "job-0001 [job]"; the workbook, CSV and field
sheet call it "the job"; `show` prints "job-0001 <title> [job]"; the usage says
"on the job: overhead (10) profit (8)".

    $B line m4.json "the job" x "1 EA" --status Assumed --source s
    -> buildos: Not in this job: the job

`job` and the title are refused the same way. Only `job-0001` works. I tried
three names before finding it, to enter overhead. Seat: builder.

### 9. A lump sum, hours, sheets and rolls cannot be typed as a line (a word)

    $B line FILE "wall 1" t "1 LS" --cost-type general --status Assumed --source s
    -> "1 LS" is not a measure; a measure is a number and one of LF, SF, SQ, CY, EA

Same for "8 hr", "2 sheets", "3 rolls", "10 lb", "1 month". LS is how a permit,
a dumpster or a sub's number is carried, and the program's own sheet prints
hr, sheets and rolls. Seat: builder, subcontractor.

### 10. A phantom supplier "generic" and a wall of "left out" lines (untidy, misleading)

Before any supplier is named (m3.json, or any job after `import assemblies
starter`), `estimate` prints "SUPPLIERS, SIDE BY SIDE" with one column,
"generic", all Unknown, then "? generic leaves out wall-0004: ..." for every
line. On m3.json that is 49 of 524 lines; on a small whole house several
hundred, repeating the left-out list, by inside numbers (wall-0004) where the
rest says "wall 1". I never asked "generic" for anything. Seat: builder.

### 11. The workbook's Price cell does not say it is short (misleading)

The program prints "leaves out 44 lines" and "leaves out 1 priced line with no
cost type, ~$180.00" under PRICE. In `export estimate x.xlsx`, tab Recap, the
note beside Price reads only "as written: Assumed"; the left-out statements
start some twenty rows lower, under Bought whole. A banker or owner reads the
price cell. "as written:" tells me nothing. Seat: builder, owner.

### 12. A verify row's dollars cannot be opened, and some rows cannot be done (misleading)

`vif` gives, for a 12 ft bump-out wall, "~$65,510.93, 41 lines" (its own lines
come to about $21,000) and nothing lists which 41. On the field: "Great Room
... ~$10,064.25 ... check: ~a point inside it" (that is the flooring
allowance; a point is not a thing I check). "check: ~footprint, ~edge 1 ...
~edge 6". Its total ($351,782.71) is $180 over the job cost because it counts
the line that has no cost type and is in no total. Seat: builder, field man.

### 13. Words and small things

- `set ... quantity 5000` on a labor line: "has an order factor in "SF/hr";
  for a line in EA ordered by the hr it is "hr/EA" ..." I cannot act on that.
- `labor <file> job-0001 off --line "Permit runner"` (a General conditions
  line): `cost line "Permit runner": is switched off, and only a Labor line
  can be`. It was not switched off; the sentence says the opposite of no.
- `estimate` under Job cost: "9 lines of 0". Nine lines of zero what?
- "Downspouts ... a figure it is worked out from is not known" does not say
  which or how to give it. It is `set F "eave 1" downspouts "2 EA" --line
  Downspouts`; a bare `2` is refused.
- The field sheet's example for an LF line is "like 72 SF".
- "cannot be extended", "comes out in EA", "carried by its allowance": the
  first two are not how I talk.

## What held

- From an empty job: an L-shaped house, six outside walls (128 LF outside),
  two partitions (50 LF), 3 doors, 3 windows. Gross 1,602 SF, net 1,506,
  inside faces 1,856.12, floor 912 SF / 128 LF, three rooms 830.88 SF, roof
  plan 1,044 SF x 1.118 = 1,167.23 SF, eaves 136 LF: all match my hand figures.
  Concrete 11.26 CY + 5% = 11.82. Walls' total adds to its rows.
- Refused well: overlapping door, window head above the wall, wall drawn over
  a wall, two rooms of one name, opening off the end of its wall, a height
  with no unit, negative price and quantity.
- A supplier list: $285.00/SQ taken as $2.85/SF, yd3 as CY, LF for a piece,
  $0.00, negative, "TBD", unknown material, two prices for one thing: each
  named and not taken. "$1,004.10" read right.
- Recap by hand: material 324,528.37 + labor 16,560.09 + general conditions
  450.00 + allowance 10,064.25 = 351,602.71; 10% = 35,160.27; 8% on 386,762.98
  = 30,941.04; price 417,704.02. Divisions add to 341,538.46 + allowance.
- The workbook recalculated in LibreOffice gives the same material, labor,
  overhead, profit and price to the cent, with live formulas.
- The homeowner PDF's parts add to the price. Database out and into another
  copy and a new job: no row refused, same price.
- Sample house (`sixteen`): 5 hard clashes. `vif` is sorted by dollars.
  A height and an overhang brought back on the field sheet became measured and
  moved the price, and the roof was solved again.
- Removing a wall said what went with it, in lines and dollars.

## Not run

The window; IFC, glTF, BCF, DXF; drawings, scans, maker's sheets; bids, copies
for other parties; crew-rate and assembly CSV round trips; a second pass of
the unpriced sample's dollars line by line. I did not work the stud, hip,
ridge or valley counts by hand. Findings 1 to 7 were each seen at least twice (the
same commands again, or the same fault on a second job); 8 to 13 rest on the
runs named, not all repeated. No helper agent was used.
