# Window demonstrations, group 3 of 4, run and read by seat (cloud runner, 2026-12-25)

As it arrived, whole, on 72105b06: 14 of 15 pass on the first run; itemsw needs IfcOpenShell, which the README of that commit did not name (it does since 89c648df) and passes with it. What is decided is in the call that rules the four groups together.

```
FULL REPORT. Group: clashw movew turnw itemsw itemlibw itemneww benchw shapebenchw boxesw cabinetsw trimw tradesw foundw shinglew dressw.

RESULT: 14 PASS on the first run, 1 FAIL twice (itemsw: IfcOpenShell missing, which the README never asks for; it passed when run again with that module put in place).

COMMIT: 72105b06 ("Checkpoint, not accepted: a slab goes to the outside face of its walls"). The checkout came as a detached HEAD at claude/hopeful-cannon-kng8eo; claude/nifty-tesla-qmn44n was at the same commit. No tracked file changed, nothing committed or pushed.

1. THE README (Ubuntu 24.04, 4 cores, 15 GB)
- "The checks" apt line leaves out IfcOpenShell. The README names it nowhere; itemsw cannot pass without it.
- cargo test --workspace took 74 min 30 s (1,908 passed, 0 failed, 0 ignored). The README does not warn that the tests take over an hour.
- First cargo build: 13 min 27 s, no errors. It ends with a warning that proc-macro-error2 v2.0.1 "will be rejected by a future version of Rust".
- The apt step and the rustup step worked as written, but cargo and rustup were already on the machine, so this is no test of a bare one.
- Done differently: cargo went through tools/quiet.sh, by your rule.
- NOT RUN: the git clone line (the repository was already checked out), the "Try it" commands, cargo run -p buildos-app by hand, tools/fetch-plans.sh, tools/check.sh, demos/d1.sh, the gates.

2. TABLE
clashw       PASS (run 1)
movew        PASS (run 1)
turnw        PASS (run 1)
itemsw       FAIL (run 1 and run 2)
itemlibw     PASS (run 1)
itemneww     PASS (run 1)
benchw       PASS (run 1)
shapebenchw  PASS (run 1)
boxesw       PASS (run 1)
cabinetsw    PASS (run 1)
trimw        PASS (run 1)
tradesw      PASS (run 1)
foundw       PASS (run 1)
shinglew     PASS (run 1)
dressw       PASS (run 1)

3. THE FAILURE: itemsw
- Failing line, the same on run 1 and run 2 (no line begins with FAIL; the script stops here): "demos/itemsw.sh needs IfcOpenShell to validate the model (python3 -c 'import ifcopenshell' fails; set PYTHONPATH to where it is)".
- Every step before it came out as wanted: the six files were written, one IfcFurniture in the model.
- Last picture before it, 04-model.png: the vanity selected on the slab, and the card: Wrote "job PM report", beside the job... "The job has no line items yet: the file has its headings and nothing under them."
- Separate run, not counted in the table: IfcOpenShell 0.9.0.post1 installed by pip into my scratch folder, PYTHONPATH set, results in target/window-run-ifc: PASS on run 1. So the cause is the missing module, not the program. The script and the program were not changed.

4. SEEN ON MORE THAN ONE SCRIPT (said once here)
a. Refusals and confirmations are shown nowhere while the Tool chest is open. crates/app/src/panels.rs:340-347 (job_sheet_open, said_aside) hides the message card, and 351-357 (bar_message) leaves the sheet's foot bar blank too. Delete item, Rename item, New item and the bench's rows are used exactly there. Seen in itemneww, benchw, shapebenchw.
b. "Next: ... N of 10" goes down as work is done and not yet saved: clash 01 "5" to 03 "4"; movew 01 "8" to 04 "6"; benchw 02 "9" to 03 "8"; foundw 01 "4" to 02 "3".
c. Wall corners on every plan are two overlapping boxes with a small square in the corner, not a joined corner: clash/01, turnw/01, boxes/01, foundw/04.
d. Plan dimensions are drawn inside the room but run centre to centre: Kitchen 14' 0" x 10' 0" beside 128 SF, which is the clear 13' 6" x 9' 6".
e. The estimate window's foot bar is an empty box with a dot in most pictures, and the job's name is cut ("Foundation in the window...") with room beside it.
f. Unclear wording: "Priced as", "Set one down", "no line item with a cost type is priced", "needs both".

5. FINDINGS BY SCRIPT AND SEAT (at most five a script; worst first under each seat)

clashw (demos/captured/clash)
HVAC:
- Putting on the tee turned the duct/pipe and duct/air-handler clashes from red Known to amber VIF, though nothing about the crossing changed (04-model, 04-sheet against 03-sheet).
- Elbow and tee are a dot on the plan, not a fitting (03-model, 04-model). The air handler is a plain box with no duct collars (07-model).
Plumber:
- The pipe picked from the clash shows only "Length 14.00 LF": no size, height or system, and nothing says it is in a clash (06-model, 07-model).
Builder:
- Only one of two clashes has words on the model, and its label covers the crossing (01-model).
- The clash list has no dollars and says "outside any room" for both (01-sheet).
Window: quiet, has room. Software words: "6 in round elbow, connection 1 (duct): E 0' 0", N 0' 0", H 0' 3"" (05-sheet).

movew (demos/captured/movew)
Concrete:
- After one Undo the footing is drawn over the floor inside the walls and the floor looks shrunk (05-model against 01-model); right again after saving (06-model).
Framer:
- The panel says Net face 144 SF and Gable 32 SF; the cost, $432, is 144 x $3. The gable is priced nowhere and nothing says so (02-model).
- With "4 ft" typed, no outline of the moved wall is shown, and the guide line runs to the pointer about 7 ft away (03-model).
Builder:
- Moving one wall turned 99 values and $7,864 of $8,616 to Assumed, the wall's own unchanged length among them (04-model).
- Job cost went from $7,600 to $8,616 on the sheet; the model window says only "needs overhead and profit", no figure (04-model, 04-sheet).
Window: quiet, but the message card covers the house's lower left corner (04-model). No software word noted.

turnw (demos/captured/turnw)
Electrician:
- The panel's label reads "0.42 SF" / "0.56 SF", not its size, amps or mounting height (02-, 03-, 04-model).
- "Clear of everything" is said while it stands about 1 in off the wall, not snapped to it; the depth of working space is not given (03-model).
- The label covers the panel it names (03-model, 04-model).
- Nothing is drawn in hand while placing (01-model).
Looks like the thing: a thin bar on plan; no picture shows it in 3D. Window: quiet, has room. Words: "turned (turned by hand in the model)", "4 3/8 in into each other" (03-sheet).

itemsw (demos/captured/items; it failed, read all the same, from the failed run; the pictures now in the folder are the later run's and I did not read them again)
Cabinet installer:
- The vanity is a blank box with a slab top: no doors, bowl or tap (02-model). Its label is "5.25 SF" (02-model).
Architect:
- "Not in it: 2 x wall, door, window or run type (... the name of its type stays among its values)" is software talk (03-model).
Window: quiet.

itemlibw (demos/captured/itemlib)
Cabinet installer:
- The vanity is a plain box; "Drawn as Box" changes only the colour of the top (02-model, 04-model).
- The list is bare codes (B36, BLB36, F3, T1884), each with "furnishing" under it (03-model).
Homeowner:
- The vanity is about 40 dots wide on an endless ground and the view does not go to it (02-model).
Window: 03 and 04 are busy: two full-height lists with a tiny object between. Software words: "Drawn as", "What its name says", "inside the box of its sizes", "as it is now"; "Catalog" and "Tool chest" for one thing.

itemneww (demos/captured/itemnew)
Builder:
- Delete item on a wall oven that is in use is refused, and neither window says so (03-model, 03-sheet; cause in 4a). Added, Renamed and Taken out are as silent (02-, 04-, 05-model).
- After the rename its source still reads "Wall oven, 27 in: typed in the window" (04-sheet).
Homeowner:
- The wall oven is a plain grey box standing on the ground, with no install height (03-model). It does not look like an oven.
Window: left panel fine, right list long. Software words: "Kind", with "equipment" to be typed (01-model); "No trade said" (02-model).

benchw (demos/captured/bench)
Plumber:
- The water heater is a plain cylinder: no water, flue or relief connections (07-model). The vanity has no bowl (02-model).
Cabinet installer:
- With 48 in typed it is still named "Vanity, 36 in", and nothing on screen says how many placed ones changed (03-model; cause in 4a).
Builder:
- The sample house's recap reads "Labor None" beside $203,387.93 of material (01-sheet).
- Two vanities stand outdoors against the house and nothing remarks on it (01-model, 05-model).
Architect:
- The bench's dimension lines hide behind the cabinet and one figure is lost when it is turned (04-model).
The house reads as a house, but has no downspouts, no hip or ridge caps and no step at the front door (01-model). Window: busy with both lists open, the bench itself quiet; ten tabs wrap onto two lines (01-sheet, against VISUAL.md G16).

shapebenchw (demos/captured/shapebench, folders a to d)
Cabinet installer:
- Sizes are formulas in mixed units: "height - min(40 mm, 0.06 * height)", "-width / 2", "32.925 in" (a/02-model, c/01-model).
- A figure that is refused (height + 1 in) shows only the ordinary hint; the refusal is not seen (b/03-model).
- With the panel added it still does not look like a door (c/02-model, c/03-model).
Builder:
- The message is one amber paragraph with a formula in it: where the assembly writes "net area + gable area" (d/02-model).
- Price goes from "needs overhead and profit" to "Unknown" with no old figure (d/02-model).
Window: busy, cramped on the right; the most software-like screen of the fifteen. Software words: "block", "Form box", "There when always", "Across from / Back to / Up from", "starter shape", "the table", "cost type".

boxesw (demos/captured/boxes)
Cabinet installer:
- Help says to type another start "in Starts at", but that field is not on screen yet (02-model).
- What was typed (SB36) is shown nowhere (02-model).
- The message card covers half the picked wall (02-model, 03-model).
- 14' 0" is not the clear length the boxes have to fit (02-model).
Window: cramped at the foot: four stacked panels cover the left half of the wall being worked on. Software word: appliances typed in square brackets, "[Dishwasher]".

cabinetsw (demos/captured/cabinets)
Cabinet installer:
- In 3D the run reads as one plank: no doors, drawers, gaps, sink or tap; the dishwasher is a grey block; the countertop is the colour of the boxes (09-model).
- "Countertop ... 34 1/2 in up" is its underside; the 36 in finished height is not given (05-model).
- The 1.75 ft left to the corner is in decimal feet, and no filler or end panel is offered (05-model).
Architect:
- "Along wall 6", but no wall is numbered on the plan (03-model, 05-model).
Supplier:
- The sheet lists codes only (B18, SB36), with no description, size or finish (06-sheet).
Window: cramped: up to five stacked panels cover about a third of it and the house's corner (03 to 08). Software words: "no cabinet rule reads Q. The letters the rules read are..." (08-model); "cost code: unknown, not coded" (05-sheet).

trimw (demos/captured/trimw)
Roofer:
- The corner boards come up through the roof: a white piece stands out of the roof near the eave at both front corners (01-, 04-, 06-, 08-, 13-model; plainest in 04).
- The roof is flat grey with violet, brown and green lines on its edges and no key; the lines and the "Plane 1 262 SF 6:12" label stay when the panels are put away (02-model).
Finish carpenter:
- Head casing does not meet the legs: it sits between them and stands higher, leaving a notch at each top corner (06-model, 08-model).
- With Trim switched off the door and window casings stay and only change profile (05-model, 07-model).
Builder:
- Price Unknown, "107 lines not priced" on one small building, no figure anywhere (01-model, 01-sheet).
The house reads as a shed on bare ground: no foundation, plain slab door. Window: quiet with Layers shut; with it open the panel covers the window being looked at (04-model, 05-model). Words: "Architectural" as a switch; "Trim: switched off."

tradesw (demos/captured/layers)
HVAC:
- A supply duct comes out through the finished roof, and the clash marks do not name it (14-model, beside the green vent; also dress/priced/03-model).
Electrician:
- Eight of ten labels read "size not known"; no circuit, wire size, or named panel or device can be found (09-model).
Framer:
- The hip roof has no hip rafters: the jacks end on nothing. "joists: direction not said" stands over joists that are drawn. The 6x6 posts are dark blue sticks (10-model).
Builder:
- $468,050.22 has no Assumed mark on the first sheet, over 140 assumed and 255 unknown values (01-sheet). On the second job the red line says the roof is counted twice (06-sheet), and the model window does not say it (06-model).
- Clash marks float on the siding with the house solid: "two pipes" is on the wall, with nothing to show which pipes or which room (16-model).
The fixtures behind the glass are recognisable as tubs and a sink but too faint to check (07-model). Window: the house alone is quiet; Layers open is a full-height list of over 20 switches, and the labels crowd (07-, 08-model). Words: "Mechanical" in the list and "HVAC" on the button for one trade; "Architectural".

foundw (demos/captured/foundw)
Concrete:
- A picked footing shows no width, depth, length or yards, only "Price it"; the wall beside it shows its figures (04-model against 07-model).
- Quantities run to four decimals: "66.6667 SF", "2.0576 CY", "4.1481 CY" (06-model, 07-model).
Builder:
- As opened the foundation is a pale line on the ground; nothing says it is below or how to see it (01-model).
- On a foundation the next step offered is "Add doors and windows" (01-model to 08-model).
- "the line has no price (no price entered)" is said on every line in the panel and again on the sheet (06-model, 08-sheet).
Looks like a foundation once the ground is off (03-model). Window: quiet until line items open, then the right panel is full height with 2 to 3 of 5 lines in view (06-model). Words: "Extension", explained as "quantity x unit cost (the line has no price (no price entered))".

shinglew (demos/captured/shinglew)
Roofer:
- The whole roof picked shows no squares, area, pitch, hip, ridge or eave length (02-model).
- Hips and ridge stay coloured lines with no caps drawn after the assembly is on; the eave edge stays bare grey (04-model).
Supplier:
- "To order 48.4248 sheet": sheets are not rounded up to whole ones (04-model).
- The sheet opens on the recap: no sheets, rolls or bundles are on the picture meant to show them (05-sheet).
Builder:
- With the roof up, the next step is "Import a drawing and set its scale - 2 of 10" (01-model to 05-model).
The shingles read as shingles; the building is a blank box. Window: quiet until the 14 line items open, then 2 of 14 are in view (04-model). Word: "Order factor".

dressw (demos/captured/dress, folders one-each, priced, bare)
Roofer:
- The gutters do not meet at the corner: two open box ends with a gap (one-each/04-model, 03-model).
- Standing seam roof with no hip or ridge caps (one-each/01-, 04-model); the blue duct through the roof again (priced/03-model).
Mason:
- The brick has no lintel, soldier course or sill at the door or window, and no return at the corner: it stops flat against the stucco (one-each/01-, 04-model). The stone repeats in blocks with straight vertical joints (one-each/02-model).
Builder:
- The wall's panel shows its finish only as "Where it came from: Brick veneer"; there is no Finish row (one-each/03-model).
Homeowner:
- The tool dock covers the foot of the house, and in one picture the door's too (one-each/03-, 04-model, priced/02-model).
The sample house reads as a house as it will be built apart from the caps, the downspouts and a step at the door. The "one-each" building is a sample board, not a house. Window: quiet, has room. Word: "needs both" in the price's place (one-each/01-sheet).

6. HOW IT WAS READ
- Every model picture of the 14 that passed was opened. Sheet pictures were read on tiled pages; those identical to one already read were not opened twice.
- The window runs were one at a time with no build beside them. The report ends here; I am stopping.
```
