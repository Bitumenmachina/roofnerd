# The window read on 9293dad7 by nine runners, from named seats (2026-12-27)

Nine cloud runners on Sonnet, each on its own clean copy of the branch
at 9293dad7, each following the README to install and build, then
running its group of the 74 window demonstrations through
`tools/window-run.sh` and reading the pictures from the seats call 286
names. Their brief is `record/handoff/cloud-runner-window.md`. What is
below is what each sent, as sent (the last reports; a group's earlier
messages said the same in less); the lead's ruling is call 515 in
`record/DECISIONS.md`. Runners find; they do not decide.

**The README, nine times:** every runner built from it as written, in
10 to 17 minutes on four cores. Three stumbles: the clone line names
the other branch; `itemsw` needs IfcOpenShell, which the README gives
to one tool; `xdotool` is named only under "The checks".

**Results, 74 demonstrations:** 64 pass (`trimw` and `roomlinew` on
their second run, `itemsw` once IfcOpenShell was in). Ten fail twice:

| Demonstration | What was red | What it was |
| --- | --- | --- |
| `benchw` | the fascia with Trim off reads 8.44, over 9 wanted | the eave moved with call 511 and the patch read did not (mended, call 515) |
| `cabinetsw` | Bath and Utility lost their names at larger lettering | the program's: a room's tag gained a line (mended, call 515) |
| `cardw` | the dock moves a dot; the Door card is two rows | the program's (contract 498S, joined after this run: call 514) |
| `fixes209w` | stopped at the takeoff's heading | two expectations left behind by calls 510 and 511 (mended, call 515) |
| `lightw` | cold water and refrigerant, 0 dots in their colors | two colors moved by contract 495K (mended, call 515) |
| `navw` | the dive ends 1.01 ft from the receptacle, about 0.8 wanted | not traced when this was filed (call 515) |
| `partitionw` | 8d, wall 5's gypsum board | the command line's "sheets" (mended, call 515) |
| `screensw` | the door's hand, three lines | a door's panel says its hands on two rows (mended, call 515) |
| `shapebenchw` | "2 things set down from them" | the command line's "placed" (mended, call 515) |
| `vocab1w` | the menu's rows | the menu has Builder (mended, call 515) |

All nine groups' last reports are below.

### Group 1

27a group 1: pictures of bringw, buildw, builtw read. Worst so far (full list in the final report): builtw/04-model.png the hip cap runs past the eave corner and hangs over the fascia; buildw/01-model.png the wall size label 30' 0" is printed over the drawing's own title; builtw/09-model.png the door panel says "Hardware hand LH" and "Yard hand left hand" together. cabinetsw, cardw, carryw still running.

### Group 1

27a group 1 FINAL: 9 of 9 run on 9293dad7: 6 PASS, 3 FAIL (benchw, cabinetsw, cardw), each failure the same on both runs. Nothing committed, pushed or mended.

README, followed on this checkout
- Step 1 (apt): exit 0.
- Step 2 (rustup): exit 0. On a machine that already has rustup it also updates the default stable toolchain; the repo's 1.97.1 auto-installs at first cargo.
- Step 3 git clone: NOT run (used the checkout here, branch claude/hopeful-cannon-kng8eo; the README names claude/nifty-tesla-qmn44n, not checked). cargo build (via tools/quiet.sh): 10m45s on 4 cores, exit 0 (README says about 15).
- Try it: sixteen (first cargo run 130s), estimate, vif, clashes all exit 0; bare `cargo run -p buildos` exit 1 as README says. `xvfb-run -a cargo run -p buildos-app`, with and without house.json: both windows created, no panic, stopped by my timeout.
- The checks: apt line, fetch-plans, pip ifcopenshell all exit 0.
- Not run: cargo test --workspace, tools/check.sh, demos/d1.sh, pricew, ifc-check.py, tools/installs.sh.
No step failed.

RESULTS (run 1 / run 2)
allowancew2 PASS (10 min)
benchw FAIL / FAIL (17, 18 min)
boxesw PASS (3 min)
bringw PASS (4 min)
buildw PASS (7 min)
builtw PASS (10 min)
cabinetsw FAIL / FAIL (10, 10 min)
cardw FAIL / FAIL (14, 14 min)
carryw PASS (3 min)

FAILURES
benchw: "FAIL fascia: mean difference 8.44 of 255 over 46 by 18 dots (over 9 wanted)" (run 2: 8.47), at "and beside the house with its Trim switch off (08): seen". The five other places passed; the steps after it (6 Undo, 7 heater, 8 saved job) did not run. Last picture benchw/08-model.png (Trim off): casings and corner boards gone, a white fascia band still along the eaves; cropped against 01 it looks almost the same. My reading, not proven: either Trim no longer hides the fascia or something else white sits there.
cabinetsw: "FAIL: a room has lost its name: ['Bath', 'Utility']", at map-house (sample house, 1366x768, lettering two steps up). Last picture cabinetsw/larger-house/01-model.png: Kitchen, Office, Living room named, Bath and Utility not; the three labels cover much of the house and each other's walls. Later steps (what was said, saved job) did not run.
cardw: 71 lines, 2 red:
"LINE t-Door-K5 FAIL: the dock's left, top and height as before the tool was taken: before 21.0,592.0 465.0x83.0; in hand 21.0,593.0 465.0x83.0" (1 dot down)
"LINE w-Door-K7 FAIL: ... now 16.0,794.0 811.0x78.0; before 16.0,816.0 980.0x56.0; after its last lettering 15.0"
Last picture card/w/03-model.png (Fixture card in hand, one row, fine). The Door card, card/w/02-model.png, is narrower and two lines tall: the hint has wrapped under "Priced as".

FINDINGS, passed scripts (worst first under each seat)

allowancew2. Window: plan quiet with room; the estimate window is dense with long sentences.
Estimator: (1) 09-model: the Den panel's "Work" section is open with nothing in it, no value, no Existing/Demolish/New. (2) 04-model: "Can't carry lines: wall 1's lines cannot carry it yet, as a line would be in no total: \"Hang\" has no price." Hard to read; "carry lines" is not plain. (3) 05/07-sheet and 03-model: allowance explanations run 3 to 4 lines ("...its lines are in no total until they carry it"). (4) 01-sheet, 10-sheet: ($1,170.00), ($1,080.00) in parentheses read as credits. (5) 01-sheet: header "139 values known" ("values" is not a builder's word).
Homeowner: (1) 06-model, 07-model: the outside walls turn dark grey once one wall is set to demolish; nothing on screen says why with Legend shut. (2) 06-model: "1 VIF" is unexplained.
Builder: (1) 04-model: the message covers the selected wall's size label.

boxesw. Window: quiet until the cabinet tool is in hand, then two panels of small text.
Finish carpenter: (1) 02-model: the box list is one unbroken run of codes in small type. (2) 02-model: size "14' 6\"" and the two "10' 6\"" sit far from the walls with no dimension or witness lines, so read as unattached.
Homeowner: (1) 01-model: room label says "13 ft 6 in", wall label says 14' 6": two styles on one plan.

bringw. Window: quiet, lots of room.
Estimator: (1) 06-sheet: "Great room 101: 6 figures are not worked out / its outline counts on South wall, East wall..." does not say what is wrong or what to do. (2) 06-sheet: "Great room 101, a point inside it: E 15' 0\", N 10' 0\"" means nothing to a builder. (3) 06-sheet: the source line "made-up-house.ifc, brought in on screen: made-up-house.ifc..." repeats on many rows, cut off. (4) 04-model: "5 prices read, 3 set: 2 not used" does not say which without More. (5) 06-sheet: software words "the model has no level above this one", "type: 6 in wall".
Plumber / HVAC: (1) 03-model to 06-model: pipe, duct and beam hang over a roofless room, unlabelled; which is which cannot be told with Legend shut.

buildw. Window: quiet, room.
Architect / builder: (1) 01-model to 05-model: the wall size label 30' 0" is printed over the drawing's own title line, hiding part of it.
Framer: (1) 01-model to 05-model: the partition size 19' 6" stands off in the west room, not clearly the partition's.
Electrician: (1) 06-sheet: "Receptacles of West room: 6 EA ... its outline counts on wall 1, wall 3, wall 4..." does not say why 6.
Homeowner / roofer: (1) 06-model (3D): roof edges in orange, purple and green with no key on screen.

