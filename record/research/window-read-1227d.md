# The window demonstrations on 635f00ce, read from the seats (2026-12-27, round d)

Nine runners on Sonnet, each on a machine of its own, each built from the README as
written and ran its group of `demos/*w.sh` through `tools/window-run.sh`, then read the
pictures from the seats named in `record/handoff/cloud-runner-window.md`. They report;
they change nothing. Each report is below as it was sent. What the lead ruled on them
is the call that files this page.

## Group 9: pagesw, partitionw, teeoffw, outinw

All four PASS on run 1.

COMMIT 635f00ce (results.txt says 635f00c, programs frozen 2026-12-27 22:21 and 22:38 UTC).

README
No step failed as written on this container: apt line, rustup line (Rust was already here, so it updated, warning of existing settings), clone line (branch claude/nifty-tesla-qmn44n into a scratch folder: also 635f00ce), cargo build (exit 0, 12m09s wall, 4 cores). Checks section: apt line, tools/fetch-plans.sh, pip install ifcopenshell all exit 0. python3/pip here are a local 3.13; whether a stock Ubuntu 24.04 system pip accepts that pip line was not tried. Not run: cargo run by hand, cargo test --workspace, tools/check.sh.

RESULTS
pagesw PASS (run 1, 6 min)
partitionw PASS (run 1, 5 min)
teeoffw PASS (run 1, 6 min)
outinw PASS (run 1, 56 min, run alone)
No failures. Pictures read: all 10 of pagesw, all 8 of partitionw, all 20 of teeoffw (three were opened after the first report: 03-sheet, 06-sheet, 08-sheet; they add no new finding), all 24 of outinw.

FINDINGS, worst first under each seat

== pagesw ==
Window: quiet, model keeps the room. The second window is nearly empty.
Estimator: (1) "0 values known / 2 assumed", "1 value known / 3 assumed / 1 unknown" on a job with nothing drawn: a count of "values" tells nothing (a/01-sheet, a/02-sheet). (2) "The drawing made-up-set, page 3: its page is read." does not say what was done or what is next; the title FOUNDATION PLAN the list had just read is not in it (a/02-model).
Builder: (1) The same level reads "ground" in the model window's level button and "Ground" in the second window (b/01-model, b/01-sheet). (2) "5 drawn, no line" beside "Not priced" does not say 5 what (b/02-model). (3) A file-name syntax is typed into the box, "made-up-set.pdf, 1", under "Or type its name" (a/01-model).
Homeowner: "corner on the plan: E 0' 0", N 0' 0"" and "its lower-left corner put at the plan's corner; not yet lined up..." cannot be understood (a/02-sheet).
Finish carpenter: "hand not said / its hinge is not said, and its swing is not said" is not how a door is spoken of (b/02-sheet).

== partitionw ==
Window: model view quiet with room; the bottom left stacks up to four floating pieces (message, E/N/H readout, Face card, dock) (04-model). Second window busy: 97 to 142 open items under a 4 to 7 row takeoff.
Estimator: (1) The row "Exterior wall, 2x6, lap siding, 6 in, total" is captioned "outside walls at the outside face, partitions one face" and adds walls 1 to 4 and 7 (outside face) to wall 6 (one face): 101.50 LF, 913.50 SF, a subtotal of two different measures (04-sheet). (2) Partition wall 5 reads 15.50 LF, 139.50 SF "one face" in Takeoff (center line x 9), while demos/partitionw.md works its face at 15 ft, 135 SF, which is what the gypsum lines use (270 SF both faces): two figures for one face (03-sheet). I did not open the Estimate tab to see the line figure. (3) "order factor: 0.002088889 pail/SF", "0.00148 roll/SF", "0.0027 LB/SF" cannot be read or checked by eye (01-sheet). (4) "82 values known / 326 assumed / 127 unknown" and "Open items 97" against "6 VIF": three counts with no stated relation (01-sheet).
Framer: wall 6, picked as an exterior wall and drawn inside, reads "Exterior wall ..., one face", and nothing on the plan tells it from the partition (04-model, 04-sheet).
Homeowner: "The walls just laid by Face" with "Other side" cannot be understood (04-model). The "E 28' 0" N 8' 0" H 0' 0"" readout means nothing to them (01-model).
Builder: faint marks show through just above the top wall, apparently a label hidden under the wall line; nothing readable there (03-model, 04-model).
Software words: none seen outright; "values known" is the nearest.

== teeoffw ==
Window: plan quiet with room; with a duct open the right card runs from top to near the bottom and covers the picked duct's own label, showing only "du" (09-model, 10-model). Second window: busy, long sentences.
HVAC: (1) After a tee is deleted the branch still runs into the side of the main (02-model), or meets it as an elbow with no fitting (04-model), and I saw no open item, VIF row or mark saying a tap or elbow is missing (06-sheet and 08-sheet show none for the branch left on the main after tee 2 / tee 3 is deleted). (2) The message says only "Deleted 6 in round tee." / "... tee 2." / "... tee 3." (02-model, 06-model, 08-model); whether the run became one piece again or was not joined is behind "More", which is the thing that matters. (3) Duct 3 changed to 8 in: surface goes 65.97 to 87.96 SF, cost stays $420.00 (priced by LF), its tee is still "6 in round", and nothing says reducer (10-model).
Estimator: (1) VIF "What" is a paragraph that cannot be used in the field: "...check what it is, where it is, which way it faces, its size, its connection 1 (duct), ... and its system. the pieces add to the run's length wherever the cut is", with "the" lower case after the period (01-sheet, every VIF sheet). (2) "Duct 1: 2 figures are not worked out ... cut at 6 in round tee" does not say which figures (01-sheet). (3) "6 drawn, no line" and "3 VIF, the whole price": neither says what it means (01-model). (4) Two half-filled marks side by side on each VIF row, no key (01-sheet).
Plumber/HVAC field man: "connection 1 (duct): E 0' 0", N 0' 0", H 0' 3"" and "turned: 180 deg" cannot be used on site (01-sheet).
Builder: "Next: Import a drawing and set its scale · 3 of 9" on a job already drawn and priced, where the step line says step 3 and names step 1's work (01-model).

