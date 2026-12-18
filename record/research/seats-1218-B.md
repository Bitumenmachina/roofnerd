# The five seats, 2026-12-18: builder, supplier, subcontractor

A judge that did not build it (Opus), briefed for call 395. It read the pictures of
the walk of 2026-12-18 (`research/walk-1218.md`) and ran the command line on made-up
jobs of its own, from the three seats named. Its notes, as it wrote them. It finds;
it does not decide.

Written as I go. Program: /home/user/roofnerd/plumbline/target/debug/plumbline. All jobs made up, in this folder.

## Builder, command line (house: `plumbline sixteen h.json`; outputs est.txt, vif.txt, cl.txt in this folder)

### `sixteen h.json` -> "wrote h.json". Fine.

### `estimate h.json` (est.txt, 717 lines)
- WORKS: the recap at the bottom is what a builder wants: "THE RECAP ... Job cost $393,981.66 ... Overhead at 10.00 % $39,398.17 / Profit at 8.00 % $34,670.39 / PRICE $468,050.22", and "BY DIVISION" 1 to 16 with dollars and line counts, adding to "the sixteen divisions $393,981.66". Profit is taken on cost plus overhead (393,981.66 + 39,398.17 = 433,379.83 x 8% = 34,670.39) - correct, but the sheet does not say "on cost plus overhead"; a builder who marks up on cost alone will think it's wrong.
- WORKS: line descriptions are builder words: "Wall framing, 2x6 at 16 in", "Cedar lap siding, installed", "Stone veneer wainscot, 3 ft [Subcontract]", "Concrete footing, in place ... CY".
- PART: the body is 700 lines, thing by thing, wall by wall, window by window: eight "Window unit, clad wood, double-hung..." blocks repeated; no division on any line in this view; no level named on a wall, so "south wall [wall] (wall-0010)" and "south wall [wall] (wall-0045)" read the same (which floor?).
- PART: "Labor none" in the recap of a whole house; framing, siding, drywall all sit in MATERIAL as installed $/SF. A GC who carries his own framing crew wants labor split; here it reads like every line is material.
- PART: "Superintendent, days on site [Supervision] 480.0000 hr" - says days, priced in hours, four decimals.
- WORDS (est.txt): "(job-0001)", "(wall-0010)", "[wall]", "[roof plane]", "plane 1", "wall 1", "partition at 14", "door" (an unnamed door), "flags:  ~ Assumed    ? Unknown    (no mark) Known" (no line in the whole house carries a mark - every made-up price shows as Known), "THE SHEET", "column totals". Quantities in four decimals mixed with two: "307.7072 SF", "614.7188 SF", "2.9630 CY", "53.5391 SF" next to "307.71 SF". "second-floor lights, piece 4 of 4 [cable] ... 1.30 LF $2.93" - cable priced in pieces of a run; an electrician bids by circuit or opening, not 1.3 LF pieces. "! its quantity: less 6.3 ft behind 2 things set against the walls" - OK idea, odd words.

### `vif h.json` (vif.txt)
- WORKS: first line is the one a builder wants: "Verify in field: 85 questions. $17,060.62 rides on them (60 lines of the estimate, each counted once)." Sorted by dollars, heat pump $7,800 first.
- PART/DOES NOT TRUST: the top items are "heat pump [equipment-0096] (equipment), on first floor: $7,800.00 ... check: ~what it is, ~size" - "what it is" is not something you verify in the field; that is a selection/submittal question. Then three rows "Water heater, 50 gal ... and cold to the water heater, piece 1 of 3 ... in the same space by 0.38 in" - the water heater "clashing" with the very pipe that feeds it is a false alarm any plumber laughs at. 85 questions of which ~20 are "elbow N ... check: ~size" at $38 each: noise.
- WORDS: "[equipment-0152]", "[pipe-0167]", "(fitting)", "piece 4 of 4", "at (15.25, 27.4792, 0.7)" - coordinates in decimal feet from an origin no one sees; "check: ~what it is, ~size; measure: ~connection 1 size, ~connection 2 size"; "?type"; "in the same space by 0.50 in" (the trade says hard clash / interference).

### `clashes h.json` (cl.txt)
- WORKS: grouped into three kinds a coordinator knows: "In the same space: 11 (5 findings, 6 to verify in the field)", "Set against (... not a clash): 10", "Through a wall or a floor (a hole to cut): 47". The holes-to-cut list with sizes ("1 hole, 3.00 in round") is genuinely useful to a plumber/framer.
- DOES NOT TRUST: false clashes between a fixture and its own connection: "Water closet (water closet 1) [fixture-0154] and soil stack [pipe-0246]: in each other by 0.30 in"; water heater vs "cold to the water heater". A sink "set 1.80 in into" the north wall listed as a finding.
- WORDS: same ids and coordinates; "at (0.6, 25, -0.1667)"; "through 2 pieces of the run".

### `export estimate h.json est.xlsx` -> "wrote est.xlsx: the estimate of h.json; 3 sheets: Estimate, Recap, Divisions; 483 figures that are formulas"
- WORKS, proven: Amount is `=ROUND(D5*F5,2)`; Recap is SUMIF by cost type; Divisions is SUMIF by division; overhead and profit percent are cells (B11 = 10, B13 = 8). I changed the slab's unit cost F14 from 6.50 to 7.50 and overhead from 10 to 12 in a copy (recalc/est-changed.xlsx) and recalculated it headless in LibreOffice: slab amount 8,400 (was 7,280), job cost 395,101.66 (= 393,981.66 + 1,120), Div 3 33,605.40 (= 32,485.40 + 1,120), overhead 47,412.20, price 477,914.97. Cached values are written too (opens with numbers even in a viewer that does not recalc).
- WORKS: Estimate tab has a Division column and a "How sure" column, title row says "(not a real job)".
- PART: one flat list of 432 lines, no subtotal per wall/room or per division on the Estimate tab, no level column (two "south wall" rows, which floor?), no frozen header row (freeze_panes None). The Note column carries "its hours are 60.00 EA at 8 hr/EA" for the superintendent (days written as EA).
- PART: Recap formulas are long nested IF(COUNTIFS(...)) - fine for Excel, frightening if a builder clicks one.

