# The window read, round f of 2026-12-28: all 74 demonstrations, nine runners

Nine runners (Sonnet, each on its own clean clone, built from the README
as written) ran `tools/window-run.sh` on their group on a0682a87, the
commit of the second acceptance pass, and read every picture from the
seats of call 286. Each report is below as it was sent, in the order
they came. Nothing here is ruled; the ruling is a call.

## Group 3, as sent 2026-12-28T10:54:25Z

Group 3 final report: all 9 window demonstrations PASS on run 1, on a0682a87. Picture findings below. Nothing committed or pushed; git status is clean.

README STUMBLES
- The clone line (branch claude/nifty-tesla-qmn44n) was NOT run; I used the given checkout.
- apt, rustup, cargo build, fetch-plans.sh, pip install ifcopenshell all worked as written. rustup was already there; the line updated the existing stable toolchain. pip warned about running as root.
- First cargo build: 13m23s on 4 cores (README says about 15).
- Try it: sixteen, estimate, vif, clashes ran (job written to my scratch folder, not house.json); bare `cargo run -p buildos` exits 1 as said. buildos-app under xvfb-run opened its windows and was ended by my 60 s timeout; it prints developer INFO/WARN lines (tonemapping/dithering) to the terminal.
- Not run: cargo test --workspace, tools/check.sh, demos/d1.sh.

RESULTS: firstw PASS, fixes209w PASS, foundw PASS, gablew PASS, glassw PASS, house PASS, itemlibw PASS, itemneww PASS, drawnw PASS. No failures, no reruns.

The sample house read as you said (1,154.25 SF, $468,909.98, 5 clashes). Byte-identical pictures were read once.

FINDINGS (pictures in demos/captured/; at most three a script, worst first)

firstw — quiet, has room (the sheet is dense).
- Estimator/electrician (first/06-sheet): "House: 19 figures are not worked out / its outline counts on wall 1, wall 2, wall 3..." and "Receptacles of House: 11 EA / its outline counts on..." do not say what is wrong or what to do.
- Homeowner (first/06-sheet): "136 values known, 574 assumed, 236 unknown" on a job nobody has field-checked; cannot tell what it means or whether to trust the price.
- Builder (first/03-model): chip "The walls just laid by Face / Other side" is not readable English; with two other chips it covers the foundation plan.