builtw. Window: quiet, room.
Roofer: (1) 04-model: the hip cap runs past the eave corner and hangs over the fascia as a blunt block. (2) 05-model to 07-model: the gable roof is a flat grey sheet with coloured edges, no key on screen (01-04 show seams).
Finish carpenter: (1) 09-model, 11-model: the door panel gives "Hardware hand LH" and "Yard hand left hand" together; a reader cannot tell which to order by. (2) same: "Where it came from: A frame and a plain leaf" is not a source.
Homeowner / builder: (1) 13-model (and 12-model's big red ?): "hand not said", "not said", "its hinge is not said, and its swing is not said" reads as machine wording.
Mason: (1) 01-model: the dark brick units fall in a regular repeating grid and read as a pattern, not a blend.
Estimator: (1) 13-sheet: "no line item with a cost type is priced" is hard to follow.

carryw. Window: quiet, room.
Plumber: (1) 01-model to 05-model: the water closet is a plain block and drum, hard to take for a chosen fixture. (2) 05-sheet: "position: E 7' 0\", N 0' 10 1/2\" ... set by eye" cannot be used to set a fixture (no wall it is measured from).
Builder: (1) 04-model: "Moved Harbor Vanity 36 1' 11 15/16\" east, 0' 1 13/16\" north" (sixteenths are noise here).
The clash itself (02-model, 03-model) is clear: red, with 1 11/16 in said.

Software words seen: "model" (bringw 06-sheet; "On the model" heading in Layers, cabinetsw 09-model), "values" (estimate header, all), "type" (bringw 06-sheet).

Scope of reading: allowancew2 all 11 model pictures and sheets 01-11; boxesw all 6; bringw all 6 model, sheets 03 and 06; buildw all 6 model, sheets 02 and 06; builtw all 13 model, sheet 13; carryw all 5 model, sheet 05. Other sheet pictures were not opened.

### Group 2

27a group 2: clashw PASS (run 1), d2 PASS (run 1), d4w PASS (run 1) at 9293dad7. d5w, doorpickw, draww now running; picture findings come in the full report.

### Group 2

27a group 2: dressw, facew, fieldw PASS (run 1). All 9 pass at 9293dad7; full report follows after their pictures are read. One to look at now (draww, draw/04-model + 04-sheet): a wall typed 24 ft on an open chain reads 23' 9" on the plan and "outside face 23.75 LF" in Takeoff (the middle wall 15' 6", its inside face); once the loop closes the same walls read 24' 6" / 16' 6".

### Group 2

27a group 2: FINAL REPORT, part 1 of 1. Commit 9293dad7 (claude/hopeful-cannon-kng8eo). Working tree unchanged; nothing committed or pushed.

README
- Step 1 (apt): worked as written.
- Step 2 (rustup): not run; Rust was already on the machine (cargo 1.97.1).
- Step 3: `git clone` not run (checkout already there). Its branch is claude/nifty-tesla-qmn44n; I did not check that it matches this commit.
- `cargo build`: exit 0, 757 s wall (cargo said 12m37s), 4 cores; target/ 8.7 GB after it.
- sixteen, estimate, vif, clashes ran; bare `buildos` ended exit 1 as said; the app opened under xvfb-run and ran until my timeout.
- "The checks" apt list installed. fetch-plans.sh, pip ifcopenshell, check.sh, cargo test: not run.
- No stumbles.

RESULTS (all on run 1): clashw PASS, d2 PASS, d4w PASS, d5w PASS, doorpickw PASS, draww PASS, dressw PASS, facew PASS, fieldw PASS. No failures.

PICTURES: model pictures and distinct sheet pictures read; pictures a pixel comparison found nearly the same as one already read (mostly repeated sheets) were skipped. Folders are under demos/captured/: clash, d2, d4 (d4w), d5 (d5w), doorpickw, draw (draww), dress, facew, field (fieldw).

LOOK FIRST (across scripts)
A. draw/04-model + 04-sheet: wall typed 24 ft, message "24' 0\" long", but on the open chain the plan reads 23' 9" and Takeoff "outside face 23.75 LF"; wall 2 reads 15' 6" (its inside face); total 63.00 LF. Once the loop closes: 24' 6" / 16' 6". An open chain is read at the wrong face.
B. d2, d4, d5 01-model: "Next: Add level · 1 of 9" (or 2 of 9) on a house that already has walls and a roof.
C. "Where it came from" shows "Bare", "A frame", "Brick veneer", "Standing seam" as its value (d2/02, draw/10, draw/12, dress/one-each/03-model): none of these says where anything came from.

FINDINGS (worst first, max five a script)

clashw
- HVAC / plumber: supply duct and cold water pipe are both blue in 3D; the pipe is a hairline, hard to tell from a duct line (clash/07-model).
- Plumber: the pipe's panel gives length, size, system but no height, though the clash is about height (clash/06-model).
- HVAC: the clash card sits on the air handler and over the clash mark (clash/05, 07-model).
- Builder: Open items reads like program records: "connection 1: Supply Air (duct): E 0' 0\", N 0' 0\", H 2' 0\"", "6 in round elbow, what it is: 6 in round elbow"; toast "Added 6 in round elbow, a bend" (clash/07-sheet, 03-model).
- Estimator: "Not tested / all shapes tested" heads a list of things not tested (clash/01-sheet).
Window: quiet, has room. Software words: "connection 1", "entered on screen".

d2
- Homeowner / builder: wrong next step, "Add level · 1 of 9" (d2/01-model).
- Estimator: plane 1 copper panels quantity box says "Unknown" while the model panel shows Quantity 283.9250 SF for the same line (waste not entered, unexplained) (d2/08-sheet vs 07/08-model).
- Roofer: on switching to Plan the thing panel stays scrolled, so which plane, surface and pitch are off the panel (d2/08-model).
- Homeowner: recap repeats "the line has no cost type, so it is in no row of the recap"; "0 of 16 with work" though copper lines exist (d2/01-sheet).
- Roofer: key tips "Key =", "Key ]", "Key P" stay over the panel after the click (d2/03, 04, 06-model).
Window: model quiet; sheet and the opened line-item panel busy. Software words: none beyond the above.

d4w
- Roofer: a selected plane on the far side (east, north) draws its outline and dimensions through the roof over the near planes; 22' 6" reads as the south plane's (d4/03, 05, 06-model).
- Homeowner: "East's allowance of $7,043.61 stands: 1 line still to price ... its lines are in no total until they carry it" with a "Carry lines" button: cannot be understood cold (d4/03-model).
- Builder: shed and headwall are priced on Budget but cannot be found on the model from the opening view (d4/01-model vs 02-sheet).
- Estimator: toast "North: allowance set to $28.00" lacks /SF, and the panel shows $11,739.36 (d4/06-model).
- Estimator: "which cost code scheme this job is to follow is not settled" in Open items (d4/02-sheet).
Window: model quiet; sheet busy with repeated sentences. Software words: "scheme".

d5w
- Estimator: Quotes "Total" shows Tinners Yard $6,714.91, cheapest at a glance, though it holds 2 of 4 lines (d5/04-sheet).
- Estimator: with labor off, "Off ($1,207.48)" is clipped on its left and reads "ff (...)" (d5/11-sheet).
- Sheet metal: headwall selected, nothing on the model is highlighted (d5/08-model).
- Roofer: "To order 461.1890 LB = with waste × factor": factor not named or shown; four decimals (d5/07-model).
- Builder: the line-item panel is a long wall of figures and formulas, most of it below the fold (d5/07 to 10-model).
Window: model quiet until a panel is open, then busy. "Next: Add level · 2 of 9" also here. Software words: none new.

doorpickw
- Finish carpenter: the door put in interior partition wall 5 is priced "Entry door" (doorpickw/03-model).
- Builder / homeowner: the north exterior door swings out (doorpickw/05-model).
- Finish carpenter: no door size or mark on the plan (doorpickw/05-model).
- Estimator: "Joint compound, order factor: 0.002088889 pail/SF" (doorpickw/01-sheet).
Window: quiet, has room. Software words: none.

draww
- Framer / estimator: item A above (draw/04-model, 04-sheet).
- Estimator: a loose 5 ft wall off the house is counted "outside face" and added to the outside total, 98 to 103 LF (draw/10-model, 10-sheet).
- Finish carpenter: a window's panel says only "Opening 12.00 SF": no width, height or sill (draw/12-model).
- Plumber / builder: lavatory stands through the exterior wall and the plan shows no mark on it (draw/07-model; a Clashes count of 1 shows on the sheet, I did not check which pair).
- Electrician: "\"Steam\" is not a system a conduit goes on" with no list of those that are (draw/14-model).
Also: "hinge: left from outside (the wall's first end)", "swing: out (right of the wall's line)" (draw/05-sheet); the front door swings out (draw/05-model). Window: quiet, has room. Software words: "entered on screen".

dressw
- Roofer: hip flashing is a wide flat dark band, off the hip line and running past the eave corner (dress/close/04-model, close/01-model).
- Homeowner / roofer: two unexplained small squares (blue, grey) show on top of the standing seam roof in the top view (dress/priced/03-model).
- Estimator / homeowner: brick veneer wall of 184.50 SF shows "Cost $24.00, All in $0.13 /SF" (sample price, but it reads as wrong) (dress/one-each/03-model).
- Homeowner: "Where it came from: Brick veneer" (item C) (dress/one-each/03-model).
Window: quiet, has room; the dressed whole house reads well. Software words: none.

facew
- Estimator: toast "Added wall 4, 25' 6\" long" while plan and Takeoff say 26' 0"; same for wall 5 (facew/03-model, 03-sheet).
- Estimator: Open items says "traced by its face over the plan plan" (doubled word) (facew/03-sheet, 04-sheet).
- Builder: "West: 6 figures are not worked out / its outline counts on wall 1, wall 3, wall 4..." cannot be understood (facew/05-sheet).
- Framer: room sizes are written "15 ft × 25 ft", "23 ft 6 in × 25 ft" while every dimension beside them is 26' 0" (facew/05-model).
Window: quiet, has room. Software words: none.

fieldw
- HVAC / plumber: duct panel lists two identical lines "Clash, VIF: 12 × 8 duct and 2 in pipe"; cannot tell pipe 1 from pipe 2; same on the two plan cards (field/05-model, 01-model).
- Homeowner / builder: "5 VIF, the whole price" beside "Price so far $615.86" does not say what it means; the list says $518.40 cost impact and "with ground" in the dollar column (field/01-model, 01-sheet).
- HVAC: "Size 12 × 8" with no unit, "System none" (field/05-model).
- Builder: the measured-value toast covers the bottom 24' 6" dimension (field/04, 06-model).
Window: quiet, has room; the Where-it-came-from panel is dense when open. Software words: none.

Not exercised or not seen in these pictures: the Legend open; the sample house's 212 LF.

### Group 3

27a group 3: last three PASS (itemlibw, itemneww, drawnw, run 1). All nine run on 9293dad7: 8 PASS, 1 FAIL (fixes209w, sent above). Reading the last pictures; full report follows.

### Group 3

27a group 3 FINAL REPORT: 8 PASS, 1 FAIL (fixes209w), on 9293dad7 (claude/hopeful-cannon-kng8eo). Tree left clean; nothing committed or pushed.

README
- apt line, rustup line, cargo build, Try-it verbs and buildos-app under xvfb-run all worked (app stopped by me at 150 s). Build 11 min 48 s on 4 cores (README says ~15).
- git clone step NOT run (used the provided checkout). The README's clone line names claude/nifty-tesla-qmn44n.
- Rust was already installed, so the rustup line updated 'stable'; 1.97.1 auto-installed at first build.
- "The checks" apt line and tools/fetch-plans.sh worked. xdotool (needed by window-run) is only in that section. cargo test and check.sh NOT run.

RESULTS
firstw PASS | fixes209w FAIL | foundw PASS | gablew PASS | glassw PASS | house PASS | itemlibw PASS | itemneww PASS | drawnw PASS (every PASS on run 1)

FAILURE: fixes209w, both runs. No "FAIL:" line is printed. set -euo pipefail ends it at demos/fixes209w.sh ~l.186: grep -F -A3 "Set down on this level" "$T/a-takeoff.txt", just after "(the model's own, takeoff, says:)". takeoff now prints "Placed on this level:" (crates/cli/src/money.rs:140). Parts b and c therefore never ran. Last pictures a/03: sheet "2 furnishings placed, not priced.", 7 open items; model shows the vanity alone.

FINDINGS (worst first under each script; only seats with something to say)

firstw (window: quiet, the model has room; in plan the lower-left stacks up to 3 cards over the drawing)
- Estimator: room label reads "40 ft 3 in × 22 ft 11 in" while the walls beside it read 41' 3" and 23' 11": two ways of writing feet on one drawing, and nothing says one is inside. first/04-model
- Estimator: open items show order factors like "0.002088889 pail/SF", "0.00148 roll/SF". first/03-sheet
- Finish carpenter: the door is drawn swinging out of the house. first/04-model
- Homeowner: the room label sits over the middle of the plan and hides its text. first/04-model
- Builder: card "The walls just laid by Face / Other side" does not say what Face is. first/03-model

foundw (quiet until a thing's panel is open; then a tall dense column at right)
- Builder: with 4 walls and 4 footings drawn the step card reads "Next: Draw the walls · 2 of 9" and its button says "Add level". foundw/01..08-model
- Concrete: one wall reads 40.67 LF / 162.67 SF outside face, while its lines are worked on centerline (forms 320.00 SF); "(face area is on its centerline)" under the line reads as a contradiction. foundw/07-model
- Concrete: Takeoff says only "4 footings, 136.00 LF, 7.00 CY"; no width or depth. foundw/01-sheet
- Concrete: under Layers the foundation walls and footings are "Architectural 8". foundw/03-model
- Estimator: "7 CY, 6.3086 worked out". foundw/07-sheet

gablew (quiet at first; busy with line items open)
- Roofer/estimator: fractional bundles and prices: "4.9374 bundle", "$33.3333/bundle", "2.4597 sheet". gablew/02-sheet, 03-model
- Homeowner: the panel row "Where it came from" shows "Lap siding" (a finish, not a source). gablew/01-model
- Roofer: "rises from edge 2 of Main roof" / "Made a gable on edge 2": nothing on screen says which edge is 2, and from the view after, no gable end can be seen. gablew/03-model, 04-model
- Roofer: dimension chips 12' 0", 12' 0", 16' 0" on the selected plane do not say what they measure. gablew/03-model
- Builder: "6 VIF, the whole price" is not readable as a sentence. gablew/01-model
(cards: none else)

glassw (quiet, roomy)
- Finish carpenter: "Hand — hand not said / its hinge is not said, and its swing is not said" reads as a machine's. glass/08-model
- Finish carpenter/homeowner: "Where it came from: A frame and a plain leaf" (not a source). glass/08-model
- Finish carpenter: the window is a flat pane in a casing; no sash or lites. glass/06-model, 07-model

house (first screen quiet; with Layers and a system open, cramped at right)
- Concrete/estimator: the sample house floor is 1,120.00 SF (40' × 28', wall centers) though its outside walls are 40' 6" × 28' 6" (= 1,154.25 SF). Patrick's ruling: a slab is to the outside of the wall. house/05-sheet, 07-model (takeoff.txt agrees)
- HVAC/plumber: the Layers panel covers the picked system's panel, so its Runs and Pieces figures are hidden. house/03-model, 04-model
- Plumber/homeowner: in plan, room labels sit on the fixtures and pipes (Utility over the water heater, Bath over the tub); five red "?" circles say nothing by themselves. house/06-model
- Plumber: "not said  bend  2 EA" as a fitting; "1 joined length: each is runs joined end to end"; pipe is "1/2 in round" with no material. house/05-model, 04-sheet
- HVAC/homeowner: on foot, a round duct hangs in the room below the ceiling. house/08-model

itemlibw (first screen quiet; with the list and item panel both open, busy)
- Finish carpenter/estimator: the item's own panel shows no width, depth or height; the size is only in the list. itemlib/03-model
- Homeowner: cabinets are listed as "B36, BLB36, DB18, F3, LS36 / furnishing". itemlib/03-model
- Builder: "bench items.csv written to job." cannot be understood. itemlib/05-model
- Estimator: "Not priced: what is set down from it is in no line and no total until it is priced as an assembly." is long for a panel. itemlib/03-model

itemneww (quiet)
- Estimator: after the rename, Open items lists "Wall oven, single, size: 27 × 24 × 29 in" twice, one still quoting the old name. itemnew/04-sheet
- Builder: "Can't delete the item: one is set down from Wall oven, 27 in: take it out of the job first" is hard to read. itemnew/03-model
- Builder: sheet foot says "More in Activity log." (software words). itemnew/01-sheet

drawnw (quiet, roomy)
- Plumber/homeowner: on foot the water closet's tank floats above the bowl as a loose box. drawnw/house/07-model
- Estimator: "2 line items have no division" (garage) and "7 line items have no division" (house): the shingle and membrane lines are in no division, and every division reads "None". drawnw/garage/01-sheet, house/01-sheet
- Roofer: no hip or ridge cap and no drip edge drawn; the courses just meet. drawnw/house/04-model, 05-model
- Finish carpenter: a stray black dot stands outside the wall beside the door in plan, and the window's sill sits offset from the wall. drawnw/house/06-model

Words on screen that read as software's: "Activity log", "bench items.csv written to job", "joined length", layer "Architectural" (a discipline, not a builder's part), "Pin" on Layers.

Not run: any script outside these nine; cargo test; check.sh.

### Group 4

27a group 4: final report. 7 PASS, 2 FAIL (lightw, navw) on 9293dad7. Nothing pushed, committed or changed; git status clean.

SETUP (Ubuntu 24.04, 4 cores). README apt, rustup, cargo build (12m48s) and cargo run -p buildos-app (on xvfb) all worked. Used the given checkout, did not clone.
Stumbles: (1) "pip install ifcopenshell" is given as needed only for tools/ifc-check.py, but demos/itemsw.sh needs it too and fails without it. (2) The clone line names claude/nifty-tesla-qmn44n; this checkout was hopeful-cannon.
Not run: tools/check.sh, cargo test, demos/d1.sh, README's pricew example.

RESULTS
itemsw PASS (run 1, second call). First call failed both runs only because I had skipped the pip line.
jobcountsw PASS (1)
layoutsw PASS (1)
lettersw PASS (1)
lightw FAIL (both)
moneyw PASS (1)
movew PASS (1)
navw FAIL (both)
legendw PASS (1)

FAILURES
lightw: "on the plan, cold water in its color: 0 dots FAIL: wanted 85 or more" and "on the plan, refrigerant in its color: 0 dots FAIL: wanted 85 or more" (the other run read cold water 1). Wire OK. Last picture light/04-model.png draws cold water at RGB 40,194,204 (check wants 6,182,212) and refrigerant at 238,153,201 (wants 219,39,119), both visibly there, paler. Either the check is behind a colour change or the plan now washes them out; I did not settle which.
navw: "FAIL  2  the eye at the end, ft from what it looks at: 1.014  (want about 0.8 (call 487, point 3; it was 0.667))"; run 2 1.021. Run 1 also failed session a: 1.614 (want about 1.1), which read 1.153 ok on run 2, so the end of the dive moves between runs. b misses its ±0.2 by about 0.02. The receptacle fills 480 of a 480 limit. Last picture navw/b/02-model.png: the kitchen receptacle close up, named and sized, a wire pipe drawn through its face, nothing around it to say which wall.

FINDINGS (worst first; paths under demos/captured/)

jobcountsw. Window quiet; cramped with Tool chest and item panel both open. Words: bench, block(s), starter shape.
- Estimator: Tool chest headings "11 Equipment", "12 Furnishings" read as counts (jobcounts 02-model.png). "Not in the job: 191 assumed, 177 unknown" says nothing of what is counted (02-model.png).
- Builder: the "1 piece of equipment" the job names is not seen in the view (01-model.png).
- Estimator: message cut at the right; Shape rows "enamel, box" cannot be told apart (03-model.png).
- Homeowner: "4 VIF", "2 drawn, no line" not understandable (01-model.png).

layoutsw. Model window quiet; sheet fuller. Software strings: "(addition-12)", "(addition-12-ft)".
- Builder: new and existing walls look the same, plain white (01-model.png).
- Estimator: two alternates both titled "Addition 12 ft", told apart only by file slugs (07-sheet.png, 09-sheet.png).
- Estimator: compare table says "needs markup" where the model window says "needs overhead and profit" (04-sheet.png).
- Builder: open items cut mid-sentence, bottom list clipped with no "more below" (01-sheet.png, 04-sheet.png).
- Homeowner: areas to thousandths, "368.125 SF"; "5 VIF, the whole price" unclear.

itemsw. Quiet, roomy. Words: IFC, Database, .glb, .bcfzip.
- HVAC/builder: the crossing ducts that are the clash sit cut off at the top edge of the window (items/two/01-model.png to 03).
- Homeowner: a plain tan square, nothing says it is a slab (items/01-model.png).
- Estimator: "Price it" on the thing, "Priced as" elsewhere (items/02-model.png).

lettersw. 3D quiet; plan cramped at small sizes.
- Builder: room labels cover walls, ducts and fixtures in kitchen, utility, office (letters/a/01-model.png, a/02).
- Builder: the top overall dimension 40' 8" is hidden behind the "Next:" pill (letters/b/01-model.png).
- Estimator: "No items yet. Import the Sample catalog..." on a whole sample house (letters/b/03-model.png).
- Estimator: Recap clipped at Job cost, Price out of view; job name truncated (letters/b/02-sheet.png).

moneyw. Quiet until the wall's panel is open, then a long crowded column.
- Estimator: the line card says "quantity ÷ factor" (the field is Production rate), "order × unit cost", "net area (net area is on its centerline)" (money/04-model.png).
- Estimator: material quantity to four places, "143.1084 SF" (05-sheet.png).
- Builder: one thing written two ways in one message, "9' 2\", measured (it was 9 ft" (02-model.png).
- Homeowner: two amber dots per VIF row and "with Main roof" / "no dollars" unexplained (01-sheet.png).

movew. Quiet, plenty of room.
- Builder: Move shows only a line and a square handle, no outline of where the wall will land (03-model.png, 06-model.png).
- Estimator: after a 4 ft move VIF goes 2 to 9 and $5,136 to $7,864 with nothing on screen saying why (04-model.png).
- Homeowner: model says "needs overhead and profit", sheet says "needs both" (01-model.png, 01-sheet.png).

legendw. Quiet; the service core of the whole-house plan is crowded. 
- Estimator: the takeoff lists wall 5, the wall to demolish, with no demolish mark and counts it in "Walls, total" 98.00 LF / 882 SF; no new or existing column either (legend/d/01-sheet.png).
- Builder: in 3D the legend's New and Existing swatches are the same empty box, and so are the walls (legend/d/03-model.png).
- Electrician/plumber: with Known/Assumed colouring on, power and water lines turn tan and leave the legend's systems, so they cannot be told apart (legend/h/04-model.png).
- Plumber/HVAC: room labels sit over the utility and bath equipment and pipes (legend/h/02-model.png, h/06-model.png).
- Roofer: only the 24' eaves are dimensioned, not the two short sides, where the plane labels sit (legend/r/02-model.png).

### Group 5

27a group 5 — last three: roadw PASS (run 1), roofw PASS (run 1), onewallw PASS (run 1). All nine passed on the first run at 9293dad7. Reading the last pictures; full report follows.

### Group 5

27a group 5 — FINAL REPORT: 9 of 9 window demonstrations PASS on run 1; findings from the pictures below.

COMMIT 9293dad7 (tree clean after the runs; nothing pushed or committed).

README
- Step 1 (apt) and step 2 (rustup) ran as written, exit 0. First `cargo build`: 783 s (13 min, 4 cores).
- `buildos sixteen`, `estimate`, `vif`, `clashes` exit 0; bare `buildos` ends exit 1 as README says; `buildos-app` under xvfb-run stayed open until a 120 s timeout stopped it.
- "The checks" apt line and tools/fetch-plans.sh ran, exit 0.
- No stumble seen in what was run. Departures: the clone line was NOT run (clean checkout already here; no outside request naming the repository); cargo went through tools/quiet.sh.
- NOT run: cargo test --workspace, tools/check.sh, demos/d1.sh, pip install ifcopenshell.
- One refusal: an `rm` of my own scratch picture tiles was denied by the built-in safety check. I did not retry it and did not remove anything.

RESULTS
pagew PASS | planw PASS | pricedw PASS | quantityw PASS | quietw PASS | renow PASS | roadw PASS | roofw PASS | onewallw PASS
No failures, so no failure particulars.

HOW THE PICTURES WERE READ: pagew, planw and part of pricedw at full size. quantityw, quietw, renow, roadw, roofw, onewallw as tiled sheets at about 60% size, with a few opened full size. pricedw: about half its 22 pictures opened; a/02-model, a/03-model, a/05-model, a/06-model, a/07-model and sheet 07, 08, b/02-sheet were NOT read. Paths are under demos/captured/.

FINDINGS (worst first within each script)

== onewallw
BUILDER/ESTIMATOR:
1. Wall panel does not multiply: "Outside face 195.00 SF", Cost $804.00, "All in $4.22/SF". 804/195 = 4.12; 4.22 is 804/190.5, the centerline net (Face area 211.50 less the door). (onewallw/05-model.png)
2. "Outside face 195.00 SF" beside Length 24.00 and Height 9' (216): nothing says openings are taken off; below, Face area reads 211.50 "on its centerline". Three wall areas on one panel. (05-model)
FRAMER/ROOFER:
3. Roof panel states "Roof 6 in above the walls' top" while the row under it reads "Height above plate 0 in, none said, taken as 0 ft". Reads as a contradiction, not as a question to check. (01-model)
HOMEOWNER:
4. VIF list: nearly every row "no dollars", "wall 2 (wall)", rooms "Check where it is." (01-sheet)
5. Red "?" on the door in plan, unexplained on the face of the drawing. (04-model)
Quiet/busy: model keeps the window; the open roof/wall panel is a long column of figures. Software-like words: "VIF", "no dollars".

== renow
ESTIMATOR/MASON:
1. Brick veneer is priced at 216.00 SF, "net area is on its centerline", on a wall whose panel says Outside face 220.50 SF / 24.50 LF. Against call 513's outside-face rule. (renow/multi/14-model.png)
BUILDER:
2. Wall 5 set to demolish: no removal line or figure appears; recap unchanged, the wall is only one of the "4 walls" not priced. (renow/04-sheet.png, multi/05-sheet)
3. "Selected all 5 walls", yet the panel shows one wall's takeoff only (wall 1). (multi/09-model)
4. Walls of text in the panel: "Work (...) and Delete act on all that are selected. Every other button acts on this one only..." and the bearing-wall paragraph; against short words (call 297). (multi/02-model, multi/06-model)
ELECTRICIAN:
5. "Receptacles of Living: 7 EA — for the rooms NEC 210.52(A) covers (kitchen, family room, dining..." is cut off. (multi/12-sheet)
Quiet/busy: quiet, with room, until "Where it came from" opens, then a tall dense column. Software word: "button".

== planw
BUILDER/CONCRETE:
1. While tracing, three walls down, labels read 41' 0" and 23' 5" though the drawing says 41' 3" / 23' 11" and the toast says "Added wall 3, 41' 3" long"; on closing they become 41' 9" / 24' 5". Figures jump and match neither. (plan/06-model.png, 07-model)
2. Traced on the drawing's overall dimensions with Centerline, the takeoff says 41.75 LF / 24.42 LF, 6 in over the drawing (the script's intent, but a stranger would not trust it). Note: "Face" was the preset in 02-model, "Centerline" was picked. (07-model, 08-sheet)
ESTIMATOR:
3. Layers flyout covers the lower half of the Drawing panel, cutting its "Not read from it" note mid-sentence. (01-model)
4. "3 drawn, no line" and "6 VIF" are not readable to a first-timer. (06-model)
HOMEOWNER:
5. "usda-7213, page 4, corner on the plan: E 0' 0", N 0' 0" ... not yet lined up..." (cut off). (01-sheet)
Quiet/busy: quiet in 3D; on plan the dimension chips, wall tag and lower-left stack (message, readout, tool bar, dock: four layers) crowd the drawing. "Wall 3" tag covers a printed dimension in 06-model. Software-like: "snap to", "VIF".