### `export pm h.json pm.xlsx` -> "...3 sheets: Lines, Budget, Verify in field; figures, no formulas"
- WORKS: Budget by cost type and by division with How sure; Verify in field sheet sorted by "Riding on it".
- PART: "Code" column empty on every line I saw; "Work" column says "new work" on everything; "no dollars" rows at the bottom: "Duct 14 in × 8 in, assumed (type) ... measure: width, depth" - a duct TYPE is not something you measure in the field.

### `export field-sheet h.json field.xlsx` -> "86 rows to measure ... 32 of the 85 questions on the list to verify are not rows, and the sheet says why under its rows"
- WORKS: columns a super can use: "Where | What | What to measure | The job has | How sure | Riding on its question | As found | Measured by | On"; "Where" says "first floor, utility". "Check its size. Write same if it is as drawn." is good field wording.
- PART: the first rows are "heat pump ... Check what it is" and twenty-odd duct elbows "Measure its connection 1 size, with its unit." at $38 - a super would stop reading.
- WORDS: Reference column "equipment-0096 what it is", "fitting-0099 connection 1 size"; the "Not a row: a run through a wall or a floor is a hole to cut, and where it is is looked at: there is no length to type for it" lines (and the same sentence in the terminal) read as the program explaining itself.

## Supplier, command line

