# The window read on 904c4cf6 by nine runners, from named seats (2026-12-26)

Nine cloud runners on Sonnet, each on its own clean copy of the branch
at 904c4cf6, each following the README to install and build, then
running its group of the 71 window demonstrations through
`tools/window-run.sh` and reading the pictures from the seats call 286
names. Their brief is `record/handoff/cloud-runner-window.md`. What is
below is what each sent, as sent (the last reports; a group's earlier
messages said the same in less); the lead's ruling is call 508 in
`record/DECISIONS.md`. Runners find; they do not decide.

**The README, nine times:** every runner built from it as written, in
11 to 15 minutes on four cores. Each noted that the first apt line does
not bring what a window demonstration needs; the second apt line, under
"The checks", does.

**Results, 71 demonstrations:** 66 pass on the first run. Five fail:

| Demonstration | What was red | What it was |
| --- | --- | --- |
| `builtw` | no face line across the door's opening | the script's door had no hand, and its leaf check read the "?" ring (contract 506S, joined in call 507) |
| `screensw` | the taken job is not the command line's, byte for byte | the same: the window's door has a hand, the command line's had none (506S) |
| `itemsw` | the window did not say the old lead-in | a check left behind by 473M's wording (mended in call 506) |
| `cardw` | the dock moves a dot when a tool is taken; the Door card is two rows | the program's (contract 498S, out) |
| `outinw` | a line added in a copy is listed as its thing; a file's name and folder said | the first is the program's (mended in call 506); the second was two rules meeting (ruled in call 506) |

All nine groups' last reports are below.

### Group 1

26c group 1: FINAL REPORT. Commit 904c4cf6.

README
- Steps 1 and 2 ran as written (rustup was already present). `cargo build`: 11m15s on 4 cores, rc 0, 4 warnings in buildos-app.
- "Try it": fetch-plans.sh, `sixteen`, `estimate`, `vif`, `clashes` rc 0; `cargo run -p buildos` rc 1 as README says. `cargo run -p buildos-app` (bare and with house.json) under xvfb-run stayed up until my 240 s timeout, no panic line; no picture taken.
- Stumble: window demonstrations need xdotool (and xvfb); README's step 1 installs neither xdotool nor names it. I installed both.
- Not run: the clone line (no outside request naming the repo), cargo test, docs/using.md.

RESULTS
allowancew2 PASS | benchw PASS | boxesw PASS | bringw PASS | buildw PASS | builtw FAIL (both runs) | cabinetsw PASS | cardw FAIL (both runs) | carryw PASS
(all passes on run 1; no window run was beside a build)

FAILURES
builtw, runs 1 and 2, one red line each: "plan: no face line across the door's opening (91 against 204) FAIL" (run 2: 202). demos/builtw.sh:161, samples picture 10-model (last is 11-model). 10-model: a large red "?" circle is drawn over the door opening. The sampled dot reads 91, same as the "leaf" dot, so likely both read the ring and the passing "leaf is a line" check is vacuous (my inference). 10-model shows no leaf or swing for a framer to read.
cardw, both runs, 2 red of 71 lines:
- "t-Door-K5 FAIL: the dock's left, top and height as before the tool was taken: before 21.0,592.0 465.0x83.0; in hand 21.0,593.0 465.0x83.0"
- "w-Door-K7 FAIL: the card's left, top and height within 2 dots of the programs of before; ...: now 16.0,794.0 811.0x78.0; before 16.0,816.0 980.0x56.0; after its last lettering 15.0"
Pictures demos/captured/card/w/02-model: the Door card is now two rows (hint under the fields). card/t/02-model: card fits, nothing visibly wrong.

FINDINGS (passing scripts; worst first per script)

allowancew2. Model window quiet, roomy; estimate window wordy.
- estimator, 09-sheet: wall 1's lines say "in no total: its allowance stands until its lines carry it" while the recap says that allowance is in no total (wall to demolish). Div 7 header reads "Unknown".
- estimator, 10-model: price $20,671.95 gives no sign the oak floor is counted twice (only 10-sheet says).
- builder, 02/04/05/09/11-sheet: recap is paragraphs of prose ("It leaves out 1 line, named below: it is the price of the lines in the job cost, not of the job"); "wall 1's allowance..." starts lowercase.
- plumber/electrician, 01,02-model: water closet and pendant tagged by area ("3.38 SF", "2.25 SF"); pendant, equipment, furnishing are unlabelled squares.
- homeowner, 08,09-model: other walls turn dark grey, demolished wall red dashed, no key. (Also 10-model: "Work" opened with nothing under it; 07-model writes "~$1,440.00".)

benchw. Busy: item list and item panel take both sides, helper paragraphs.
- finish carpenter, 03,05,06-model: item still named "Vanity, 36 in" (panel and list) with width set to 48 in.
- all, 02,07-model: the message's "More" button is cut off to "Mo".
- finish carpenter/homeowner, 02-07-model: shape rows "timber, box", "worktop, box", "enamel, round", "blocks" (US: wood, countertop).
- estimator, 01-08-sheet: Labor "None", Fabrication "None" on a $468k house; job name cut to "(not a...".
- finish carpenter, 04-model: the "34 1/2 in" tag floats over the sink, away from its line.

boxesw. Quiet; with the cabinet tool open two help cards take the lower third.
- estimator/framer, 01-03-model + 01-sheet: wall 1 shows three figures: panel "130.50 SF / 14.50 LF", tag on wall "126.00 SF", takeoff "14.00 LF / 126.00 SF"; nothing says corner vs centre.
- framer/homeowner, 02,03-model: dimensions inside the room read 14'0" x 10'0" beside "Kitchen 128 SF" (they are to wall centres, not said).
- finish carpenter, 02,03-model: box list is one unbroken row of 28 codes; "No run is started yet, so the boxes typed were not set" gives no next step.

bringw. Quiet, roomy.
- estimator, 06-sheet: after a price list ("5 prices read, 3 set: 2 not used", 04-model) and a prior estimate ("4 kept to compare", 05-model) the sheet still says "No line items or allowances" and shows neither; which 2 were unused is not on screen.
- builder/homeowner, 04,06-sheet: rows read "made-up-house.ifc, brought in on screen: made-up-house.ifc...", "South wall, type: 6 in wall", "a point inside it: E 15' 0\", N 10' 0\"", "the model has no level above this one".
- plumber/HVAC, 03-06-model: imported pipe, duct, beam carry no tag or key.
- all, 06-model: the "Ctrl+S" tip covers the x on the Next line.

buildw. Quiet, roomy.
- framer, 01-05-model: traced over a plan marked 30'-0", the walls read 29' 6" / 19' 6" (to centres, not said); figures sit on wall lines and break them.
- homeowner/builder, 03-05-model: only "East room 328 SF" is tagged; West room (on 03-06-sheet) has no tag.
- roofer, 06-model: hips orange, ridge magenta, eaves green, no key.
- builder, 02-06-sheet: "West room: 6 figures are not worked out / its outline counts on wall 1, wall 3, wall 4..."; "Floor 1, edge: outside face / by what its type is called, as laid".