fixes209w — quiet in 3D; busy with Layers open. 
- Plumber (fixes209w/b/06-sheet): "Pipe, size unknown 9.40 LF" and a fitting line named "not said, Bend, 2 EA"; cannot order either.
- Estimator (fixes209w/b/05-sheet): 13 fixtures are one run-on comma list whose names hold commas ("register, living west, register, living middle, ..."); cannot count or find one.
- Builder (fixes209w/b/01-model): "house.ifc written to b." names only a folder; reads as cut off. (Also c/01-model: the price note "Not typed here: it is what the price list says..." and the "what kind of thing it is" captions are wordy. a/01-model: the made-up job is still named "Set down (not a real job)", the demonstration's own words.)

foundw — quiet, has room.
- Builder (foundw/01-model to 08): "Next: Draw the walls · 2 of 9" with an "Add level" button, while 4 walls and 4 footings are drawn.
- Concrete (foundw/07-model): the panel says "Outside face 162.67 SF" and the forms line below says 320.00 SF = 2 x a centerline face area (160); two face areas for one wall on one panel, would not trust.
- Concrete/estimator (foundw/06-model, 07-model): quantities to four places (66.6667 SF, 3.9506 CY, 4.1481 CY).

gablew — model window quiet until a thing's panel is open; sheet dense.
- Roofer (gablew/02-sheet to 04-sheet): per-plane orders as "4.9374 bundle", "6.1716 bundle", "0.16 roll", "2.46 sheet" at "$33.3333/bundle".
- Estimator/builder (gablew/01-model): top bar "6 VIF, the whole price" does not read as anything.
- Builder (gablew/02-model): the assembly-change message is three lines of running prose (what came off, what it came to, what had no price); hard to take in.

glassw — quiet, has room.
- Finish carpenter (glass/08-model, 09-model): "Hand: hand not said / its hinge is not said, and its swing is not said / Hinge: not said / Swing: not said"; the same fact four times, and "not said" is not a trade word (LH/RH).
- Finish carpenter (glass/08-model, 09-model): "Where it came from: A frame and a plain leaf" describes what is drawn, not where it came from.
- Homeowner (glass/07-sheet, 01-sheet): header says "1 unknown" and nothing on the page says which.

house — first screen quiet; busy with Layers and a panel together.
- HVAC/plumber (house/03-model, 04-model): the Layers panel covers the picked system's panel; only its title, Runs and Pieces show. Sizes and fittings are hidden.
- Homeowner (house/08-model, Walk): walls, ceiling and floor are flat near-equal greys, and a blue duct hangs in the open below the ceiling; would not believe that is the room.
- Plumber (house/05-model, 06-model): "not said bend 2 EA", "1 joined length", "3 joins with no fitting"; and on the plan the red "?" circles at the doors are not explained with Legend shut.

itemlibw — busy with the list and item panel both open (model keeps about 60%).
- Homeowner/builder (itemlib/03-model, 04-model): list entries "B36, BLB36, DB18, F3, LS36, SB33, T1884" with only "furnishing" and sizes; cannot tell what they are.
- Builder (itemlib/05-model): "bench items.csv written to job." reads as if it went into the job; "job" is the folder.
- Finish carpenter (itemlib/02-model, 04-model): the placed vanity is a speck far off, and as "Box" it cannot be told from anything; the view does not go to it.

itemneww — quiet, has room.
- Estimator (itemnew/04-sheet, 05 identical): after a rename, Open items lists "Wall oven, single, size: 27 x 24 x 29 in" TWICE, one still carrying the old name ("Wall oven, 27 in: typed in the window..."). Looks like a real fault, not only wording.
- Builder (itemnew/01-model): "Kind" is a free text box showing "equipment"; a new user cannot know the allowed words. Hint "Tab or Enter to the next... Esc cancels" is keyboard talk.
- Homeowner (itemnew/03-model, 04-model): a wall oven is drawn standing on the floor like a range.

drawnw — quiet, has room.
- Estimator (drawnw/house/01-sheet, garage/01-sheet): "7 line items have no division" (garage: 2) and all shown divisions read "None"; shingles and membrane are not under division 7, so the estimate does not read by division.
- Roofer (drawnw/house/04-model, 03-model): hips have no cap shingles or hip flashing drawn; courses just meet in a stair-step.
- Plumber/homeowner (drawnw/house/07-model): the water closet's tank appears to float above the bowl, a box over a cylinder.

SOFTWARE WORDS seen: no plain software term on a label. Closest: "Esc"/"Tab or Enter" hints (itemnew/01), ".csv/.ifc written to &lt;folder&gt;" messages, "joined length" (house/05).

## Group 2, as sent 2026-12-28T10:55:48Z

WINDOW GROUP 2, ROUND 28f, FINAL REPORT

COMMIT: a0682a87. Nothing committed or pushed.

README
- No step failed. First cargo build 13m05s on 4 cores. The first cargo run after it compiled another 2m41s. rustup was already on the container (the curl line exit 0, warned, updated stable; rust-toolchain.toml pins 1.97.1).
- Clone step not run (already checked out on claude/hopeful-cannon-kng8eo; README's clone line names claude/nifty-tesla-qmn44n).
- sixteen/estimate/vif/clashes exit 0; bare buildos exit 1 as written. Window: ran the built target/debug/buildos-app under xvfb-run (not cargo run), still up at 90 s.
- Check prerequisites (apt, fetch-plans, ifcopenshell) exit 0. NOT run: tools/check.sh, demos/d1.sh, cargo test, pricew.

RESULTS (all run 1, no reruns)
clashw PASS
d2 PASS
d4w PASS
d5w PASS
doorpickw PASS
draww PASS
dressw PASS
facew PASS
fieldw PASS

Pictures read at full size, except draww's sheet pictures, dressw's sheet pictures and facew's sheet pictures (reduced contact sheets).

clashw (model quiet with room; with Layers open a quarter of the width goes; sheet wordy; software-like: "connection 1 (duct)", "turned: 180 deg", "values known")
- HVAC: clash cards cover the riser and marks they describe (clash/house/02-model.png); the "Known" card covers the air handler and gives no overlap (clash/05-model.png).
- Plumber: a place reads "4' 4\" E, 5' 10\" N of the SW corner, 8' 5\" up", overlaps in decimal inches; not findable with a tape in a room (clash/house/05-sheet.png).
- Estimator: Open items lines such as "connection 1 (duct): E 0' 0\", N 0' 0\", H 0' 3\"" and a cut-off "put where..." cannot be read (clash/04-sheet.png, 06-sheet.png).

d2 (3D quiet with room; thing panel with line items open is long)
- Estimator: plane 1's line is "Unknown" on the sheet while the model panel gives 283.9250 SF for it (d2/08-sheet.png against 07-model.png).
- Estimator: assembly lines arrive "Cost type not entered", "Division not entered", so copper roofing is in no division and no recap row (d2/07-sheet.png, 08-sheet.png).
- Builder: "Next: Add level · 1 of 9" on a house that already has walls and a roof (d2/01-model.png).

d4w (quiet with room)
- Builder: toast "North: allowance set to $28.00." drops "/SF" while the panel shows $11,739.36 (d4/06-model.png).
- Homeowner: the allowance is explained in a prose paragraph with "~$" and "its lines are in no total until they carry it", button "Carry lines" (d4/03-model.png, 05-model.png).
- Builder: "Next: Add level · 2 of 9" on finished walls and roof (d4/01-model.png).

d5w (quiet; a thing's panel is long, "more below"). CORRECTS the file names in my earlier short note.
- Estimator: switched-off labor "Off ($1,207.48)" is clipped at its left edge (d5/11-sheet.png).
- Estimator: Quotes shows Tinners Yard $6,714.91 (2 of 4 lines) in line with full totals, so it reads as low bid (d5/04-sheet.png).
- Homeowner: "Price so far" is explained by long sentences, "the price of the lines in the job cost, not of the job" (d5/06-sheet.png).

doorpickw (quiet with room)
- Finish carpenter: swing follows the face clicked, so the north outside door swings out without a word; the script never presses Swing (doorpickw/05-model.png).
- Finish carpenter: doors carry no number or size on the plan; "door 1" cannot be found (doorpickw/05-model.png).
- Builder: the partition's "16' 0\"" sits out in the left room and reads as the room's width (doorpickw/01-model.png).

draww (quiet with room)
- Plumber: the lavatory on the north outside wall stands half outside the house and nothing on the plan says so (draw/07-model.png).
- Finish carpenter: front door swings outward (draw/05-model.png).
- HVAC: pipe and duct runs carry no size or name on the plan (draw/06-model.png).

dressw (quiet with room)
- Estimator: brick veneer wall of 184.50 SF shows Cost $24.00, "All in $0.13 /SF". The script gives the line a bare $24; the panel divides it by the wall's SF anyway (dress/one-each/03-model.png).
- Roofer: hip caps draw as wide dark bands running past the eave corner (dress/close/04-model.png, 01-model.png).
- Mason: a sliver of stone wainscot sticks out past the left corner (dress/one-each/01-model.png, 03-model.png).

facew (quiet with room)
- Estimator: Open items "West: 6 figures are not worked out", "its outline counts on wall 1, wall 3, wall 4..." do not say what is missing or what to do (facew/05-sheet.png).
- Drywall/finish: "Walls, total 1,413.00 SF" adds outside faces to one face of the partition; no inside-face area of the walls to board (facew/05-sheet.png).
- Builder: the partition's "25' 0\"" stands alone inside the West room, beside a room tag already reading 15' 0" × 25' 0" (facew/05-model.png).

fieldw (quiet with room; "values known" again)
- Builder: the model says "5 VIF, the whole price" at $628.69; the VIF list says "$529.20 cost impact" (field/01-model.png, 01-sheet.png).
- Plumber: pipes carry no number on the plan, so the list's "pipe 1" and "pipe 2" cannot be told apart (field/02-model.png, 01-sheet.png).
- HVAC: after measuring, the card left on the plan reads "Known" with no overlap or pipe number and sits over the pipe; "Known" does not say it is a confirmed hit (field/06-model.png).

## Group 9, as sent 2026-12-28T10:59:17Z

ROUND 28f, WINDOW GROUP 9, FINAL REPORT
Commit a0682a87 (claude/hopeful-cannon-kng8eo). Nothing committed or pushed; tree clean.

README: no stumbles. Ran the Install apt line, the rustup line (Rust was already on the machine), the first three "checks" lines (apt, tools/fetch-plans.sh, pip ifcopenshell), then `cargo build` through tools/quiet.sh: 11m19s on 4 cores. Not run: the git clone line (checkout already there), tools/check.sh, demos/d1.sh, `cargo test`.

RESULTS
pagesw      PASS (run 1)
partitionw  PASS (run 1)
teeoffw     PASS (run 1)
outinw      PASS (run 1, 09:57 to 10:55, alone)
No failures. I read the model pictures and a sample of the sheet pictures, not every sheet picture (several of teeoffw's and outinw's sheets were not opened).

FINDINGS (worst first, at most 3 a script)

pagesw. Window quiet, with room.
- Homeowner, builder (a/02-model): the message after picking a sheet reads "The drawing made-up-set, page 3: its page is read." It says nothing a person can act on.
- Homeowner (a/01-model): the name box arrives holding "made-up-set.pdf, 1", and what ", 1" means is not said. Page 5's small picture is cut at its bottom edge with no "more below".
- Estimator (a/02-sheet): open item "corner on the plan: E 0' 0\", N 0' 0\"" reads as survey coordinates, and its reason is cut off at "not yet lined up...".

partitionw. Model window quiet; sheet window busy below the wall table (long list of order factors such as "0.002088889 pail/SF").
- Estimator, framer (04-sheet): "Exterior wall, 2x6, lap siding, 6 in, total 101.50 LF / 913.50 SF" takes in wall 6, which stands inside the house (marked only "one face" in its own row), under "outside walls at the outside face, partitions one face". As the script intends (it was picked as exterior by hand), but nothing flags an exterior-siding wall inside the house.
- Builder, homeowner (04-model; also 01 and 03): fragments of lettering show from under the north wall line (and a tick on the east wall), like labels hidden behind the walls. Confirmed on an enlarged crop.
- Homeowner (04-model): the chip "The walls just laid by Face / Other side" does not say what Other side will do.

teeoffw. Model window quiet; with a duct selected (09, 10) the panel fills the right edge top to bottom.
- HVAC, estimator (10-model, 10-sheet): duct 3 changed from 6 in to 8 in round: surface goes 65.97 to 87.96 SF, but Cost stays $420.00 at $10.00/LF, and the tee it runs from stays 6 x 6 x 6 in with no flag of a size mismatch. (The made-up price may be per LF regardless of size; nothing on screen says so.)
- Estimator, builder (every VIF list sheet): each tee's row is a long machine sentence, "...check what it is, where it is, which way it faces, its size, its connection 1 (duct), its connection 2 (duct), its connection 3 (duct) and its system. the pieces add to..." (lower-case "the"), repeated on three rows.
- Builder (03-model): with two things selected the card carries a four-line explanation ("Work (Existing, To demolish, New work) and Delete act on all that are selected. Every other button acts on this one only...") and its head names one tee "and 1 more", not the duct.

outinw. Window quiet, with room; menus are long when Database is open but the house stays clear.
- Estimator, builder (d/02-sheet, d/03-sheet): under "Price so far" the recap reads 'Not in job cost: the job: "South wall": the line has no cost type, so it is in no row of the recap', then "the job: ..." again for each line. Wordy, and "the job:" means nothing.
- Builder (d/02-model): the job-copy card shows "job cost $355,397.19" on both "Take all" and the one change, and nowhere what the change is worth ($50.00, which is in the message log).
- Estimator (b/03-model): "Imported the crew rates ...: 16 lines read, 1 set" does not say what became of the other 15.
Words: "Database" (menu) and "Database (Excel)" are software words, though the owner's own; "CSV" and "IFC" are trade-known file kinds.

Also seen, not counted above: teeoffw shows "Next: Import a drawing and set its scale · 3 of 9" on a job with ducts already drawn and priced; its price chip reads "3 VIF, the whole price" beside "needs overhead and profit".

## Group 1, as sent 2026-12-28T11:09:49Z

FINAL REPORT, window runner group 1, round 28f
Commit a0682a87 (claude/hopeful-cannon-kng8eo). Nothing committed or pushed.

README
- "Install on Linux" and the first three lines of "The checks" worked as written. No step needed changing.
- Rust was already on the machine; the rustup line ran over it and updated stable (not needed); the pinned 1.97.1 was fetched automatically.
- The clone line was run into a scratch folder: nifty-tesla-qmn44n is also at a0682a87. The build and runs were in the session's own checkout.
- First build 13m23s on 4 cores (README says about 15).
- "cargo run -p buildos-app" under xvfb-run: started, stopped by my 90 s timeout, no panic; two WARN lines (XSETTINGS, software rendering). I did not look at that window.
- Not run: "Try it", cargo test, tools/check.sh.

RESULTS (all on run 1; no failures, no reruns)
allowancew2 PASS | benchw PASS | boxesw PASS | bringw PASS | buildw PASS | builtw PASS | cabinetsw PASS | cardw PASS | carryw PASS

PICTURES
All 164 were read by Sonnet helpers (counts match the folders). I spot-checked a few myself; findings marked * are ones I confirmed on the picture. The rest are the helpers' reading, unconfirmed. Paths are under demos/captured/.

allowancew2 (26) - window quiet; software words: none
- ROOFER: Roof sheet's ROOFING column says "Not priced" for every plane, while the plane 1 panel shows "Allowance $3,756.59" and the price carries it. [allowancew2/roof/01-sheet.png* vs roof/01-model.png]
- BUILDER: Messages leave out what matters: "Made a gable on edge 1 of Main roof." does not say $3,756.59 of allowance came off (price moves $12,987.07 to $12,987.10); "Can't carry lines: wall 1's lines cannot carry it yet, as a line would be in no total." does not name Hang; setting Den's Oak price does not say the floor is now counted twice. [roof/02-model.png, 03-model.png, 09-model.png]
- ROOFER: Label "Plane 4 313 SF 6:12" has a black square (the "known" mark) while the sheet marks the same 313.05 SF Assumed. [roof/02-model.png vs roof/02-sheet.png]
(Minor, confirmed*: recap sentence starts lowercase "wall 1's allowance" on 01-sheet; the panel writes "Wall 1's". Division 7 shows ($1,170.00), intended per the demo, may read as a credit.)

benchw (16) - bench busy and cramped (two full-height lists squeeze the item); software word: "window" ("typed in the window...")
- FINISH CARPENTER / HOMEOWNER: item still named "Vanity, 36 in" but reads 48 in wide; nothing flags the disagreement. [05-model.png, 06-model.png]
- FINISH CARPENTER: vanity runs off the bottom of the screen; "34 1/2 in" and "48 in" tags do not show what they measure. [04-model.png]
- PLUMBER: panel says "Drawn as tank, a starter shape: 1 block." / "1 enamel, round", but the picture also has copper pipes and a grey box, unlisted. [07-model.png]

boxesw (6) - quiet; software words: none
- ELECTRICIAN: "Receptacles of Kitchen: 4 EA" shows no working, and the reason is cut off "(kitchen, family room, dining..." [01/02/03-sheet.png]
- BUILDER: tag says "wall 1 14' 6\" outside" but the blue outline stops short of both outside corners. [01-model.png]

bringw (12) - quiet; software words: none
- CONCRETE*: "Floor slab 600.00 SF" is the room's "to wall centers" figure; the walls read 30.50 x 20.50 LF outside face = 625.25 SF. The slab came in from IFC and nothing says it stops short of the outside (calls 455: slab to outside of wall). [bring/03-sheet.png]
- ESTIMATOR: after importing the prior estimate (4 lines kept to compare) and prices (3 set), the estimate still says "No line items or allowances in this job"; nothing says where they went. [05-model.png, 05-sheet.png]
- BUILDER/HOMEOWNER: a blue tube and a teal line float unlabelled with Legend shut; can't match them to "1 duct, 1 pipe, 1 beam". [03-model.png]

buildw (12) - quiet; software words: none
- ROOFER*: after "Added roof: 4 planes", the Takeoff shows walls, floor, rooms, then Open items: no roof SF/SQ or eave/hip/ridge LF in that view. [build/05-sheet.png]
- FRAMER*: partition wall 5 reads 19.50 LF / 156.00 SF "one face" (plan 19' 6"), but the rooms either side read x 19' 0" clear: one face would be 19.00 LF / 152 SF. [05-model.png, 05-sheet.png]
- ARCHITECT/ESTIMATOR*: the program's 30' 0" label sits on top of the plan's title and scale note. [05-model.png, 01-model.png]

builtw (26) - quiet; software words: none
- FINISH CARPENTER: door panel "Where it came from" reads "A frame and a plain leaf": a description, not a source. [09-model.png]
- MASON: close up, two bands of brick near the top read as projecting courses the job does not have. [02-model.png]
- ESTIMATOR: unpriced lines are "wall 1/2/3", "eave 1/3" with no side of the house and no quantity on the first screen. [01-sheet.png, 05-sheet.png]

cabinetsw (26) - quiet, card dense; software words: "tool chest", "no cabinet rule reads Q" (08/09-model)
- ESTIMATOR: Living 368.12 + Kitchen 182.12 = 550.24, "Rooms, total 550.26 SF" (likely rounding). [01-sheet.png]
- FINISH CARPENTER: "a run of 13' 0\", from 1' 0\" to 14' 0\"; 1' 9\" left to the corner" sums to 15' 9" in a 15' 6" kitchen; the start looks measured from the wall centerline. [07-model.png]
- FINISH CARPENTER: at Larger text no cabinet box shows its code. [larger/01-model.png]

cardw (30) - busy at small and large-text sizes, quiet at 1600 wide; software words: none
- HOMEOWNER/BUILDER*: room tags pile over the house; at largest text only "Bath" and "Living room" show and they cover most of the plan. [card/f/01-model.png; also s, t, d]
- ESTIMATOR: model window says $468,910, estimate says $468,909.98, nothing says one is rounded. [f/01-model.png, f/01-sheet.png]
- BUILDER: "Wall · 1" hover tag hides the start of "Tab to the next." [t/01-model.png]

carryw (10) - quiet; software words: none
- PLUMBER: estimate reads "Clashes 1" but nothing on the model is lit until the vanity is selected. [01-model.png]
- PLUMBER: selected, only the vanity turns red; nothing on screen names what it hits. [02-model.png, 05-model.png]
- PLUMBER: the "ground / Water closet and Harbor Vanity 36 / VIF" tag covers the clash and the faucet. [03-model.png]

## Group 4, as sent 2026-12-28T11:27:15Z

FINAL REPORT: window runner group 4, round 28f. Commit a0682a87. Nothing committed or pushed; tree clean.

README
- Install steps 1-3 worked as written (rustup already present; its installer ran over it, rc 0). First cargo build 12 min 00 s, 4 cores, target/ 6.1G. The checks' first three lines: rc 0.
- "Try it" verbs ran (sixteen, estimate, vif, clashes: rc 0; bare `buildos` rc 1 as the README says). `cargo run -p buildos-app` under xvfb-run came up and was ended by my 120 s timeout.
- Not run: the clone line (checkout already there), cargo test, check.sh.

RESULTS (tools/window-run.sh)
itemsw PASS (run 1) | jobcountsw PASS (1) | layoutsw PASS (1) | lettersw PASS (1) | lightw PASS (1) | moneyw FAIL (runs 1 and 2) | movew PASS (1) | navw PASS (1, 41 min) | legendw PASS (1)

FAILURE
moneyw, both runs: "FAIL: the roof is a question, with the plane's dollars: not said: Main roof [roof-0008] (roof): ~$71.55, 1 line" (demos/moneyw.sh:58). The list now prints "Main roof: footprint and pitch [roof-0008] (roof): ~$71.55, 1 line", under a new first item "Main roof: eave at the walls [roof-0008] (roof): ~$512.55, 2 lines". It stops at that line, before any picture, so none of moneyw's later checks ran.

How pictures were read: items, jobcountsw, layoutsw, letters, light one by one (identical files once). movew, navw, legend mostly as labelled contact sheets with byte-identical files read once, so small print there was read at reduced size.

FINDINGS (worst first, at most three a script)

itemsw
- HVAC: the two-ducts job opens with the ducts cut off by the top of the screen; only their shadows are in view (items/two/01-model).
- HVAC/estimator: the Takeoff for that job lists only floor 1; the three drawn ducts are on it nowhere, though the model says "3 drawn, no line" (items/two/01-sheet).
- Builder: an open item reads "position: E 5' 2 7/16", N 3' 0", and 1 more for the same reason"; maker and model number are listed as open items beside real doubts (items/02-sheet).
Window: quiet, room. Words: "glb", "bcfzip" in messages (file types).

jobcountsw
- Homeowner/builder: the bench panel is paragraphs: "A starter shape is kept as the job's own before it is changed: its figures are shown here and not typed", "Click a block to outline it on the bench"; rows "1 enamel, box" mean nothing (03-model).
- Estimator: "Priced as" is a button with no verb; beside "Nothing is priced on 2 things that could be (1 wall, 1 piece of equipment): they are in no line and no total above" (01-sheet).
- Estimator: "Not in the job: 91 assumed, 177 unknown" in the Tool chest does not say of what (02-model).
Window: first screen quiet; with Tool chest and bench panel both open the model has the middle third only (03-model). Words: "box", "blocks".

layoutsw
- Estimator: with two alternates both titled "Addition 12 ft", the columns are told apart only by file names "addition-12", "addition-12-ft", and the difference heading is five lines: "Addition 12 ft (addition-12-ft) less Addition 12 ft (addition-12)" (04-sheet; also the picker, 09-sheet).
- Estimator: one missing thing has three names: model "needs overhead and profit" (01-model), Compare "needs markup" (03-sheet); Recap elsewhere says "needs both" (movew/01-sheet).
- Builder: open items are cut off mid-sentence and unreadable: "Living: 6 figures are not worked out / wall 1 is cut to wall 5, whose line or..." (01-sheet).
Window: quiet, room. Words: the file-name slugs.

lettersw
- Builder/homeowner: at the small window the plan's room labels sit on each other and on the walls and fixtures; Utility and Bath cover the bath and plumbing (a/01-model).
- Estimator: the priced sample house's Tool chest says "No items yet. Import the Sample catalog..." while its estimate has 17 furnishing lines (b/03-model).
- Estimator: at the small sheet the General conditions row is cut in half under the pinned Price bar (b/02-sheet, a/01-sheet the same at Job cost).
Window: quiet, room. Words: none new.

lightw
- Homeowner: red "?" rings on five doors of the plan with nothing on screen saying they mean the swing is not set (04-model).
- Finish carpenter/homeowner: the front door has no knob or threshold (02-model).
- Plumber: Bath and Utility labels cover the fixtures and pipe runs they name (04-model).
Window: quiet. Words: none.

movew
- Estimator: "By division: 9 line items have no division" over sixteen rows each "No line items / None" (01-sheet).
- Builder/framer: the dashed line across the middle of the plan is named nowhere on the picture and there is no legend open (01-model).
- Builder: the picked wall's panel says "Where it came from  Bare", which does not read as a source (02-model).
Window: quiet, room. Words: none. (The refusal "Can't move wall 2: it would run into wall 4." reads well.)

navw
- Electrician: the receptacle close-up has the cable drawn down across the face of the device, and no height above floor, circuit or rating; it floats with no wall to read it against (a/07 to a/10, b/02).
- Finish carpenter: front door close-up has no knob, lockset or threshold (e/07 to e/11).
- Builder: the door panel says one fact four times: "Hand: hand not said", "its hinge is not said, and its swing is not said", "Hinge: not said", "Swing: not said" (e/01-model).
Window: quiet, room. Words: "Tilt on zoom", "Pin".

legendw
- Builder/demolition: the Takeoff does not mark wall 5 as to be demolished and adds it into "Walls, total 98.00 LF / 882.00 SF" with new and existing walls (d/01-sheet).
- Homeowner/builder: in 3D the Legend's "New" and "Existing to remain" swatches are the same white box, and the walls look the same (d/03-model). On plan they differ.
- Estimator: the second window's Plan header gives "PRICE $468,909.98" in an amber colour with no Assumed mark; everywhere else the same price carries the half-circle. Colour alone says it (h/07-sheet, read at full size).
Window: quiet; the open Legend on the second window covers the plan's north-west corner (h/07-sheet). Words: none.

End of report.

## Group 4, as sent 2026-12-28T10:06:06Z

Group 4, progress 3/9: itemsw PASS, jobcountsw PASS, layoutsw PASS (all run 1), on a0682a87. Picture findings follow in the final report. Running lettersw, lightw, moneyw next.

## Group 4, as sent 2026-12-28T10:23:55Z

Group 4, progress 6/9 on a0682a87: itemsw, jobcountsw, layoutsw, lettersw, lightw PASS (run 1). moneyw FAIL both runs: "FAIL: the roof is a question, with the plane's dollars: not said: Main roof [roof-0008] (roof): ~$71.55, 1 line" (the list now says "Main roof: footprint and pitch [roof-0008] (roof): ~$71.55, 1 line"; it stops before any picture). Running movew, navw, legendw.

## Group 4, as sent 2026-12-28T11:28:22Z

Group 4, second report: moneyw still FAILS, both runs, with the mended script (blob bafff646, same at 057130d9 and tip 2c09dc90; binaries built at a0682a87, no rebuild, run alone).
Failing line (moneyw.sh:61): "FAIL: the eave at the walls is with it, counted once: not said: Main roof: eave at the walls [roof-0008] (roof): with Main roof: footprint and pitch (~$71.55, 1 line)". The first mended check (footprint and pitch ~$71.55) now passes.
What `vif` prints at that point:
  VIF list (verify in field): 6 items, ~$512.55 cost impact on 2 line items
  Main roof: eave at the walls [roof-0008] (roof): ~$512.55, 2 lines
  Main roof: footprint and pitch [roof-0008] (roof): ~$71.55, 1 line
  plane 1 [plane-0009] (roof plane): with Main roof: eave at the walls (~$71.55, 1 line)
So the eave row is the one carrying dollars (2 lines, $512.55) and it is plane 1 that is "with" it; the new check expects the eave row to be "with" footprint and pitch. It stops before any picture, so there are no pictures to read and the window part of moneyw is still not run. I put demos/moneyw.sh back to HEAD afterwards; tree clean.

## Group 5, as sent 2026-12-28T11:32:53Z

WINDOW RUNNER GROUP 5, ROUND 28f: FINAL REPORT
Commit a0682a87. Nothing committed or pushed; tracked files unchanged.

README (install)
apt lines, check prerequisites (apt line, tools/fetch-plans.sh, pip install ifcopenshell), cargo build (739 s on 4 cores; README says about 15 min), sample-house commands and the app opening both windows under xvfb-run all worked. rustup was already present and fetched 1.97.1 itself. Not done as written: git clone (used the session's checkout; ls-remote shows nifty-tesla-qmn44n and hopeful-cannon-kng8eo both at a0682a87). tools/check.sh and demos/d1.sh were not run.

RESULTS
pagew PASS (run 1)
planw PASS (run 1)
pricedw PASS (run 1)
quantityw PASS (run 1)
quietw PASS (run 1)
renow FAIL run 1, PASS run 2
roadw PASS (run 1)
roofw PASS (run 1)
onewallw PASS (run 1)

renow run 1 failing line: "partition has no fill (04): the middle of the wall is paper, lum 223: FAIL". Run 2 passed, so a measure that does not repeat. Run 1's pictures are gone. Last 30 lines of renow.1.log:
    Selected all 5 walls on Ground
    Marked 5 things: existing to remain
    Deleted 2 things
    Took "Brick veneer" off wall 
    Its quantity, 60 SF, is Assumed: entered on screen
    under Show: no key rows with nothing marked; Existing once three are existing, gone with Undo; only Demolition with a demolition alone
    one Undo took all three marks back (the job saved after it has none)
/tmp/tmp.MVIgbVWz8X/job2.json: job checks out
! Wall 5 is bearing and comes down: what it carries needs a beam, its posts and their footings, sized by an engineer, and shoring while it is out. None of that is in this price unless a line of this job says so.
! Wall 5 is said bearing, and nothing is found under it for 16.00 LF (no footing) (worked from what is drawn above and below this line; it is not an engineer's finding).
    to demolish
    ~ bearing          bearing
    ~ in the wall      a 2 in drain
    Patch and match siding
    Brick veneer
    saved: the partition to demolish, bearing and what is in it Assumed (~) from the screen, what a bearing wall needs said; the south wall with its brick and the typed 60 SF
&lt;stdin&gt;:7: DeprecationWarning: Image.Image.getdata is deprecated and will be removed in Pillow 14 (2027-10-15). Use get_flattened_data instead.
    pixels of the picked blue along the east wall: unpicked (01) 0, picked with Shift (02) 240
    outlined blue once picked along with the others: as wanted

== The pictures, measured ==
    south wall in 3D, colour strength unmarked (01) 62.2, existing (10) 30.4: falls over a third (51 percent): as wanted
    ...and over 45 percent (call 178 stricter test): as wanted
    existing brick keeps its pattern: spread of brightness 11.72 (unmarked 23.10), wanted over 10: as wanted
    switch off (11): strength 58.4 against unmarked 62.2, the wall as new work is: as wanted
    plan (07): existing south wall fill lum 210, new north wall fill lum 98: existing lighter by over 60: as wanted
    partition on the plan: red pixels as opened (02) 0, comes down (04) 612: a red dashed outline: as wanted
    Demolition off (08): red pixels 0, the house as the work leaves it: as wanted
    Demolition on again (09): red pixels 621 as on (04) 612: as wanted
    partition has no fill (04): the middle of the wall is paper, lum 223: FAIL

FINDINGS (worst first, at most three a script). Paths under demos/captured/. Many pictures were read on reduced contact sheets, the telling ones at full size.

pagew
- Builder: page picker thumbnails for pages 2, 3 and 4 are blank white; pages 1 and 2 say "no title read" (page 4 still "reading"), so the floor plan cannot be picked by eye. pagew/02-model
- Estimator: sheet's only open item, "Ground, elevation: 0 ft, and 1 more for the same reason", on a job with nothing drawn; nothing to do with it. pagew/01-sheet
- Window: quiet, plenty of room. Words: "VIF list" / "More: Takeoff 0" reads as a menu label, not a builder's phrase.

planw
- Framer/builder: wall size tags print over the drawing: over its dimension string (14' 3 1/2") on the USDA plan and over its title on the made-up plan; on the made-up plan "30' 6"" sits just above the printed 30'-0". plan/07-model, plan/made-up/03-model
- Estimator: panel "Not read from it" is two long sentences ("it is a scan (1 picture and no drawn lines): there is nothing on it to snap to...") and stays up through tracing. plan/01..06-model
- Homeowner: top right says "Not priced, 3 drawn, no line, 6 VIF"; none of the three can be understood. plan/06-model
- Window: quiet with room while tracing. "Snap to" is the only CAD-ish word.

pricedw
- Estimator: Recap is a column of "Unknown" with sheet counts to four decimals ("31 sheets, 30.1218 worked out", "1.0535 worked out" rolls). pricedw/a/04-sheet, a/08-sheet
- Homeowner/builder: red "?" circles on both doors in plan with nothing on screen saying what is asked. pricedw/a/07-model, a/08-model
- Builder: "Layers: 1 off" does not say which layer; a wall drawn outside the roof stands bare beside the dressed house with no word why. pricedw/a/07-model, b/02-model
- Window: model window quiet; sheet is a dense wall of Unknown.

quantityw
- Estimator: refusal reads "Can't price it by that: wall 1 cost line "Lap siding"." and gives no reason (roof area on a wall). quantityw/03-model
- Estimator: the panel heads the wall "180.00 SF outside face" while the line says 198.00 SF "face area × 1.1 (face area is on its centerline)"; two faces for one wall, not reconcilable at a glance on a wall where they differ. quantityw/03-model
- Builder: "cost line" in the message, "line item" everywhere else. quantityw/03-model
- Window: roomy.

quietw
- Estimator/homeowner: at 720 wide the model window prints Price $468,910 while the sheet beside it says $468,909.98. quiet/f/01-model to 04-model against quiet/f/*-sheet
- Plumber/HVAC: first-floor plan at this size: room tags cover the runs and fixtures in Utility, Bath and Kitchen; red "?" circles unexplained. quiet/e/03-model, f/03-model
- Estimator: with the short sheet window (880×420) the Recap shows one row between the header and the pinned Price. quiet/p/04-sheet (p/02, p/03 show one to four rows)
- Window: 3D first screen is quiet and the model has the room; the plan with all trades on is busy.

renow
- Builder: after Shift-picking, the message says "Added wall 5. 3 things are selected." It reads as a new wall having been added. renow/multi/02-model
- Estimator: a partition marked To demolish puts no demolition anywhere in the Recap (only "Nothing is priced on 5 things"; no quantity to demolish in view). renow/04-sheet, renow/multi/05-sheet
- Builder: the wall panel is paragraphs (multi-select note; a Takeoff list of 14 figures with formulas, "Detail comes to ... the detail is not whole: its one line cannot be extended"). renow/multi/03-model, multi/09-model
- Window: plan quiet; open panel busy. "Detail ... extended" is not plain.

roadw
- Estimator: "Not priced" and By item quantities read "24.22 sheet", "24.2158 sheet", "18.00 piece", "0.86 roll": decimals of things bought whole, and singular units. road/02-sheet, road/06-sheet
- Builder: the wall panel after the assembly is a long stack of rules ("quantity × (1 + waste ÷ 100), rounded up to a whole number") with 19 lines; the price a builder wants is off the bottom ("more below"). road/08-model, road/10-model
- Window: quiet until the wall panel opens. No software word seen beyond "Key U" tooltip.

roofw
- Roofer: shingles "13.1187 bundle" costed at $459.15 (13.1187 × $35): a roofer buys 14; whole-bundle rounding is apart in the Recap. roofw/05-sheet
- Roofer: typed/announced rate "2 hr/SQ" comes back on the line as "at 0.02 hr/SF"; roof lines are in SF, sheets and rolls, not SQ. roofw/05-model against roofw/05-sheet
- Roofer: "6.29 sheet", "0.42 roll" per plane, fractions per plane that nobody orders. roofw/03-sheet, roofw/05-sheet
- Window: roomy; the plane panel is long.

onewallw
- Estimator: VIF list is 13 rows, 11 of them "no dollars", each the same "Measure its height; check its type..." sentence; the two that matter are only found because they sort first. onewallw/02-sheet
- Framer: "Roof 6 in above the walls' top" shows on the panel while the line below says Height above plate "0 in, none said, taken as 0 ft"; reads as two answers. onewallw/01-model
- Homeowner: the red "?" on the front door in plan has no words. onewallw/04-model
- Window: quiet. "no dollars" is odd wording.

## Group 4, as sent 2026-12-28T11:36:01Z

Group 4, moneyw with the corrected script (from tip 670ae583, grep "512.55, 2 lines" = 1): PASS, run 1. Binaries built at a0682a87, no rebuild, run alone. demos/moneyw.sh put back to HEAD afterwards; tree clean. (The earlier mended version's failure at "the eave at the walls is with it" was the check's.) So group 4 is 9 of 9, moneyw on the corrected script only.

Pictures (money/, all 12 read), worst first:
- Estimator: overhead typed at 200% is taken with only "The job: overhead set to 200.00 %."; overhead, profit and price then carry the Assumed half-circle and nothing on screen says why (06-model, 06-sheet).
- Estimator: wall 1's panel shows "Cost ◐ $441.00" as Assumed, while its own line's Extension, and By item and Finishes on the estimate, show $441.00 with no mark (04-model, 04-sheet).
- Estimator/builder: the labor line "Hang the board" lands under "No division", on a board line that is in 9 Finishes (04-sheet).
Window: model windows quiet with room; the picked wall's panel is long, its top scrolled out of sight (04-model). Words: "quantity ÷ factor" under Hours, where the line above calls it "Production rate".

## Group 7, as sent 2026-12-28T09:38:21Z

Window runner group 7, round 28f: build done. Commit a0682a87. README followed on the given checkout (I did not re-run its git clone line). apt, rustup, cargo build (9m59s on 4 cores), check prerequisites, fetch-plans and pip ifcopenshell all succeeded as written. Starting the nine demonstrations.

## Group 7, as sent 2026-12-28T12:02:49Z

FINAL REPORT, window runner group 7, round 28f

COMMIT: a0682a87. Nothing committed or pushed; git status clean after the runs.
RESULT: 9 of 9 PASS, all on run 1. No failures, no reruns.

name        result  UTC
thingsw     PASS    09:38-09:53
toolsw      PASS    09:53-09:56
tracew      PASS    09:56-10:25
tradesw     PASS    10:25-10:40
turnw       PASS    10:40-10:45
vocab1w     PASS    10:45-10:59
vocab4w     PASS    11:00-11:39
waysw       PASS    11:39-11:53
wholejobw   PASS    11:53-12:01

README (Install on Linux + first three lines under "The checks"):
- Every command I ran succeeded as written. First build (cargo build, 4 cores): 9m59s (README says about 15).
- NOT run: the git clone line (I used the given checkout; that line clones claude/nifty-tesla-qmn44n, not the branch I tested) and the first `cargo run`.
- Step 2 on a machine that already had rustup: the installer updated stable to 1.101.0; the build then used the pinned 1.97.1. Harmless.
- pip install ifcopenshell worked here, with only the run-as-root warning. Not tested: a stock Ubuntu 24.04 system pip, which I would expect to refuse it (externally managed).

HOW I READ PICTURES: many at reduced size or in contact sheets; a few at full size.

FINDINGS (worst first, at most three a script)

thingsw
- Estimator: the placed list joins names with commas when the names hold commas ("Vanity, 36 in, Oven cabinet, 30 in"), so one item cannot be told from the next. thingsw/01-sheet
- Electrician, builder: the bench panel is paragraphs about the program ("A starter shape is kept as the job's own before it is changed...", "3 blocks", "porcelain, box" for a receptacle). thingsw/09-model
- Electrician: receptacle, switch and smoke alarm are each listed as "fixture"; the trade's word is device. thingsw/09-model
Window: quiet, with room (01-08). The bench (09) is busy: two tall panels take about 40% of the width. Words: "blocks", "starter shape".

toolsw
- Finish carpenter: "hinge: left from the push side (the wall's first end)" and "swing: to the north (left of the wall's line)" do not give a door hand a carpenter can order from. tools/03-sheet, 06-sheet
- Builder: "Nothing was placed: the door's sizes are still open." and "Saved. What is being typed is not in it yet: Enter sets it." do not read as a builder's words and are hard to follow. tools/05-model, 06-model
- Finish carpenter: the two doors on plan carry no width and no mark. tools/06-model
Window: quiet, with room. Words: none clearly software; "E 21' 8\"  S 9' 0\"  H 0' 0\"" in the readout is coordinate talk.

tracew
- Builder: open items print "wall line: W 0' 3 3/8\", S 0' 2 15/16\" to E 30' 2 9/16\", S 0' 3\"". Nobody on site can use it. tracew/04-sheet
- Framer: a scan trace is given to 1/16 and opposite walls differ (31' 0\" against 30' 11 15/16\"; 16' 11 15/16\" against 17' 0 1/16\"). Would not trust it. tracew/04-model
- Builder: the next step "Add doors and windows" reads "3 of 9" and later "4 of 9" (it counts steps done, but reads as the step's number). tracew/04-model, 08-model
Window: quiet, with room.

tradesw
- Electrician: every run is tagged "power, size not known" or "lighting, size not known" (10 of the 12 tags), and devices can hardly be made out in the glass view. layers/09-model
- Roofer, builder: with Finishes off the house is plain white; no weather barrier or opening flashing can be seen or is named. layers/02-model
- Plumber: size tags stack in a heap and cannot be matched to their pipes; far off, the tags cover the house and no pipe shows. layers/07-model, 16-model
Window: first screen quiet. With Layers open it is busy (a full-height list of about 25 rows over the right quarter).

turnw
- Builder: the plan shows no wall sizes at all, though the same plan view in toolsw, tracew and vocab4w shows them. Cause not looked into. turnw/01-model to 04-model
- Electrician: the panel is set into the wall and the line says only "Placed on Ground."; the red fill is the only sign on the screen (the rest may be behind More, which I did not see). turnw/02-model
- Electrician: after "Imported the catalog \"turned items\": 57 items read, 1 set on the job." the placed panel is 20 in wide where it was 15; the line does not say a placed thing changed size. turnw/04-model
Window: quiet, with room. Words: "catalog ... set on the job" is unclear.

vocab1w
- Builder: the Activity log is mostly "Text size: 1 of 4" lines and ends with a sentence of instructions. vocab1/w/05-model
- Homeowner, builder: the recap of a whole house shows "Labor None" and "Fabrication None"; would not trust that. vocab1/h/01-sheet
- New user: the job menu item "Builder" does not say what it opens. vocab1/w/01-model
Window: quiet, with room. Words: "Database" (Import and Export menus).

vocab4w
- Estimator: program words on the sheet and the item's panel: "The item itself", "the line is made of the element's material, and the element does not say what it is made of". vocab4/q/01-sheet, u/06-sheet, u/07-sheet, u/06-model
- Builder, plumber: the Clashes tab carries the program's testing rules as prose ("walls and floors are not tested against each other...", "a joint is not a clash..."), runs are named "piece 2 of 3", and sizes are decimal inches ("4.95 in", "1.27 in"). vocab4/h/04-sheet, 05-sheet
- Field man: the VIF list has rows "door (door)", "west door (door)"; two plain "door (door)" rows cannot be told apart except by floor. vocab4/h/02-sheet
Window: model window quiet; an item's panel with Line items open is dense small type. Words: "element".

waysw
- Electrician, plumber, builder: at the small window with large text, room tags cover the plan; walls, doors and runs under them cannot be read. ways/d/02-model, e/01-model
- Estimator, homeowner: the model window says "$468,910" while the sheet beside it says "$468,909.98". ways/d/01-model and d/01-sheet
- Finish carpenter: the Cabinets "More" key is a block of box codes over most of the plan. ways/e/02-model
Window: a-c quiet, with room. d-e cramped: tags, tool card and bars leave little of the plan, and on the large-text sheet the "Job cost" row is sliced by the pinned Price bar (c, d, e sheets). Words: none.

wholejobw
- Estimator: the drawing under the 3D view is pale grey on grey; its title and sizes can barely be read. wholejobw/01-model
- Builder: after "The whole job, in view." the traced walls are framed but the drawing runs off the screen. wholejobw/02-model
Window: quiet, with room. Words: none.

## Group 6, as sent 2026-12-28T12:09:33Z

FINAL REPORT, window runner group 6, round 28f
Commit: a0682a87 (detached HEAD). Nothing committed or pushed; tree clean.

README "Install on Linux" and first three lines of "The checks"
- apt line: rc 0. rustup line: rc 0; rustup was already there, so it updated stable, then the pinned 1.97.1 installed on the first cargo call.
- git clone line: not run (the clean clone already existed).
- cargo build: rc 0, 12m18s on 4 cores.
- cargo run -p buildos-app under xvfb-run -a: built and stayed up; I stopped it by timeout at 420 s. Log warnings only (XSETTINGS, software renderer).
- checks' apt line, tools/fetch-plans.sh, pip install ifcopenshell: rc 0 (pip warns about running as root).
- Not run: "Try it" commands, tools/check.sh, cargo test.

RESULTS (tools/window-run.sh, all on run 1; no failures, no reruns)
roomlinew PASS (5 min) | saidw PASS (50 min) | scalew PASS (6) | scanw PASS (12) | screensw PASS (26) | shapebenchw PASS (21) | sheetsw PASS (16) | shinglew PASS (4)

Who read the pictures: I read roomlinew, scalew, shinglew. Sonnet helpers read saidw (78), screensw (61), scanw (30), shapebenchw (26), sheetsw (44); I re-checked only the items marked [checked].
Note: demos/scanw.md, shapebenchw.md, roomlinew.md, shinglew.md do not exist (only the .sh).

ACROSS SCRIPTS [checked]: "Open items N" counts rows after some are already folded, so it does not agree with the rows' "and M more". screensw/f/02-sheet: heading "1", its one row "... and 12 more for the same reason". scanw/04-sheet: heading 3, rows make 4 (helper: 13-sheet 10 vs 12, 08-sheet 6 vs 8). model.rs:1357 pre-folds notes; sheet.rs:961 prints items.len().

FINDINGS, worst first, at most three a script

roomlinew
1. Estimator [checked]: rooms total does not equal its rows and moves when a room is only split. One room: 550.25 SF. After the room line: 368.12 SF, total 368.13 (03-sheet). Two rooms: 368.12 + 182.12, total 550.26 (04-sheet, 05-sheet, 06-sheet).
2. Builder/homeowner: "Living: 6 figures are not worked out", reason "wall 1 is cut to wall 5, whose line or..." cut off; cannot tell what is wrong or what to do (04-sheet on).
3. Framer: the blue dashed room line lies inside the red dashed wall 2; on the plan I cannot tell whether a wall stands there, or what red dashes mean without opening Legend (04-model).
Window: quiet, has room. Software words: none.

scalew
1. Builder/estimator: two levels carry a drawing of the same name. "Made-up-plan, scale: none" and "Made-up-plan, scale dimension: 30 ft" stand together; neither says which level (05-sheet).
2. Homeowner: Layers shows headings "Building" and "Systems" with nothing under them and no mark that they open (04-model).
3. Builder: setting the scale is "1 of 9" on Ground and "2 of 9" on Upper (01-model, 05-model).
Window: quiet, has room. Software words: "snap" ("8 drawn lines to snap to").

shinglew
1. Estimator: recap "Labor 80.35 hr more on 2 lines with no price", with no hours that they are "more" than (04-sheet).
2. Roofer/estimator: figures to four places and a singular unit, "To order 48.4248 sheet", "Quantity 1,408.7228 SF"; the recap says 49 sheets (04-model).
3. Builder: with a roof and walls drawn ("13 drawn, no line"), the next step still says "Import a drawing and set its scale · 2 of 9" (01-model).
Window: quiet at rest; the roof's panel with line items open is dense small print. Software words: none.

saidw
1. HVAC/framer: mark says "2 clashes" but only one cross shows; the other is under the "Great room 101" label (saidw pictures said/n/07 to n/12-model).
2. Plumber: the two windows name one clash differently: "1 in cold water and 2 in waste, Known $171.00" in the model, "water service, piece 4 of 4 and waste from the kitchen sink, piece 2 of 3" on Clashes, rows with no size or dollars (said/w/02-model, w/02-sheet).
3. Builder: "Next: Draw the walls · 2 of 9" beside a button "Add level", with 4 foundation walls already drawn (said/g/01-model, g/02-model).
Window: quiet at large sizes; cramped at 720x520 (said/t/02-model) and with item list, item panel or Activity log open together (w/06, w/07). Words: "Activity log", "Import", "drop it on this window", "of the job's zero" (said/r/01-sheet; the whole house says "of the SW corner").

screensw
1. Builder [checked]: under the script's window manager at 1366x768 the estimate window covers most of the model: price, Move, Delete and view controls hidden, "More tools" cut to "More too" (screensw/h3/desktop.png; h2 at 1920 hides the price panel and half the house). The check asks only that each window is whole on screen. Each window alone looks right.
2. Estimator [checked]: "Open items 1" over "... and 12 more" (screensw/f/02-sheet, f/03-sheet).
3. Homeowner/estimator: "Price $468,909.98" marked Assumed only, header says "264 unknown", recap "Labor None"; nothing says what the price leaves out (screensw/a/01-sheet).
Window: model window quiet; the two together crowded at 1366/1920. Words: "Activity log", "Import", "Export", "Shortcuts".

scanw
1. Builder: "Imported the scan "big-house": not likely the size of a house." the one button says "It is lying on its side: stand it up", which the message never said; no units fix offered (scanw/13-model).
2. Estimator [checked in 04]: Open items count, above (04, 08, 13-sheet).
3. Homeowner: "Can't import the scan: made-up-room: no point of it is at that height." No height named, no next step (scanw/11-model).
Window: quiet, has room; up to three strips stack bottom left (09, 10-model). Words: none clear; "56,658 points".

shapebenchw
1. Finish carpenter: after "Add block" the vanity is a see-through box with torn grey streaks from the countertop; sink, doors, top unreadable (shapebenchw/b/01-model).
2. Finish carpenter: "Can't change that block: shape "vanity with a panel", block 4." with no reason, after typing "height + 1 in", which looks like the hinted form (b/03-model).
3. Estimator: wall cost goes $770.00 to "Unknown", explained in a seven-line paragraph quoting the assembly's formula text (d/02-model).
Window: busy and cramped on the bench (item list and item panel full height on both sides). Words: "Form", "box", "blocks", "word for word", formulas "height - min(40 mm, 0.06 * height)" (mm to a US builder, a/02-model).

sheetsw
1. Electrician/plumber/HVAC [checked]: at 1366 with large lettering the room labels and the "south wall 40' 6" outside" tag cover most of a plan about 280 px wide; no Kitchen or Bath label, runs cannot be followed (sheets/1366/11-model).
2. Finish carpenter [checked]: panel says "west window"; the window outlined blue is in the bottom wall, north up, which is the south wall (sheets/1600/11-model).
3. Builder: mid-move there is no ghost of the thing moving; only a small blue mark in empty ground below the house (sheets/1600/11-model, 1366/11-model). A still picture; may be how the script held the pointer.
Window: quiet and roomy at 1600; busy in the move state at 1366. Words: "Database" (Import/Export menus, 1600/02, 03-model). Recap rows add to the job cost and the price agrees across both windows (helper).

Done. Stopping.

## Group 8, as sent 2026-12-28T12:25:17Z

GROUP 8, ROUND 28f, FINAL REPORT. All 8 PASS on run 1. Nothing committed or pushed; git status clean; no run still going.

COMMIT: a0682a87, claude/hopeful-cannon-kng8eo.

README: no step failed. apt lines, rustup line, tools/fetch-plans.sh, pip install ifcopenshell (0.9.0.post1), build, sixteen/estimate/vif/clashes and the window under xvfb-run all worked as written. rustup was already in the image; the line also updated its stable toolchain. NOT RUN: the git clone line (used the checkout as given). First build 13 min 34 s on 4 cores; target/ 9.0 GB. Not asked, not run: tools/check.sh, cargo test.

RESULTS (UTC 2026-12-28)
pricedcardw PASS 09:49-10:03
gableendw PASS 10:03-10:16
trimw PASS 10:16-10:35
pricew PASS 10:35-10:41
startw PASS 10:41-10:56
fixes197w PASS 10:56-11:26
twoplansw PASS 11:26-11:57
doorhandw PASS 11:57-12:23
No failures and no reruns.

PICTURES: read; many of them, and nearly all of fixes197w, twoplansw and doorhandw, as contact sheets at reduced size, so small type there may hide more. Paths are under demos/captured/&lt;folder&gt;/ (pricew's folder is price).

pricedcardw. Quiet, has room. No software word.
MASON and BUILDER: walls priced lap siding, brick, stone or not at all look the same on plan; "1 drawn, no line" / "5 drawn, no line" does not say which wall, nor does the sheet's "1 wall, 6 in wall" / "5 walls, 6 in wall" (05-model, 06-model, 11-model, 08-sheet, 10-sheet).
BUILDER: the door swing is drawn over the wall's 20' 0" size, and the "Wall 1" label covers the door just added (11-model, 12-model, 13-model).

gableendw. Quiet, has room; wall panel plus Layers fills the right side.
ESTIMATOR and MASON: the shed house's tall wall reads 24' 6" outside, 220.50 SF (a 9 ft wall) though it is drawn far taller up to the rake, and the selection box splits at 9 ft (07-shed-north-selected).
MASON: wall 4 "Outside face 148.50 SF" leaves the gable out, "Gable 40.22 SF" is shown apart; cannot tell whether the siding takes in both (03-west-selected, 04-west-bare).
ESTIMATOR: under "Where it came from" stands "Lap siding", a finish and not a source (04-west-bare).

trimw. Quiet until Layers is open, which covers the lower right over the house.
FINISH CARPENTER and HOMEOWNER: with Trim off, eaves and rakes show a dark slate band that reads as a hole or a missing part (03-model, 05-model, 07-model, 09-model).
BUILDER: Layers stays open over the house and hides the window in the south wall (04-model, 05-model).
HOMEOWNER: the View menu has the word "Sun" with no control or setting beside it, and no date or time is given for the sun shown (08-model).

pricew. Quiet; busy with the line panel open.
BUILDER and ESTIMATOR: the message after changing wall 1's assembly is garbled: "3 line items of the assembly it had came off" (05-model).
ESTIMATOR: the chip "2 VIF, the whole price" cannot be understood (07-model, 08-model).
ESTIMATOR: the line panel is a long column of formulas ("quantity × (1 + waste ÷ 100)") with small grey notes, and a black "Unknown" tip covers the next row while a unit cost is typed (04-model, 06-sheet).

startw. Quiet, has room.
ESTIMATOR: Open items give raw figures, "order factor: 0.002088889 pail/SF", "0.00148 roll/SF"; "order factor" reads as a software word (03-sheet, 04-sheet).
HOMEOWNER: the price-list import message covers the front wall, the door and its dimension (opened/01-model).
HOMEOWNER: the ground's grid lines show through the finished floor in 3D (06-model).

fixes197w. Quiet on plan; cramped with the Items list and an item's panel both open (a/04 to a/09, b/01 to b/03).
HOMEOWNER and BUILDER: a door with no hand said is drawn as a large red circled "?" bigger than the door, and reads as an error; the sample house shows it too (c/01 to c/10-model; twoplansw b/07, c/01).
FINISH CARPENTER and BUILDER: "Door 1 carries 5 cost lines, and what comes down is not built." cannot be understood (c/08-model).
ESTIMATOR: the item is still named "Vanity, 36 in" after its width is typed to 48 in (b/03-model).
Words: "Drawn as tank, a starter shape: 1 block" and "Click a block to outline it" are CAD words (b/01-model). Also "Corner boards now stops" (d2/03-model).

twoplansw. Model window quiet; the two-plan view is busy with all trades on.
ELECTRICIAN: Open items say "Receptacles of living room: 10 EA" but the plans show no receptacle or switch symbols, only a light purple line and one box (a/02-sheet, a/05-sheet, a/06-sheet).
BUILDER and PLUMBER: the second window's plan has no room names or sizes and no pipe or duct sizes, though the model window's plan names rooms; runs and ducts pile up unlabeled (a/02-sheet, b/01-sheet).
ESTIMATOR: the narrow window gives the price as $468,910 where everywhere else says $468,909.98 (e/narrow-model).

doorhandw. Quiet, has room.
FINISH CARPENTER and BUILDER: the Swing note reads "entered on screen; not yet checked against a drawing; found as drawn (checked on site)", which contradicts itself (05-model).
FINISH CARPENTER: door 4 shows "Hardware hand RHR" and "Yard hand left hand" together, with no word on which to order by (04-model).
ESTIMATOR: the sheet reads "4 of 16 with work; 1 line item has no division" (again/01-sheet to again/12-sheet).