== pricedw
ESTIMATOR:
1. Recap after pricing is a column of "Unknown" with "30.1218 worked out" (four decimals) and "Not in job cost: ... and 73 more"; a first-timer cannot find what to do first. (pricedw/a/04-sheet.png)
CONCRETE:
2. "Floor 1, edge: centerlines — by what its type is called, as laid": unreadable, and if that floor is a slab it goes against call 455 (outside of wall). (a/01-sheet)
HOMEOWNER/BUILDER:
3. Open items: "its outline counts on wall 1, wall 3, wall 4...", "6 figures are not worked out", "Door 1, hand: hand not said". (a/01-sheet)
4. Room tags write "17 ft 7 in × 19 ft 6 in" while dimensions beside them write 30' 6". One thing, two forms. (b/01 set: a/07-model, a/08-model)
ROOFER:
5. Roof edges drawn orange/green/purple with a bare black square on each plane tag; meaning is behind the shut Legend. (a/01-model)
Quiet/busy: quiet, with room. Words: "VIF", "figures".

== quantityw
ESTIMATOR:
1. Refused formula answers with a red paragraph listing about twenty internal figure names ("plan length, ... outside net length, inside net area, both faces net area ... is not a value entered on the line"). (quantityw/03-model.png)
2. Line note "net area is on its centerline" / "face area is on its centerline" beside a panel headed "Outside face 180.00 SF": reader cannot tell which face was priced. (01-model, 03-model)
MASON/FINISH CARPENTER: nothing beyond these.
Quiet/busy: quiet; the opened Line items panel is dense with small grey type.