== outinw ==
Window: quiet, the house keeps the window; menus are small and top left. Second window: orderly but dense. The Database menu is nine to ten rows.
Estimator: (1) After the estimate is brought into an empty job, the second window says "Estimate 0" and "No line items or allowances in this job."; the 830 lines and $355,097.22 show only as one open item, "lines of a prior estimate" (b/04-sheet). May be by design; I did not open "More". (2) Plumber's copy: "Take all / job cost $355,147.22" gives the new total with no figure now and no difference beside it (d/02-model). (3) "3,785 values known, 2,979 assumed, 264 unknown" tells nothing (a/01-sheet). (4) "14 CY, 13.8272 worked out", "0.381 worked out" four places, under "ROUNDING UP" with "Bought whole / materials sold whole" (a/01-sheet).
Builder: (1) "Not in job cost: the job: "South wall": the line has no cost type, so it is in no row of the recap": "the job:" twice over, wordy, and "row of the recap" is the program talking about itself (d/03-sheet, d/02-sheet). (2) "house bid request, Division 9, Finishes.xlsx written to a." ends in a bare folder name ("a" is the script's folder) and reads as cut off; "29 earlier" beside it (a/04-model).
Homeowner: (1) The front door has no knob or hardware (a/01-model). (2) Dark bars show inside the upper windows and read as something broken in the glass (a/01-model). (3) "102 VIF, $27,002.13 cost impact" beside the price is not understandable (a/01-model).
Software words on screen: none seen beyond file endings in the written-file message (allowed by call 503) and "Database", "CSV".

## Group 1: allowancew2, benchw, boxesw, bringw, buildw, builtw, cabinetsw, cardw, carryw

COMMIT: 635f00ce34761c86bd2fa39e64b80c6c015a53b1 (hopeful-cannon-kng8eo and nifty-tesla-qmn44n both at it). Nothing pushed, committed or changed; git status clean.

README: no stumbles. apt lines, rustup, clone (into a scratch folder; it gave 635f00ce), "Try it", fetch-plans, ifcopenshell all worked (pip only warned about running as root). One departure: cargo build ran in my own checkout (through tools/quiet.sh), not in the scratch clone. First build 12m36s on 4 cores; "Try it" first cargo run 140 s.
NOT RUN: tools/check.sh, cargo test.

RESULTS (tools/window-run.sh)
allowancew2  PASS (run 1)
benchw       PASS (run 1)
boxesw       FAIL (run 1 and run 2, same lines)
bringw       PASS (run 1)
buildw       PASS (run 1)
builtw       PASS (run 1)
cabinetsw    PASS (run 1)
cardw        PASS (run 1)
carryw       PASS (run 1)

FAILURE: boxesw. B0-B6 pass. Then:
  FAIL: nothing is picked on this screen
  LINE B7 FAIL: nothing floats on the picked wall at step 3: see above
  FAIL: nothing is picked on this screen
  LINE B7 FAIL: nothing floats on the picked wall at step 4: see above
  FAIL: red: B7 B7
(demos/boxesw.sh line 85, demos/onscreen.py line 39.) boxes/01-model.png: wall 1 picked (blue, tag, panel). After Cabinets is taken (02-model.png, 03-model.png) no wall is picked or lit; the plan has moved up about 68 px; the bottom third is covered by the message "No run is started yet, so the boxes typed were not set.", the card and the dock.

FINDINGS (worst first, at most five a script; files are under demos/captured/)

allowancew2
- estimator: Oak is counted on floor 1 (864 SF) and again in Den (834.25 SF); flagged "1 counted twice" but both stay in the $20,671.95. allowancew2/09-sheet.png, 09-model.png
- roofer: all four planes read "Not priced" under ROOFING while the picked plane's panel shows Allowance $3,756.59. allowancew2/roof/01-sheet.png, roof/01-model.png
- estimator: "Can't carry lines: wall 1's lines cannot carry it yet, as a line would be in no total." does not say which line or why. allowancew2/04-model.png
- framer, homeowner: with wall 1 set to demolish, the other walls turn from white to dark grey and no legend is open to say why. allowancew2/06-model.png to 09-model.png
- estimator: recap footnotes are paragraphs and "Nothing selected." repeats at the sheet's foot. allowancew2/08-sheet.png, 10-sheet.png
Window: model keeps most of it, plan quiet; sheet wordy. Words: "drawn, no line", "Priced as".

benchw
- finish carpenter: width changed to 48 in, list and panel title still read "Vanity, 36 in". benchw/03-model.png, 05-model.png
- finish carpenter: close view has "34 1/2 in" floating over the sink, dimension lines off the cabinet, cabinet cut by the window edge. benchw/04-model.png
- plumber: a pipe stands free beside the water heater, floor to a box. benchw/07-model.png
- finish carpenter: Shape reads "timber, box", "worktop, box" (wood, countertop), "3 blocks", "starter shape". benchw/02-model.png
- homeowner: two vanities stand on the ground outside the house. benchw/01-model.png, 05-model.png, 06-model.png, 08-model.png
Window: bench view quiet; item list plus item panel is busy (about 40% covered). Words: "starter shape", "blocks", "set down from it" note is wordy.

boxesw (failed; beyond the failure nothing further filed)

bringw
- estimator, concrete: walls read 30.50 x 20.50 LF "outside face"; Floor slab reads 600.00 SF, the figure in Great room's "to wall centers" column. To the outside of the wall it is 625.25 SF (call 455). The file is an imported IFC, so its own outline may be what is carried. bringw: bring/03-sheet.png, 04-sheet.png
- estimator: Open items lean on machine wording: "made-up-house.ifc, brought in on screen: made-up-house.ifc, ..." (name twice), "6 figures are not worked out", "its outline counts on South wall...", "the model has no level above this one". bring/04-sheet.png to 06-sheet.png
- estimator: "5 prices read, 3 set: 2 not used" does not say which without More. bring/04-model.png
- plumber, HVAC: pipe and duct in two close blues, no legend open, floating in a roofless box. bring/03-model.png
Window: quiet, roomy. Words: "the model has no level above this one", "brought in on screen".

buildw
- builder, estimator: the scale dimension tag "30' 0"" prints over the plan's own title line, so the title cannot be read. build/01-model.png to 06-model.png
- roofer: roof lines in orange, green and purple with no legend open. build/06-model.png
- homeowner: the 3D house shows no doors though the drawing shows a swing. build/06-model.png
- estimator: 30' 0" and 30'-0" both stand on screen. build/01-model.png to 06-model.png
- estimator: Open items sentences as under bringw. build/04-sheet.png
Window: quiet, roomy; sheet Open items wordy. Words: "model" in Open items.

builtw
- finish carpenter: a thin dark outline floats around window and door trim, off the casing. builtw/07-model.png to 09-model.png
- builder, finish carpenter: door panel reads "hand not said", "its hinge is not said, and its swing is not said"; not trade talk, and the program's own word is Unknown. builtw/12-model.png, 13-model.png
- roofer: hip cap ends jut past the fascia at the eave corner. builtw/04-model.png
- homeowner: a red "?" circle on the door with nothing to say what it means. builtw/12-model.png
- estimator: "There is no job cost: no line with a cost type and no allowance comes to a figure" plus "and 14 more, each marked below", over rows of Unknown/None. builtw sheet pictures
Window: model keeps it, quiet. Words: "cost type".

cabinetsw
- estimator: wall 2, dashed red and blue on the plan (red dash is how a wall coming out is drawn in allowancew2), is listed like the others with no word for that, and its 16.00 LF / 144 SF is in Walls, total 122.00 LF / 1,098.00 SF. Would not trust the total. cabinetsw/01-model.png, 01-sheet.png
- finish carpenter: the cabinet code card is small type and covers the bottom third. cabinetsw/02-model.png to 04-model.png
- finish carpenter: "Set 6 boxes" counts the dishwasher as a box, and Countertop is listed among "6 furnishings". cabinetsw/05-model.png, sheet pictures
- homeowner: see-through view shows cabinets and dishwasher in wire walls with no floor. cabinetsw/09-model.png
- builder: Layers reads "On no system  none". cabinetsw/09-model.png
(larger/01: Job cost "no line item with a cost type is priced", same word. larger-house/01: room tags and door "?" circles over the plan, as under cardw.)
Window: busy at the foot while the tool is in hand, otherwise roomy. Words: "On no system", "cost type".

cardw
- builder, homeowner: at 720x520 and at 1024 large lettering the room tags cover the plan (Bath and Living room hide walls; Kitchen, Office, Utility drop out in f). card/s/01-model.png, card/f/01-model.png
- builder: with More open at 720x520 the card covers nearly the whole plan. card/d/02-model.png
- estimator: Job cost row is cut under the pinned Price row ("432 line items" half hidden). card/s/01-sheet.png, card/f/01-sheet.png
- plumber, HVAC, electrician: coloured runs with no legend open, room tags on top of ducts and pipes, 12' 0" and 40' 0" across the runs. card/w/01-model.png to 03-model.png
- builder: tooltip "Wall · 1" covers the card's hint "Tab to the next". card/t/01-model.png
Also: header reads "$468,346" at small sizes, the sheet $468,346.14. Window: cramped small, roomy at 1600x960.

carryw
- plumber, homeowner: water closet and vanity are into each other and nothing on the model marks it until the vanity is picked (the sheet only says "Clashes 1"). carry/01-model.png
- estimator: clash tag "Water closet and Harbor Vanity 36 • VIF" carries no dollars. carry/03-model.png
- builder: Next says "Import a drawing and set its scale · 1 of 9" on a job that already has things in it. carry/01-model.png to 05-model.png
- plumber: water closet drawn as two boxes and a cylinder. carry/01-model.png
Window: quiet, roomy. No software words; the clash messages read plainly.

## The builder of piece 2a: window runs on its laid piece (de00d3b9 with its diff, before the lead's 14b)

13 PASS, 1 FAIL. No failure is the piece's own.

PASS, all on run 1: facew, draww, planw, partitionw, onewallw, fieldw, moneyw, movew, layoutsw, quietw, jobcountsw, fixes197w, vocab4w. (My batch hit its time limit during vocab4w; vocab4w and twoplansw were started again from the beginning.)
FAIL, both runs: twoplansw, only "14b: at 720 wide the price is on the bar". Same line fails on de00d3b without the piece. The picture shows the price there as whole dollars, $468,346, which is what your new 14b reads. I have not run your new 14b.

Pictures: I read 24 of them, one or more from each of the 14, not all. By seat:
- Estimator: movew wall 2 says 16' 6" outside, 148.50 SF, $445.50 at $3.00/SF: agrees. Takeoff says "outside face" or "one face" on each wall and the totals add (98.00 LF / 882.00 SF; 117.00 LF / 1,053.00 SF).
- Architect: facew 40' 0" by 26' 0" outside, partition 25' 0" clear, rooms 15' 0" and 23' 6": closes. partitionw: the stub butted from outside reads its full 6' 0".
- Sample: $468,346.14, 93 VIF, $27,003.44.

Seen, not mended, for you to judge:
1. Drywaller: moneyw wall 1, "Gypsum board, hung and finished" on an outside wall takes "outside net area", 220.50 SF. Board hangs on the inside, so that is over. It follows the ruling (all but Division 3 on the outside face); the piece does this.
2. Architect: sample first floor, the long partition is dimensioned 40' 0" while the living room under it is 39' 6" clear. A partition drawn on center lines reads center to center; one drawn by Face reads clear (partitionw 15' 6").  I did not check whether that predates the piece.
3. Framer: movew, the blue outline of a picked outside wall stops at the center line at the corner while its label says the outside length.
4. HVAC, plumber: sample plan, the room labels of Utility and Bath cover the ducts, pipes and fixtures. fieldw: the message card covers the bottom 24' 6" dimension.

