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