cabinetsw. Plan roomy; cabinet tool's two cards take the lower third.
- finish carpenter, 05,06-model: "a run of 13 ft... 1.75 ft left to the corner" (trade writes 1' 9").
- finish carpenter, 08-model: bad box "Q99" gets a three-line message ending in an unrelated "F42" example.
- builder/framer, 01-08-model: the partition to come out is red dashed with a blue dashed line through it; no key, can't tell if something new goes there.
- homeowner, 01,05-sheet: "Living: 6 figures are not worked out / wall 1 is cut to wall 5, whose line or...".

carryw. Quiet, roomy.
- builder/plumber, 01-model: vanity and water closet overlap as the job opens, with no mark and no price/VIF pill, though 01-sheet counts 1 clash; it shows only once the vanity is selected (02,03).
- finish carpenter/homeowner, 02-05-model: vanity tagged "5.25 SF".
- builder, 04,05-model, 03,04-sheet: hand moves reported to sixteenths ("1' 11 15/16\" east", "E 8' 11 15/16\"").
- plumber, 03-model: the clash label sits over the two things it is about.

SOFTWARE WORDS seen: "values known" (every estimate window header); "type" ("South wall, type: 6 in wall"); "the model has no level above"; "~" before dollars.

### Group 2

26c group 2: FINAL REPORT

COMMIT: 904c4cf6 (hopeful-cannon-kng8eo and nifty-tesla-qmn44n both there at setup). Tree clean at end. Nothing committed or pushed.

README
- apt packages (README's list, plus the checks' list xvfb xdotool openbox tint2 x11-utils python3 python3-pil python3-openpyxl python3-numpy): worked.
- rustup installer: ran; rustup was already present, toolchain 1.97.1 had installed itself on the first cargo call.
- git clone: NOT repeated, the session was already cloned.
- cargo build (through tools/quiet.sh): ok, 801 s wall on 4 cores, 15 GB. 4 dead-code warnings in buildos-app (panels.rs: ALL, bring_button, bring_block, write_block) and a future-incompat note for proc-macro-error2 2.0.1.
- sixteen (161 s with the CLI compile), estimate, vif, clashes: rc 0. buildos alone: rc 1, as README says.
- xvfb-run -a cargo run -p buildos-app: stayed up until my 420 s timeout stopped it; warnings only.
- One stumble: "sixteen house.json" leaves an untracked house.json in the repo root (not ignored). I removed it.
- Not run: cargo test, tools/check.sh, tools/fetch-plans.sh, pip ifcopenshell.

RESULTS (tools/window-run.sh, all run 1, UTC 2026-12-26)
clashw PASS | d2 PASS | d4w PASS | d5w PASS | doorpickw PASS | draww PASS | dressw PASS | facew PASS | fieldw PASS
No failures. I read every picture each script took (byte-identical duplicates once). Picture paths are under demos/captured/. At most five findings a script, worst first within it.

clashw: model quiet on the small job; busy on the whole house (Layers panel takes about a fifth, "more below"). Software-ish words: "values known".
- Plumber/HVAC: hover card covers the air handler and duct it is about; the 3-clash card covers much of the house (clash/06-model, 07-model, clash/house/02-model).
- Plumber: one pipe is "3 in waste stack" on the card and "soil stack" in the list (clash/house/02-model, house/05-sheet).
- Estimator: two unexplained half-moon marks before every cost in the VIF list (clash/house/06-sheet).
- Builder: "connection 1 (duct): E 0' 0\", N 0' 0\", H 0' 3\"" and truncated open-item text mean nothing to a tradesman (clash/05-sheet).
- Homeowner: see-through house with many lines; 3D clash marks are bare crosses, the thin pipe unnamed (clash/house/02-model).

d2: quiet with room, except the long right panel in 07.
- Roofer: plane 1 quantity is "Unknown" on the sheet while the panel shows Quantity 283.9250 SF; reads as a contradiction (d2/07-model, 08-sheet).
- Estimator: the same long "Not in job cost ... no cost type ... no row of the recap" line repeats (d2/08-sheet).
- Builder: a black key glyph sits on top of "Eave out 6 in" / "Whole roof" (d2/03, 04, 06-model).
- Roofer: scrolled panel loses the thing's name; areas to four decimals, 283.9250 SF (d2/07-model).
- Homeowner: "Next: Add level · 1 of 9" on a house with walls and roof already (d2/01-model).

d4w: quiet; panel grows long with line items open. Software words: "schedule not built", "Carry lines".
- Estimator: the budget sheet shows a developer's note, "which cost code scheme this job is to follow is not settled", and "schedule not built" (d4/02-sheet).
- Estimator: message "North: allowance set to $28.00." drops /SF beside a card reading $11,739.36 (d4/05-model/06-model).
- Builder: "its lines are in no total until they carry it" is obscure (d4 right panel).
- Homeowner: "Price needs overhead and profit" / "Price needs both" is unclear.
- Builder: "Next: Add level · 2 of 9" on a built house (d4/01-model).

d5w: quiet at open; busy with Line items open (panel about 20%, "more below").
- Estimator: switched-off labor cell is clipped, "Off ($1,207.48)" shows as ")ff ($1,207.48)" (d5/11-sheet). A plain visual bug.
- Estimator: in Quotes, "Tinners Yard" $6,714.91 looks cheapest but covers only 2 of 4 lines (d5/05-sheet).
- Estimator: "with waste × factor" never shows the factor (d5 line detail).
- Roofer: quantities to four decimals, "861.5955 LB", "6.7082 hr" (d5 sheets).
- Builder: the house is a blank box; "Next: Add level · 2 of 9" (d5 model pictures).

doorpickw: window quiet; preview and placement clear. Software/jargon: "order factor".
- Architect: plan dimensions sit on the walls and the partition line strikes through "24' 0\"" (doorpickw/01-model, 02-model).
- Estimator: "order factor: 0.002088889 pail/SF", "0.0027 LB/SF" cannot be read or checked (doorpickw/01-sheet).
- Builder: the fields read "3 ft / 0 ft" before and "3' 0\" / 0' 0\"" after reopening; a "Sill height" field on a door (again/01-model).
- Estimator: recap "73 not priced" and "Rounding up ... 24.2158 worked out" hard to follow (again/01-sheet).
- Homeowner: "Price Unknown · 99 lines, no price" gives nothing to go on.

draww: quiet with room (3D house tiny in mid-window, draw/15-model).
- Plumber: a lavatory placed straddling the exterior north wall with no warning (draw/09-model).
- Architect: windows on plan are solid navy blocks, not a window symbol (draw/07-model on).
- Architect: open items read as developer text, "offered: the jamb nearer the wall's end", "swing: out (right of the wall's line)", "W 2' 1\", S 9' 3\" to ..." (draw/07-sheet, 10-sheet).
- Builder: "Where it came from: A frame" unclear (draw/13-model).
- Builder: "system" in "\"Steam\" is not a system a conduit goes on"; "0 of 9" counts from zero (draw/14-model, 03-model).

dressw: window quiet with room. Software words: "values known".
- Estimator: one wall, two areas at once: panel "Outside face 148.50 SF", its label "144.00 SF" (dress/close/02-model); 184.50 vs 180.00 (dress/one-each/03-model). Would not trust either.
- Builder: a red spike sticks up from the foot of the demolished wall (dress/close/01-model, 02-model). Looks like a drawing fault.
- Roofer: wide dark hip bands with a stub block proud of the eave corner, and the green eave line floating off the fascia (dress/close/04-model). The metal roof in one-each has no hip or ridge cap at all (one-each/01-model, 04-model; unpriced, but it reads as unfinished).
- Roofer/builder: an unnamed blue dash and grey square lie on the roof seen from above (dress/priced/03-model).
- Homeowner: the panel says "Where it came from: Brick veneer" / "Bare", which is a finish, not a source (close/02-model, one-each/03-model).

facew: window quiet with room. Words: "Face is off".
- Estimator: column "Face, one side" for a 40 ft outside wall shows 39.50 LF and 355.50 SF, measured to the centerline, while floor 1 is 40 × 26 = 1,040 SF to the outside (facew/03-sheet, 05-sheet).
- Builder: open item reads "traced by its face over the plan plan" (facew/03-sheet, 04-sheet).
- Builder: "Face is off: no wall of the plan lies under this point." reads as "a face is missing", not "the Face setting was turned off" (facew/06-model).
- Estimator: "West: 6 figures are not worked out / its outline counts on wall 1, wall 3, wall 4..." cannot be understood (facew/05-sheet).
- Architect: "25' 6\"" labels sit on the wall lines; the "E 54' 7\" S 16' 4\" H 0' 0\"" readout means nothing to a new user (facew/03-model, 01-model).

fieldw: quiet with room; the right panel grows tall with "Where it came from" open.
- HVAC/plumber: clash cards sit on the crossings and hide them, headed "ground", the level, not the clash (field/01-model).
- HVAC: after measuring, the card reads "12 × 8 duct and 2 in pipe / ● Known"; "Known" does not say they still clash (field/06-model, 07-model).
- Estimator: VIF list shows two half-moons before the one cost and "no dollars" on both clashes; top chip "5 VIF, the whole price" is unclear (field/01-sheet, 01-model).
- HVAC: the panel prints help and formula text, "the bottom, the center or the top of its section: where its heights are taken to", "true length × 2 × (its type's width ÷ 12 + ...)" (field/06-model).
- Builder: "Not tested" is five paragraphs of program caveats, "as its hand is not held" (field/05-sheet).

### Group 3

26c group 3 FINAL REPORT
Commit: 904c4cf6 (nothing committed or pushed; tree clean).

README
- Steps 1-3 worked as written on Ubuntu 24.04, 4 cores. First cargo build 14m 37s (README: about 15), target/ 5.9 GB. The build warns (dead code in buildos-app; future-incompat in proc-macro-error2).
- The clone line (claude/nifty-tesla-qmn44n) clones and gives 904c4cf6. I tried it in a scratch folder but built in the session's checkout (same commit).
- Not a bare machine: rustup was already there (installer warned of an existing settings file).
- "Try it" commands ran; the app opened under xvfb-run. "The checks" apt line, fetch-plans.sh and pip install ifcopenshell worked (pip warns about root).
- No place where the README had to be changed or worked around. NOT run: tools/check.sh, cargo test, demos/d1.sh.

RESULTS (all first run; no failures)
firstw PASS | fixes209w PASS | foundw PASS | gablew PASS | glassw PASS | house PASS | itemlibw PASS | itemneww PASS

FINDINGS FROM THE PICTURES (demos/captured/&lt;folder&gt;/)

firstw (folder first). Quiet, model keeps nearly all the window; sheet quiet. No software words.
- Estimator: model says "124 lines, no price", the sheet at the same step "83 lines, no price" (tab "Estimate 130") (06-model, 06-sheet).
- Builder: wall tags 40' 9" and 23' 5" (wall centres) over a drawing that says 41'-3" and 23'-11"; nothing says what is measured, reads as a bad trace (03-model, 04-model). "The walls just laid by Face · Other side" is hard to understand (03-model).
- Homeowner: "A new job, not yet saved. Next, at the top left, says where to start." is instructions about the screen (01-model).

fixes209w. Model quiet and roomy; item list + item panel together is wordy and crowded (c/01-model). Software words: "house.ifc written to b." (b/01-model); "inside the box of its sizes" (c/01-model).
- Plumber: the pipe table's SIZE column reads "Bend", "Fixture", "Equipment"; pipe is "1/2 in round"; a row is "not said · Bend · 2 EA" (b/06-sheet).
- HVAC: plan length tags and room names stacked over ducts in Utility/Bath (b/02-model).
- Homeowner: red "?" circles on door openings, no key (b/02-model); the "written to b." message reads cut off (b/01-model).
- Estimator: item panel carries long explanations ("Not typed here...", "what kind of thing it is", "Not priced: what is set down from it...") (c/01-model); a vanity's position is "W 38' 0 1/8", S 26' 8"", unusable in the field (a/01-sheet).

foundw. Model roomy; panel with line items open is a long wordy column. No clear software words; "7 drawn, no line" is the program's shorthand.
- Concrete: one wall, differing figures: tag "wall 1 160.00 SF", panel "Outside face 162.67 SF · Length 40.67 LF", forms "320.00 SF = 2 × face area" (i.e. 160), sheet "40.00 LF" (07-model, 08-model, 01-sheet). Quantities to four places: 66.6667 SF, 2.0576 CY, 3.9506 CY (06-model, 07-model).
- Builder: "Next: Draw the walls · 2 of 9" with an "Add level" button on a job whose walls are drawn (01 to 08-model). With the ground on, the foundation is a faint hairline rectangle in 3D (01-model, 02-model).
- Estimator: recap "ROUNDING UP / Bought whole 1 material sold whole has a line with no price / Concrete 7 CY, 6.3086 worked out / Unknown" is unclear (07-sheet).
- Homeowner: panel prints "NRMCA CIP 31: order 4% to 10%..." (06-model, 07-model).

gablew. Model roomy; line-item panel long and wordy. "Order factor" is arguably not a builder's word.
- Estimator: tag "216.00 SF" vs panel "Outside face 220.50 SF" for one wall (01-model, 02-model). "6.1716 bundle" at "$33.3333/bundle", "71.5542 SF", "0.20 roll" (04-sheet, 03-model). "5 VIF, the whole price" does not say what it means (01 to 03-model).
- Builder: change-of-assembly message is a four-line paragraph (02-model). After "Made a gable on edge 2" no gable shows from this side (04-model).
- Homeowner: only the priced wall is dressed; the others are blank grey (01 to 04-model).

glassw (folder glass). Quiet; Layers panel covers the lower right of the house when open. No software words.
- Finish carpenter: door panel "hand not said / its hinge is not said, and its swing is not said", three rows to say blank (08-model, 09-model).
- Builder: "Where it came from · A frame and a plain leaf" spills past the panel's right edge (08-model, 09-model).
- Roofer: orange, green and purple roof lines in 3D, no key on that window (01-model).

house. Quiet with the model large, EXCEPT two panels on top of each other. No clear software words.
- Plumber: the Layers panel lies over the picked system's panel, cutting off its "Runs" and "Pieces" figures (03-model, 04-model). "3 joins with no fitting · a run meets another along its length", "not said bend 2 EA" hard to read (05-model).
- HVAC: walking, a bare blue duct hangs below the ceiling in the open room, no soffit (08-model).
- Homeowner: roof off, a white wire cage stands at the corner with nothing to say what it is (05-model).
- Builder: plan has red "?" at five doors with no key, tags and room names over ducts (06-model, 07-model).

itemlibw (folder itemlib). First screen quiet; with the list and item panel open, two long columns, busy. No clear software words.
- Homeowner: list names are codes (B36, BLB36, DB18, F3, LS36, T1884) (03-model, 04-model); the placed vanity is a speck, hard to see or check (02-model to 05-model).
- Finish carpenter: "Drawn as · What its name says" is an odd choice to offer (03-model).
- Builder: "bench items.csv written to job." reads oddly (05-model).

itemneww (folder itemnew). Quiet with room. No software words.
- Estimator: after renaming to "Wall oven, single" the sheet's source line still says "Wall oven, 27 in: typed in the window" (05-sheet).
- Builder: the New item form takes Kind as typed text ("equipment"), with "like 29 in" as the hint (01-model).
- Homeowner: the oven set down is too small on screen to read (03-model to 05-model).

### Group 4

26c group 4 FINAL report, part 1 of 1
Commit 904c4cf6 (detached from claude/hopeful-cannon-kng8eo). Nothing committed or pushed; tree clean.

README
- Step 1 (apt) and step 2 (rustup) ran as written. rustup was already on the container; it fetched 1.97.1 as the README says.
- Step 3: `cargo build` exit 0, 15m15s on 4 cores ("about 15 minutes" is right). 4 dead-code warnings in buildos-app (model.rs:81 WriteOut::ALL; panels.rs bring_button, bring_block, write_block).
- NOT run: the README's `git clone` line (I used the given checkout; it names claude/nifty-tesla-qmn44n, not compared with this commit), `cargo run -p buildos-app` by hand, `cargo test --workspace`, tools/check.sh.
- "The checks" apt line, fetch-plans.sh, pip install ifcopenshell (root warning only) all worked.

RESULTS (tools/window-run.sh)
itemsw      FAIL (run 1 and run 2)
jobcountsw  PASS
layoutsw    PASS
lettersw    PASS
lightw      PASS (pictures 05-10, the Sun card, sit behind SUN= in the script: not taken, not read)
moneyw      PASS
movew       PASS
navw        PASS (run 1, 44 min)

FAILURE: itemsw
Line: "FAIL: the window did not say: “ducts”: the house of “ducts” as 3 parts in one glTF file, in meters, up as the format has it"
The window said: "ducts.glb written to two. | The house of “ducts” as 3 parts in one glTF file, in meters, …". The script still builds its expectation from the command line's "wrote X:" lead-in; the window's "&lt;name&gt; written to &lt;folder&gt;." head came in 341ae7a (473M) (git log -S on bring.rs). Likely an expectation left behind. Everything before it passed (job read back, IFC no fault, workbook, lenses, glTF byte-equal to the CLI's). What follows that line in the script did not run.
Last pictures, demos/captured/items/04-model.png and 04-sheet.png: the vanity selected on a 96 SF slab, message "job PM report.xlsx written to tmp.…" with "5 earlier"; sheet on Takeoff, floor "Not priced", Open items 6.

FINDINGS (passing scripts; worst first; at most five a script)

jobcountsw — quiet, model has room; with tool chest and item panel both open (03) they take about 40% of the width.
 builder: 03-model, the top message's "More" is clipped to "Mor" at its right edge.
 estimator: 01-sheet "…they are in no line and no total above", with no total above; the button "Priced as" does not say what it does.
 estimator: 02-model "Not in the job: 191 assumed, 177 unknown" cannot be understood.
 homeowner: 03-model "On the bench", "starter shape", "enamel, box / steel, box"; "Work" row with no value.
 words: "bench", "starter shape", "blocks".

layoutsw — model quiet with room; sheet calm.
 homeowner: 01-model, a red dashed wall with no word or key saying what red means.
 homeowner: 01-model "5 VIF, the whole price" and "2 drawn, no line" cannot be read.
 estimator: model says "needs overhead and profit" (01-model), Compare says "needs markup" (04-sheet): two words for one thing.
 estimator: 04-sheet, 05-sheet, 09-sheet put file names in the columns and list ("(addition-12)", "addition-12-ft"); the difference column's head runs four lines.
 builder: 01-sheet Open items cut mid-sentence: "wall 1 is cut to wall 5, whose line or…", "Living: 6 figures are not worked out".

lettersw — quiet at every size; at 720x520 the plan and sheet are tight.
 estimator: a/01-sheet, a/02-sheet at 720x520 show the recap only to Overhead: no Price on the first screen.
 builder: b/01-, b/02-, b/03-sheet the "Job cost" row is sliced through mid-letter by the message band at the foot.
 framer: a/01-model plan: dimension labels sit on walls and each other, only Living room is named, red "?" circles unexplained.
 homeowner: a/01-model, b/01-model top right is a bare "$468,084.30" with no word "Price" (the wide window has it).
 builder: b/03-model "Tool chest: No items yet. Import the Sample catalog" on the sample whole house.

lightw — very quiet (all panels put away).
 plumber / electrician / HVAC: 04-model lines in cyan, purple, red and blue with no key; ducts run over room names; "40' 0"" and "10' 0"" sit inside rooms over ducts; red "?" at doors unexplained.
 finish carpenter: 02-model, 03-model the middle upper window's top sash has vertical bars only, no horizontal muntins, unlike its neighbours.
 roofer: 03-model the hip cap ends in a black block at the eave corner; no drip edge or gutter shows.
 estimator: 01-sheet (03 too) "Labor None, Fabrication None" on a whole house: would not trust it without being told labor is inside Subcontract.

moneyw — quiet; the roof panel is long ("more below").
 roofer: 02-model measuring one eave turns "5 VIF, $71.55" into "6 VIF, the whole price"; 03-model after every check it still says "1 VIF, the whole price": cannot tell what is left or why it is the whole price.
 estimator: 06-model overhead typed as 200 % shows only "overhead set to 200.00 %."; the warning ("If 20.00 % was meant…", per the script) is behind More.
 builder: 04-model wall 1 reads 216.00 SF on the label and 220.50 SF "Outside face" in the panel; "Cost Unknown" beside a $432.00 line.
 estimator: 04-sheet the labor line "Hang the board" lands under "NO DIVISION".
 estimator: 03-sheet, 06-sheet "14/15 divisions with no line" jammed against "Price so far".

movew — quiet, plenty of room.
 estimator: 04-model/04-sheet moving one wall 4 ft takes values known 198 to 79, assumed 9 to 128, VIF 1 to 8; the screen says "Moved wall 2 4 ft east." and nothing about that (at least not before "More").
 framer: 01-model a heavy dashed line runs across the middle of the plan through "Inside 364 SF", and a grey band rings the house; neither is named; the 16' 0" labels sit on the dashed line.
 framer: 02-model wall label 144.00 SF vs panel "Outside face 148.50 SF".
 builder: 02-model "Where it came from: Bare" means nothing.
 estimator: 01-sheet all 9 line items "in no division"; the overhead and profit notes are crammed between rows.

navw (model pictures read at half size, four to a page; the three strips and both distinct sheets read) — quiet, room; clean.
 electrician: a/03 to a/09, b/02 the power run comes through the face of the receptacle, and with See through on there is no wall or stud to place it by.
 plumber: a/03 to a/05 the kitchen sink hangs with no counter or cabinet; the drain sits beside the basins; a black dashed line from the sink is unexplained.
 finish carpenter: e/01 to e/11 the door panel says "not said" four ways ("hand not said", "Its hinge is not said, and its swing is not said"), and "Where it came from: A panel door" is not a source.
 estimator: a/03 the receptacle's label reads "0.03 SF".
 homeowner: h/01, h/02 the view ends filled with siding or bare ground with nothing to say where you are.

Seen and not sure of: navw e/08-model has one small dark mark on the siding above the door.

### Group 5

26c group 5: FINAL REPORT. Where this differs from my interim messages, this stands.

COMMIT 904c4cf6 (both branches at it). Nothing pushed, committed or changed in the tree by me.

README
No stumbles. apt line, rustup line (container already had rustup; it installed over it, the repo's toolchain 1.97.1 came by itself), clone line (checked in a scratch clone), build, both windows under xvfb-run, sample-house verbs, window-test apt line and tools/fetch-plans.sh all worked. First build 12m18s (4 cores, 16 GB), one future-incompat warning (proc-macro-error2). `buildos` with no verb exits 1, as the README says.
NOT run: cargo test --workspace, tools/check.sh, pip install ifcopenshell.

WINDOW RUNS (all passed on run 1; no failures)
pagew PASS | planw PASS | pricedw PASS | quantityw PASS | quietw PASS | renow PASS | roadw PASS | roofw PASS

Pictures: all opened. 31 of them (11 quiet sheets, 20 renow/multi) were read as reduced contact sheets. Paths are under demos/captured/.

FINDINGS

pagew. Quiet, with room. Words: "VIF list", "More: Takeoff".
- Estimator/builder: Page 2 and Page 4 (FLOOR PLAN) thumbnails are blank white; Pages 1 and 2 "no title read"; name box "usda-7213.pdf, 1". pagew/02-model
- Builder: "The drawing usda-7213, page 4: its page is read." and its "More" say nothing; the plan opens small. pagew/03-model
- Estimator: open items unreadable: "corner on the plan: E 0' 0\", N 0' 0\"", "its lower-left corner put at the plan's corner; not yet lined up..." (cut off). pagew/03-sheet
- Estimator: "1 value known, 3 assumed" before anything is drawn; "Ground, elevation: 0 ft, and 1 more for the same reason". pagew/01-sheet

planw. Model mostly quiet; the "Drawing" panel stays and is wordy. No other software word noted.
- Builder/estimator: pointer readout "Plan 34' 8\" E 55' 2\" N 28' 0\" H 0' 0\" On the an…" runs past its panel into the drawing. plan/05-model
- Builder: Layers pop-up covers the Drawing panel and cuts "Not read from it"; "Systems"/"Building" headings with nothing under them. plan/01-model, plan/made-up/03-model
- Builder: while walls are drawn the right panel still talks about the scan ("it is a scan (1 picture and no drawn lines)...") and says nothing of the wall. plan/06-model, 08-model
- Estimator: 23.92 LF where the plan reads 23' 11"; "Wall 1, type: 6 in wall, and 8 more for the same reason"; job name cut "Traced from USDA Plan No....". plan/06-sheet

pricedw. Model quiet; estimate sheet dense, "Unknown" repeated down it. Words: "VIF".
- Framer/estimator: "Priced as" for 4 walls "Outside, 6 in" offers Basement wall, Foundation wall, Interior partitions, "Take down a partition". pricedw/a/03-sheet
- Estimator: open items unreadable: "its outline counts on wall 1, wall 3, wall 4...", "Living: 6 figures are not worked out", "by what its type is called, as laid", reason "made-up", "Door 1, hand: hand not said". pricedw/a/01-sheet
- Homeowner: Recap all "Unknown", "ROUNDING UP", "30.1218 worked out", "129 unknown", chip "22 drawn, no line 76 lines, no price". pricedw/a/04-sheet, a/04-model
- Builder/finish carpenter: two large red "?" circles cover the doors. pricedw/a/07-model
- Electrician: "Receptacles of Living: 7 EA" is counted, but none is drawn and divisions 15/16 have no line. pricedw/a/01-sheet, a/06-sheet

quantityw. Quiet.
- Estimator: quantity 198.00 SF with no formula on the line; "face area × 1.1" is only in the model's panel. quantityw/02-sheet
- Builder: the error is one long block listing every figure name, ending "...and is not a value entered on the line." quantityw/03-model

quietw. Quiet, the model keeps most of the window; at text size 3-4 on 1366x696 it is tighter. Words: "VIF", "cost impact", "values known".
- Estimator/mason: two areas for one selected wall on one screen: tag "south wall 329.99 SF", panel "Outside face 334.99 SF" (quiet/w/02-model); "wall 2 144.00 SF" vs 148.50 SF (quiet/a/01-model). The highlight on the south wall outlines only the ground storey.
- Builder: on 1366x696 the dock loses Roof at text size 3 (quiet/s/03-model) and Floor, Room and Roof at size 4 (quiet/s/04-model).
- Estimator/homeowner: Price $468,084.30 beside "264 unknown", and the Recap says nothing of what the price leaves out; "Labor None". quiet/s/01-sheet
- Builder: "6 VIF, the whole price" does not read; "0 of 16 with work; 4 line items in no division". quiet/a/01-model, a/01-sheet
- Finish carpenter: a selected window gives only "Opening 25.00 SF", no width x height. quiet/r/02-model

renow. Quiet in the model; the wall panel is wordy, and long once "Where it came from" is open. No software word beyond "VIF".
- Builder: "Wall 5 is bearing and comes down: ... a beam, its posts and their footings... None of that is in this price" shows only in the wall's panel under "Where it came from"; the estimate sheet says nothing of it. renow/multi/06-model, multi/06-sheet
- Estimator: a wall marked to demolish gets no demolition quantity or line, and nothing on the sheet names it as unpriced demolition. renow/04-sheet, multi/05-sheet
- Plumber: "a 2 in drain" entered in a wall that comes down shows in that panel; the sheet's recap is unchanged and does not mention it. renow/multi/08-model, multi/08-sheet
- Estimator/mason: tag "wall 1 216.00 SF" vs panel "Outside face 220.50 SF". renow/06-model
- Homeowner: in 3D the demolished partition's red dashed outline draws through the front brick wall, as if the front wall were being cut. renow/11-model

roadw. Quiet until a wall is selected; then the right panel is a long column of small formula text. Words: "VIF", "Extension".
- Homeowner/estimator: "Price so far" falls from $4,244.84 to $3,280.42 when wall 1 becomes brick; the only note showing is "Saved." road/07-model
- Estimator/mason: tag "wall 1 180.00 SF" vs panel "Outside face 184.50 SF" (the brick is taken at 184.50). road/07-model, 07-sheet
- Builder: a black key letter "U" sits on top of the "Labor on or off" button and hides the word. road/08-model
- Estimator: under "By item", "Brick veneer" and "Brick ties and flashing" name no wall or place count. road/07-sheet
- Estimator: the same sheathing reads "24.22 sheet" on one view and "24.2158 sheet" on another. road/04-sheet, road/06-sheet

roofw. Quiet; with a plane selected the right panel is dense. Words: "VIF", "Extension".
- Roofer: orders are not whole: "To order 13.0711 sheet", "13.1187 bundle", "0.42 roll" (the recap's "39 sheets" is elsewhere). roofw/02-model, 04-sheet
- Roofer: the rate typed as 2 hr/SQ reads back on the line as "at 0.02 hr/SF". roofw/05-model (note), 05-sheet
- Roofer/homeowner: the shingles in 3D read as speckle or gravel, not courses. roofw/02-model
- Builder: "Add doors and windows · 4 of 9" reads as step 4; the number went 3 to 4 when the roof was added and the named step did not change (it counts steps done). roofw/eaves/01-model, eaves/02-model
- Builder/homeowner: "5 VIF, the whole price" does not read. roofw/03-model

Done; stopping.

### Group 6

26c group 6: FINAL report.

COMMIT 904c4cf6. Nothing committed or pushed; tree clean.

README: the apt line, rustup, cargo build (13m59s, 4 cores), cargo run -p buildos-app under xvfb-run (up until my timeout stopped it, no panic), the sample-house verbs, the checks' apt and pip lines and tools/fetch-plans.sh all worked as written. Not exercised: git clone (used the checkout already here, hopeful-cannon-kng8eo; README names nifty-tesla-qmn44n). rustup was already on the machine. cargo test and tools/check.sh not run.

RESULTS
roomlinew PASS
saidw PASS (48 min)
scalew PASS
scanw PASS
screensw FAIL (run 1 and run 2)
shapebenchw PASS
sheetsw PASS
shinglew PASS
All passes on run 1.

FAILURE: screensw
Line: "FAIL: the taken job is, byte for byte, the job the command line makes by drawing the same wall and door" (same in both runs; its other checks ok). Last pictures of that part, screensw/f/02-model and f/03-model, show the recovered wall and door, then "Saved.": nothing looks wrong.
Cause seen: I ran part f again through window-run.sh (ONLY=f, STATE kept, separate WINDOW_RUN_OUT; failed both runs again) and compared the two job files. The only difference: the window's door has "hinge" (value "first", source "offered: the jamb nearer the wall's end", Assumed) and "swing" (value "right", "offered: the side it was set from", Assumed); the script's command-line `door` call sets neither. An expectation left behind.

PICTURES: I read roomlinew, scalew, shinglew. Sonnet helpers read all of saidw, scanw, shapebenchw, sheetsw; I spot-checked the main ones. screensw (failed): only f/02, f/03.

roomlinew
- Estimator/framer: the wall marked demolish (wall 2, 16 LF) has no mark on its Takeoff row and is counted in "Walls, total 120.00 LF / 1,080.00 SF" (01-sheet and all later).
- Estimator: "Living: 6 figures are not worked out" while the Living row shows its figures (01-sheet).
- Builder/homeowner: the red dashed outline (the demolished wall) has no label; the blue room line lies on top of it (03-model).
- Builder: "Den" sits on the plan with no area and no Unknown mark, unlike its neighbours (04-model).
- Estimator: rooms 368.12 + 182.12 show a total of 550.25 (03-sheet).
Window: quiet, room.

saidw
- Finish carpenter: the Cabinets tool shows three messages at once that disagree ("No run is started yet...", "This job has no cabinet boxes to set. Import the sample catalog first", "Click a wall's face... Then type the boxes"); at 720x520 and 1024x768 they cover the south wall and its dimension (s/02, f/02; also t/02, w/02; n/05 asks for a wall's face on a job with no walls).
- Framer: "2 clashes", the right-hand cross is on the duct with nothing crossing it; the VIF list names the Ridge beam, which the plan does not draw (n/09-n/12).
- Concrete: four 8 in foundation walls show in 3D as a hair-thin white outline; "Next: Draw the walls" though drawn, with an "Add level" button beside it (g/01).
- Estimator: empty job says "No VIF: every value that can be measured is Known" under a header of "0 values known" (n/02-sheet).
- Plumber/HVAC: duct and pipe tagged "ground" hang above the ridge and the walls read as a dark band on the ground; this is the See through state on a made-up crossing, but reads wrong cold (r/01-model).
Window: quiet at first; cramped with Cabinets at small sizes, busy with item list plus item panel (w/08, where "More" is clipped to "Mo").
Words: "snap to", "drop it on this window", "Tab to the next. Enter", "Bench", "starter shape", "Layers", British "timber"/"worktop".

scalew
- Builder: after a level is added, the same drawing shows under "Upper" and Next says "Set the drawing's scale" again; nothing on the plan says which level the drawing belongs to (05-model).
- Homeowner: "Made-up-plan, corner on the plan: E 0' 0", N 0' 0"" means nothing to them (03-sheet).
- Builder: "1/4" = 1'-0"" is letter-spaced apart in the message (03-model).
- Estimator: the "Estimate" button is lit while the sheet shows Takeoff (01-sheet; also roomlinew).
Window: quiet, room. Words: "its page is read ... to snap to".

scanw
- Builder: the warning reads only "If that is not the size of the house, choose the other measure at the head of the list..." with no size, no scan name and the list shut; under it "It is lying on its side: stand it up" on a scan whose only doubt was the measure (13-model; helper traced the button to crates/app/src/bring.rs).
- Builder: "no point of it is at that height: nothing to draw" names no height (11-model, 12-model).
- Framer: an unlabeled solid gray square at the scan's corner reads as a post or pier (04-model on).
- Framer: two scans lie over each other in one gray; cannot tell which to trace (10-model to 12-model).
- Estimator: "1 value known", "27 assumed", "VIF list 6", "Open items 10" do not reconcile on screen; scan rows cut off at "(measured in meters..." (13-sheet, 15-sheet).
Window: quiet, room. Words: "file", "folder", "this window", "Activity log".

shapebenchw
- Builder/estimator: wall 1's tag says 200.00 SF, its panel "Outside face 205.00 SF"; nothing on the tag says it is another measure (d/01-model, d/02-model).
- Finish carpenter: block field shows "height - min(40 mm, 0.06 * height)" on an inch job; block list reads "timber, box" two or three times over (a/02, c/01, c/02).
- Finish carpenter: with the new front panel, bits of the door pulls show through it (b/02, b/03, c/02).
- Estimator: the assembly-change message is a five-line paragraph; "(2 of them had no price yet)" is hard to tie to what came off (d/02).
- Homeowner: message text runs under its "More" link, clipped to "Mo"/"Mor" (a/01, c/04).
Window: plan screens quiet; bench screens busy, item list and item panel take about 40% of the width.
Words: "min(... * height)", "Form", "There when", "worktop", "timber".

sheetsw
- Builder: Tool chest says "No items yet. Import the Sample catalog" on the fully priced sample house (1600/04, 1366/04).
- Estimator: Recap shows Labor "None" and Fabrication "None" on a 16-division house, with no word on whether labor is inside another figure (1600/01-sheet). Sums check.
- Builder: at 1366 with the largest lettering, Getting started shows only the ticked steps; the one open step is under "more below", a blue sliver (1366/07).
- Mason/framer: in Move, what is being moved is a short blue stub with a small square below the house, no name (1600/11, 1366/11).
- Homeowner: "93 VIF, $27,003.44 cost impact" is not explained on the first screen; the sheet says "$20,146.70 of it Assumed" (1600/01).
Window: quiet, room; tighter at 1366 largest lettering. Words: "Database", "Activity log", "Orbit", "Pan", "Right-drag".

shinglew
- Estimator: three counts for one roof: message "14 line items added. 14 not priced", price chip "12 lines, no price", Recap "10 not priced" plus "2 not priced" (04-model, 04-sheet).
- Estimator: "Bought whole: 1 material sold whole has a line with no price; 1 has a line with no quantity, not in this" cannot be parsed; "80.35 hr more on 2 lines" does not say more than what (04-sheet).
- Homeowner: "Next: Import a drawing and set its scale" on a house already built and roofed (01-05 model).
Surface 1,408.72 SF and hips 22' 6" check by hand.
Window: quiet until the roof panel opens with 14 line items; then dense at the right, model still keeps most of it. No software word seen.

### Group 7

26c group 7: FINAL REPORT. Commit 904c4cf6 (tree clean, nothing committed or pushed).

README (Ubuntu 24.04, 4 cores): apt step and rustup step ran as written (rustup was already on the box, so it updated it; 1.97.1 fetched itself). `cargo build` rc 0, 13 min 11 s. sixteen/estimate/vif/clashes/no-verb ran as written. `xvfb-run -a cargo run -p buildos-app` ran to my 420 s timeout, no panic (not looked at). Checks packages and tools/fetch-plans.sh ran. NOT run: the README's git clone line (used the checkout given), pip ifcopenshell, tools/check.sh, cargo test. No stumbles.

RESULTS (each PASS on run 1): thingsw PASS (17 min), toolsw PASS (4), tracew PASS (28), tradesw PASS (15), turnw PASS (5), vocab1w PASS (14), vocab4w PASS (40), waysw PASS (11), wholejobw PASS (8). No failures.

How pictures were read: most on contact sheets at 40-62% size, the ones behind a finding mostly at full size; byte-identical pictures once.

FINDINGS (worst first)

thingsw
- plumber, homeowner: kitchen sink lies on the floor against the wall (set down with no height; the panel by contrast hangs at its height). 04-, 05-, 06-model.
- estimator, plumber: water heater picked is tagged "3.36 SF"; a footprint area means nothing for equipment. 08-model.
- electrician: on the bench the three size marks (1/2 in, 2 3/4 in, 4 1/2 in) are drawn on the floor well away from the receptacle; cannot tell what each measures. 09-model.
- builder: the bench is crowded (Items list, side panel, message, dock) and wordy: "This item: 3 assumed, 2 unknown" does not say which two; "A starter shape is kept as the job's own before it is changed..." 09-model.
Quiet and roomy 01-08; 09 busy. Software words: "starter shape", "blocks", "enamel, box", "Box", "bench".

toolsw
- finish carpenter: hand is said as "left from the push side (the wall's first end)" and "to the north (left of the wall's line)", not LH/RH. 06-sheet.
- finish carpenter, builder: plan doors carry no size; 3' 6" and 2' 8" cannot be read off the plan. 05-, 06-model.
- builder: "Saved. What is being typed is not in it yet: Enter sets it." reads as a riddle; "it" is not named. 06-model.
- homeowner: coordinate strip "E 21' 8" S 9' 0" H 0' 0"" unexplained. 02-model.
Quiet, roomy. Software words: "first end", "wall's line".

tracew
- framer, estimator: wall figures on plan (30' 6", 16' 5 15/16") do not say centerline or face, on walls set by Face; and a scan trace is given to 1/16 in (15' 11 15/16" beside 16' 0 1/16"), which I would not trust. 04-, 05-, 08-model.
- estimator, concrete: AREA column: ground "floor 1" 526.95 SF reads as outside of walls, upper "floor 1" 479.96 SF as wall centers; nothing on the sheet says which is which (call 455 is slabs; lead to judge the upper). again/02-, again/03-sheet, 08-sheet.
- framer: Open items line "Wall 1, wall line: W 0' 3 3/8", S 0' 2 15/16" to E 30' 2 9/16", S 0' 3"" cannot be read as a place. 04-, 05-sheet.
- builder: Next line reads "Add doors and windows · 3 of 9" and then the same words "· 4 of 9"; also no doors have been added. 07- vs 08-model.
- homeowner, builder: scan message "198,325 points, measured in meters" on a US job. 02-model.
Quiet, roomy. Software words: "points", "On the angle" is odd but not software.

tradesw
- HVAC: with All back on, a short blue duct piece sits on the outside of the roof slope beside the vent, as if the supply duct pokes through the roof. 14-model.
- electrician: "power, size not known" / "lighting, size not known" repeated on about ten tags; the view is mostly that sentence. 09-model.
- plumber: in Plumbing view the pipes are hair-thin under glass and the tags sit in a pile off the runs; which tag is which pipe is guesswork. 07-model.
- framer: tag "joists: direction not said" floats by a post with no word of which floor or what to do. 10-model.
- estimator: top bar "Price so far ... 3 drawn, no line  3 lines, no price" is cryptic; Recap shows Labor "None" on a house with 480 hr supervision, which I would question. 06-model, 16-sheet.
Model window quiet with Layers shut; with Layers open a 40-row panel down the right side, busy. Words: "Layers", "Pin" (acceptable); none plainly software.

turnw
- electrician: the panelboard set by a click stands through the wall face; it shows as a small red fill with no word ("Set one down on Ground."); only the estimate window says Clashes 1. 02-model.
- electrician: panel tag reads "0.42 SF" (then "0.56 SF"), meaningless for a panel. 02-, 04-model.
- electrician: on plan the panel is a bare sliver, no panel symbol; turned, it is barely visible under its own tag. 03-model.
- builder: "Imported the catalog "turned items": 57 items read, 1 set on the job." does not say the placed panel changed from 15 in to 20 in. 04-model.
Quiet, roomy. No software words.

vocab1w
- builder: Import: Drawing sheet is very small grey text with "Up to the folder above", "Or type its name" and a typing box; a veteran would not read it easily. w/07-model.
- homeowner: Import's first rows mix "Any file", "Drawing", "Price list" with "Sample assemblies", "Sample catalog"; samples read as his own files. w/02-model.
Quiet, roomy. Software words: "folder", "Database", "Activity log".

vocab4w
- plumber, estimator: a lavatory's "Set in place" line from the sample assembly is under DIVISION 11 Equipment, not 15 Mechanical. (Its "item itself" in Div 7 was typed by the script, not a finding.) q/01-sheet.
- estimator: VIF list rows carry two Assumed half-circles side by side before the cost, unexplained; rows read "door (door)", "west door (door)", "heat pump (equipment)". h/02-sheet.
- estimator, builder: "the line is made of the element's material, and the element does not say what it is made of" in Recap, panel and Quotes; "extension  order × unit cost", "quantity × factor". u/06-, u/07-sheet, u/06-model.
- plumber: lavatory tagged "3.00 SF". q/01-model, u/06-model.
- builder: foot of the clash list is five long lines of what is not tested ("walls and floors are not tested against each other, nor wall against wall, nor floor against floor...") against call 297's short words. h/05-sheet.
Model quiet; estimate window dense but has room. Software words: "element".

waysw
- homeowner, HVAC: walking inside, a supply duct hangs bare below the ceiling across a finished room. c/03-model.
- homeowner: Walk shows only "On foot. More"; nothing on screen says how to move or get back. c/03-model.
- builder: small window at text size 4: the price chip loses the word "Price", a bare "$468,084.30". d/01-, d/02-model.
- builder: same size, the wall fields or the Tools sheet cover most of the plan being drawn on. d/02-, d/03-model.
Quiet at the opening size; cramped at the small window with text 4. No software words beyond "3D".

wholejobw
- estimator, builder: in 3D the imported sheet is pale on pale; lines and "30 ft" can hardly be read, and before walls it looks like a blank card. 01-model, 02-model.
- homeowner: Open items "its lower-left corner put at the plan's corner; not yet lined up..." cut off and unclear. 01-sheet.
Quiet, roomy. No software words.

END of report.

### Group 8

26c group 8 — FINAL REPORT, part 1 of 2 (part 2: findings for trimw onward)

COMMIT 904c4cf6. All eight PASS, each on its first run. git status clean; nothing committed or pushed.

README STUMBLES
1. The "Install on Linux" apt line alone is not enough for window demos: my first call (pricedcardw gableendw trimw) failed all three, both runs, with "needs xdotool, which is not installed". The second apt line, under "The checks", fixed it, plus tools/fetch-plans.sh for plan demos. Those setup failures are not in the results below; the reruns are.
2. rustup step not needed (cargo already there). The README clone line gives the same commit; I used the existing checkout.
3. First cargo build 12m05s on 4 cores, rc 0 (buildos-app 4 warnings). "Try it" verbs worked; the app ran under xvfb-run until my 90 s timeout.

NOT RUN: tools/check.sh, cargo test, the gates, ifcopenshell, a build from a separate fresh clone.
PICTURES: many duplicates or near-duplicates not opened one by one, notably twoplansw's later model pictures (sessions a, b, d, e, g in part), some pricedcardw, trimw, fixes197w and pricew sheets, and doorhandw again/ sheets. Several read as reduced contact sheets.

RESULTS
pricedcardw PASS | gableendw PASS | trimw PASS | pricew PASS | startw PASS | fixes197w PASS | twoplansw PASS | doorhandw PASS
No failure particulars.

FINDINGS (worst first; files under demos/captured/)

pricedcardw — model window quiet and roomy; the estimate window's Open items list is dense.
ESTIMATOR: pricedcardw 05-sheet: Recap "Rounding up" rows (sheathing, weather barrier, gypsum) read "Unknown"; quantities to 4 decimals (18.5625 sheets). 03-sheet: Open items shows "0.002088889 pail/SF" and cuts off source citations.
BUILDER: 03-model: after the first priced wall the message says only "Added wall 1, 20' 0\" long."; "priced as" is behind More. 07-model: door swing overlaps the 20' 0" dimension.
FINISH CARPENTER: 09-model, 10-model: a window on plan is a solid navy block, not a window symbol.
HOMEOWNER: 09/10-model: "5 drawn, no line · 64 lines, no price" is cryptic.

gableendw — quiet, mostly bare model.
ESTIMATOR/BUILDER (worst): gableendw 04-west-bare.png (also 03): tag on the model reads "wall 4 144.00 SF", the panel says Outside face 148.50 SF (Length 16.50 LF, Gable 40.22 SF). The script does not check the tag.
ROOFER: 06-shed-home.png: stray white line across the roof plane just under the ridge.
HOMEOWNER: 01, 08: brown, green, magenta, orange edge colours with no legend; black square on "Plane 1 262 SF 6:12" means nothing.
BUILDER: 04: "Systems" heading in Layers with nothing under it.
(Step counter "Add the floor and name the rooms" is 5 of 9 here, 4 of 9 in pricedcardw.)

### Group 8

26c group 8 — FINAL REPORT, part 2 of 2

trimw — quiet; the Layers panel (01, 04–07) covers part of what is being looked at.
FINISH CARPENTER/ROOFER: trimw 03, 05, 07, 09, 10-model, Trim off: a white gutter-like bar hangs at the eave with a dark gap behind it, reads detached. 03, 09, 10: small light streak in the ground shadow (about x420-460, y770).
BUILDER: 08-model: View panel row "Sun" has no control or value.
ESTIMATOR: sheets: Recap all Unknown; long wordy "Nothing is priced on 3 things that could be (...)" line.

pricew (dir price) — wall panel with 20 line items is long and dense; model still the majority.
ESTIMATOR (worst): price 03–08-model: tag "wall 1 180.00 SF", panel Outside face 184.50 SF. Also, worth a check, not proven wrong: the framing labor row works on 216 SF while the brick rows use 184.50.
BUILDER: 03-model, d/01: assembly list says "20 lines", the Priced as list and panel say "20 line items".
ESTIMATOR: 07-model: price strip says it needs overhead and profit while Cost is Unknown. 08-sheet: "Labor on" button cut at the bottom edge.

startw — first screen quiet and roomy.
BUILDER (worst): startw 03, 06-model: walls typed 24 ft and 30 ft set by Face are labelled 23' 6" and 29' 6" with nothing saying those are center lines (the script says outside faces are 24x30, call 487).
ESTIMATOR: opened/02-sheet: "7.0875 sheet"; "Headers 0.00 LF ... $0.00" lines with "the line's quantity is 0, so it comes to nothing".
BUILDER: opened/01, 02: "15 VIF, the whole price" is cryptic. opened/01: long import message covers the door swing.
CONCRETE/HOMEOWNER: 05-model: ground grid lines show across the slab.

fixes197w — a/b get cramped with tool chest and item panel both open (a/04, 06): two tall panels squeeze the model. Rest quiet.
ESTIMATOR (worst): fixes197w c/09, c/10-model: tag "wall 3 126.00 SF", panel 130.50. d/02, d/03-model: tag "wall 1 200.00 SF", panel 205.00.
BUILDER/HOMEOWNER: c/01–10: large red "?" circle on the door, nothing on screen says what it means.
BUILDER: b/01-model: the message's "More" is clipped to "Mo".
ESTIMATOR: b/03-model: "Vanity, 36 in" is now 48 in wide, name unchanged (script says intended).
ESTIMATOR (words): a/05-sheet "Water heater, 50 gal: "Water heater, 50 gal": it is priced from the price list under ..., and the price list has no price for that item yet" is long and says the name three times.

twoplansw — quiet and roomy in both windows.
ELECTRICIAN/PLUMBER/HVAC: twoplansw a/02-sheet, b/01-sheet: the second window's plan has coloured runs with no legend, room names or dimensions (the model window's plan has names and dimensions); at whole-house size runs pile up at the utility room.
HOMEOWNER/BUILDER: a/02, a/05, b/01: red "?" circles on every door, unexplained.
BUILDER: c/03-sheet: zoomed left pane shows only a wall, a window and a duct end, nothing to say where in the house it is.
BUILDER: e/tabs3-sheet, e/narrow-model: job name cut to "Sample whole house (not a..." / "Sample whole house...".

doorhandw — quiet, very roomy.
FINISH CARPENTER (worst): doorhandw 05-model: Swing caption reads "entered on screen; not yet checked against a drawing; found as drawn (checked on site)": not checked and checked in one line.
FINISH CARPENTER: again/09-model with again/11-model: door 5's panel says "hand not said / not said", yet 3D draws it with a knob on one side, as if the hand were settled.
HOMEOWNER/BUILDER: 04, 05-model: "RHR (hardware), left hand (yard), hinges right from outside, swings out": right and left in one line, long; "(the wall's second end)", "right of the wall's line" are program talk, not a builder's.
BUILDER: 04, 05, again/11: "Where it came from" shows "A frame and a plain leaf" (an assembly, not a source; a wall shows "Lap siding" there), and its chevron is cut by the panel's edge.
ESTIMATOR: again/ pictures: "2 drawn, no line 95 lines, no price" is cryptic.
(again/09: of the two openings one is cased and one bare; may be intended.)

SOFTWARE WORDS: none plainly so. Borderline: "Layers", "Activity log", "Open items", "line" for a line item in "64 lines, no price".

### Group 9

26c group 9: pagesw PASS, partitionw PASS, teeoffw PASS (all on run 1, on 904c4cf4, about 6 min each). outinw now running alone; reading the three scripts' pictures meanwhile.

### Group 9

26c group 9, PART 1 (commit 904c4cf4). PASS pagesw, PASS partitionw, PASS teeoffw, all on run 1. outinw still running. All pictures of the three read. Paths are under demos/captured/.

pagesw
builder/estimator: (1) 2 of the 5 rows read "no title read" and the 84x60 thumbnails show nothing legible, so pages 4 and 5 cannot be told apart from their content (a/01-model). (2) The message after picking reads "The drawing made-up-set, page 3: its page is read." which says nothing (a/02-model). (3) The recovery card says what the unsaved copy holds but not what the saved job holds, beside "replaces this job" (b/01-model). (4) The field under "Or type its name" is pre-filled "made-up-set.pdf, 1", a file-and-page code (a/01-model).
homeowner: the sheet of an empty or new job opens on "0 values known, 2 assumed", "2 values known", and "Open items ... corner on the plan: E 0' 0\", N 0' 0\"" (a/01-sheet, a/02-sheet, b/01-sheet, c/01-sheet).
Window: quiet, has room; the Import list takes the left quarter only while open. Words: "Enter imports. Esc cancels." (keyboard, not trade).

partitionw
estimator/framer: (1) Takeoff table "FACE, ONE SIDE" is center line x height, not a face: walls 1-4 show 211.50/139.50 SF, total 702, while the outside face the siding is priced on is 720 and the inside 675 (demo's own hand figures); wall 5 shows 139.50 where a face is 135 (partitionw/02-sheet, 03-sheet, 04-sheet). (2) Unpriced line counts disagree between the two windows at the same moment: model "72 lines, no price" vs sheet "52 lines, no price" (01, 02); 83 vs 60 (03); 113 vs 81 (04).
builder: (1) He typed 24 ft x 16 ft outside (Face) and the plan labels read 23' 6\" and 15' 6\" (center line), with nothing saying so (01-model to 04-model). (2) Dimension labels sit on the walls and are split by the partition that crosses them; one label above the north wall is hidden under the wall lines (03-model, 04-model). (3) "The walls just laid by Face / Other side" is still offered after walls 5-7 were laid by Centerline; which walls it flips is not clear (04-model).
homeowner: "Price Unknown" with "72 lines, no price" is all the first screen says about money (01-model).
Window: model window quiet with room, except 04-model where three stacked strips (message, coordinates, Face strip) sit over the lower left; the sheet's Open items list is a long dense wall of order factors.

teeoffw
HVAC: (1) Ducts on the plan carry no size, system or name; three runs and their branches cannot be told apart, and an 8 in piece is barely different from 6 in (01-10 model). (2) After the size of duct 3 goes to 8 in, nothing on screen says the 6 in tee no longer fits: the message, the duct panel and the VIF row are silent without opening More (10-model, 10-sheet). (3) After a tee is deleted and the pieces are not joined, the message is only \"Deleted 6 in round tee 2.\"; why is behind More, and the branch is left ending on the run with no flag (07-model, 09-model). (4) VIF rows for a tee are a run-on of \"connection 1 (duct), connection 2 (duct), connection 3 (duct)\" in about 11 px grey (all sheets).
estimator: (1) \"Duct 1: 2 figures are not worked out / cut at 6 in round tee\" does not say which figures (01-sheet). (2) Price box reads \"3 VIF, the whole price\" while the price itself reads \"needs overhead and profit\" (01, 03, 05 model).
builder: (1) Step 1's \"one run again\" news is not on screen, only \"Deleted 6 in round tee.\" + More (02-model). (2) With two selected, the panel prints a four-line paragraph of how selection works (04-model). (3) The duct's name pill is cut off under the panel (09-model, 10-model).
Window: quiet with room until the duct panel opens with \"Where it came from\", then tall and dense at the right (09, 10). Words: \"connection 1\", \"deg\", \"Selected\", \"and 1 more\" paragraph naming \"buttons\" and \"Esc\".

### Group 9

26c group 9: outinw run 1 FAIL (20:42 to 21:43 UTC), 2 lines red (x1, x2, x3, a-d ends, i1-i5, b1 PASS). Run 2 is going (about 1 h); pictures and final report after it.
LINE b2 FAIL: "the plumber's copy: Pick Take all;Pick Take none;Pick refrigerant line set, piece 1 of 4, added; job cost ~$354,993.83 to ~$355,043.83, the command line's ~$355,043.83". From demos/outinw.sh the check also wants 'hangers' in the listed rows: the row names the pipe, not the added "Pipe hangers" line (my reading; cost matches the command line).
LINE x4 FAIL: "no flag, command, folder or file's ending in the 88 lines said:" first hits: "house estimate.xlsx written to a. | The estimate, ..." , "house.ifc written to a. | ...", "house estimate.csv written to a. | ..." (also supplier and subcontractor report .xlsx). The window's messages name the file ending and the folder ("a" is the session's folder).

### Group 9

26c group 9, FINAL (part 2; part 1 had pagesw, partitionw, teeoffw findings). Commit 904c4cf4; working tree clean, nothing pushed.

README: apt lines ran as written; step 2 (rustup) not run, it was already installed; `git clone` not run (checkout already here, detached at 904c4cf, not the README's claude/nifty-tesla-qmn44n branch). First `cargo build` 13m14s on 4 cores, rc 0, 4 dead-code warnings in buildos-app (README says about 15 min). sixteen/estimate/vif/clashes ran (rc 0), bare `buildos` exits 1 as said; the window opened under xvfb-run and stayed up 120 s. Checks-section packages and fetch-plans.sh ran; pip ifcopenshell, tools/check.sh and cargo test NOT run.

TABLE: pagesw PASS (run 1) | partitionw PASS (run 1) | teeoffw PASS (run 1) | outinw FAIL (run 1, 20:42-21:43 UTC).
outinw run 2 did NOT finish: my own background task hit its 2 h limit at about 22:42 and stopped it (not a program failure); results.txt has no run-2 line. Before that run 2 passed a-end x1 x2 x3 b-end c-end i1 i3 i4 i2 i5 again; d-end, b1, b2, x4 were not reached in run 2. So b2 and x4 are seen ONCE. Not rerun. I did not touch the lock; no window-run processes remain.
Failing lines: as in my earlier message (b2: the take-changes row does not name "hangers"; x4: messages say "&lt;name&gt;.xlsx/.ifc/.csv written to a."). Last pictures: for x4, outin/a/04-model.png shows the toast "house bid request, Division 9, Finishes.xlsx written to a."; for b2, outin/d/02-model.png shows the list "Reyes Plumbing: 1 change / Take all job cost $355,043.83 / refrigerant line set, piece 1 of 4, added job cost $355,043.83 / Take none".

outinw findings (pictures are run 2's, under demos/captured/outin/)
plumber / HVAC: (1) The change coming back is named only as "refrigerant line set, piece 1 of 4, added": not that "Pipe hangers", 4 at $12.50, was added (d/02-model). (2) It is called a refrigerant line set while the sender is the plumber; he would question it (d/02-model; the script picks the first pipe, so this may be only its choice).
estimator: (1) After the markups, field sheet and bid come in, 5 lines are in no row of the recap: "the line has no cost type"; price reads "Price so far", and only 3 of the 5 are named ("South wall", "Outside walls", "Whole floor"), with "and 2 more" (d/02-sheet, d/02-model). (2) The take rows show the new job cost, not the change (+$50) (d/02-model). (3) After a prior estimate comes in, the sheet still says "No line items or allowances in this job." and the 830 lines / $354,993.83 are only an Open item (b/03 or b/04-sheet, the one listing "lines of a prior estimate").
builder: (1) Export messages say only "written to a." and More / "29 earlier": the folder's bare name tells nothing (a/04-model). (2) "Imported the crew rates “house crew rates”: 16 lines read, 1 set" does not say which rate (b/03-model).
homeowner: the recap repeats "$... of it Assumed" down every row and heads a block "Rounding up" with "0.381 worked out" figures (a/01-sheet to a/04-sheet).
Window: quiet, model keeps most of the window; Export/Import open on four or five rows with heads shut; the Database head open is a 9-10 row list, still readable. Estimate sheet dense. Words: "CSV", "IFC", "Database", "Any file", file endings in "brought in on screen" sheet text ("house estimate.csv, brought in on screen").