## Group 3: firstw, fixes209w, foundw, gablew, glassw, house, itemlibw, itemneww, drawnw

COMMIT 635f00ce. Nothing pushed, committed or changed.

README on a clean clone: no stumble. Steps 1, 2 and the clone line of step 3 worked as written (the clone gives 635f00ce; I built in the handed checkout). First cargo build 18 min on 4 cores (README: about 15). First `cargo run -p buildos -- sixteen` built 201 s more. estimate, vif, clashes, the bare verb list and the window under xvfb ran. The Checks apt line, fetch-plans and pip install ifcopenshell ran clean. Not run: cargo test, check.sh.

RESULTS (tools/window-run.sh)
firstw PASS | fixes209w PASS | foundw PASS | gablew FAIL run 1, PASS run 2 | glassw PASS | house PASS | itemlibw PASS | itemneww PASS | drawnw PASS

FAILURE, gablew run 1: "FAIL: what went with the plane: not said: 5 cost lines went with it: $82.28 is out of the job cost (4 of them had no price yet)." Run 1's messages hold the wall-assembly one only, no gable one. My guess is a click not taken; not proven. Run 1's pictures were overwritten by run 2, so I cannot say what the last one showed. Log: target/window-run/gablew.1.log (in my container).

HOW PICTURES WERE READ: Sonnet helpers read every picture from the seats; I spot-checked only itemlib/03-model and foundw/07-model. Findings below are theirs, condensed.

WORTH THE LEAD'S EYE FIRST
a) foundw 07-model (I saw it): wall 1 shows Outside face 162.67 SF, Length 40.67 LF, but "Wall forms, both faces 320.00 SF: 2 × face area (face area is on its centerline)", and concrete also "on its centerline". Footing reads 40.00 LF. Check against call 522.
b) house 05-sheet, 07-model: "Slab on grade, 4 in 1,120.00 SF" = 40 x 28, while walls read 40' 6" x 28' 6" outside (would be 1,154.25). The sample house from `buildos sixteen` also prints 1,120.00 SF. Against call 455.
c) fixes209w c/01-model: Water heater shows "Price $1,850.00/EA" and under it "Not priced: what is set down from it is in no line and no total...".
d) Every script with a roof or wall change: foundw model pictures keep "Next: Draw the walls · 2 of 9 / Add level" with four walls and footings drawn (I saw it on 07).

== firstw (model quiet with room; estimate window busy and cramped from 03. Software words: "values", "Layers")
Estimator: 02-06 sheet "Estimate" lit but page is takeoff, beside tab "Estimate 130"; 03-06 sheet "Open items 185" mostly "order factor: 0.002088889 pail/SF" conversions; 06-sheet "136 values known · 574 assumed · 236 unknown" reconciles with no other count; 04/05-sheet "House: 19 figures are not worked out ... outline counts on wall 1, wall 2..." unreadable; 03-06 sheet Open items card cut off, lines end "..." or sliced.
Builder: 03-model "The walls just laid by Face [Other side]" unreadable; 03/04-sheet "wall 1..4", no side named; 02/03/05-model messages, "Plan E 55' 8" N 20' 1" H 0' 0"" and tool bar sit on the foundation plan; 03-06 model "Layers: 1 off" not which.
Framer: assumed mark on lengths, not on "2×6, lap siding", so build-up reads as off the drawing; no stud/plate/header counts, only "Plate, 2×6, order factor: 16 LF/piece".
Roofer: 05/06 sheet no roof SF, squares, ridge, hip, eave; only "Roof: 4 figures are not worked out"; 05-model no pitch/overhang/ridge figure, dashed lines through room names; 06-model eave a flat blue-gray band.
Concrete: 04-06 sheet slab SF only, no CY/edge LF/mesh/gravel though the plan's note calls for them; 05-model "Added roof" message covers the plan's slab note.
Electrician: 04-06 sheet "Receptacles of House: 11 EA" with nothing showing where or how.
Finish carpenter: 06-model door flat brown slab, no casing or hardware.
Homeowner: "124 lines, no price" and "21 VIF" mean nothing; 05/06 sheet no overall size or cost to be found.