== quietw
HOMEOWNER/ESTIMATOR:
1. Sheet header says "264 unknown" while the recap shows a price of $468,084.30 marked only Assumed; nothing on the recap says what is unknown or whether it is in the price. (quiet/l/01-sheet.png and the other sample-house sheets)
2. At text size 4 the first screen loses tools: Roof, then Floor/Room, and Walk / Whole job / compass leave the bars. (quiet/s/04-model, w/l/m 04)
3. On the large screen at the first text size the tools and words are tiny. (quiet/x/01-model)
FINISH CARPENTER/FRAMER:
4. A window's panel gives "Opening 25.00 SF" and cost, no width × height. (quiet/r/02-model)
BUILDER:
5. Job name cut to "Sample whole house (not a..." on every sheet; "93 VIF, $27,003.44 cost impact" and "Clear the VIF list" are not a homeowner's words. (all sheets; quiet/l/01-model)
Quiet/busy: quiet, plenty of room; model keeps most of the window. New job is very bare and clear.

== roadw
ESTIMATOR/FRAMER:
1. Orders shown in fractions: "18.00 piece", "0.86 roll", "24.22 sheet", "772.20 SF". A yard is not sent 0.86 roll. (road/02-sheet.png)
2. Price so far falls from $4,244.84 to $3,280.42 when wall 1 is made brick (brick unpriced); the message on the model says only "Saved." (road/08-model)
3. Price panel "Open items" list repeats rows of red circles on their own line above each text. (road/03-model)
FINISH CARPENTER/HOMEOWNER:
4. Window is a flat blue-grey rectangle and door has no casing on the siding house before brick. (road/01-model)
BUILDER:
5. "Getting started" step text for "Price it" is a paragraph. (road/07-model)
Quiet/busy: quiet in the model; the sheet's By item / Not priced tables are dense.

== roofw
ROOFER:
1. Rate typed as 2 hr/SQ (message says so) is shown on the sheet as "at 0.02 hr/SF"; a roofer cannot recognise their own figure. (roofw/05-model.png, 05-sheet)
2. Line panel: "418.2750 SF" with waste, "13.0711 sheet", "13.1187 bundle": nothing whole to order on the line. (03-model, 04-sheet)
3. Eave lines marked and listed, but "Nothing is priced on 9 things (4 eaves, 4 hips, 1 ridge)" after the shingle assembly: drip edge, hip and ridge cap are not offered by it. (02-sheet)
BUILDER:
4. "Next: Import a drawing and set its scale · 2 of 9" still leads while the roof is being priced. (01-model)
HOMEOWNER:
5. Walls under the roof are blank grey boxes with no openings. (eaves/03-model; the job has none drawn)
Quiet/busy: quiet; the plane panel is a long dense column once lines are on.

== pagew
BUILDER:
1. Page picker: the FLOOR PLAN page's thumbnail (page 4) is blank white; the sheet cannot be picked by eye. (pagew/02-model.png)
2. "no title read" on pages 1 and 2 reads as machine talk. (02-model)
HOMEOWNER:
3. "The drawing usda-7213, page 4: its page is read." says nothing a person can use. (03-model)
ESTIMATOR:
4. Empty job already claims "2 assumed", and Open items lists "Ground, elevation: 0 ft ... not yet checked against a drawing". (01-sheet)
5. "VIF list" and "More: Takeoff 0" as the only tabs on a first sheet. (01-sheet)
Quiet/busy: quiet, with room. Software-like: "Enter imports. Esc cancels." is fine; "VIF" is not a plain word.

SEEN ACROSS SCRIPTS: the outside-face rule is not carried to the priced quantity on centerline-drawn walls or to "All in $/SF" (onewallw 1, renow 1, quantityw 2): worth a check in the core. I read pictures only; I did not confirm in the code that these are one cause.

### Group 6

27a group 6, FINAL REPORT

COMMIT: 9293dad7.

README: followed from the top on the clean clone; nothing needed a workaround. Not run: git clone (already cloned); tools/check.sh and cargo test (not my task). rustup was already installed, the curl line ran over it cleanly. First build 9m43s on 4 cores (README says about 15), one future-incompat warning (proc-macro-error2), target/ 6.0 GB. App window opened under xvfb-run.

RESULTS (tools/window-run.sh)
roomlinew     PASS run 2 (FAIL run 1)
saidw         PASS run 1 (47 min)
scalew        PASS run 1
scanw         PASS run 1
screensw      FAIL runs 1 and 2
shapebenchw   FAIL runs 1 and 2
sheetsw       PASS run 1
shinglew      PASS run 1

FAILURES
roomlinew run 1: "the line lies over the pink of the wall that came down (red over blue by 20 at its sides): FAIL". The check is pink &gt; 20 and the printed figure is 20 on the failing run and on the passing one: it sits on its threshold. I sampled 03-model.png (run 2): the inside of the demolished wall's dashed outline is pure white; only the edges of the red dashes are pinkish. I saw no pink fill; the check appears to measure dash fringe. Run 1's pictures were overwritten by run 2.
screensw, both runs: "FAIL: the window's door has the hand the tool offers: LH, left hand; its hinge turned on its panel: RH, right hand; and then its swing: LH, left hand". The script (lines 322-324) looks for one line "LH (hardware), left hand (yard)"; crates/app/src/panels_500wa.rs:102-115 asserts no line says both any more. So I infer the script was left behind; I did not see what the window said at that step. Other checks in the log read ok. Last picture of part f (f/03-model.png): one wall with a door, "Saved.", nothing about hand on screen.
shapebenchw, both runs: "FAIL: it does not say: vanity with a panel: 3 blocks; 1 item drawn as it, 2 things set down from them". The command line printed "... 2 things placed from them" (crates/cli/src/show.rs:316). The window still says "set down from" (a/04-model.png message): one thing, two words. Last picture a/04: vanity on the bench, message "kept as a new shape ... 2 things set down from it follow."

PICTURE FINDINGS (passed scripts only; worst first within a script)

