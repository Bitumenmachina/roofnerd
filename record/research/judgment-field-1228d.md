# Judgment, the superintendent's seat: Assumed to Known (1228d)

Commit built: `dd061aa7` (`cargo build -p buildos`; the offline build failed
first and the crates were fetched). Command line only, in a folder outside
the repository. Found, not decided.

## Setup used below

    $B sixteen h.json                 # sample, 90 questions, $26,766.89
    $B export field-sheet h.json fs.csv
    # "fill REF = X": put X in As found on the row whose Reference is REF,
    # with Measured by and On, then: $B import field-sheet h.json fs.csv

Shed `s.json` (every figure Assumed): `new`; `level ground` 0 and 8 ft;
`type wall "stud wall"` 6 in; `type floor slab` 4 in; door 3 ft x 6'8";
window 3 x 3 ft; footing 16 in; pipe 1 in; `wall ... --points "0,0 20,0 20,10 0,10"
--closed --face outside --height "8 ft"`; `floor --walls`; a door, a window,
`footing --depth "10 in"`, `room`, `run`, `place`, and
`roof s.json "main roof" --points "0,0 20,0 20,10 0,10" --pitch 6:12
--eave-height "8 ft" --overhang "1 ft"`; starter assemblies; all
`--status Assumed --source guess`.

## Findings, worst first

### 1. A laser reading is thrown away by the next reading, and reads Assumed (wrong quantity, silent loss)

On the shed's field sheet fill `8' 2"` on `eave height` of main roof and
`16 in` on its `overhang`, and import the one sheet. Said: "main roof: eave
height is 8' 2", measured", then "main roof: overhang is 16 in, measured ...
The eave line moved 4 in out; eave height 8 ft, was 8 ft 2 in", then "2
values were measured". `show roof-0021` after: `~ eave height 8 ft`,
`overhang 16 in`. The same with two `measure` commands in that order (run
both ways). The eave height is back on the list; the sheet told the man it
was taken. The sheet puts the eave height row above the overhang row.

### 2. "It is another thing": the price of the old thing turns firm (wrong money, reads Known)

`h.json`, fill `96 what it is` = `Gas furnace, 80k BTU` and `96 size` =
`same`. Said: "found on site ... the price is $468,909.98, as it was". After:
`estimate` has "heat pump ... Set and connected $7,800.00" with **no `~`**,
`vif` has dropped the $7,800 question (90 to 89 items, $26,766.89 to
$18,966.89), the homeowner's page still says "heat pump". Nothing anywhere
asks for a furnace price. Right: the price is the old unit's; it stays a
question until priced. Also "what it is is".

### 3. "not there" / "unknown" / "?" through `measure` is stored as a measured name (reads Known)

`$B measure a.json fixture-0153 "what it is" "not there" --source eye` (on
`sixteen --assembled`): "lavatory 1: what it is is not there, found on site",
price unchanged, `show` reads "what it is  not there (eye, measured ...)",
the $640 line still priced. On `h.json`, `measure equipment-0096 "what it is"
"unknown"` (also `?`, `n/a`): "found on site", then "(it was ?, Known: eye)";
`vif` no longer asks what it is. The field sheet treats the same words as a
note only: two answers to one reading. `remove` is never named as what to do.

### 4. $3,779.31 of Assumed duct and cable lines is on no row of the list (silently dropped)

`h.json`: `estimate` shows 21 "Ductwork, installed" and 15 "Cable, pulled"
lines marked `~` (duct-0102 `~$306.00`, cable-0263 `~$70.99`). Printing every
row (`vif h.json --row 1` ... `--row 90`) and matching lines: none of the 36
is on any row. The list carries only their types: "Duct 16 in x 8 in, assumed
[type-0097] (type): no cost impact"; the field sheet says "no dollars". The
man drops those rows as worth nothing. The 80 row lines do add to $26,766.89
and match `estimate`; these 36 are outside it.

### 5. The list cannot be walked to (both field seats)

`vif` says "on first floor" and no more for every thing: "door [door-0038],
on first floor" (there are doors named "door", "west door" twice, "bath door"
twice). Clash rows give `at (16.1438, 25.95, 2.5)`, decimal feet from a corner
it does not name. `clashes` and some sheet rows have the good words ("first
floor, utility, 1' 11" E, 3' 8" N of the SW corner"); `vif` does not use them,
and door rows on the sheet say only "first floor". Every duct and cable size
row on the sheet has a blank Where and says "It stands for 13 ducts" without
saying which.

### 6. One reading makes many things Known, and names the type "assumed 2"

`h.json`, fill `116 width` = `14 in`: "3 ducts are of this type and changed
with it / it is called Duct 14 in x 8 in, assumed 2 now". One duct was taped;
three read measured, and `same` on a row "It stands for 13 ducts" does that
for 13. The type, now holding a measured width, is named "assumed", beside an
existing "Duct 14 in x 8 in, assumed".