== fixes209w (a, b quiet with room but tags/ducts/pipes pile mid-plan; c busy. Software: "Pin" b/03-07, "house.ifc written to b." b/01)
Plumber: c/01 price contradiction (c above); b/06,07-sheet "not said | Bend | 2 EA", no pipe material; b/06-sheet fixtures "2 EA" with no floor; b/05-model water heater, closet, lines under "Utility"/"Bath" tags and ducts; b/05-model dashed line never says size unknown.
HVAC: b/02,05-model no duct sizes, "Utility" tag covers air handler; b/05-sheet registers buried in one "13 fixtures" list.
Electrician: same list, no counts by type; b/02-model two purples, legend shut, nothing named.
Finish carpenter: a/01-sheet vanity counted as "2 furnishings" with a stool, "not priced".
Builder: a/01-03 model "2 drawn, no line", only vanity visible; b/03,05-07 "Layers: 1 off" with Framing and Roof both off; b/01 "house.ifc written to b." says not where; b/02 five red "?" on doors, no words; b/03 certainty colors on, cannot pick out the "3 drawn from what is unknown".
Estimator: c/01 as above; b/01-sheet "Labor None", "Fabrication None" on a $468,346.14 house; a/01-sheet "8 known, 11 assumed, 11 unknown" for two objects, reason cut off; c/01 "Not typed here: it is what the price list says..." a paragraph.
Homeowner: a/01 tiny vanity on endless grid, "3 VIF"; a/01-sheet "position: W 38' 0 1/8", S 26' 8""; c/01 "An item, placed as ... a piece of equipment" reads like a machine.

== foundw (quiet 01-05; 06-08 dense panel, recap on 06/08-sheet crowded with sentences. Software: "Pin" 03-model)
Concrete/mason: 04,06-model footing "Length 40.00 LF" vs wall 40.67; 07-model forms 320.00 vs outside face 162.67; 07/08-sheet "Concrete 7 CY, 6.3086 worked out" is one footing and one wall, while 01-sheet shows 7.00 CY for four footings alone, easy to order short; 01-sheet "4 footings, 136.00 LF, 7.00 CY" one row, no width/depth; 07-model sides not named.
Builder: 01,02-model foundation a faint white outline, reads as nothing; "Next: Draw the walls" stale; 06,07-model "Cost Unknown, 5 lines, no price", no place to type a price in view.
Estimator: 06/08-sheet "Labor 0.82 hr more on 1 line with no price"; "Unknown" column with repeated reasons, "Bought whole 1 material sold whole has a line with no price".
Homeowner: 01-model no foundation visible to speak of.

== gablew (model quiet at rest; long panel with line items, estimate window busy. Software: "values")
Estimator: 04-model no job price anywhere, toast only "Made a gable on edge 2 of Main roof." + "More", cost change hidden; 02-model wall "Cost: Unknown" where it was $970.20, toast a dense paragraph; "12 drawn, no line", "6 VIF, the whole price"; 01-model $970.20 beside "17 lines, no price" of 20; sheets "4.9374 bundle", "0.08 roll", "2.46 sheet" with no order count in view.
Roofer: 03-model selected plane 2 has no tag or fill; colored edges, legend shut, no LF; 03/04-sheet no hip/ridge cap, starter or drip edge; no cap shingles drawn.
Framer: "Order factor 16 LF/piece", "To order 2.4597 sheet". Mason: 02 after "brick veneer" no brick drawn, counted or in the masonry division in view. Homeowner: no price; gable change on far end, hardly visible.

== glassw (quiet with room. Software: "Pin" 05-model, "values")
Roofer: 01-sheet "SQUARES 5.62", no waste or order quantity; edges unnamed, only planes 1 and 4 tagged.
Finish carpenter: 08-model "hand not said... hinge is not said... swing is not said" (thrice); "Where it came from: A frame and a plain leaf" gives no source; door flat slab, window a flat pane.
Estimator: "1 unknown" with nothing saying which; "19 drawn, no line"; 01-sheet tab "Estimate 0".
Homeowner: 05,07-model Layers panel covers the window end of house; roof reads unfinished. Builder: 02-model "Systems" heading empty, "Architectural 4" of what.

== house (quiet at rest; 03,04 cramped with two panels stacked; plan 06,07 busy. Software: "Key X" tip and "Pin" 02-model, "values")
Concrete: slab (b above); no CY/edge LF/footing in view.
HVAC: 03-model Layers over Supply air panel, sizes hidden; 06-model no duct sizes, room tags cover ducts; 08-model bare round duct hangs below ceiling and stops; 03-sheet "SIZE" column holds "Bend", "Equipment", "Fixture"; "Open items 21" cut off.
Plumber: 04-model Layers covers Hot water panel; tags cover heater and fixtures; "not said ... Bend ... 2 EA"; "size unknown 9.40 LF" not marked which run; 05-model heater and red pipe draw through the outside wall.
Electrician: 06,07-model purple lines, no device symbols or circuits; two near-equal purples; 05-08 sheet no electrical list.
Framer: walls LF/SF only, no studs/plates/headers in view.
Builder: red "?" in doors, no swing; "Clashes 11" on sheet but none shown in 02-04 (switch off); "1 joined length", "3 joins with no fitting"; second window stays on first floor takeoff whatever is picked.
Estimator: "239 drawn, no line", "92 VIF", every wall row "Not priced". Homeowner: 08-model washed-out rooms, no floor or base; 01-model flat windows and bare roof.

== itemlibw (01,02 quiet; 03,04 busy with two tall panels, "more below" each. Software: "bench items.csv written to job." 05-model, "Click one." 03-05)
Estimator: 03-05 model the item's own panel shows no size, trade or price figure (the list at left does show sizes and "furnishing"; I saw 03); 01-model after "Imported 57 sample items" no list on screen; 05 message names no folder; 02-05 sheet "Estimate" lit while "More: Takeoff" lit under it, "Estimate 0".
Finish carpenter: cabinets, sofa, bed all "furnishing", no trade heading in view; "36 × 21 × 34 1/2 in" with no W D H; "Drawn as" has no vanity.
Plumber: 02-model vanity a speck, no bowl or front. Builder: 02 after setting down, "Nothing selected."; ~20 "Change" buttons and 20 shape names. Homeowner: "B36", "LS36", "T1884"; "1 VIF"; 02-sheet "and 1 more for the same reason".

== itemneww (quiet 01; 02-05 the right panel a full-height column of shape names. Software: "Tab or Enter... Esc cancels." 01, "Click one.")
Estimator: 04/05-sheet after rename "Open items" lists the size twice with old name, "7 assumed" to "8 assumed"; 02-model says Added but tool chest "Not in the job: 1 assumed, 2 unknown"; 02/03 "No trade said", no control in view to set it; panel shows no typed sizes or Assumed; 03-05 oven drawn as an oven front, the script expects "drawn as a box".
Builder: 03 "Can't delete the item: one is set down from Wall oven, 27 in."; 01 no Add/Cancel button; "No items yet..." stays under the open form; "Kind" blank box, no choices, no trade field.
Electrician: no volts, amps or circuit on the oven. Finish carpenter: oven on bare floor, no mount height or opening. Homeowner: "1 VIF"; 04-sheet "W 2' 5 1/16", N 12' 5"" from what.