### Sixteen house: `export supplier h.json yard.xlsx` -> "wrote yard.xlsx: the materials to quote, with none of our prices of h.json; 1 sheet: To quote; figures, no formulas"
- Sheet: title "Sample whole house (not a real job): materials to quote", "Quantities only, by what is bought and the unit it is bought by. None of our prices are in this list." Columns "What to quote | Quantity | Unit | Lines | How sure | Note | Work | Price". 36 rows.
- WORKS: Price column empty for the yard; our prices are not in it; one row per kind, totals rolled up across walls (e.g. "Corner boards, 5/4 x 6 cedar 128 LF", "Exterior casing, 5/4 x 4 cedar 289 LF", "Interior door, six panel, prehung 8 EA").
- DOES NOT (yard's seat): this is a list of installed scopes, not a material list. "Wall framing, 2x6 at 16 in 2584 SF" - a yard sells 2x6 studs EA by length, plates LF, headers; "Gypsum board, hung and finished 2253.49 SF", "Paint, two coats", "Batt insulation 2253.49 SF" (yard sells bags/bundles by R-value and width), "Standing seam roofing 1408.7228 SF" (not SQ), "Cedar lap siding, installed ... SF", "Kitchen appliances 1 EA", "Cabinets and countertops 1 EA", "Window treatment 17 EA", "Toilet and bath accessories 2 EA". No pieces, sheets, bundles, squares, no lengths, no waste, no window sizes/rough openings, no job name/address/delivery date/quote-by date/builder's contact.
- WORDS: "Lines", "How sure"/"Known", "Work: new work" mean nothing to a yard; "1120.0644 SF", "2008.8282 SF", "1408.7228 SF".

### Typed five prices in the Price column (yard-filled.xlsx: framing 3.95, batt 1.45, siding 8.75, standing seam "11.20" as text, window 1095) and ran
`import prices h.json yard-filled.xlsx --supplier "Cedar Flats Lumber (made up)" --status Assumed --source "made-up quote"`:
```
  set: 0
  the same as the job already has: 0
  not used: 5
    row 5: the job has no material called "Wall framing, 2x6 at 16 in"
    row 7: the job has no material called "Batt insulation"
    row 8: the job has no material called "Cedar lap siding, installed"
    row 18: the job has no material called "Window unit, clad wood, double-hung, divided lites, bronze"
    row 34: the job has no material called "Standing seam roofing"
  NOTE: 31 rows Cedar Flats Lumber (made up) did not quote: nothing is set for them
  not read: 2 rows above the headings
  not read: the column "Quantity" ... "Lines" ... "Note" ... "Work" ... "How sure"
  not read: how its cells are shown (dollar signs, decimals, color, bold) was not read: a cell is the figure in it
```
Exit code 0. Job file byte-for-byte unchanged; job cost still $393,981.66. `price h.json list` says "The price list is empty: no line of this job is made of a material or an item, and none has a price." So: **on the sample whole house, the sheet the program sends the yard cannot come back into the same job at all.** It says so honestly (no silent zero), but the round trip is broken for the very house used in demos. Also "not read: 2 rows above the headings" - there are 3 (title, note, blank).

### Small job from the starter assemblies (small.json), verbs typed by hand from yard.sh's `draw`:
`new small.json "Garage studio (made up)"`, `import assemblies small.json starter` ("set: 42"), `level ... "Main"`, `type ... wall "Outside, 6 in"` / `"Brick, 6 in"`, `set ... priced_as "Exterior wall, 2x6, lap siding"` / `"...brick veneer"`, `wall small.json level-0098 type-0099 --points "0,0 24,0 24,20 0,20"` (3 walls) and `type-0100 --points "0,20 0,0"` (1 wall).
- The builder has to type ids the program printed ("level-0098", "type-0099") to draw a wall - fine for a script, not for a person.
- Drawing a wall prints ~40 lines like "? generic leaves out wall-0102: "Headers, two plies": its material, "Header", has no price (no price entered)" - "generic" is a word no builder uses (looks like the name of a price set).
- Estimate before prices: every line "no price / no figure", recap "Job cost none   no line with a cost type comes to a figure" ("none" for a job with 51 lines).
- WORKS: the starter wall carries labor lines ("Frame and sheathe the wall", "Hang the siding": "the line has no production rate ... and no price") - labor is split here, unlike the sixteen house.

`export supplier small.json syard.xlsx`: 12 rows:
"Stud, 2x6 78 EA | Plate, 2x6 20 piece | Header 0 LF | Sill, 2x6 0 LF | Wall sheathing 26 sheet | Weather barrier 792 SF | Batt insulation 792 SF | Lap siding 612 SF | Corner board 54 LF | Gypsum board 30 sheet | Paint 792 SF | Brick ties and flashing 180 SF", all "Assumed", "new work".
- WORKS (yard's seat): this one is a material list a yard recognises: studs EA, sheathing and drywall in sheets.
- PART: no stud length (a 9 ft wall wants 104-5/8 precuts; the yard must ask), plate "piece" of what length, sheathing not named (OSB 7/16? plywood?), drywall not 1/2 or 5/8, 4x8 or 4x12; batts no R-value; paint in SF (yard sells gallons); lap siding in SF (sold by piece/SQ, by exposure); "Header 0 LF" and "Sill, 2x6 0 LF" rows asking to quote nothing; the brick itself is not on the list, only "Brick ties and flashing".

Typed five prices (syard-filled.xlsx: stud "$6.89" as text with a dollar sign, plate 11.40, sheathing 18.75, gypsum 14.2, lap siding 3.15) and `import prices small.json syard-filled.xlsx --supplier "Cedar Flats Lumber (made up)" --status Assumed --source "made-up quote"`:
```
  set: 5
    Stud, 2x6 from Cedar Flats Lumber (made up): $6.89/EA, which Cedar Flats Lumber (made up) had not quoted; the job had no price for it and takes Cedar Flats Lumber (made up)'s
    ... Plate $11.40/piece, Wall sheathing $18.75/sheet, Lap siding $3.15/SF, Gypsum board $14.20/sheet
  not used: 0
  NOTE: 7 rows Cedar Flats Lumber (made up) did not quote: nothing is set for them
```
Recap after: "Material ~$3,606.72 19 lines ... ? leaves out 24 lines of this cost type with no figure yet". Checked by hand: 78x6.89=537.42 + 20x11.40=228 + 26x18.75=487.50 + 612x3.15=1,927.80 + 30x14.20=426 = 3,606.72. Correct. `price small.json list` shows each material "estimator ~ $6.89/EA (Cedar Flats Lumber (made up)'s price list: made-up quote)" and the supplier's own line, "~$537.42 riding". The "~" mark carries Assumed through. **The round trip works here.**
- WORDS: "(material-0018)", "[Material]", "bought by the EA", "riding", "lines 4 lines on 4 things; 4 with no figure"; the import's repeated "which X had not quoted; the job had no price for it and takes X's" is long.

### How the two differ
The sixteen house prices every line by itself (installed $/SF, no material behind it), so its yard sheet is a list of installed scopes ("Wall framing, 2x6 at 16 in 2584 SF") and the import finds no material to set: 0 of 5 set. The starter-assembly job's lines are made of materials of a price list, so its yard sheet lists materials in yard units and 5 of 5 came back and priced the job. The sample house a demo would open is the one where the supplier road is dead.

## Subcontractor, command line

### `export subcontractor h.json plumber.xlsx --division 15` -> "wrote plumber.xlsx: the subcontract scope, with none of our prices of h.json; 1 sheet: Scope; figures, no formulas"
Sheet "Scope", "Scope and quantities only: the lines of the estimate whose cost type is Subcontract. None of our prices are in this list." Columns "Where | Scope | Quantity | Unit | How sure | Note | Work | Division | System"; 148 rows; last row "42 other lines, in other divisions, are not in this list".
- WORKS: each fixture is named ("lavatory 1", "water closet 2", "tub 1", "kitchen sink" - "Set and connected 1 EA"), the System column (Cold water, Hot water, Sanitary, Vent) lets a plumber sort his work; `--system Sanitary` cuts it further.
- DOES NOT (plumber's seat): Division 15 is plumbing AND HVAC together (MasterFormat 95), so the plumber gets 20 rows of "Ductwork, installed", registers, the heat pump, the refrigerant line set - he has to know to use --system. One row is plainly wrong: "service entrance, elbow 1 | Fitting, installed | 1 EA | 15 Mechanical | Power" - an electrical service elbow in the plumber's division.
- DOES NOT: no pipe size or material on any row ("Piping, installed" only - 3 in PVC soil stack and 1/2 in PEX to a lav read the same); no fixture count summary (plumbers bid by fixture / rough-in / top-out / trim); runs are split into crumbs: "cold to the water heater, piece 2 of 3 | Piping, installed | 1.0198 LF", "waste from lavatory 1, piece 1 of 2 | 0.4 LF". Every fixture's supply is listed under "Cold water" only (the 7 fixtures' "Set and connected" rows all say System "Cold water").
- No gas, no hose bibbs, no water heater venting seen.

### `export subcontractor h.json electrician.xlsx --division 16` -> 24 rows; "166 other lines, in other divisions, are not in this list"
- WORKS: meter, panel, service entrance conduit, circuits named ("kitchen circuit", "living circuit", "first-floor lights", "second-floor lights"), devices "receptacle, kitchen", "light, hall".
- DOES NOT (electrician's seat): a whole two-storey house with 2 receptacles, 2 lights, 4 circuits - an electrician bids by openings/devices, service size (200 A?), panel spaces, circuits, and wire gauge; none of amps, wire size (12/2? 14/2?), box counts, switches or smoke detectors are there. Cable lengths in crumbs: "first-floor lights, piece 4 of 4 | Cable, pulled | 0.5 LF". Service elbow is in the plumber's sheet, not his.

### Can the sub give a number back?
- The scope sheet has **no Price column** (the yard's sheet has one; this does not).
- I added a "Price" column myself (plumber-priced.xlsx, $14/LF on each "Piping, installed") and tried `import prices hsub.json plumber-priced.xlsx --supplier "Made-up Plumbing" ...`: refused - "this is not a price list this program can read: within its first rows it has no row of headings with a column for what is priced (Material, Item or Description) and one for the price (Price, Unit price or Cost)". (The sheet's own first column is "Where", second "Scope".)
- `import prior hsub.json plumber-priced.xlsx --name "plumber bid" ...` took it: "plumber bid: a prior estimate of 148 lines, kept to be set against this job; it is no part of this job's price". `compare hsub.json` then shows "Piping, installed (63 lines ... added together) prior: 221.02 LF at $14.00: $3,094.28 ... this job: 221.02 LF: $2,099.69 ... amount ~-$994.59", but the 63 lines lump refrigerant line set with water and waste, and "Set and connected prior 21.00 EA: no amount / this job 27.00 EA". Job cost unchanged. So: **no road for a sub's bid to become the sub's price in the job**; the only way in is as a side-by-side "prior estimate", a workaround.

## Pictures: first/ (the first job on USDA plan 7213). Read 01-model, 01-sheet, 02-model, 02-sheet, 03-model, 04-model, 05-model, 05-sheet, 06-model, 06-sheet. Not opened: 03-sheet, 04-sheet.
- 01-model: empty ground, "Next: Add a level · 0 of 10", status "A new job, not yet saved. Next, at the top left, says where to start." Tools: Wall Door Window Floor Room Roof, More tools. Clean, a builder knows where to start.
- 02-model: the plan sheet laid down; "usda-7213, page 4: 41' 3" between the two points; the drawing is 87' 6 13/16" wide". Builder WORKS: scale from one dimension.
- 03/04/05-model: the outside rectangle traced over the plan with "41' 3"" and "23' 11"" on it, "House 954 SF", roof dashed hips, "Added roof: 4 planes, 6:12 on every side, eaves at 8 ft." Good, readable.
- 06-model (3D): a white box with a plain hip roof (grey-blue), brown door, one small window, sitting on the paper sheet. Builder: it stands up, but it is a box - no interior walls traced, one door, two windows of the plan's many; the carport, patio, storage are not there. The coloured edges on the roof (orange hips, purple ridge, green eaves) are unexplained.
- 06-sheet (Takeoff tab): a real takeoff table a builder reads: "WALL OR FLOOR | LENGTH | FACE, ONE SIDE | OPENINGS | NET, ONE SIDE", "wall 1 Not priced 6 in wall 41.25 LF 330.00 SF 33.00 SF 297.00 SF", "Walls, total 130.33 LF 1,042.67 SF 997.67 SF", room "House ... INSIDE THE WALLS 954.23 SF". WORKS.
- 06-sheet "Open items 7" is where it reads as a machine: "House: 6 figures are not worked out / its outline counts on wall 1, wall 2, wall 3 and wall 4, whose heights are assumed"; "Receptacles of House: 11 EA / ... for the rooms NEC 210.52(A) covers (kitchen, family room, ... ) fireplaces, stationary appliances and fixed cabinets also break wall space and are not drawn; a bathroom, a hallway, a foyer and a kitchen's counters have rules of their own (210.52(D), (H), (I), (C)), not worked here" (a four-line paragraph); "Ground, elevation: 0 ft, and 7 more for the same reason / entered on screen; not yet checked against a drawing"; "usda-7213, page 4, corner on the plan: E 0' 0", N 0' 0" / its lower-left corner put at the plan's corner; not yet lined up with anything"; "Wall 1, type: 6 in wall, and 28 more for the same reason". Header "5 values known · 148 assumed" - 148 for four walls, a door and two windows reads as alarming.
- Tabs "Estimate 0 | VIF list 20 | Alternates 0 | Takeoff 6 | Roof 4": "VIF list 20" for a box with nothing priced.

## Pictures: price/ (pricing from the window). Read 01-model, 01-sheet, 03-model, 04-model, 05-sheet, 06-model, 07-sheet, 08-model, 08-sheet. Not opened: 02-*, 03-sheet, 04-sheet, 05-model, 06-sheet, 07-model.
- 01-sheet (Roof tab) WORKS for builder and roofer: "SURFACE 562.47 SF on the slope", "SQUARES 5.62 SQ 100 SF each", "PREDOMINANT PITCH 8:12", eaves/hips/ridge in LF with "ON THE TAPE 14' 0 7/8"" beside "14.07 LF". This is the best builder screen I saw.
- 03-model: wall 1 picked; panel "Net face 180.00 SF / Length 24.00 LF", "Price it", buttons "Assembly | Allowance, $/SF | Unit cost | Add line item | Material | Labor on or off", "Assemblies for a wall: Exterior wall, 2×6, lap siding 13 lines / ... brick veneer 12 lines / ... stucco / Interior partition, 2×4 / Foundation wall ... / Take down a partition"; status "Pick an assembly for this wall from the list on the right." WORKS - a builder knows "assembly".
- 04-model: "Wall 1 is now "Exterior wall, 2×6, lap siding": 13 line items added." and the wall shows lap siding. Panel shows the stretch-out: "Studs, 2×6 at 16 in / Waste 10 % culls, corners and blocking: the estimator's allowance / Quantity 29 EA studs, rounded up to a whole number / With waste 32 EA / Extension unknown". "Plates, 2×6 / Order factor 16 LF/piece / a 16 ft plate: the lengths a yard stocks vary". WORKS: an estimator sees how the count is built. PART: each line is 6 rows tall in a narrow panel, "more below" - a 13-line wall is a long scroll.
- 06/08-model: priced as brick veneer, the wall turns brick in 3D (WORKS: you see what you priced). Unit cost typed in a field "Unit cost of "Brick veneer" 24", "Enter sets Esc cancels". Top right "Price Unknown ○ 18 things not priced 13 lines not priced", later "Price ○ needs overhead and profit".
- 05/07/08-sheet: estimate window WORKS for a builder: "Recap" by cost type, "By division 4 of 16 with work", "Line items 12" grouped "DIVISION 4 MASONRY ... 1 priced, 1 not $4,320.00", columns "QUANTITY | UNIT COST | MATERIAL | LABOR | SUB, GENERAL", chips "Div 4", "Subcontract", "at 40 SF/hr", "Labor on". "By item" view rolled up by division.
- WORDS: "Extension unknown / with waste × unit cost (its material, "Stud, 2×6", has no price (no price entered))" (double brackets), "Not in job cost: wall 1: "Studs, 2×6 at 16 in": its material, "Stud, 2×6", has no price (no price entered)", "Nothing is priced on 18 things that could be (3 walls, 1 door, 1 window, 4 roof planes, 4 eaves, 4 hips, 1 ridge): they are in no line and no total above.", "Job cost no line item with a cost type is priced", "Plates, 2×6 5.00 piece". "165 values known · 22 assumed · 74 unknown" in the header.
- NOT SEEN in these pictures: three suppliers side by side.

## Pictures: field/ (field measurements typed as a laser types them). Read 01-model, 01-sheet, 03-model, 04-sheet, 05-model, 06-sheet, 07-model, 07-sheet. Not opened: 02-*, 03-sheet, 05-sheet, 06-model.
- 01-sheet VIF list WORKS for the builder: "VIF list 5 · $518.40 cost impact · 1 line of the estimate, each counted once"; columns "COST IMPACT | WHAT | WHERE"; "ground (level) Measure its elevation and its level height." "$518.40"; "duct 1 and pipe 1 In the same space, by 2 in. Measure either one." "no dollars". Top bar "Price ◐ $615.86 ○ 6 things not priced | 5 VIF, $518.40 cost impact".
- 03-model: level picked, "Where it came from / As drawn / Elevation ◐ 0 ft scaled off a made-up plan  Measure", field "Measured on site / As the tape or laser reads, or same / Enter sets Esc cancels". WORKS: clean, a super would get it.
- 05-model: duct picked: "Type ◐ 12 × 8 ... Check", "Line on the plan ◐ E 2' 0", N 8' 0" to E 22' 0", N 8' 0"", "Height above its level ◐ 8 ft Measure". Price now "$607.31" (it was $615.86: the level height measured moved the price). WORKS.
- 07-model: after the duct's underside is shot: message "Duct 1: height above its level is 7' 10 3/4", measured (it was 8 ft, Assumed: scaled off a made-up plan) / duct 1's height is now held to its bottom (it was held to its center) / A second reading came straight after that one and was not used. One reading to a value: click the next value, then shoot." Top: "1 VIF". One clash marked red on the plan.
- 06-sheet Clashes WORKS: "Hard clashes 1 · 1 Known | ITEMS duct 1 and pipe 2 | OVERLAP 2.25 in | LOCATION (E, N, UP) outside any room 18' 0", 8' 0", 8' 0"". "Hard clash" is the coordinator's word - good. "Not tested ... walls and floors are not tested against each other ... the roof's planes are not tested" - honest.
- 04-sheet Recap: "Overhead at 10.00 % of the job cost $51.12 / Profit at 8.00 % of the job cost and overhead $44.99 / Price $607.31" - here the window DOES say profit is on cost and overhead (the CLI does not). "By division 0 of 16 with work; 1 line item in no division".
- WORDS: "duct 1's height is now held to its bottom (it was held to its center)", "Height is to its bottom / the bottom, the center or the top of its section: where its heights are taken to", "Open items: Wall 1, cost code: unknown / not coded", "Surface area true length × 2 × (its type's width ÷ 12 + its type's depth ÷ 12)" (fine for an estimator, clutter for a sub), "Line on the plan E 2' 0", N 8' 0" ..." (coordinates; no one on site measures from E/N of a made-up origin), "◐" half-moon marks with no key on the model window.
- The demo's money is tiny ($607) and the test house is a 24x16 box with a duct and two pipes - fine as proof, thin as a demo.

## Pictures: layers/ (each trade's layer). Read every NN-model 01,02,03,05-17 and 17-sheet. Not opened: 04-model, the sheets 01-16.
- 01-model: the sample house dressed: lap siding, stone wainscot, standing seam hip roof, divided-lite windows with casing, a door. Top: "Price $468,050.22   85 VIF, $17,060.62 cost impact". Looks like a house a homeowner would recognise. WORKS (builder pride).
- 02/03-model: Layers panel "All | Foundation | Framing | Outside | Plumbing | HVAC | Electrical | Inside" trade buttons, and switches "Ground, Finishes 18, Trim 92, Framing 16, Architectural 26, Roof 4 / Mechanical 51, Electrical 25, Plumbing 94 / Supply air 195.00 LF, Return air 22.20 LF, Refrigerant 34.50 LF, Cold water 69.62 LF, Hot water 50.00 LF, Sanitary 54.80 LF, Vent 12.10 LF, Power 98.80 LF, Lighting 84.00 LF". 03: "Framing: switched on." the walls as studs, plates, headers - framer WORKS.
- 05/12-model (Inside, first floor): roof off, level looked into: blue supply ducts, magenta return, purple wiring, rooms with floors. Readable as a house with its systems.
- 07-model Plumbing (PLUMBER WORKS): rest of the house as glass, pipes labelled with size and service: "2 in vent", "1 1/2 in waste", "3/4 in hot water", "3 in waste stack", "3/4 in cold water", "4 in waste", "1 in cold water". Status "Plumbing: the rest of the house shown as glass, sizes on." This is the screen a plumber would want - **and the sizes here are not on his scope sheet** (plumber.xlsx says only "Piping, installed").
- 08-model HVAC: "12 × 8 supply", "6 in supply", "20 × 10 return", "7/8 in refrigerant", "16 × 8 supply". Good.
- 09-model Electrical (ELECTRICIAN DOES NOT TRUST): labels "lighting, size not known", "power, size not known" on every run; only "2 in conduit, power" has a size. No devices/boxes visible at this zoom; a few purple lines through glass. An electrician sees nothing of switches, boxes, panel schedule.
- 10-model Framing: rafters, joists, studs; "LVL 3 1/2 × 11 7/8", "6×6 post", "joists: direction not said". Framer: good, "joists: direction not said" is honest.
- 11-model Foundation: "foundation wall, 8 in concrete", "footing 24 in x 12 in", "Pad 36 × 36", ground taken away. WORKS.
- 15-model: Plumbing pressed again from the top-down view and the house is a small grey box in the middle of the screen with four labels ("2 in vent", "3 in waste stack", "4 in waste", "1 in cold water") - the plumber's work is too small to read; he would have to zoom.
- 16/17-model Clashes on: markers ("duct and pipe", "fixture and pipe", "equipment and pipe", "two pipes", "duct and beam") float on the OUTSIDE of the closed, sided house; you cannot see what hits what. Panel: "Clashes 12 / 5 Known / 7 VIF". Builder/sub: must switch to glass to see a clash.
- 17-sheet Clashes tab: "Hard clashes 12 · 5 Known · 7 VIF", "Within tolerance, not clashes 10 · 8 Known · 2 VIF", columns "ITEMS | OVERLAP | LOCATION (E, N, UP)". Same false clashes as the command line: "Water heater, 50 gal and cold to the water heater, piece 1 of 3 equipment and pipe 0.38 in", "Water closet (water closet 1) and soil stack fixture and pipe 0.30 in ... outside any room" (a water closet "outside any room"?). Header "3,643 values known · 153 assumed · 268 unknown"; tabs "Estimate 435 | Budget 249 | VIF list 89 | Clashes 12 | Alternates 0 | Takeoff 59 | Roof 4 | Mechanical 51 | Electrical 25 | Plumbing 94".
- NOTE inconsistency: the window says "89 VIF, $27,058.62 cost impact" and "3 things not priced 3 lines not priced" for the sample house after the beam/posts were added (pictures 06-17), while 01-05 say "85 VIF, $17,060.62" - two different houses under one title; a viewer would not know why the numbers changed.
- WORDS: "Architectural 26", "See through", "Known, Assumed, Unknown" as a switch, "LOCATION (E, N, UP) 18' 6", 22' 0", 8' 4 13/16"", "piece 2 of 3", "joists: direction not said", "power, size not known".

## Pictures: carry/ (vanity carried clear). Read 01-model, 02-model, 04-model, 05-model, 05-sheet. Not opened: 03-*, 01-04 sheets.
- 02-model: vanity selected turns RED where it stands into the water closet; label "Harbor Vanity 36 ◐ 5.25 SF"; panel "Furnishing / Harbor Vanity 36 / Price it". 04-model: carried east, its own colour again, message "Moved Harbor Vanity 36 2' 0" east, 0' 1 13/16" north. It is clear of everything." 05-model: "Undone: Moved Harbor Vanity 36 ...". WORKS - builder and plumber get this at a glance; the best "show a homeowner" moment.
- 05-sheet Takeoff/Open items WORKS: the item made from a maker's sheet cites its lines: "Harbor Vanity 36, size: 36 × 21 × 34 1/2 in / Harbor Vanity 36: vanity.pdf, page 1: "Overall dimensions: 36" W x 21" D x 34-1/2" H"", "maker: Northfield Millwork", "model: NV-3621", "weight: 96 LB".
- PART: the scene is a floor slab with a white block water closet and a vanity box - no walls, no room; a vanity's tag in "SF" (5.25 SF) is not how anyone sizes a vanity (36 in). "1 fixture, 1 furnishing placed, not priced." "position: E 7' 0", N 0' 10 1/2" ... set by eye".

## Pictures: dress/ (bare, one-each, priced). Read bare/01-model, one-each/01,03,04-model, priced/02,03-model, priced/01-sheet. Not opened: one-each/02-model, priced/01-model, every other sheet.
- bare/01-model: the sample house with nothing priced: white walls, flat blue glass, plain door, "Plane 1 453 SF 6:12". Shows the point: dress follows price.
- one-each/01,03,04: a small house: brick wall with a six-panel door and a divided-lite double-hung, stucco wall, standing-seam hip roof with fascia. 04 is close up and reads real. WORKS for a homeowner/builder.
- one-each/03-model, panel: "wall 1 ... Net face 180.00 SF, Length 24.00 LF, Cost $24.00, All in $0.13 /SF, Where it came from: Brick veneer". **A brick veneer wall of 180 SF at $24.00 total, "$0.13 /SF", on screen** - a made-up figure, but a builder in a demo would stop on it: it looks like a wrong number.
- priced/02-model: the sample house close, lap siding, stone wainscot, divided-lite windows with brown sash and white casing, standing seam. Good.
- priced/03-model: status "The whole job, in view." - the view is straight down on the roof; the house's walls are not visible; reads as a grey rectangle.
- priced/01-sheet: window recap equals the command line to the cent ("Job cost 432 line items $393,981.66 ... Price $468,050.22", "By division 16 of 16 with work"). WORKS: one number in both places. Header "3,575 values known · 140 assumed · 255 unknown" while every line of `estimate` is unmarked (Known) - a builder asks "is my price solid or not?" and gets two answers.
- "Labor None" again in the window recap for the whole sample house.

---------------------------------------------------------------------
# SEAT 1: THE BUILDER (custom-home GC, estimates his own jobs)

1. Works
- Recap and division-by-division price he can defend: `estimate` "THE RECAP ... PRICE $468,050.22" and "BY DIVISION" 1-16; the window's Recap/By division (dress/priced/01-sheet) agrees to the cent.
- The workbook is live: `export estimate` -> est.xlsx, amounts `=ROUND(D*F,2)`, recap SUMIF, OH/profit percent cells; I changed a price and overhead and recalculated: every total followed correctly.
- Takeoff from a PDF in the window: scale from one dimension, walls traced, "Walls, total 130.33 LF 1,042.67 SF" (first/06-sheet); Roof tab "5.62 SQ", "8:12", hips "14' 0 7/8"" (price/01-sheet).
- Price a wall by picking an assembly; stretch-out on the line (waste %, order factor, quantity, with waste) (price/04-model); the wall dresses as what it is priced as (price/06-model, dress/*).
- VIF list sorted by dollars with the total riding: "Verify in field: 85 questions. $17,060.62 rides on them"; a measured value moves the price live ($615.86 -> $607.31, field/05-model) and clears the clash (field/06-sheet "Hard clashes 1 · 1 Known").
- Field sheet to hand his super: field.xlsx "What to measure | The job has | As found | Measured by | On", "Check its size. Write same if it is as drawn."
- PM workbook with Budget by cost type and by division (pm.xlsx).
- Vanity carried clear of the water closet, red to clear (carry/02, 04).

2. Works in part
- The first job traces the shell only: the farmhouse's interior walls, most windows, carport, patio are not traced in the demo; 3D is a white box (first/06-model).
- Command-line estimate is 700 lines thing by thing, no level on a wall, quantities in four decimals ("614.7188 SF").
- Recap shows "Labor None" on the whole sample house: everything is installed $/SF in Material; a GC with his own framing crew cannot see labor. The starter assemblies DO split labor ("Frame and sheathe the wall ... at 40 SF/hr"), the sample house does not.
- VIF and clashes contain false alarms a sub will laugh at: a fixture clashing with its own pipe ("Water heater ... and cold to the water heater", "Water closet ... and soil stack 0.30 in"); 20+ $38 elbow rows "check: ~size".
- Clash markers float on the outside of the sided house (layers/16-model); must switch to glass.
- Two numbers for "how sure": header "3,575 values known · 140 assumed · 255 unknown" but every estimate line reads Known.
- Profit is on cost + overhead: the window says so, `estimate` does not.

3. Does not
- Sending scope to his yard on the sample house: the yard's priced sheet comes back with "set: 0 ... not used: 5 ... the job has no material called ..." (works only on a job built from starter assemblies).
- Getting a sub's number back into the job: no Price column on the sub's sheet, `import prices` refuses it, `import prior` keeps it beside the job, "no part of this job's price".
- Three suppliers side by side: not seen on any screen I read.

4. Words (builder would not say, or reads as a machine)
- est.txt / vif.txt / cl.txt: "(job-0001)", "(wall-0010)", "[equipment-0152]", "[pipe-0167]", "[roof plane]", "plane 1", "wall 1", "partition at 14", "piece 4 of 4", "at (15.25, 27.4792, 0.7)", "check: ~what it is, ~size; measure: ~connection 1 size", "?type", "in the same space by 0.50 in", "column totals", "THE SHEET", "flags: ~ Assumed ? Unknown (no mark) Known", "480.0000 hr", "! its quantity: less 6.3 ft behind 2 things set against the walls".
- small job: "? generic leaves out wall-0102: ...", "Job cost none   no line with a cost type comes to a figure", "level-0098", "type-0099" (ids he must type to draw a wall).
- Window: "Open items" paragraphs: "House: 6 figures are not worked out", the NEC 210.52 paragraph, "and 28 more for the same reason", "its lower-left corner put at the plan's corner; not yet lined up with anything" (first/06-sheet); "Extension unknown with waste × unit cost (its material, "Stud, 2×6", has no price (no price entered))" (price/04-model); "duct 1's height is now held to its bottom (it was held to its center)" (field/07-model); "LOCATION (E, N, UP)"; "Architectural 26", "See through"; "Cost $24.00 All in $0.13 /SF" for a brick wall (dress/one-each/03).
- field.xlsx Reference "equipment-0096 what it is"; "Not a row: a run through a wall or a floor is a hole to cut, and where it is is looked at: there is no length to type for it".

5. Five things that would stop a real demo to the builder, worst first
1. The yard round trip on the sample house is dead: the sheet the program sent comes back "set: 0" (and the demo house is the one he'd be shown).
2. No road for a sub's bid back into his price.
3. False clashes and $38-elbow noise at the top of the VIF/clash list (water heater vs its own cold supply; water closet vs its own stack) - he will stop trusting the list.
4. Ids, coordinates and "piece 3 of 4" everywhere in the printed lists and the field sheet's Reference column.
5. "Labor None" on a whole house, and "Known" on every made-up price - the price looks more certain and less split than a GC's.

6. Would he open it again? Yes, for the takeoff/roof screens, the live workbook and the VIF-by-dollars idea; but he would not send its lists to his yard or subs yet.

---------------------------------------------------------------------
# SEAT 2: THE SUPPLIER (inside sales, lumber and building-materials yard)

1. Works
- On a job built from the starter assemblies: syard.xlsx lists "Stud, 2x6 78 EA | Plate, 2x6 20 piece | Wall sheathing 26 sheet | Gypsum board 30 sheet | Lap siding 612 SF | Corner board 54 LF" with an empty Price column and none of the builder's prices. I typed five prices (one as "$6.89" text) and `import prices ... --supplier "Cedar Flats Lumber (made up)" --status Assumed --source "made-up quote"` set all five: "set: 5", job material became "~$3,606.72" which I checked by hand; the job's price list then shows "Cedar Flats Lumber (made up) ~ $6.89/EA (made-up quote) ~$537.42 riding". Nothing retyped.
- The import says exactly what it did not read ("not read: the column "Quantity"", "7 rows ... did not quote: nothing is set for them") - no silent zeros.

2. Works in part
- The small job's list is close to a yard list but missing what a yard needs to quote: stud length (9 ft wall -> 104-5/8 precut?), plate length ("20 piece" of what), sheathing kind and thickness, drywall thickness and sheet size, batt R-value and width, paint in gallons not "792 SF", lap siding in SF (sold by piece/SQ), "Header 0 LF" and "Sill, 2x6 0 LF" rows with nothing to quote, brick missing (only "Brick ties and flashing 180 SF").
- No job name/address, delivery date, quote-by date, builder contact or quote number on the sheet; the yard's own name is typed on the builder's command line, not on the sheet.

3. Does not
- On the sample whole house the sheet is installed scopes, not materials: "Wall framing, 2x6 at 16 in 2584 SF", "Gypsum board, hung and finished 2253.49 SF", "Paint, two coats", "Kitchen appliances 1 EA", "Window treatment 17 EA", "Standing seam roofing 1408.7228 SF". A yard cannot quote it, and if it does, the import sets nothing: "set: 0 ... not used: 5 / row 5: the job has no material called "Wall framing, 2x6 at 16 in"" (exit 0, job unchanged, `price list` "The price list is empty").
- Windows and doors carry no size or rough opening ("Window unit, clad wood, double-hung, divided lites, bronze 17 EA").

4. Words
- yard.xlsx / syard.xlsx columns "Lines", "How sure" ("Known"/"Assumed"), "Work" ("new work") - none mean anything to a yard. "What to quote" is fine. "1120.0644 SF", "2008.8282 SF", "1408.7228 SF". Import report: "which Cedar Flats Lumber (made up) had not quoted; the job had no price for it and takes Cedar Flats Lumber (made up)'s", "not read: how its cells are shown (dollar signs, decimals, color, bold) was not read: a cell is the figure in it", "not read: 2 rows above the headings" (there are 3). `price list`: "(material-0018)", "[Material]", "bought by the EA", "riding", "4 lines on 4 things".
- Two sheets of the same name with different meaning: "materials to quote" holds installed scopes on one job and materials on the other.

5. Five things that would stop a real demo to the supplier, worst first
1. On the sample house, his quote cannot come back ("set: 0").
2. On the sample house, the list is installed work, not material (framing in SF, paint, appliances).
3. Even on the good job, no lengths/sizes/grades: he has to call the builder before quoting studs, plates, sheathing, drywall.
4. Units a yard does not sell in (paint SF, siding SF, roofing SF not SQ, batts SF) and zero-quantity rows.
5. No header block (job, ship-to, need-by, quote-by, contact) and machine columns (Lines, How sure, Work).

6. Would he open it again? On a starter-assembly job, yes - type the price once and it lands; on the sample house, no.

---------------------------------------------------------------------
# SEAT 3: THE SUBCONTRACTOR (plumber, then electrician)

1. Works
- Plumber in the window: the Plumbing button shows the rest of the house as glass with every pipe labelled by size and service: "3 in waste stack", "4 in waste", "3/4 in hot water", "1 in cold water", "2 in vent" (layers/07-model). HVAC the same ("12 × 8 supply", "20 × 10 return", layers/08). This is the best sub screen.
- Clashes he can act on: "Hard clashes ... OVERLAP 2.25 in" (field/06-sheet); holes to cut with sizes in `clashes`: "1 hole, 3.00 in round" through the floor.
- Vanity carried off the water closet with the clash going red to clear (carry/).
- plumber.xlsx names each fixture ("lavatory 1", "water closet 2", "tub 1", "kitchen sink" "Set and connected 1 EA") with a System column (Cold water, Hot water, Sanitary, Vent); `--system Sanitary` cuts it.
- electrician.xlsx names meter, panel, circuits ("kitchen circuit", "first-floor lights") and devices.

2. Works in part
- Division 15 is plumbing + HVAC together, so the plumber's sheet starts with 20 rows of ductwork and the heat pump; he has to know `--system`.
- "Where" is the run's name, not the room and floor; runs are split into crumbs ("cold to the water heater, piece 2 of 3 1.0198 LF", "waste from lavatory 1, piece 1 of 2 0.4 LF").
- Plumbing view from the top (layers/15-model) leaves the house tiny in the middle of the screen.
- Clash markers on the outside of the closed house (layers/16-model).

3. Does not
- No pipe size or material on the plumber's sheet ("Piping, installed" only) though the window shows sizes; no fixture count summary (rough-in / top-out / trim).
- A plainly wrong row: "service entrance, elbow 1 | Fitting, installed | 15 Mechanical | Power" in the plumber's Division 15.
- False clashes with his own connections: "Water closet (water closet 1) and soil stack 0.30 in", "Water heater, 50 gal and cold to the water heater ... 0.38 in"; water closet "outside any room".
- Electrician: every run "power, size not known" / "lighting, size not known" (layers/09-model); 2 receptacles, 2 lights, 4 circuits for a two-storey house; no amps, wire gauge, boxes, switches, smokes, panel schedule. He cannot bid from this.
- **Giving a number back: there is no way.** The scope sheet has no Price column. Adding one and `import prices` is refused: "this is not a price list this program can read: within its first rows it has no row of headings with a column for what is priced (Material, Item or Description) and one for the price (Price, Unit price or Cost)". `import prior` takes it only as "a prior estimate ... kept to be set against this job; it is no part of this job's price", and `compare` lumps his water pipe with the refrigerant line set ("Piping, installed (63 lines ...)").

4. Words
- plumber.xlsx/electrician.xlsx: "Set and connected", "Piping, installed", "Cable, pulled" (OK-ish), "Work: new work", "How sure: Known", "piece 4 of 4", "elbow 1", "42 other lines, in other divisions, are not in this list", "Scope and quantities only: the lines of the estimate whose cost type is Subcontract."
- Window: "power, size not known", "LOCATION (E, N, UP) 18' 6", 22' 0", 8' 4 13/16"", "outside any room", "equipment and pipe", "Height is to its bottom / the bottom, the center or the top of its section: where its heights are taken to", "See through".
- `clashes`: "[fixture-0154]", "at (18.5, 21.8875, 1.2)", "through 2 pieces of the run".

5. Five things that would stop a real demo to the sub, worst first
1. He cannot give his number back into the job (no Price column; import refuses; "prior" is not his price).
2. His sheet has no pipe sizes / wire sizes - the window knows them, the sheet does not send them.
3. False clashes with his own fixture connections at the top of the list.
4. Division 15 mixes plumbing with HVAC, an electrical elbow sits in the plumber's sheet, and runs come in 0.4 LF crumbs instead of by fixture/circuit.
5. Electrician's work is too thin to bid (two receptacles, sizes "not known", no devices/boxes/panel).

6. Would he open it again? The plumber would open the window again to see his pipes in the house with sizes and his clashes; neither would use the spreadsheet he was sent, and neither can answer with a price.

---------------------------------------------------------------------
# What I did not look at
- The manual (manual/manual.md) - not read.
- Pictures not opened: first/03-sheet, 04-sheet; price/02-*, 03-sheet, 04-sheet, 05-model, 06-sheet, 07-model; field/02-*, 03-sheet, 05-sheet, 06-model; layers/04-model and sheets 01-16; carry/03-*, sheets 01-04; dress/one-each/02-model, priced/01-model, and the other dress sheets.
- Not run: export ifc, gltf, dxf, bcf, vif, plan-set, database; export to CSV of estimate/pm/subcontractor (I ran supplier CSV once: "36 rows under its headings", not opened); a second or third supplier on one job; `--status Known` imports; the window itself (by the rules).
- I recalculated one workbook copy (recalc/est-changed.xlsx) headless in LibreOffice to prove the formulas; nothing under /home/user/roofnerd was changed.