### 7. A reading it cannot read is filed as a note, "0 not taken" (silent loss)

`116 width` = `16 lb`; `96 size` = `36 x 36 x 36` (no unit) or `36 x 36 in`
(two of three): "noted ...; it stays ..., Assumed", exit success, "0 rows
taken, 1 kept as a note, 0 not taken". But `16` alone, `3.812 m` and `200 ft`
are refused with the reason and what to type. `190 type` = `copper` is also
only a note, and no type names are offered.

### 8. A window measured bigger makes the job cheaper

`sixteen --assembled`: `measure a.json type-0020 width "6'" --source tape`:
"the price was $422,152.46 and is $421,906.58 ... ~$226.17 of wall is cut out
of the job cost, and 4 doors and windows are at their old price". It says so
once; `vif` (99 items, $26,685.81 after) asks nothing about repricing the 4
windows.

### 9. A clash still standing after a reading is not mentioned (misleading)

`measure h.json duct-0100 "height above its level" "7' 6\"" --source laser`:
`clashes` still has duct-0100 and soil stack overlapping 3 1/2 in (now at z
7.5), but `measure` says only which neighbours it "no longer meets" and "the
price is ... as it was". Nothing says "still in each other".

### 10. Unknown is called Assumed; Known money is called Assumed

After every sheet row was answered, the three pipes of unknown type show
`?$46.55` on their lines, and the recap says "$89.30 of it Assumed". The field
sheet's foot says "$26,766.89 (Assumed) rides on them" though the door lines
in it are Known in `estimate`.

### 11. `show` and `estimate` mark the same money differently

`show h.json duct-0102`: "extension: Ductwork, installed 306 $", no mark.
`estimate`: `~$306.00`. Same for cable-0263.

### 12. A door's hand tops the list once the rest is measured (misleading order)

After all 83 readable rows: 12 items, $10,354.30, of which $10,265.00 is
"check: ?hand" on nine doors. Left or right hand changes none of it.

### 13. A reading with no name is taken (reads Known, nobody said)

Fill As found, leave Measured by and On blank: taken as measured, `show`
says "(the row names no one) ... no day kept". `measure` at the command line
refuses without `--source`.

### 14. Words

- "hand hand not said" (field sheet, As drawn).
- "(it was 8 ft, Assumed: tape, JD; moved with the overhang)": my name on a
  figure I never gave.
- "1 ft 9.54 in above the top of wall 1: 9 ft 10.67 in" (`vif`, shed after
  measuring): no tape reads that.
- "Within tolerance (2 in or less, not a clash)" sits under a hard-clash list
  that holds 5/16 in and 1 1/4 in; it does not say the 2 in is for walls and
  floors only, if it is.
- `measure wall-0010 height` on the sample: "has no entered value called
  "height"; it has: type, wall line, top level": does not say to measure the
  level height.
- `measure wall-0014 "wall line" "not there"`: ""not there" is not a number".
- A downspout count: `2` is refused for wanting a unit, which is right and
  says so; the value is named `downspouts`, though `vif` prints
  `"Downspouts"`, and typing what `vif` prints is refused.

## Tried and held

- `vif` is in dollar order (clashes and things mixed, zero rows last), on
  both samples. Rows added by hand: 80 lines, $26,766.89, each matching its
  `estimate` line.
- `12' 6 1/2"` and `150.5 in` on a duct width refused as over twice, with
  `--anyway` named; metric refused; no unit refused (CSV, xlsx and `measure`);
  `30 degrees` refused with how to write a pitch.
- Same sheet twice: "found the same again". Two rows for one value: both
  refused. A sheet older than a later reading: refused, names the reading.
  A removed thing's row: "the job has no 189", the rest taken. Columns moved:
  refused to put over without "The job has". Excel date text taken.
- Clearing a clash: `duct-0119` height to `24' 6"` said "clash cleared" and
  named the pieces left behind. Confirming: width and depth said "clash
  confirmed, now a finding"; the finding moved to "Hard clashes, all of it
  Known" with its dollars.
- A wall length on a closed box is refused and says which wall to move.
- Shed: level height, wall height, door centre and sill, window sill and
  width, slab, pipe height and size, fixture height and size, eave height,
  overhang, pitch, footing depth and width each took and read measured
  (except as in 1). Downspouts 1 to 2 EA moved the price $76.03, which is
  $64 x 1.10 x 1.08.

## The builder's findings (read after my walk)

- 3 (typed count reads Known): not met; I did not try a typed count.
- 6 (old unit's price stays): met; see 2, with a different kind of unit the
  line also turns firm.
- 7 (a door's hand carries the door): met; see 12.

## Not run

The window; `tools/check.sh` and the other check scripts; no helper agent.
Ceiling on its own (only level height); IFC and BCF; the workbook lenses; a
sheet from a copy made with `buildos copy`. The shed had no prices, so its
dollars were not worked.