== drawnw (model quiet with room; estimate window busy, wordy. Software: "values")
Roofer: garage 01-03 sheet "7 Thermal and Moisture Protection: No line items" while two shingle lines sit under "no division" (house: "7 line items have no division", row 7 cut off); house/02 vs garage/02 "Three-tab" draws the same random tabs as laminated; no hip/ridge cap; no squares on first screen, "plane 1", "plane 2" not told apart, copper line under "and 4 more".
Estimator: every division "No line items / None" while Recap says lines unpriced; long "There is no job cost..." sentences; house sheets list sliced mid-row; "Priced as" says nothing.
Builder: house/05,06 door is a gap with a large red "?", no leaf or words; house/06 pale strips stick past the inner wall face at window and door; nothing locates window or door.
Plumber: house/07 water closet a box on a can; wall and floor one tone, no rough-in size. Finish carpenter: door flat slab, window one pane. Homeowner: "16 drawn, no line"; '"Self-adhered membrane": the line has no price' on which part of roof; blue-gray eave band unexplained.

## Group 5: pagew, planw, pricedw, quantityw, quietw, renow, roadw, roofw, onewallw

All 9 run: 8 PASS, 1 FAIL (quantityw).

COMMIT 635f00ce. Tree clean after the runs. Nothing pushed or committed.