roomlinew. Quiet, has room. 
- Estimator (01/03/05-sheet): the WALL takeoff lists wall 2, marked to demolish, with no word saying so, and adds it into "Walls, total 122.00 LF / 1,098.00 SF".
- Builder, homeowner (01/03-model): the demolished wall is two thin red dashed lines, no fill, no word; the blue room line runs between them and reads as part of it.
- Estimator (01-sheet): "Living: 6 figures are not worked out" while Living shows 550.25 SF; reasons cut off with "...".
- Builder (01-06-model): two length styles at once (16' 6" on the drawing, 35 ft 6 in x 15 ft 6 in in room tags); a 16' 0" floats inside the room unlabelled; no overall 36' size.
- Homeowner (05/06-model): "Den" on the plan with no area and no Unknown mark.
Words: "8 drawn, no line" reads confusingly beside "room line".

saidw. Model window mostly quiet at 1600; busy and cramped with the cabinet tool in hand, and at 1024 and 720.
- Finish carpenter (w/08-model): bench lists "timber, box" and "worktop, box": British words (the rest of the program says Countertop), and "box" for a shape.
- Plumber (w/01-sheet): "Hard clashes" lists a fixture against its own connections (water closet and soil stack 0.30 in; water heater and its cold 0.38 in). Would not trust.
- Builder (s/02, f/02, t/02, w/04, n/04-model): cabinet tool stacks a red strip, a grey strip, a tool hint and the coordinate readout; at 720/1024 they cover most of the plan and its bottom dimension; offered on a job with no walls or boxes.
- Builder (n/09, n/12-model): drawing and imported model do not line up (two house outlines) and nothing says so.
- Everyone (w/08-model): the bench message strip is clipped; "More" reads "Mo".

scalew. Quiet, lots of room.
- Builder, first-timer (01/05-model): the visible message is "its page is read. It has 8 drawn lines to snap to."; "It has no scale yet" is hidden behind More. "its page is read" is program talk.
- Builder (05 vs 01-model): the same next step reads 2 of 9, earlier 1 of 9.
- Estimator (01/05-sheet): "VIF list 1/3" and open items with nothing drawn; "Ground, elevation: 0 ft, and 1 more for the same reason".

scanw. Quiet, lots of room.
- Builder (13-model): "If that is not the size of the house, choose the other measure at the head of the list": the visible message gives no size (first line is behind More) and the list is shut.
- Builder (10-15-model): earlier scans stay under the plan as faint, unnamed outlines on top of one another; cannot tell which is which or see how to hide one.
- Builder (12-model): "no point of it is at that height: nothing to draw" does not say what height or what to do, for a file that had imported before.
- Estimator (08-15-sheet): open items are mostly about the scans and a wall line as "E 4' 0", N 3' 9" to E 28' 0", N 3' 9""; reasons cut off at "(measured in meters...".
- Builder (08-12-model): the 24' 0" figure sits well inside the room, away from its wall. Readout "On a middle" (07-model) is not a builder's phrase.

sheetsw. Quiet with room at 1600. At 1366 with largest text, menus cover much of the house.
- Estimator (1366/*-sheet): the first screen of the estimate stops at Overhead; Profit and Price are off it.
- Homeowner (1600/01-model, 01-sheet): "Price $468,084.30" with no "so far" while the header counts 264 unknown.
- Estimator (*-sheet): "Labor None" and "Fabrication None" on a whole house; would not trust the recap.
- Concrete (*/11-model): the foundation plan is nested outlines with two overall sizes: no footing or wall sizes, nothing naming which is which.
- Builder (*/04-model): Tool chest says "No items yet" on the sample whole house.
Software words seen: "Database" (Import/Export menus), "Activity log".

shinglew. Quiet at first; the roof panel with line items open is a dense column of text.
- Roofer, estimator (04/05-model): quantities to four places ("1,408.7228 SF", "1,549.5951 SF", "48.4248 sheet").
- Estimator, homeowner (04/05-sheet): "Bought whole 1 material sold whole has a line with no price; 1 has a line with no quantity, not in this" cannot be understood.
- Roofer (04/05-model): sheathing waste reason is "cuts at the hips and valleys" on a roof whose Valley reads none.
- Builder (01-05-model): "Next: Import a drawing and set its scale · 2 of 9" on a job with walls and roof already drawn.

HOW READ / NOT DONE: roomlinew pictures are from run 2. The repetitive sets (scanw sheets, sheetsw, shinglew sheets 02-05) were read as downscaled contact sheets. Pictures of the two failed scripts were not reviewed beyond the last ones named. No helper agents, no permission refusals, nothing committed or pushed, no file of the repository edited.

### Group 7

27a group 7 (3 of 9): PASS thingsw (run 1, 16 min), PASS toolsw (run 1, 4 min), PASS tracew (run 1, 28 min). Picture findings come with the full report.

### Group 7

27a group 7 (9 of 9 run): PASS vocab4w, waysw, wholejobw (run 1). Totals: 8 PASS, 1 FAIL (vocab1w, both runs, the new "Builder" menu row). Now reading the last pictures; full report follows.

### Group 7

27a group 7 FULL REPORT (1 of 1)

COMMIT 9293dad791533bd2b6fc094c99a5e93560ca80eb (checkout of claude/hopeful-cannon-kng8eo). Nothing committed or pushed. No command refused for permission.

README
- apt and rustup steps ran (cargo 1.97.1 installed itself). The clone line names claude/nifty-tesla-qmn44n; it gave the same commit. I removed that clone and built in the existing checkout.
- First build 12m40s on 4 cores (README says about 15), exit 0, one future-incompatibility warning (proc-macro-error2).
- "Try it": sixteen, estimate, vif, clashes exit 0; bare verbs exits 1 as the README says; the windows ran under xvfb until my 100 s timeout, no panic.
- Stumble: xdotool was not installed and README.md does not name it (needed only for the window demonstrations; I installed it with apt).
- NOT run: cargo test --workspace, the gates, tools/check.sh, tools/fetch-plans.sh.

RESULTS
thingsw PASS (run 1)
toolsw PASS (run 1)
tracew PASS (run 1)
tradesw PASS (run 1)
turnw PASS (run 1)
vocab1w FAIL (run 1 and run 2)
vocab4w PASS (run 1)
waysw PASS (run 1)
wholejobw PASS (run 1)

FAILURE: vocab1w, same on both runs, 22 of 25 green ("lines: 25, red: v1, v1b, v10")
- v1: the menu's rows in order: Import, Export, Save, Save as, Activity log, Shortcuts, Getting started, Smaller text, Larger text: ['Import', 'Export', 'Save', 'Save as', 'Builder', 'Activity log', 'Shortcuts', 'Getting started', 'Smaller text', 'Larger text']
- v1b: nothing written in the menu but its rows, Save's key (Ctrl+S) and the size of the text: also written: ['Builder']; all: ['Import', 'Export', 'Save', 'Ctrl+S', 'Save as', 'Builder', 'Activity log', 'Shortcuts', 'Getting started', 'Text size: 1 of 4', 'Smaller', 'Larger']
- v10: at 720 by 520: every row of the menu whole inside the sheet, none cut: window 720 520; rows [the ten above, with 'Builder']; cut none; scrolled away none
- All three follow from the new "Builder" menu row (crates/app/src/clusters.rs:731): an expectation left behind. The checks are evaluated after the sessions; last picture vocab1/s/01-model shows the menu at 720x520 with every row whole, Builder among them.

PICTURE FINDINGS (worst first; paths under demos/captured/)

thingsw. Quiet with room, except the bench (09), which is busy.
- Plumber, thingsw/01-model, 06-model: a double-bowl sink set down with no height lies on the floor; nothing at the thing says so (only the sheet's Open items).
- Roofer, thingsw/roof/01..04-model: an unlabeled solid blue box sits on the standing-seam roof with no curb or flashing (footer: 1 duct drawn, no line); vent and exhaust flashings are flat plates across the seams, no boot.
- Electrician, thingsw/09-model: size marks (1/2 in, 2 3/4 in, 4 1/2 in) float on the floor away from the receptacle; blocks read "enamel, box" and "porcelain, box" ("box" reads as a junction box).
- Builder, thingsw/09-model: the bench panel is paragraphs.
- Homeowner, thingsw/roof/01-model: a blue vertical stripe shows through the lower right window.
Words: bench, starter shape, blocks (09-model).

toolsw. Quiet with room.
- Finish carpenter, tools/06-sheet, 02-model: "hinge: left from the push side (the wall's first end)", "swing: to the north (left of the wall's line)"; the card says "Hand" with Flip hinge / Flip swing and never says LH or RH.
- Homeowner, tools/02-model: the readout "Plan E 21' 8\" S 9' 0\" H 0' 0\"" cannot be read as anything.
- Estimator, tools/01-model: the 24' 0" figure stands well off the wall with no dimension or witness line.
- Homeowner, tools/04-model: "Nothing was placed: the door's sizes are still open." does not say which size or what to do.

tracew. Quiet with room on the plan.
- Estimator, tracew/04-sheet, again/01-sheet: Walls total 95.99 LF over rows 31.00+17.00+31.00+17.00 (96.00); upper 93.99 over 94.00; again/02-sheet and 03-sheet: the parts 95.99 + 16.00 stand under a total of 112.00; Hall perimeter 89.99.
- Framer, tracew/04-model, more/01-model: status "Added wall 4, 16' 5 15/16\" long" while the plan marks that side 16' 11 15/16" (length added by the face, not said).
- Builder/homeowner, tracew/08-model, again/03-model: room tags in decimal inches ("29 ft 5.98 in × 15 ft 6.05 in") while walls read in sixteenths.
- Homeowner, tracew/02-sheet onward: "(measured in meters)" and "198,325 points, measured in meters" in a feet job.
- Builder, tracew/07-model: thin blue lines across the plan with nothing saying what they are (they appear to be the scan's straight lines).

tradesw (pictures in layers/). Quiet until Layers opens; that sheet is about 30 rows and takes the right fifth.
- Electrician, layers/09-model: nine tags all "power, size not known" or "lighting, size not known"; no panel, receptacle, switch or light can be made out.
- Plumber, layers/07-model, 15-model: pipe runs hardly visible, tags cover them with no leader, three "1 in cold water"; in 15 the house is a thumbnail.
- Finish carpenter, layers/05-model, 13-model: interior doors white on white walls, nearly invisible; no room names inside.
- Estimator, layers/06-sheet: two identical left-out rows 'floor: "Floor joists, 2×10 at 16 in"', no saying which floor.
- Builder, layers/16-model: tag "11 clashes" beside Layers "Clashes 12" (the twelfth has its own card).
Words: "LOCATION (E, N, UP)", "piece 2 of 3" (17-sheet).

turnw. Quiet with room.
- Electrician, turnw/02-model: panelboard set into the wall, drawn red; the message is only "Set one down on Ground." and the card says nothing of the wall.
- Builder, turnw/01..04-model: walls carry no sizes on the plan (toolsw and tracew plans do).
- Estimator, turnw/03-sheet, 04-sheet: "turned: 90 deg / turned (turned by hand in the model)"; "position: E 23' 5 7/8\", N 8' 0\"".

vocab4w. Model window quiet with room; the estimate window is heavy with text.
- Estimator, vocab4/u/04-model, u/04-sheet (also u/02-model): the line under a quantity says "face area (face area is on its centerline)" beside a figure labeled Outside face, 180.00 SF.
- Builder/estimator, vocab4/u/06, u/07, u/09: "the line is made of the element's material, and the element does not say what it is made of" ("element" is a software word); also "quantity × factor", "order × unit cost".
- Estimator, vocab4/h/02-sheet: VIF rows carry two identical dots side by side, unexplained; rows named "door (door)", "front door (door)"; two "west door" told apart only by floor.
- Builder, vocab4/h/04-sheet: the foot of Clashes is long legal-like sentences ("has no shape to test", "as its hand is not held").
- Estimator, vocab4/u/04, u/09: the top reads "needs overhead and profit" beside "3 VIF, the whole price".
Words: element, factor, shape to test; "GENERIC" heads a quotes column.

waysw. Quiet with room; text at its largest and narrow windows stay clear of each other.
- Homeowner, ways/d/01-model: at 1024 wide the word "Price" drops and the figure stands bare.
- Builder, ways/d/02-model: the Wall tool panel covers the lower half of the plan and half of its bottom 40' 8" figure.
- HVAC/homeowner, ways/c/03-model: on foot, a blue run hangs exposed under the ceiling with nothing saying what it is.
- Finish carpenter, ways/c/03-model: white doors on white walls, the far one barely visible.

wholejobw. Quiet with room.
- Builder, wholejobw/01-model: the traced-on sheet is so faint in the whole-job view that its lines and figures cannot be read.
- Estimator, wholejobw/01-sheet, 02-sheet: "Made-up-plan, corner on the plan: E 0' 0\", N 0' 0\"" under Open items reads as program data, not a site question.

END OF REPORT.

### Group 8

27a group 8: all 8 runs done on 9293dad7. pricedcardw, gableendw, pricew, startw, fixes197w, twoplansw, doorhandw PASS on run 1; trimw FAIL run 1, PASS run 2. No script failed twice. Full report with picture findings follows once the last two sets are read.

### Group 8

27a group 8, FINAL REPORT

COMMIT: 9293dad7 (both claude/hopeful-cannon-kng8eo and claude/nifty-tesla-qmn44n were at it). Nothing pushed, committed or changed in tracked files.

README: no step failed. apt line, rustup line, fetch-plans, pip ifcopenshell and the checks' apt line all exited 0. First cargo build (through tools/quiet.sh): 13m49s on 4 cores; rustc 1.97.1 from rust-toolchain.toml. Sample-house verbs ran (bare `buildos` exit 1 as said). cargo run -p buildos-app ran 90 s under xvfb, no panic; no job.json existed afterwards (nothing was saved). NOT run: the git clone step, cargo test, tools/check.sh, demos/d1.sh.

RESULTS (tools/window-run.sh)
pricedcardw PASS (run 1)
gableendw PASS (run 1)
trimw FAIL run 1, PASS run 2
pricew PASS (run 1)
startw PASS (run 1)
fixes197w PASS (run 1)
twoplansw PASS (run 1)
doorhandw PASS (run 1)

FAILURE: trimw run 1, only failing line: "FAIL no casing at the door-head-east, 03 against 10: mean difference 3.03 of 255 (3.0 at most)". Over by 0.03; the other casing places read 1.67 to 2.15 on the lines I saw. Run 2 overwrote run 1's pictures, so what they showed is not known.

NOTE: gableendw, pricew, fixes197w and twoplansw have no demos/&lt;name&gt;.md beside the script.

PICTURES: read by Opus helpers, not by me; I did not spot-check their findings. All pictures in the folders were read (trimw 27, pricedcardw 28, gableendw 10, price 16, startw 18, fixes197w 64, twoplansw 46, doorhandw 36).

=== pricedcardw (model quiet, room; sheet busy)
Estimator: (1) unknown counts disagree: 05-sheet head "99 unknown", Open items 51 no price + 5 = 56; 03-sheet 43 vs 20. (2) 03/04/10-model: card says "Priced as Exterior wall, 2×6, lap siding" while box at top right says "Not priced"; the pricing message is behind "More". (3) 03/04/05-sheet: "Joint compound, order factor: 0.002088889 pail/SF" should read SF per pail; the items to act on sit above a long run of these.
Builder/framer: (4) 05-model: priced and unpriced walls drawn alike; "1 drawn, no line" does not show which.
Mason: (5) 05-model: brick veneer wall drawn 6 in like lap walls, no brick or air space on plan.
Words: values known, order factor, "Nothing is priced on 1 thing that could be", "no line item with a cost type is priced", "Tool put away", Layers/Undo/Redo (unsure).

=== gableendw (quiet, room; nine of ten shots have panels put away, so first screen unjudged)
Estimator/siding: (1) 07-shed-north-selected tag "24' 6\" outside · 220.50 SF" leaves out the gable (script: 208.25 SF more) without saying so; 03-west-selected 148.50 without 40.22. (2) 03, 07, 05 have every panel put away, though the script says they show the wall panel with/without Gable; only 04-west-bare shows it. The script's check reads the map, so it can pass with no panel on screen (agent's reading; I did not check the script).
Roofer: (3) 01/02/06/08: plane tags carry the black square (Known on the sheet) though the roof is entered Assumed; unconfirmed, no legend open. (4) 06-shed-home: pale line across roof just below high edge; 07a-shed-north: no fascia/soffit at high edge, dark underside strip.
Homeowner: (5) 01/06/08: flat blue-grey roof with colored edge lines, nothing says no roofing picked.
Words: Pin, On the model, "Finishes: switched off.", Layers/Import (unsure).

=== trimw (model quiet, room; sheet orderly but wordy; no plain first screen pictured)
Roofer: (1) 07, 05, 09 (faint in 03, 10): with no fascia the gutter hangs off the roof: dark gap and a bright stripe of sun inside the eave shade. (2) 02/04/13-model: blank slab roof with unexplained colored edge lines and black square.
Finish carpenter: (3) 04, 08: eave fascia cannot be found, gutter covers it and reads as fascia; rake, gutter end, corner board run together with a pale sliver under the rake (unsure).
Estimator: (4) 01-sheet: tab "Estimate 107" vs 79 material + 22 labor = 101 not priced; same 6 over in 10-13; what the 6 are is not in view.
Homeowner: (5) 03, 10-12, 14: without corner boards the far right of the front wall fades into the ground.
Words: Pin, "Import one", "Tilt on zoom", Layers (unsure), values known, "no line item with a cost type is priced", "no line with a cost type and no allowance comes to a figure", "3 drawn, no line". No sheet picture shows a trim line.

=== pricew (model quiet; wall panel dense; recap busy)
Estimator: (1) 07/08-model: after brick is priced $4,428.00 the price box still shows no dollars; "2 VIF, the whole price" unreadable. (2) 04/05/07/08-model: wall panel shows studs and plates; the brick line just priced is under "more below"; about 2 of 19 lines fit. (3) 01-03-sheet: second window has Estimate lit but shows roof planes under tab "More: Roof", even with wall 1 picked.
Mason: (4) 05-model Thickness still 6" with brick on; 08-sheet "Brick ties and flashing" one line by SF (ties by each/box, flashing by LF). Unsure if choices.
Homeowner: (5) 03-08-model: blue wall 1 tag sits on the roof under "Plane 1 184 SF"; reads as one.
Words: Imported, Undo, Redo, "Layers: 1 off", values known, "36.33 hr more on 5 lines", "19 drawn, no line".

=== startw (model quiet: six tools and next step; sheets busy, 97-143 open items; first sheet nearly blank "No levels.")
Estimator: (1) opened/02: Division 6 at $2,726.34 but price box gives no dollars; no job cost in either window. (2) 03/04-sheet: "order factor: 0.002088889 pail/SF"; "Great room: 19 figures are not worked out" marked Assumed, not Unknown, not saying which.
Homeowner/builder: (3) 07-model: "Whole job" does not fill the window (house about 370 of 1,600 dots); 06 walls read plain white.
Finish carpenter: (4) 04/05/opened-02: entry door drawn swinging outward; nothing shows how it was set or how to flip.
Builder: (5) opened/01: price list message covers the entry door and the 24' 0" dimension; hard to follow ("128 prices read, 109 set: ..."), brown lettering reads as warning.
Words: Imported, Undo, Redo, Layers, values known, "entered on screen", "Let go.", "Tool put away.", "In 3D.", order factor, "the line's quantity is 0, so it comes to nothing".
Unverified, for the lead: demos/startw.md lines 101-102 say no labor line has a rate so no line has hours; 05-sheet shows "Labor 264.38 hr more on 26 lines with no price".

=== fixes197w (quiet on house views; busy with an item open; cramped with Cabinets in hand)
Estimator: (1) d/03, d2/03-model: wall to siding over stone wainscot says only "1 line item added. 1 not priced."; d2 siding stays 180 SF under 3 ft of stone; d cost drops $902.00 to $631.40; the facts are behind "More".
Finish carpenter: (2) c/04-06: cabinet run "from 1 ft to 7.5 ft; 6.25 ft left" adds to 13.75 ft in a 13' 6" room; left seems measured from center line, right from face (scaled off the picture, not checked).
Builder: (3) c/08, c/09: To demolish shows no question naming demolition; 09 says only "Selected wall 3.", the door not marked is behind More; c/07 (where run starts) and c/10 (vanity has no trade) likewise hidden.
Plumber: (4) b/03: item still "Vanity, 36 in" though 48 in wide; two placed vanities now touch and read as one.
Homeowner: (5) e/04-model: after turn about corner the house is cut off, over half empty ground (may be the script's intent).
Clipped: b/01 "More" cut to "Mo"; c/07 message covers the lower 14' 6" dimension.
Words: Activity log, "typed in the window", starter shape, "1 block", "Keep as a new shape", "What its name says", "inside the box of its sizes", "type one with its brackets", values known; Bench, Layers (unsure).

=== twoplansw (quiet; crowded mid first floor and half-width plans)
Estimator: (1) c/01, c/02-model wall panel: $9,860.09 / 334.99 SF = $29.43 but shows All in $29.88/SF (that is /330; agent's guess: rate on centerline length, area on outside face). (2) c/04-sheet (and e/ sheets): 264 unknown in header, visible recap does not say what $468,084.30 leaves out; Labor "None" against $203,226.62 material on 238 lines.
Plumber: (3) b/05-07, d/01-sheet: Plumbing off and nothing says so; button plain "Layers" where model says "Layers: 1 off"; bath looks empty; two "First floor" plans differ.
Plumber/HVAC: (4) c/01, c/02-model: Utility and Bath labels cover toilet, part of tub and water heater, air handler and duct.
Builder/homeowner: (5) b/01, a/02, a/05-sheet: two stories, no stair or opening on either plan; second window's plans have no room names or dimensions.
Words: values known, "its page is read. It has 8 drawn lines to snap to" (g/01), "On an end".
Note: b/07 is meant to show "Draw in the model window..."; both windows show only "Saved." (F2 pressed before the shot), so the picture proves neither way.

=== doorhandw (model quiet, room; recap denser)
Finish carpenter: (1) again/06, 09: door 5 has no hand (red "?" on plan) but 3D draws a finished door with knob right; reads hinged left. (2) 05-model: after marked Known, note reads "entered on screen; not yet checked against a drawing; found as drawn (checked on site)".
Framer: (3) again/10-12: plan dimensions (32' 6", 16' 6") gone after reopen and 3D to Plan, nothing says why (unsure).
Estimator: (4) 02-06-sheet Takeoff "Walls, total" leaves Openings blank though net dropped by the openings.
Homeowner: (5) again/01, 05: in 3D an in-swing and out-swing door look alike; only plan says which way; no hinges seen on door 4 (may be angle).
Words: Layers, "Selected door 4.", "Nothing selected.", "T again for 3D", "entered on screen", values known, order factor; "hand not said"; "Where it came from" answered by "A frame and a plain leaf".

### Group 9

27a group 9, report part 1: picture findings for pagesw, partitionw, teeoffw (all their pictures read; teeoffw's ten sheet windows read as one reduced sheet). Part 2 = outinw and the README.

== pagesw (PASS)
ESTIMATOR: (1) After a page is laid, the notice reads "The drawing made-up-set, page 3: its page is read." I cannot tell what happened or what to do (a/02-model). (2) Window headed "Estimate" (button lit) shows level/walls and Open items under "More: Takeoff"; I cannot tell which page I am on (a/01-sheet, a/02-sheet). (3) The corner-of-drawing open item is cut off mid-sentence, "not yet lined up..." (a/02-sheet).
BUILDER: (1) Card says "Not saved, 12 minutes ago" while the job's header says "Saved"; two statements that read as opposites (b/01-model). (2) Level reads "ground" in the model window, "Ground" in the other (b/01-model, b/02-model vs sheets).
FINISH CARPENTER: "Door 1, hand: hand not said / its hinge is not said, and its swing is not said" reads as machine talk (b/02-sheet).
Window: quiet, has room. Words: "its page is read", "no title read" (a/01-model).

== partitionw (FAIL 8d, see my first-three message)
FRAMER: (1) After a 6 ft wall is run out from the east wall, wall 2 reads 15.50 LF and 139.50 SF, and the plan dimensions the east wall 15' 6" against 16' 0" on the west; the wall is 16 ft of framing and nothing says why it lost 6 in (04-model, 04-sheet; 16.00 LF in 03-sheet).
ESTIMATOR: (1) Drawn text overlap/clipping: the row "Exterior wall, 2x6, lap siding, 6 in, total" carries the tail of another line, "rtitions one face" (04-sheet; crop checked at 2x). (2) Open items show "order factor: 0.002088889 pail/SF", "0.00148 roll/SF"; the command line was changed to "per 1,000 SF", this window was not (01-04 sheets). (3) "113 lines, no price" plus 142 open items on a seven-wall job; the list buries what matters (04-sheet). (4) wall 6, drawn across the inside and picked as exterior by hand, is listed "one face" inside an exterior total whose other walls are "outside face" (04-sheet).
BUILDER / HOMEOWNER: nothing further.
Window: model window quiet with room; the sheet window is dense. Words: "order factor".

== teeoffw (PASS)
HVAC: (1) The plan carries no size, system or name on any run; I cannot tell supply from return, or a 6 in run from an 8 in one except by line width (01..08-model). (2) After a tee is deleted the notice says only "Deleted 6 in round tee."; whether the run is one piece again, or why not, is behind "More" (02-, 06-, 08-model). (3) VIF list "What" is small grey run-on text, "its connection 1 (duct), its connection 2 (duct), its connection 3 (duct) and its system. the pieces add to the run's length wherever the cut is" (all sheets). (4) The picked duct's name tag is hidden under its own panel, only "du" shows (09-, 10-model).
ESTIMATOR: (1) Top right reads "3 VIF, the whole price" then "2 VIF, $600.00 cost impact"; "the whole price" does not tell me the dollars (01- vs 02-model). (2) Two amber half-dots per VIF row with no word on what each is (sheets).
BUILDER: (1) "Next: Import a drawing and set its scale · 3 of 9" on a job already drawn: step 1's words with a count of 3 (all model pictures). (2) With two picked, the panel opens with a four-line paragraph on which buttons act on what (04-model).
Window: model window quiet, roomy. Words: "not coded", "its connection 1 (duct)", "figures are not worked out".

### Group 9

27a group 9, final report part 2 of 2: outinw PASS; 3 of 4 pass, partitionw fails one check. Commit 9293dad7.

== TABLE
pagesw PASS (run 1) | partitionw FAIL (runs 1 and 2) | teeoffw PASS (run 1) | outinw PASS (run 1, 07:03 to 08:24 UTC, 81 min)
partitionw's failing line, both runs: "FAIL 8d: wall 5's gypsum board, both sides, 9.2813 sheets, $148.50". Last picture (04) shows seven walls drawn, the notice "Tool put away." and "The walls just laid by Face / Other side". Cause given in my first message is read from source, not reproduced.

== outinw findings (all 12 model pictures read; 11 of its sheet windows as one reduced sheet, d/02 at full size)
ESTIMATOR: (1) After Markups come in, the price turns to "Price so far", 5 lines have no cost type, and the recap explains it as 'Not in job cost: the job: "South wall": the line has no cost type, so it is in no row of the recap', five times over; "the job:" says nothing (d/02-sheet). (2) Job copy back: "Take all" and the one change both show only "job cost $355,043.83"; the figure it is now ($354,993.83) and the difference are not beside it (d/02-model). (3) "Imported the crew rates ...: 16 lines read, 1 set": "set" reads as a set of something (b/03-model). (4) Import rows are "Catalog", "Assemblies", "Shapes" where Export says "(CSV)"/"(Excel)", and the head "Database" holds a row "Database" (b/02-model vs a/02-model).
BUILDER: after nine tables are brought into an empty job, the sheet window shows only "No levels." or "No line items..." and the crew rate; the catalog and assemblies that came in are nowhere on it (b sheets).
HOMEOWNER: a dark bar shows inside the upper windows (a/01-model). Low.
Trades on the house (framer, roofer, mason): nothing found.
Window: quiet, with room; menus open with few rows and one head at a time. Words: "cost type", "lines read", "1 set".

== README
No step failed. apt line, rustup line, the checks' apt line, tools/fetch-plans.sh: rc 0. cargo build: rc 0, 17m01s on 4 cores (README: "about 15"), target/ 6.0 GB. Try-it: sixteen, estimate, vif, clashes and the bare verb list behaved as written; cargo run -p buildos-app ran 100 s under xvfb-run without a panic (stopped by my timeout). Differences: (1) the clone step was not run, I used the session's checkout; its line names claude/nifty-tesla-qmn44n, not the branch under test; (2) cargo steps went through tools/quiet.sh; (3) this machine already had rustup, so step 2 updated its stable toolchain and 1.97.1 was fetched by the pin.
NOT RUN: cargo test, tools/check.sh, demos/d1.sh, the ifcopenshell install.

Nothing pushed, committed or changed in the tree by me. Done.


## The ten that had failed, run again on 21419259 (two runners, 2026-12-27; call 517)

### 27b A

27b A FINAL: lightw, vocab1w, screensw, shapebenchw, cardw all PASS, each on run 1, commit 21419259. Nothing pushed, committed or mended; git status clean.

RESULTS (and the line that failed before)
lightw PASS 10:32-10:35. Green: "on the plan, cold water in its color: 546 dots", "... refrigerant in its color: 590 dots" (floor 85; wire 1955).
vocab1w PASS 10:35-10:49, "lines: 25, red: none". Green: v1 "...Save as, Builder, Activity log...", v1b "also written: nothing", v10 "cut none; scrolled away none".
screensw PASS 10:50-11:16, 85 ok. Green: "the window's door has the hand the tool offers: LH, left hand" / "its hinge turned on its panel: RH, right hand" / "and then its swing: LH, left hand".
shapebenchw PASS 11:16-11:37, sessions a-e. Green: "vanity with a panel: 3 blocks; 1 item drawn as it, 2 things placed from them".
cardw PASS 11:37-11:56, "lines: 79, red: none". Green: t-Door-K5 "before 21.0,592.0 465.0x83.0; in hand 21.0,592.0 465.0x83.0"; w-Door-K7 "now 16.0,816.0 980.0x56.0; before 16.0,816.0 980.0x56.0".

README: built in one pass. apt lines ok; rustup line ok (Rust already there, "existing settings" warning); nifty-tesla clone line gives 21419259; cargo build 12m28s (749 s wall, 4 cores); app starts under xvfb-run, no panic in 200 s. Deviations: cargo through tools/quiet.sh; my first app start was from outside the repo, so rustup took another Rust and recompiled (my mistake, not the README's). Not run: cargo test, check.sh, fetch-plans.sh, pip ifcopenshell.

PICTURES. lightw read by me (4 model, 2 distinct sheets); the other four by one Opus helper each. I did NOT spot-check the helpers' findings. Paths under demos/captured/.

lightw (Tab hides the panels; model quiet with room; plan busy at the middle rooms)
Plumber: light/04-model: room tags cover the water heater and pipe runs in Utility and Bath; pipe stubs leave the walls (cyan left, brown top) with no name.
HVAC: light/04-model: tags cover the duct trunk where the branches meet.
Electrician: light/04-model: power runs pass under tags; a purple stub runs out the right wall to nothing.
Builder: light/04-model: sizes written two ways (12' 0" and 13 ft 6 3/4 in); 12' 0" and 40' 0" float inside with no witness lines.
Estimator: light/01-sheet: Labor "None" on a $468,084.30 house; price does not say what the 264 unknown leave out; job name cut off.
Homeowner: light/04-model: red "?" on every door and no legend; light/01-model: blue shapes show through two right-hand windows.
Roofer: light/03-model: hip cap ends square over the eave corner; no gutter or drip edge.
Words: "values known".

vocab1w (empty job quiet with room; whole house with Layers pinned, h/01, busy: ~20 switches down the right)
Estimator: h/01-sheet: price does not say what the 264 unknown leave out; Labor "None"; $20,146.70 Assumed shows in no division row. w/01-sheet: "Estimate" lit but page is "More: Takeoff 0", "No levels." w/02-model: Estimate and Price list imports do not say what files they take.
Builder: h/01-model: "93 VIF, $27,003.44 cost impact" unexplained (in price or on top?). w/04-model: Activity log lists text size changes, no time or name. w/01-model: "Builder" row does not say what it opens. w/07-model: "No drawing here" leaves folder hunting or typing a file name.
Homeowner: w/01-model: "Add level" means nothing on a bare first screen. h/01-sheet: Known/Assumed/Unknown unexplained. h/01-model: no step or light at the front door.
Roofer: h/01-model: no gutters, downspouts or penetrations. s/01-model: Roof leaves the tool bar in the small window. w/05-model: "M" for eave is not explained.
Plumber: h/01-model: vent 12.10 LF looks short for two floors; no gas line and nothing says there is none.
Electrician: h/01-model: power 98.80 LF looks far short; Power and Lighting purples too close.
HVAC: h/01-model: return 22.20 LF against supply 195.00; no exhaust runs.
Mason: h/01-model: no cap or sill at top of stone. Framer: h/01-model: "Layers: 1 off" does not name Framing.
Words: Database, Activity log, values known, Shortcuts, Pinned, "Text size: 1 of 4", "Up to the folder above", Import/Export, bare "IFC".

screensw (model quiet with room, except h3 small desktop where the sheet lies over it)
Estimator: a/01-sheet: price silent on unknowns; Labor "None"; Assumed money in no division row. f/02-sheet: "Estimate" lit on the Takeoff page with a second "Estimate" below; model says "2 drawn, no line" but the door has no row.
Builder: h3/desktop, h2/desktop: sheet covers house, price and view controls. g/01-model: "Saved" top left while the notice says "Not saved". g/02-model: "Left it." does not say the work is gone. e/03-model, a/06-model: larger text or narrower window drops Walk, Whole job, compass.
Homeowner: a/01-model: VIF cost line unexplained; "Layers: 1 off" does not say what; no step at door. e/02-sheet: job name cut with room beside it.
Elec/Plumb/HVAC: a/01-sheet, c/01-sheet: division list cut at a blank band, nothing says more is below. a/04-model: Systems goes under "More tools", icon a cabinet. a/01-model: Systems icon is an empty box.
Roofer: a/01-model: no gutters or vents. a/08-model: Roof and Room leave the bar at 1000 wide.
Mason: a/01-model: lower casings run into the stone, no sill. Concrete: a/01-model: stone runs to grade, no foundation or landing.
Framer: f/02-sheet: walls total leaves Openings blank though the row shows 21.00 SF; "and 12 more" not listed. Finish carpenter: f/02-model: door, casing and wall one pale color.
Words: Import, Export, Shortcuts, Activity log, Ctrl+S, Layers, "values known", "recovered work", titles "BuildOS: model / sheet".

shapebenchw (bench busy at the sides: two near full-height panels, ~40% of width, item list stays open)
Finish carpenter: c/02-model: block 3 "worktop" outlined floating above the drawn counter (underside 32.925 in, panel to 28.5 in meets the counter). c/04-model: 34 1/2 in includes the countertop. a/01-model: doors, pulls, toe kick drawn but list has only "timber, box" and "worktop, box". b/02-model: added panel covers doors and half buries pulls. a/02-model: "min(40 mm, 0.06 * height)": metric.
Plumber: a/01-model: sink and faucet named by no block; no drain or supply; "2 unknown" not named.
Builder: b/01-model: Add block swallows the vanity. a/03-model: field takes typing then refuses, shown twice. a/04-model: blocks 1 and 2 read the same. b/02-model: "Back from / Back to" does not say from what.
Estimator: d/01-sheet: 20 line items, recap accounts for 18 (d/02: 19 and 17). a/01-model, c/02-model: "unpriced" sits below the editing or off the panel. d/01-sheet: "37.70 hr more" than what? d/02-model: five-line message, the $770.00 near its end.
Homeowner: c/03-model: two bath vanities stand outdoors. a/01-model: list opens on codes (BLB36, LS36, T1884). b/03-model: three-line red message.
Words: block, box, Form, "There when: always", min(), "*", "starter shape", "word for word", "timber", "worktop".
One thing, two words: window "set down" / command line "placed" (still, after the mend); Shape/Drawn as/Form; "Take block away"/"Delete item"/"Remove line item"; line items/lines; not priced/no price; 34 1/2 / 34.5 in.

cardw (quiet with room at 1600x960; cramped in f, s, d; d/02 panels over half the window)
Framer: w/02-model: no door leaf or swing, red "?" in each opening. f/01-model: Bath tag covers partitions and doors. w/01-model: "Face" does not say which. t/01-model: "Wall · 1" tip covers the start of the instruction.
Finish carpenter: c/01-model: hint names "Starts at" and typed boxes, neither field on screen; LS36 "turning corner" (trade: lazy Susan); appliances typed in square brackets. d/02-model: lists cover the lower house. w/02-model: Hinge/Swing do not show the door's hand now.
Plumber: w/03-model: tags cover toilet, tub, water heater; Fixture is a blank to type, no list; size in decimal feet. s/03-model: bath fixtures unreadable. HVAC: c/01-model: Office tag half over the condenser.
Builder: f/01-model: only Bath and Living room named (3 rooms unnamed). c/01-model: Kitchen tag runs outside the wall. d/02-model: position strip cuts the Bath size. s/01-model: "?" marks shrink to blots.
Estimator: w/01-sheet: unknowns not said at Price; Labor "None". w/01-model: new wall "Not priced", no warning on the card. f/01-sheet: Price bar cuts the Job cost row. d/01-sheet: Overhead and Profit hidden under an empty band.
Homeowner: w/01-model: VIF dollars read as an extra charge; runs in colours not named (Legend shut); 40' 6" and 39 ft 6 in.
Words: "values", "Tab to the next", "Esc cancels"/"Esc ends", "Layers", "What it is".

### 27b B

27b B: FINAL REPORT. Commit 21419259. Ran navw, cabinetsw, fixes209w, benchw, partitionw. Nothing pushed, committed or changed (git shows only ignored demos/captured, target).

README: steps 1 and 2 passed as written; `cargo build` exit 0 in 835 s (4 cores, warm rustup present). `xvfb-run -a cargo run -p buildos-app` came up and was still running at a 100 s timeout. Stumbles: (1) the clone line names claude/nifty-tesla-qmn44n (same head today; I used the given checkout, did not re-clone); (2) xdotool, which window demos need, is not installed by it (I apt-installed it). Not run: fetch-plans, the other "Try it" verbs, cargo test.

RESULTS
navw: FAIL, FAIL. Earlier failing line NOT green.
cabinetsw: PASS run 1. Earlier "a room has lost its name: ['Bath','Utility']" now green: "9 names and sizes on the plan, none on another; the rooms: Bath, Kitchen, Living room, Office, Utility".
fixes209w: PASS run 1, sessions a b c. Earlier stop at the takeoff heading now green: "the Takeoff list reads: Placed on Ground: 2 furnishings" / "PASS (sessions run: a b c)".
benchw: PASS run 1. Earlier "fascia 8.44 (over 9 wanted)" now green: "ok   fascia: mean difference 30.11 of 255 over 46 by 18 dots (over 9 wanted)"; steps 6-8 ran.
partitionw: PASS run 1. Earlier 8d now green: "PASS 8d: wall 5's gypsum board, both sides, 9.2813 sheets, $148.50".

NAVW, part 2, every figure line (click count; pointer drift; fills; eye)
Run 1 a: 23 clicks; worst 0.57 dots at click 11; "fills 302 wide, 480 high" ok; "eye at the end ... 1.177 (want about 1.1)" ok.
Run 1 b: 24; 1.14 at 14; "357 wide, 480 high" ok; "FAIL 2 the eye at the end, ft from what it looks at: 1.004 (want about 0.8 (call 487, point 3; it was 0.667))".
Run 2 a: 22; 0.76 at 11; "299 wide, 480 high" ok; "FAIL ... 1.562 (want about 1.1 ...)".
Run 2 b: 24; 1.04 at 12; "374 wide, 480 high" ok; "0.959 (want about 0.8)" ok.
Tilt/other lines: run 1 a start 60.2 ok; b 60.2,60.2 ok; all other checks in both runs' logs that my filter showed are ok; the only FAIL line per run is the one above.
Selected receptacle at the end, from the kept map lines, wide x high dots: run1 a 302x480, b 357x480; run2 a 299x480, b 374x480.
Last pictures (a/09, b/02): receptacle close up, selected and named, the cable drawn through its face, nothing that says which wall.

NAVW FINDING (read, not fixed)
1) The stop is set by nav.rs Held::keeps, the small-thing rule: the 8 corners of the thing's BOX may span no more than THING_MOST 0.5 of the window's height (480). See through is on in a/b, so no face rule. Both runs, all four dives end at exactly 480. The rule works as written.
2) The 0.8/1.1 hand figures in demos/navw.md assume the view square to the wall. It is turned -37.8 degrees, so the 3 in width adds to the height seen from above: depth along the look = 0.25 sin37.8 + 0.1 cos37.8 = 0.232 ft; b: 0.4 cos60 + 0.232 sin60 = 0.40 ft seen, half the window at 1.10 ft. a (tilt 12.5): 0.44 ft, 1.21 ft. Measured eye-to-receptacle-middle from the view lines: b 1.144 and 1.104, a 1.204 and 1.227. So the eye really stops 1.1 ft off in b, not 0.8.
3) The checked figure is not eye-to-receptacle. It is eye to the orbit target, which closes on the place proportionally and is still 0.11 to 0.36 ft away from the receptacle at the end (run1 a 0.114, b 0.163; run2 a 0.356, b 0.164). How far off depends on where the middle-button slide and click left the target at p0 (target-to-receptacle at p0: run1 a 0.74 ft, run2 a 3.86 ft). So b passes or fails by run (1.004 / 0.959, limit 1.0), and a too (1.177 / 1.562).
4) The flush change is NOT in play here, contrary to the premise: the sample's kitchen receptacle box is north 27.60-27.70 (sample.rs:511, depth 0.1 at 27.65), the north wall's inside face is at 27.75, a gap of 0.6 in; device_on_wall (scene.rs ~513) wants within ON_THE_FACE_FT = 1/4 in, so forms::flush is not applied. The pictures show the plate filling the whole box; the place under the pointer works out to north 27.60, the box front. Also flush would not move the stop itself (held_at and the map's selected line use the box, not the drawn parts).
5) Why it moved from 1.00 (904c4cf6) to 1.01: not proven. 904c4cf6..9293dad7 has no change to nav.rs; sample.rs moved the eave 19 -> 18.625 ft (changes the framed view the dive starts from, hence the target path), and forms.rs added only the water closet. With the margin at 0.000-0.004 and the run-to-run spread above, I believe it is that pivot wobble, not a change of the rule. I did not build 904c4cf6.

PICTURE FINDINGS (passed scripts; all pictures of cabinetsw model+sheet read except duplicate sheets and 09/11 model and 02/04/06 model; fixes209w all model + the distinct sheets a/03, b/01, b/05, c/01; benchw all model + sheets 01, 08; partitionw all four model, sheets 01, 03, 04)

cabinetsw
 finish carpenter: (a) the boxes key panel covers the plan's south dimensions, 24' 3" and 12' 3" barely peek out (03, 05, 07-model); (b) message gives "1.75 ft left to the corner" where the trade says 1' 9" (05-model).
 builder: the dashed red/blue partition has no words on the plan saying demolition (01-model); walls 4-7 and wall 2 read "outside face"/"one face" with no name of which wall is which on plan (01-sheet).
 estimator: "Not in job cost: B18: \"B18\": the line has no price", the code said twice (08-sheet).
 homeowner: see-through 3D after undo is near-invisible white lines (10-model). At 1366x768 the room tags cover most of the sample house and each other's walls (larger-house/01).
 room/quiet: plan is quiet with room; with the Cabinets tool the key + tool bar take the lower third, cramped there.

fixes209w
 plumber/HVAC: room tags sit on the fixtures and equipment (Bath tag over tub/lavatory, Utility tag over heater and air handler) (b/02-model).
 electrician/plumber: with Known/Assumed/Unknown on, known runs fade to near nothing on the plan (b/03-model).
 plumber: rows read "not said / Bend / 2 EA", and "Bend", "Fixture", "Equipment" sit in the SIZE column (b/05-sheet).
 estimator: the item panel explains itself in long captions ("what kind of thing it is", "which trade's item it is") and says "set down from it" where other screens say "placed" (c/01-model).
 homeowner: nothing in the pictured model window shows that the stool was placed but not drawn (a/01-03-model; the words are only on the takeoff).
 room/quiet: quiet and roomy on a/b; c/01 with both side panels is busy.

benchw
 finish carpenter: after turning, the "34 1/2 in" label floats over the sink bowl with its line behind the cabinet, reads as the bowl's size; "48 in" has no visible line (04-model).
 finish carpenter/builder: Shape list says "timber" and "worktop", British, not wood / countertop (02, 03-model).
 roofer/framer: with Trim switched off a white band still runs along the eaves, so it reads as trim still on (08-model).
 homeowner: "Bench", "blocks", "Drawn as ... What its name says" are not plain words (01, 02-model).
 room/quiet: bench itself has room; both side panels open leave the model about 60 percent, busy.

partitionw
 estimator/framer (worst, please look): wall 2 (east, outside face) reads 16.00 LF / 144.00 SF in 03-sheet and 15.50 LF / 139.50 SF in 04-sheet, after walls 6 and 7 were drawn; the plan labels it 15' 6" opposite a 16' 0" west wall (04-model). Wall 7 is the 6 ft stub butting it from outside, 6 in thick; I believe that junction cuts it, not verified. The script does not check wall 2 after wall 7.
 estimator: "order factor: 0.002088889 pail/SF", "0.00148 roll/SF" are unreadable as figures (01, 03, 04-sheet).
 builder: "15' 6\"" for wall 2 stands outside the house below the stub, easy to read as the stub's (04-model).
 room/quiet: quiet, plenty of room.

Software words seen: "values" (estimate header), "model" ("On the model" in Layers), "blocks" (bench).

### 27b B

27b B: two corrections to the final report. (1) The plumber finding "not said / Bend / 2 EA ... in the SIZE column" is fixes209w b/06-sheet, not b/05-sheet. (2) Pictures not read in cabinetsw: model 02, 04, 09, 11; sheets 02, 04, 06, 09, 11 (02, 04, 09, 11 sheets are byte-identical to ones read; 06-sheet is not a duplicate of one I checked); 06-model was read. Also not read: cabinetsw larger*/01-sheet and fixes209w sheets a/01, a/02 and b/02-04, b/07.

