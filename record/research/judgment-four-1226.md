# Judgment, not ruled: four command-line pieces (2026-12-26)

Judge of four checkpoints, none judged before. Commit built: 11250c6 (`cargo build -p buildos`;
the `--offline` build failed for want of a crate and the ordinary one passed). Binary:
`target/debug/buildos`. All jobs made in a temporary folder; every name and figure is made up.
The window was not started; `tools/check.sh`, `tools/committed.sh`, `tools/window-run.sh` not run.

Written as found. Severity words: wrong money or quantity / silent loss / misleading / a word / untidy.

## Worst first, across the four

1. **4.1** A price on one stud length is put on all three (10 studs quoted, 389 priced). Wrong money. SUPPLIER.
2. **2.1** At about 3 ft 9 in of overhang or more, an eave 3 ft above the walls raises nothing: "nothing ... to verify". ROOFER, FRAMER.
3. **3.2** A panel too tall for its table row is set on the floor and reads Known. ELECTRICIAN.
4. **3.1** A changed mounting height keeps the old standard as its source. ELECTRICIAN, BUILDER.
5. **1.1** A room's allowance with no figure is counted as carried; the recap says 2 and 1 of the same thing. ESTIMATOR.
6. **3.3** `compare` cannot say which height a copy changed, or from what. BUILDER.
7. **4.3** Header `198.36 LF, 8 ft; 52 pieces` does not say how many sticks to send. SUPPLIER.
8. **2.2, 2.3** `check` calls a correct L roof, and a house with a garage, wrong (older rule, not today's). ROOFER.

The arithmetic of the four pieces held everywhere it was worked by hand. No crash, no hang.

## Piece 1: an allowance for a kind at once (`set <file> walls carry lines|allowance`). Seat: ESTIMATOR

### 1.1 A room's allowance with no figure is counted as carried (misleading; money said two ways)
From an empty job (helpers: `L`, `T` = a level 9 ft and a 6 in wall type; `K` = `--status Known --source made-up`;
overhead 10, profit 10):

    buildos wall s.json $L $T --points "0,0 20,0 20,10 0,10 0,0" --height "9 ft" $K
    buildos wall s.json $L $T --points "30,0 50,0 50,10 30,10 30,0" --height "9 ft" $K
    buildos room s.json $L Den --at 5,5 $K ; buildos room s.json $L Study --at 35,5 $K
    buildos set s.json <Den> allowance 10 $K ; buildos set s.json <Study> allowance 10 $K     # job cost $3,705.00
    buildos mark s.json <a wall of Den> demolish --keep $K
    buildos estimate s.json

Printed:

    Allowances              ~$1,852.50   2 things priced by an allowance and no cost line
    Job cost                ~$1,852.50   0 lines and 1 allowance
    ! it leaves out 1 line, named below: ...
    ! 2 things are priced by an allowance and no cost line ($1,852.50): they are carried in the job cost and the price ...
    left out of the job cost, ...: 1 line
      ? room-0012: its allowance: its floor_area has no figure: no loop of walls closes round its point

Right: one thing (Study, $1,852.50) is carried; Den's is not. The same page says "2 things ... carried" and
"1 allowance"; what is left out is an allowance and is called a line. The left-out row names the room
`room-0012`, not Den, with `floor_area` (two software words in the recap). With Den alone the whole job cost
reads "none". Not tied to `walls carry`: it is the allowance recap under it. Whether it predates today is not determined.
The homeowner's PDF of the same job: "It leaves out 1 item of work with no price yet: Allowances" and
"Allowance: Den ... no price yet".

### 1.2 "1 with no line on" for a wall that has a line (a word)
A wall with one line, a labor line switched off, under an allowance: `buildos set o.json walls carry lines` says
`no wall changed; 1 left as it was: 1 with no line on`. The one-wall verb says it well (`wall 1 has no line that is on`).
"No line on" also reads as "no line on it", which is what a wall with no line at all gets.

### 1.3 The refusal for several walls repeats its sentence once a wall (a word)
Three walls with an unpriced line: one paragraph, `wall 2's lines cannot carry it yet, as a line would be in no total:
"Siding" has no figure. It stays at its allowance.` three times over. On a house of thirty walls it cannot be read.
It does name every one, and nothing is changed. "has no figure" here means no price; an estimator would say "no price".

### 1.4 "1 not worked: no price on a line" does not say which (a word)
The in-all line (estimate, workbook Recap, PM's sheet): `carried by lines, in all: allowances ~$6,120.00, in no total;
lines ~$1,620.00; ~$4,500.00 under; 1 not worked: no price on a line`, while the job cost holds $1,710.00 of those lines.
The arithmetic is right (the unworked wall's $1,350.00 and $90.00 are both left out of it). "Not worked" reads as labor
not done; the wall is named only in its own row above.

### 1.5 Small
- `buildos set f.json walls allowance 24 ...` (the natural guess after `walls carry`): `no element walls`. "Element" is a
  software word, and there is no kind-wide way to put an allowance on; it should say so.
- `buildos set f.json walls carry` prints the whole usage, not what is missing.
- `compare` of a copy: `changed wall 1 (wall-0004), carry: allowance; in the copy lines`. Reads as code.

### Held
By hand, to the cent: two and three walls carried and put back, job cost and price (10 % and 10 %); the in-all line's
sums and marks (Assumed allowance or price gives `~`); a wall with no line left alone; a wall with a line not priced
refuses the whole kind and changes nothing; `rooms carry lines` on a room with no area refuses; `Walls`/`wall` accepted;
`--status/--source/--line` refused with a plain sentence; workbook Recap and PM's sheet carry the same sentences;
`copy` then `compare` then `take --all` brings the choice across and says it; a copied wall keeps allowance and choice.
A line at $0.00 carried by its lines takes $1,800.00 to $0.00; the recap says "1 line is priced at $0.00".

## Piece 2: a roof and its walls (`roof --overhang`, the eave off the walls' tops). Seats: ROOFER, FRAMER

### 2.1 A deep overhang switches the eave check off, and the list says all is well (misleading; the worst found)
Four walls 24 x 16 ft laid by the outside face, 9 ft high, Known (6 in or 12 in thick):

    buildos roof o.json R --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "12 ft" --overhang "3 ft 10 in" $K
    buildos vif o.json
    -> Verify in field: nothing. Every value that can be measured is Known, and no clash is a question.

The eave is 3 ft above every wall. At 3 ft 6 in overhang it says `eave 3 ft above the walls' top`; at 3 ft 10 in,
4 ft and 6 ft, both wall thicknesses, nothing. `buildos trim o.json` on the same job: every eave `overhang ? no figure
(no wall is found under this edge: none lies along it within 4 ft ...)`, seconds after the program set that eave
3 ft 10 in out from those walls and said `overhang 3 ft 10 in from the walls' outside face`. The verb takes an
overhang that the rest of the program cannot see under (4 ft reach, measured from the wall's LINE, so overhang plus
part of the thickness). Porches and deep eaves are ordinary. ROOFER loses the soffit's overhang; FRAMER is told
nothing is to be checked.

### 2.2 `check` calls a correct L-shaped roof wrong, two walls (misleading)
Walls of an L (outside corners (0,0) (40,0) (40,20) (20,20) (20,34) (0,34), mixed 4/6/12 in), then
`roof ... --points` the same six, `--overhang "18 in"`, and `buildos check`:

    ! R reaches 15 ft 9 in past wall 3: more than 4 ft, the most a roof's eave is drawn out from a wall that goes with it
    ! R reaches 21 ft 8 in past wall 4: more than 4 ft, ...

The overhang is 18 in everywhere (the figures below are exact). It happens the same with the eave line given by hand
and no `--overhang`, so it is not today's verb: the rule looks at the far wing's edge. An L is the common house.

### 2.3 Two roofs, or a house and a garage: six false "no longer reaches it" warnings (misleading; older rule)
House 24 x 16, 9 ft walls, garage 16 x 16 beside it, 8 ft walls, a roof on each (`--overhang "1 ft"`). `check` says
the three garage walls `no longer reach` House roof (`wall 6 stands 14 ft 9 in outside House roof`) and three house
walls no longer reach Garage roof. Nothing ever reached. Not today's change, but any house with a porch or garage hits it.

### 2.4 Points clicked 1 ft outside the walls take an overhang from the clicks, with no warning (wrong quantity)
`--points "-1,-1 25,-1 25,17 -1,17"`-style (1 ft off the walls) `--overhang "18 in"` gives
`overhang 18 in from the line given, typed`: the eave line is 30 in out, plan area larger, and nothing says no wall
was found. With ONE side off it does say `no wall under 1 side, worked from the line given`; with every side off it
does not. Also with no walls laid at all. ROOFER.

### 2.5 One corner mistyped by 1 ft makes a skewed roof; the side is not named (misleading)
South wall 12 in, others 4 in, 30 x 22; `--points "0,0 30,0 30,23 0,22" --overhang "18 in"`: accepted, plan 841.53 SF
for 825, `5 hips`, no ridge; the only hint is `no wall under 1 side`, which side not said.

### 2.6 Where the eave height is measured (FRAMER; a question for the lead, not a proven fault)
The eave line is the outside edge, and "meets the walls" means eave height equals plate height. With 1 ft of overhang
at 6:12 the roof is then 6 in above the plate at the wall's face (12 in at 12:12). A framer who types the fascia
height, 8 ft 6 in over 9 ft walls, is told `eave 6 in below the walls' top` and led to raise it. Nothing on the screen
says where "eave height" is taken.

### 2.7 Small
- `check` says `reaches 5 ft 3 in past wall 1` for an overhang the roof says is 5 ft (from the wall's line, not its
  face): two figures for one overhang.
- `eave 1/8 in above the walls' top` is listed: no allowance at all for a tape.
- A lower roof against a taller wall (the garage) is listed `eave 1 ft below the top of wall 2`: an ordinary
  condition, asked as a question every time. And its overhang runs 1 ft into the house with nothing said.
- `export field-sheet` of a job whose one row is this: `0 rows to measure ... 1 of the 1 question on the list to
  verify is not rows`, and the row reads `Not a row: eave 1 ft 2 in above the walls' top looked at, not measured:
  no reading is typed for it`. Neither sentence is English; the field has no line to write the eave height on.
- A roof named `Main` on a level named `Main` is refused as `two things in one place cannot go by one name`.

### Held
By hand, exact: rectangle 30 x 22 at 8:12, 18 in (plan 825, slope 991.53, eaves 116, ridge 8, hips 78.17); the L above
at 4:12, 8:12 and 12:12 (plan 1,311; slope 1,381.92 / 1,575.63 / 1,854.03; eaves 160; ridge 34; hips 83.55 / 89.90 /
99.59; valley 16.71 / 17.98 / 19.92). Mixed wall thicknesses and points taken on the inside faces give the same eave
line. Money riding with an eave 1 ft high: $423.00 board + $523.24 shingles + $52.00 drip = $998.24, 3 lines, once
each. Upper-storey walls are the ones compared (no false row from the floor below). A wall re-measured taller is named
alone. Overhang `1` refused for no unit; `-1 ft` refused; `0 ft`, `18"`, `1'6"` taken.

## Piece 3: mounting heights as the builder's table. Seats: ELECTRICIAN, BUILDER

Setup: `new`, a level 9 ft, `import items <job> starter`, `export database <job> q.xlsx`, edit with openpyxl.

### 3.1 A height changed keeps the old height's source (reads as sourced when it is not)
Change one cell, the switch's Hangs, to `top 3 ft 8 in up`; `import database`. Exported again:

    switch,top 3 ft 8 in up,Assumed,"item's mounting height; 48 in to top, WashU Medicine standard 13 Wiring Devices; ...CBC 1136A.2"

A published standard is now cited for 44 in that it gives for 48 in, on every switch set afterwards. A builder changes
the figure and leaves the other cells alone. Nothing says so.

### 3.2 A thing too tall for its row goes on the floor, as Known, and nothing says so (silently wrong)
Table: `panelboard,top 2 ft up,Known,made-up` (the panel is 30 in). `import database` takes it. Then
`place <job> <level> "Panelboard, 200 A" --at "5,5" --status Known --source "walked it"` and `show`:

    height above its level 0 ft  (walked it)

Without that row it is 3.5 ft, `~`, from the table. With it: 0 ft, Known, sourced to the placement. The row is dropped
without a word, and a height nobody gave reads as walked. The same for any thing taller than its row hangs it.

### 3.3 `compare` cannot say what a copy changed in the table (the change is not said)
`copy` for the electrician; in the copy set switch to `top 3 ft up`, panelboard `top 5 ft up`; `compare job copy`:

    In no division
        changed   job-0001 (job-0001), mounting: nothing; in the copy as the copy has it
                  in the copy: made-up

No thing named, no old height, no new one, and `job-0001 (job-0001)`. `take --all` takes it in the same words; the
rows' source becomes `made-up, taken from the copy (Electrician)`. A file sent round must say this.

### 3.4 No counter receptacle, no GFCI (the trade cannot use the table for its own heights)
`counter receptacle` or `gfci receptacle` as a row: `"..." is not something a thing can be drawn as. There are: box,
base cabinet, ... shower base`. The key is what a thing is drawn as, so every receptacle in the house hangs at one
height: counter at 42 in, general at 18 in and exterior cannot all be rows. (A kept shape under a new name may get
round it; not tried.) The refusal does not say what to do instead.

### 3.5 The trade's own writing is refused (a word; ELECTRICIAN)
`48 in AFF`, `top 4 ft AFF`, `centre 18 in up`, `center 18 in` are all refused with `write "top 6 ft up" or "center
4 ft up"`. AFF (above finished floor) is how a height is written on an electrical sheet. The refusal does say what to
write.

### 3.6 Small
- A row added by the builder can never be taken out: left out of the table it is `left as it is`, emptied it `stays`.
- A table holding one row says `receptacle is in the job and not in the table: left as it is` for rows the job does
  not hold (they are the program's).
- A switch `top 30 ft up` on a 9 ft level is taken and the switch set 29.6 ft up with no caution.
- `set <job> <switch> offset "6 ft"` is refused (`an element takes pitch, height, ... wbs ...`: software words); the
  way is `measure <switch> "height above its level"`, which the refusal does not name.

### Held
Workbook out, one cell changed, back: taken and said old to new. `48"`, `4'`, `6'-0"`, `Top 4 FT UP`, `48 inches`
read; metric, negative, a bare number refused with plain words. A height typed on `place` wins. Switches set after the
change follow it, and the clash with a pipe at 3 ft 9 in clears at 6 ft and is there at 4 ft; things already set keep
theirs, as said. `measure` moves a placed switch and says `clash cleared`. A row for `tank`, `ceiling light`,
`smoke alarm` is taken.

## Piece 4: the yard's sheet by size (`export supplier`, and the sheet back). Seat: SUPPLIER at a lumber yard's counter

Setup: `sixteen s16.json --assembled`, `export supplier s16.json sup.csv` (73 rows) and `sup.xlsx`.
Contract 469Y2 (a price for each size) is issued and is not in this commit (47d4540 adds the contract's text only).

### 4.1 A price on one length is put on every length, silently (wrong money)
On `sup.csv` type `9` in Unit price on the `Stud, 2x6` `8'-0" wall` row only (10 EA); the 9 ft (195) and 10 ft (184)
rows are left empty. `import prices <job> back.csv --supplier "North Yard" --status Assumed --source "made-up quote"`:

    set: 1
      Stud, 2x6 from North Yard: $9.00/EA, which North Yard had not quoted
    NOTE: 72 rows North Yard did not quote: nothing is set for them
    NOTE: 2 materials among them have North Yard's earlier price; it stands

`price <job> list` then has North Yard riding $3,501.00, which is all 389 studs at $9.00. The counter quoted ten 8 ft
studs; 379 studs he did not price are priced at the 8 ft figure, and "nothing is set for them" says the opposite.
The second NOTE is false as well: North Yard had no earlier price on anything. It counts the two stud rows whose
material got its price from this same sheet. Seen with one size priced and with two changes; reproduces each time.

### 4.2 Three lengths, three prices: none is taken (known, ruling 7 of call 495; a yard meets it first)
`3`, `6`, `9` on the three stud rows: `set: 0 ... rows 9, 10 and 11 of this list give it three prices ... none was
used`. So 4.1 and this together: the sheet asks a price a row and can use only one a material. A changed quantity on
a sized stud row (195 typed 150) is also not said; on `Wall sheathing` it is.

### 4.3 `Header ... 6.5 LF ... 8 ft; 2 pieces` cannot be picked (misleading quantity)
One 3 ft door in a 20 ft 2x6 wall, the starter's `Exterior wall, 2x6, lap siding` on it:
`Header,6.5,LF,Unknown,"size not said, 8 ft; 2 pieces",`. The two pieces are 3 ft 3 in each, cut from ONE 8 ft stick.
Read as written it is two 8 footers (16 LF); read by quantity it is 6.5 LF, which no yard sells. The sample:
`198.36 LF`, `8 ft; 52 pieces` (52 eight-footers would be 416 LF). The sticks to send are not said.

### 4.4 Can he quote without the drawings? No (by the rows; words as printed)
- Lumber has no species or grade anywhere (`Stud, 2x6`, `Plate, 2x6`, `Rafter, 2x8`, `Joist, 2x10`, `Rim joist`).
- A stud's "size" is the wall's height (`9'-0" wall`), not the stud's length (precut 104 5/8 in or a 10 footer).
- `Batt insulation 2,253.49 SF`: no R value or width, and 2x4 and 2x6 walls may both be in it.
- `Gravel base` and `Concrete` no grade or strength; `Corner board`, `Exterior casing`, `Fascia`, `Base and trim` no
  section; `Downspout 4 EA` no length; `Gutter` no size; `Door hardware 9 EA` not passage, privacy or entry.
- `Kitchen appliances 1 EA`, `Cabinets 1 EA`, `Countertops 1 EA`, `Laundry appliances 1 EA` cannot be quoted at all.
- Sheet thickness and header and rim sizes say "not said", which is honest and leaves the counter to ask.
- Window rows give size only, no kind of window (the sample may hold none; not tried with a casement).

### 4.5 `Known` beside `1 of 1 to verify on site` (two things said)
`"Entry door, prehung",1,EA,Known,"3'-0"" x 6'-8"", hand not said; 1 of 1 to verify on site"`, and the four-door
rows the same. A door with its hand not said and to be checked is not a Known order. `Door hardware ... 9 EA` lists
`front door, west door, bath door, east door, door`: five names for nine, one of them "door".

### 4.6 Quantities to four places (a word, untidy)
`Hardwood flooring 2053.6852 SF`, `Board screws 17.4251 lb`, `Bar, #4 510.352 lb`, `Lap siding 2085.039 SF`.
No counter writes a ten-thousandth of a foot, and rebar is sold by the stick, not by 510.352 lb.

### Held
Every row of the sample's sheet adds up to the estimate's material lines, row by row (script: each material's lines
summed against the sheet; the only differences are the 17 materials bought whole, each rounded up once). No material
line of the estimate is missing from the sheet. Window rows 4+4+4+2+2+1 = 17, the casing and flashing count. CSV and
workbook carry the same rows; a price typed in the workbook comes back as from the CSV. Prices on rows the estimator
has already priced on the line are refused by row with the reason. A changed sheathing quantity is said.

## Noticed outside the four (one line each)
- `run <job> <level> pipe "P3"`, the name just given to `type`, is refused: `its type is "P3", which is not a run type
  in this job`. Only the id (`type-0003`) is taken, though `type` answers with the name.

## Not run
The window; any `*w.sh` script; `tools/check.sh`, `tools/committed.sh`; the four command-line demonstrations themselves
(`carry.sh`, `roofmeets.sh`, `mounting.sh`, `yard.sh`: their steps were read, not run); `cargo test`. No web search: what
a trade writes (AFF, precut stud lengths) is from general knowledge and was not checked against a source. The IFC and
glTF exports, gable and shed roofs, low-slope roofs, and cabinets' heights were not tried.