README STUMBLES
- Install and "Try it" worked: apt, rustup line, cargo build (14m41s, 4 cores), window opens under xvfb-run (killed after 80 s), sixteen/estimate/vif/clashes run, bare `buildos` ends rc 1 as said.
- Not done as written: no git clone (used this checkout, so the README's clone line and branch are untested).
- rustup was already here; the curl line also updated stable. 1.97.1 fetched on first cargo call, as said.
- Checks section: apt line, fetch-plans.sh, pip install ifcopenshell worked. Python here is /usr/local 3.13; on stock Ubuntu 24.04 that pip line may be refused (externally managed): not verified.
- cargo test, check.sh, the 27 GB figure: not run.

TABLE
pagew PASS (run 1, 3 min) | planw PASS (run 1, 12) | pricedw PASS (run 1, 15) | quantityw FAIL (runs 1 and 2) | quietw PASS (run 1, 24) | renow PASS (run 1, 17) | roadw PASS (run 1, 7) | roofw PASS (run 1, 8) | onewallw PASS (run 1, 3)

THE FAILURE: quantityw, both runs
Line: 'FAIL: refused, with the figures a wall has: not said: Can't price it by that: wall 1 cost line "Lap siding": its quantity "roof area" uses "roof area", which is not a figure of this thing (a wall has plan length, height, ... both faces net area)'
What was said: 'Can't price it by that: wall 1 cost line "Lap siding". | Wall 1 cost line "Lap siding": its quantity "roof area" uses ... (same figure list) and is not a value entered on the line. A count is typed as a plain number'. The expected string is one sentence with a colon; the window now says a short line, then the detail.
Last picture (quantityw/03): field still holds "roof area"; the notice says only 'Can't price it by that: wall 1 cost line "Lap siding".' with the reason behind More. Panel: Outside face 180.00 SF, and under Quantity "face area is on its centerline".

HOW PICTURES WERE READ
All pictures of the 8 passing scripts, byte-identical duplicates once: about half at full size, the rest on reduced contact sheets (fine print less certain there). Some were read while the next call was still running (no build beside it).

FINDINGS (worst first, at most five a script)

pagew: quiet, roomy. Words: "Enter imports", "its page is read".
- Builder: pages are picked from a list where pages 2-4 are blank and "reading", and page 1's picture is unreadable; "no title read". Caught mid-read; no picture shows the finished list. (02-model)
- Homeowner: "The drawing usda-7213, page 4: its page is read." says nothing I can use. (03-model)
- Estimator: the name box fills with a file name and number "usda-7213.pdf, 1" after a pick was offered by page. (02-model)
- Builder: Open item "corner on the plan ... not yet lined up..." is cut off. (03-sheet)

planw: quiet at rest; with a tool in hand four strips stack bottom left over the drawing (notice, coordinates, tool fields, tools), and Drawing + Layers fill the right side. Words: "snap to", "entered on screen".
- Estimator: walls read 41' 9" x 24' 5" over a drawing that dimensions 41'-3" x 23'-11"; the scale was set from 41' 3" and the walls then traced on those outer lines with Set by = Centerline. Nothing on screen says the takeoff disagrees with the drawing. (plan/07, 08-model, 08-sheet)
- Architect/builder: wall labels and size figures sit on the drawing's own dimensions and title text. (plan/06-model; made-up/02, 03-model)
- Builder: Drawing panel is paragraphs ("it is a scan (1 picture and no drawn lines)...", "No scale yet. Click Set scale, then... until then."). (plan/04-model)
- Concrete/mason: the notice and tool strips cover the foundation plan while tracing. (plan/05, 06-model)
- Estimator: the job name is cut to "Traced from USDA Plan No...." (plan/*-sheet)

pricedw: model window quiet; estimate window wordy and long. Words: "boundary", "as laid", "made-up" as a source.
- Concrete: "Floor 1, edge: centerlines / by what its type is called, as laid". A slab is to be measured outside the wall (call 455). This is the script's job as opened; I did not check how its floor was made. (a/01-sheet)
- Estimator: Rounding up rows read "31 sheets, 30.1218 worked out ... Unknown": quantity is given, the Unknown is money but does not say so. (a/04-sheet)
- Builder: "Living: 6 figures are not worked out / its outline counts on wall 1, wall 3..." and "Door 1, hand: hand not said... its swing is not said" cannot be acted on as worded. (a/01-sheet)
- Estimator: an outside 6 in wall is offered "Interior partition", "Basement wall" and "Take down a partition"; the rows "4 walls, Outside, 6 in" do not look clickable. (a/02, 03-sheet)
- Homeowner: two red ? circles on the doors with nothing on screen saying what they ask. (a/07, 08-model)

quietw: quiet with room at rest at every size; the model keeps the window. Plans are crowded. Words: "Activity log", "Builder" (as a menu item).
- Plumber/HVAC: room labels sit on the bath and utility fixtures, pipes and ducts; at 720-1366 wide they cover each other's rooms and the bath cannot be read. (e/04, f/04, w/03, r/03-model)
- Electrician/plumber: coloured runs on the plan with no key showing (Legend is shut, or absent on the narrow sizes). (r/03, f/04-model)
- Estimator/homeowner: header says "264 unknown" while the recap shows a price marked only Assumed and nothing left out; Labor "None" on a $468k house. (r/01-sheet)
- Estimator: estimate window at its least size (880x420) with larger lettering shows one to four recap rows between header and pinned Price; rows are cut mid-letter under the pin. (p/02-04, s/04-sheet)
- Estimator: a job of 4 priced lines ($2,214) with no division shows every division "None"; the heading says "4 line items have no division" with no dollars. (a/01-sheet)

renow: model quiet; panels wordy when a bearing wall or several walls are picked. Words: "cost line" in notices beside "line item" on buttons (one thing, two words); "Detail comes to", "cannot be extended".
- Estimator: the demolished partition is in no line and no total; the recap says only "Nothing is priced on 5 things (4 walls, 1 room)". The bearing-wall notice (beam, posts, shoring not in the price) is on the wall's panel; I saw nothing of it on the sheet. (renow/11-sheet; multi/06, 12-sheet) [Corrected by the runner after: multi/12-sheet does show the demolition, Open items lists "Wall 5, work: to demolish" and "Wall 5, bearing: bearing"; what is not there is the beam, posts and shoring warning; the demolished wall is in no line or total.]
- Framer/builder: the Takeoff panel gives one wall as Face area 216.00 (centerline), Outside area 220.50, Plan length 24.00, Outside length 24.50, Thickness 0' 6" (6" above). (multi/09, 10-model)
- Builder: "Wall 1 carries 1 cost line, and what stands is not bought again." then buttons "Take its lines off / Keep its lines" in place of Existing / To demolish / New work: hard to tell what is asked. (renow/05-model)
- Builder: with two walls deleted the room still says "Living", with no SF and no mark. (multi/11-model)
- Homeowner: long how-to paragraphs on the panel ("Work (Existing, ...) and Delete act on all that are selected..."; the Add line item help). (multi/02, 13-model)

roadw: quiet, roomy. Words: "made of" on every material line.
- Estimator: rolls are priced in fractions, "0.2255 roll x $180 = $40.59", and plates come as "18.00 piece". (road/12-sheet)
- Homeowner: "Price so far $8,724.36" at the top with 61 lines unpriced reads as the price; only the recap on the sheet says it is not the job's price. (road/12-model, 05-sheet)
- Builder: job panel shows "Wall face, less openings 702 SF" and "Outside face, less openings 702 SF", two names, one figure. (road/03-model)
- Estimator: Price, Job cost, Overhead, Profit all "Unknown" above Markup rows reading 10.00 % and 8.00 %, sourced "made-up plan". (road/03-model)
- Homeowner: Getting started "Price it" is a paragraph. (road/07-model)

roofw: quiet, roomy; the Roof page of the sheet (squares, eaves, hips, ridge) reads well. No software words.
- Roofer: orders in fractions: "13.0711 sheet", "13.1187 bundle", "0.42 roll". (02-model, 05-sheet)
- Roofer: the plane's panel and labels are in SF only ("Surface 380.25 SF"); squares are on the roof's panel and Roof page, not here. (01-model)
- Roofer: rate typed as 2 hr/SQ comes back on the sheet as "at 0.02 hr/SF". (05-model, 05-sheet)
- Roofer: "$35.00/bundle; $105.00/SQ taken as $35.00/bundle." is hard to parse. (03-model)
- Framer: eave, hip and ridge colours with no key showing (Legend shut). (eaves/03-model)

onewallw: quiet, roomy. Words: none that are software.
- Framer/roofer: "Roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft" shows above a row "Height above plate 0 in, none said". Reads as a contradiction and does not say what to do. (01-model)
- Estimator: VIF heading "$804.00 cost impact, 2 lines counted once" over rows $804.00 (2 lines) and $381.00 (1 line), which add to more; nothing on the door's row says its dollars are inside the $804. (05-sheet)
- Estimator: unpriced things read "no dollars" (11 of 13 rows), which reads as nothing riding rather than Unknown. (05-sheet)
- Estimator: one wall panel gives Outside face 195.00 SF and Face area 211.50 SF (centerline). (05-model)
- Homeowner: rooms ask "Check where it is." (05-sheet)

## Group 4: itemsw, jobcountsw, layoutsw, lettersw, lightw, moneyw, movew, navw, legendw

All 9 scripts pass (itemsw only after the README's check installs).

COMMIT 635f00ce. Tree clean after the runs (nothing changed, committed or pushed).

README
- Step 1 apt line: worked. Step 2 rustup: worked (container already had rustup; it updated stable; 1.97.1 is fetched at build). Step 3: cargo build 13m02s on 4 cores, exit 0 (README says about 15). sixteen/estimate/vif/clashes exit 0, bare verb list exit 1 as said. buildos-app under xvfb-run ran 90 s, no panic. The clone line's branch also heads at 635f00ce; I built in the given checkout, not in a clone.
- Stumble (mine as much as the README's): window demonstrations need "The checks" section's apt line, tools/fetch-plans.sh and pip install ifcopenshell, at the bottom of the README. I did only "Install" at first, so itemsw failed. All three then worked as written (pip warns about running as root).
- Not run: cargo test --workspace, tools/check.sh, the gates, any script outside group 4.

RESULTS
itemsw       FAIL run 1, FAIL run 2 (before the check installs); PASS run 1 of a second call
jobcountsw   PASS run 1
layoutsw     PASS run 1
lettersw     PASS run 1
lightw       PASS run 1 (SUN not set, so 05-07 not taken)
moneyw       PASS run 1
movew        PASS run 1
navw         PASS run 1 (about 44 min)
legendw      PASS run 1

FAILURE PARTICULARS
itemsw, runs 1 and 2, same line, printed without the word FAIL: "demos/itemsw.sh needs IfcOpenShell to validate the model (python3 -c 'import ifcopenshell' fails; set PYTHONPATH to where it is)". It comes after the model is written and holds the one IfcFurniture. Environment, not the program.

HOW I READ THE PICTURES: model pictures of the sets mostly as contact sheets at reduced size, key ones full size; identical sheet pictures once. Small text in navw's 34 model pictures was not read one by one.

FINDINGS (worst first within each)

itemsw
- HVAC: two/01-03-model: the two ducts 8 ft up are drawn almost wholly above the top of the window; only their shadow is in view, and nothing on the model window says they clash (the sheet tab says Clashes 1).
- HVAC, estimator: two/01-03-sheet: Takeoff lists floor 1 only; the two ducts are not on it, though the model says "3 drawn, no line".
- finish carpenter: items/02-model: faucet shows, basin hardly reads under the selection box.
- estimator: items/02-sheet: "1 furnishing placed, not priced." repeats what the row above says; "floor 1" lower case.
Room: quiet, model keeps the window. Software words: none seen beyond file names in messages.

jobcountsw
- estimator: 02-model: "Not in the job: 91 assumed, 177 unknown" cannot be parsed; B36, BLB36 and "Base cabinet, 36 in" show identical descriptions; "Change" repeats on every row.
- homeowner: 01-model: "2 drawn, no line" but only the wall can be seen; the refrigerator is hidden behind it.
- builder: 03-model: Shape list is five rows "enamel, box / steel, box" that say nothing; long explaining sentences ("A starter shape is kept as the job's own before it is changed: its figures are shown here and not typed."), against call 297.
- estimator: 01-sheet: "Nothing is priced on 2 things that could be ... no total above" is long, and there is no total above it.
Room: 01 quiet; 02-03 busy (two tall panels, a long list). Words: "bench", "blocks", "starter shape".

layoutsw
- estimator: 04-sheet, 09-sheet: file names on screen ("addition-12", "addition-12-ft"); two columns both titled "Addition 12 ft"; difference header "Addition 12 ft (addition-12-ft) less Addition 12 ft (addition-12)".
- builder: one missing thing has two wordings: "needs overhead and profit" (model) and "needs markup" (Alternates sheet).
- estimator: 02-11-sheet: Open items notes are cut off mid-sentence ("wall 1 is cut to wall 5, whose line or..."); areas to thousandths ("368.125 SF").
- homeowner: 01-11-model: the red dashed wall has no label until Legend is opened; no size or room name; "5 VIF, the whole price" is not understandable.
- builder: 05/07-sheet: "Nothing drawn yet" sits in the alternates pick list beside real alternates.
Room: quiet, much room. Words: file slugs.

lettersw
- builder, homeowner: a/01-model, a/02-model (small window): room labels cover most of the plan; "Utility" sits over the top wall; rooms, doors and fixtures cannot be read under them.
- estimator: all sheets: whole house shows Labor "None" and Fabrication "None"; would not trust the $468,346 without being told it is all material and subcontract.
- estimator: a/01, a/02, b/01-03-sheet: the fixed Price bar slices the row under it in half (Job cost or General conditions); the job name is cut to "Sample whole house (not a...".
- concrete: b/01-model: foundation plan is two rectangles with overall sizes only; no footing width or thickness, nothing says which line is footing.
- builder: b/03-model: "No items yet. Import the Sample catalog (Job menu, Import), or make one with New item." wordy.
Room: quiet at a/01, b/01; b/02 tool fly-out covers the plan (expected while open). Words: none.

lightw
- plumber, electrician: 04-model: room labels cover the water heater, tub area and runs in Utility and Bath; no pipe or duct sizes; with no legend on the picture the line colors are unnamed.
- framer: 04-model: stray "12' 0"" and "40' 0"" inside the rooms with no dimension lines; overall 40' 6"/28' 6" with no witness lines.
- homeowner: 04-model: red "?" in every doorway, unexplained.
- finish carpenter, homeowner: 01-03-model: front door has no knob or hardware and no step.
Room: clean, quiet. Words: none.

moneyw
- estimator: 01/02-sheet: VIF list has two rows both "Main roof (roof)", $512.55 (2 lines) and $71.55 (1 line), under "$512.55 cost impact"; reads as not adding up.
- estimator, roofer: 04/05-sheet: quantity "143.1084 SF", four decimals.
- roofer: 01-03-model: "Roof 1 1/2 in below the walls' top: 8 ft 10 1/2 in at the outside face, top at 9 ft" is hard to follow; "plane 1 (roof plane)" says it twice and planes 2-4 "no dollars".
- builder: 04-model, 04-sheet: added labor line lands under "No division"; panel shows "quantity ÷ factor" and "order × unit cost".
- homeowner: 05/06-model: after wall 1 is deleted the roof stays with a whole side open and nothing on screen marks it as unsupported (the message gives dollars only).
Room: 01 quiet; 02-04 the right panel is a long dense column. Words: "factor".

movew
- builder: 04, 08-model: "wall 2" beside "Wall 1", "Wall 3", "Wall 4".
- builder: 04-model: message says only "Moved wall 2 4 ft east."; nothing says floor, footing and roof went with it (the .md/README line says the card says so).
- estimator: all sheets: "Price: needs both" does not say both what on that line; third wording beside "needs overhead and profit".
- concrete, homeowner: 01-08-model: broad grey band outside the walls and a dashed center line are not named on the picture (Legend shut).
Room: quiet, much room. Words: none.

navw
- electrician: a/06-10, b/02-model: the power run comes down in front of the receptacle face and ends in the middle of the plate; reads as wire through the cover.
- finish carpenter, builder: e/05-11-model: "Hand: hand not said / its hinge is not said, and its swing is not said", long and said three ways.
- homeowner: d/02-03-model: after "The whole job, in view." the house sits well right of center and a "Pinned view" mark stays over a window.
- homeowner: h/02-model (walking): most of the picture is flat dark grey ground.
- all seats: a/02, b/01, c/01-model: see-through from far out, the house is a small thumbnail where nothing can be told apart.
Room: quiet; the model keeps the window. Words: "Pin"/"Pinned view".

legendw
- builder, estimator: d/01-sheet (worst of the group): Takeoff lists the renovation's walls with no word for new, existing or demolish, and "Walls, total 98.00 LF, 882.00 SF" adds in wall 5 (16.00 LF, the wall in the middle that the legend shows as Demolish) and the existing wall. layoutsw's Alternates sheet keeps these apart. Wall 1 also carries no "Not priced" mark though Estimate has 0 lines (that may be because it is existing, but nothing says so).
- plumber, electrician: h/04-model: with Known/Assumed/Unknown on, runs turn orange and Power, Cold water, Hot water, Lighting drop out of the legend; no "Unknown" row in "How sure" while the header says 264 unknown.
- HVAC, plumber: h/06-model: "4 clashes" and "7 clashes" tags float over or away from the room names; the crosses are tiny; which things clash cannot be read.
- homeowner: h/07-sheet (second window): the open legend covers the upper left of the plan.
- builder: r/01-02-model: a job with a roof drawn still says "Next: Add level · 1 of 9" (not checked whether that job holds a level).
Room: quiet, the legend is small and useful. Words: "How sure" is fine; none software.

ACROSS SCRIPTS: the model window is quiet and has room almost everywhere; busy ones are jobcountsw's Tool chest + item panel, the line-item panel in moneyw 04, and the small window's plan in lettersw.

## Group 7: thingsw, toolsw, tracew, tradesw, turnw, vocab1w, vocab4w, waysw, wholejobw

COMMIT: 635f00ce (claude/hopeful-cannon-kng8eo; claude/nifty-tesla-qmn44n is at the same commit).

README: no stumbles; steps 1-3 worked as written. Rust was already installed (rustup only warned of an existing settings file) and I used the existing checkout instead of cloning. First build 12m26s on 4 cores, exit 0, one future-incompat warning (proc-macro-error2). sixteen/estimate/vif/clashes exit 0; the window opened under xvfb. fetch-plans and pip ifcopenshell worked. NOT run: cargo test, tools/check.sh (not asked). Nothing changed, committed or pushed.

RESULTS (all on the first run)
thingsw PASS | toolsw PASS | tracew PASS | tradesw PASS | turnw PASS | vocab1w PASS | vocab4w PASS | waysw PASS | wholejobw PASS
9 passed, 0 failed. No failing lines; no expectation left behind by call 520 or 522 showed up in this group.

Picture paths are under demos/captured/. toolsw writes to tools/, tradesw to layers/, vocab1w to vocab1/, waysw to ways/.

== thingsw == (house and row views quiet with room; the bench screen is busy)
ESTIMATOR: Labor "None" and Fabrication "None" beside a $468,346.14 price so far (thingsw/roof/01-sheet.png).
PLUMBER: double-bowl kitchen sink sits on the floor against the wall, no cabinet or counter; sheet says "no height given, set on the floor" (thingsw/05-model.png).
ROOFER: a plain blue box on the metal roof with no name or flashing; vent flashings are flat square plates laid over the standing-seam ribs (thingsw/roof/02-model.png).
ELECTRICIAN: receptacle is filed under "2 fixtures" with the kitchen sink (thingsw/01-sheet.png); on the bench the 1/2 in, 2 3/4 in, 4 1/2 in marks lie on the floor away from the receptacle (thingsw/09-model.png).
BUILDER: hover label "Water heater, 50 gal" floats over the oven cabinet and reads as the cabinet's name (thingsw/07-model.png).
Words: "3 blocks", "enamel, box", "Priced as".

== toolsw == (quiet, roomy)
FRAMER: placed doors carry no width or location dimensions; only the overall 24' 0" (tools/03-model.png, 05-model.png).
ESTIMATOR: the takeoff has no door rows or schedule, only "1 door"/"2 doors" in the header and Open items (tools/02-sheet.png, 05-sheet.png).
HOMEOWNER: "hinge: left from the push side (the wall's first end)", "swing: to the north (left of the wall's line)" are hard to read (tools/02-sheet.png).
Words: none beyond the above. Opening figures (23.33, 41.11 SF) check.

== tracew == (quiet, roomy)
ESTIMATOR: "Walls, total" LF does not add to the rows shown: 31/17/31/17 gives 95.99 (tracew/04-sheet.png), 30/16/30/16 gives 91.99 (05-sheet.png), 98.99 (06-sheet.png), 30.50/16.50 twice gives 93.99 (08-sheet.png). SF totals add.
BUILDER: typed 10 ft, drawing and takeoff read 10' 6" (outside face) with no word why (tracew/more/07-model.png then more/08-model.png).
BUILDER: opposite walls read 16' 11 15/16" against 17' 0 1/16", and 30' 11 15/16" against 31' 0" (tracew/04-model.png).
HOMEOWNER: an empty job already shows "VIF list 2" and "Ground, elevation: 0 ft, and 3 more" (tracew/01-sheet.png); "Hall: 6 figures are not worked out" is unclear (08-sheet.png).
BUILDER: scan import says "198,325 points, measured in meters" on a US job (tracew/02-model.png).

== tradesw == (with Layers open the panel is dense, the model still keeps most of the window)
ESTIMATOR: "Not in job cost: floor: Floor joists..." then "floor: Floor joists..." again, no way to tell which floor; the text above is long ("it is the price of the lines in the job cost, not of the job") (layers/06-sheet.png).
ELECTRICIAN: ten tags read "power/lighting, size not known"; no panel, receptacle or switch is named in the electrical view (layers/09-model.png).
BUILDER: with Clashes on, the tag reads "11 clashes" while the panel and sheet read 12 (the twelfth has its own differently worded tag) (layers/16-model.png, 17-sheet.png).
FRAMER: "joists: direction not said"; the 6x6 posts are drawn as dark blue-black sticks among the lumber (layers/10-model.png).
FINISH CARPENTER: the front door is a flat brown slab, no panels or hardware (layers/01-model.png).
(Also for the concrete man, below the five: footing tags "24 in x 12 in" beside pad tag "36 × 36", layers/11-model.png.)
Words: long mode messages ("the rest of the house shown as glass, sizes on").

== turnw == (quiet, roomy)
ELECTRICIAN: importing the items table changes the placed panelboard from 15 to 20 in wide; the message only says "Imported the catalog “turned items”: 57 items read, 1 set on the job." (turnw/04-model.png).
ELECTRICIAN: panel set half into the wall shows a small red mark; message "Set one down on Ground." says nothing of the wall (turnw/02-model.png).
HOMEOWNER: "turned: 90 deg / turned (turned by hand in the model)" says it twice (turnw/03-sheet.png).
ESTIMATOR: one thing, two names: wall type "wall 6 in" here and in toolsw/thingsw (turnw/01-sheet.png), "6 in wall" in tracew and wholejobw.

== vocab1w == (quiet, roomy, first screen shows few things)
HOMEOWNER: Shortcuts "P, M and G  Pitch, eave, gable": which key is which (vocab1/w/05-model.png).
HOMEOWNER: "VIF" is not explained in Getting started (vocab1/w/06-model.png).
BUILDER: Import Drawing shows "No drawing here." with "Or type its name", against the rule that a file is picked (vocab1/w/07-model.png).
BUILDER: Activity log carries noise lines such as "Text size: 1 of 4" (vocab1/w/04-model.png).
Words: "Database" in the Import and Export menus (vocab1/w/02-model.png, 03-model.png); "Activity log".

== vocab4w == (house views quiet; the item panel is tall, dense and cramped with formula text; Layers open is dense)
ESTIMATOR: a line under a panel headed "Outside face 180.00 SF" explains its quantity as "face area (face area is on its centerline)": contradicts the head and reads as nonsense (vocab4/u/04-model.png, 04-sheet.png). Worth a look against call 522.
PLUMBER: a lavatory's "Set in place" line from the sample assembly "Bought and set" lands in Division 11 Equipment, not 15 Mechanical (vocab4/q/01-sheet.png). (The Div 7 on its other line was typed by the script; not a finding.)
BUILDER: "the line is made of the element's material, and the element does not say what it is made of", with "quantity × factor", "order × unit cost" and a bare "1" under "1 EA" (vocab4/u/06-model.png, 06-sheet.png). "element" is a software word.
BUILDER: the message "Clashes: See through is on until Clashes is off." stays up after Clashes is off and the house is solid again (vocab4/h/06-model.png, 07-model.png).
HOMEOWNER: clash list and notes are not for people: "Location (E, N, up)", "4' 4" E, 5' 10" N of the SW corner", "piece 2 of 3", "a joint is not a clash: each run is left out a little way either side" (vocab4/h/04-sheet.png, 05-sheet.png).
Words: "element", "factor", a supplier column headed "Generic" (q/01-sheet.png), "Priced as", "3 VIF, the whole price".

== waysw == (quiet at the opening size; at the smallest sizes the tool palette and the cabinet key cover most of the plan)
ESTIMATOR: the same price reads "$468,346" in the model window and "$468,346.14" on the sheet (ways/d/02-model.png, e/01-model.png).
BUILDER: at the smallest size room labels pile over each other and over the walls; the plan cannot be read, and the Cabinets key then covers it almost whole (ways/e/01-model.png, e/02-model.png).
ESTIMATOR: at the largest text the "432 line items" under Job cost is sliced in half by the pinned Price row (ways/c/01-sheet.png).
HOMEOWNER: on foot, nothing on the bar shows Walk is on or how to leave it (no mode is lit); only "On foot. More" (ways/c/03-model.png).
BUILDER: a stray blue "+" sits in the top left corner of the window (ways/e/01-model.png, e/02-model.png).
Words: job menu item "Builder" does not say what it opens (ways/a/02-model.png).

== wholejobw == (quiet, roomy)
BUILDER: the traced drawing in 3D is so faint and foreshortened that its text and dimension cannot be read (wholejobw/01-model.png).
ESTIMATOR: Open items lines are cut off ("its lower-left corner put at the plan's corner; not yet lined up...") and name the file "Made-up-plan" as if it were a thing (wholejobw/01-sheet.png, 02-sheet.png).
The takeoff's LF and SF totals add (02-sheet.png). No software words seen.
