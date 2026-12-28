# The window read, round e of 2026-12-28: all 74 demonstrations, nine runners

Nine runners (Sonnet, each on its own clean clone, built from the README
as written) ran `tools/window-run.sh` on their group and read every
picture from the seats of call 286. They were started on b572e588 (the
program of 6fb19b0b); the floor's edge drawn in the siding's plane was
mended on b3975d51 while they ran (call 532), and each was asked to
finish its group once and say which commit each script ran on. Each
report is below as it was sent, in the order they came. Nothing here is
ruled; the ruling is a call.

## Group 3, as sent 2026-12-28T04:12:45Z

WINDOW RUNNER, GROUP 3, ROUND 28e — FINAL

Commit: b572e588 (claude/hopeful-cannon-kng8eo; claude/nifty-tesla-qmn44n was at the same commit). Nothing committed or pushed; working tree clean at the end.

README
No step of "Install on Linux" or the first three lines of "The checks" failed. Notes:
- Step 3's git clone was not re-run: the session's existing checkout was used, so this is not a from-nothing clone.
- The rustup installer found an existing rustup, warned about its settings file and updated stable; rust-toolchain.toml pins the build's version, so nothing followed from it.
- First cargo build: 13m16s on 4 cores (README says about 15). One future-incompat warning (proc-macro-error2).
- cargo run -p buildos-app under xvfb-run ran until my 45 s timeout; only winit XSETTINGS and software-rendering warnings. The sample-house verbs ran rc 0; bare `cargo run -p buildos` ended 1 as the README says.
- pip install ifcopenshell went in as root with pip's usual warning.
- Not run: cargo test --workspace, tools/check.sh, any command-line demonstration.

RESULTS (tools/window-run.sh, three a call, 03:02–04:11 UTC): all PASS on run 1
firstw PASS | fixes209w PASS | foundw PASS | gablew PASS | glassw PASS | house PASS | itemlibw PASS | itemneww PASS | drawnw PASS
No failures, no second runs.

Pictures: all 132 read, except those a pixel comparison found the same as one already read.
Paths below are under demos/captured/ (glassw writes to glass/).

FINDINGS, worst first

firstw — quiet, has room. Words: "Layers: 1 off", "order factor".
- ESTIMATOR: open items read "House: 19 figures are not worked out / its outline counts on wall 1, wall 2, wall 3..." — cannot tell which figures, or what to do. first/04-sheet, 06-sheet
- HOMEOWNER: top of the sheet counts "136 values known · 574 assumed · 236 unknown"; open items name the drawing "usda-7213, page 4, corner on the plan: E 0' 0", N 0' 0"". Neither can be read. first/06-sheet, 02-sheet
- FINISH CARPENTER: the window in 3D is one flat pane, no sash; the door a flat brown slab. first/06-model

fixes209w — a, b model quiet with room; c (two long panels) and the open Layers panel are busy. Words: "Bench"; "furnishing" for cabinets.
- BUILDER / HOMEOWNER: a pale ragged band runs across the sample house's front wall between the two floors; it looks torn or damaged. fixes209w/b/01-model (also house/01-model, where it is brown/tan on two walls and much worse). My inference, not verified: two faces in one plane at the upper floor's edge, which would fit 6fb19b0b laying floors to the outside face.
- ESTIMATOR: the corner says "2 drawn, no line" with a vanity and a stool placed, while the stool has no size and is not drawn (the sheet says "1 furnishing cannot be drawn"). fixes209w/a/01-model, a/02-sheet
- PLUMBER: a fitting row reads "not said · Bend · 2 EA"; nobody can order it or find it. fixes209w/b/06-sheet

foundw — quiet, has room; the thing's panel gets dense once line items open.
- BUILDER: "Next: Draw the walls · 2 of 9" with the button "Add level", on a job whose four foundation walls are already drawn. foundw/01-model to 07-model
- CONCRETE: wall 1's panel says "Outside face 162.67 SF" (tag "40' 8" outside") while its forms line under it says "320.00 SF, 2 × face area (on its centerline)": two faces for one wall side by side. foundw/06-model
- ESTIMATOR: the recap explains itself in long lines ("Overhead has not been entered; enter a percentage, 0 if there is none"; "There is no job cost: no line with a cost type and no allowance comes to a figure"). foundw/08-sheet (same in drawnw sheets)

gablew — model keeps its room; with line items open and the long message it is busy.
- ROOFER / ESTIMATOR: quantities to four places nobody can order: "To order 2.4597 sheet", "6.1716 bundle", "$33.3333/bundle". gablew/03-model, 04-sheet
- BUILDER: the corner reads "6 VIF, the whole price" (then "5 VIF, the whole price"); I could not tell what it says. gablew/01-model to 04-model
- ESTIMATOR: the message after the assembly change is three lines of prose ("3 line items of the assembly it had came off... (2 of them had no price yet)"). gablew/02-model

glassw — quiet, has room. Words: "Architectural" as a layer.
- FINISH CARPENTER: the door's panel says it three times over: "Hand: hand not said / its hinge is not said, and its swing is not said", then "Hinge not said", "Swing not said". glass/08-model, 09-model
- ESTIMATOR: "Where it came from: A frame and a plain leaf" answers how it is drawn, not where it came from. glass/08-model
- ROOFER: the fascia is a thick blank grey slab, as deep as a beam, with no gutter, drip edge or soffit. glass/04-model (same in drawnw/garage)

house — model quiet; the Layers panel plus a system panel is busy.
- BUILDER / HOMEOWNER: the torn brown/tan fragments across two walls as the sample house opens (see fixes209w). house/01-model
- HVAC: picking "Supply air" or "Hot water" with Layers open puts the system's panel UNDER the Layers panel; only its head (Runs, Pieces) shows. house/03-model, 04-model
- HOMEOWNER: on foot inside, a blue duct hangs across the room below the ceiling and ends in mid-air; it reads as a mistake. house/08-model

itemlibw — busy when the tool chest and the item panel are both open.
- FINISH CARPENTER / HOMEOWNER: cabinets and the vanity are all "furnishing", listed by code (B36, BLB36, DB18, F3, LS36) with no words. itemlib/03-model
- ESTIMATOR: explanations on the item panel where a word would do: "Click one. Every one of this item already placed is drawn that way, inside the box of its sizes"; "What its name says" as a choice. itemlib/03-model
- HOMEOWNER: an open item reads "position: W 2' 5 1/16", N 12' 5"" — measured from nothing a person can find. itemlib/05-sheet

itemneww — quiet, has room.
- ESTIMATOR: after the rename the open items carry TWO "Wall oven, single, size: 27 × 24 × 29 in" lines, one still saying "Wall oven, 27 in: typed in the window..." for one oven. itemnew/05-sheet
- BUILDER: New item asks "Kind" as a typed field ("equipment"), with no list to pick from. itemnew/01-model
(Nothing third.)

drawnw — quiet, has room.
- PLUMBER / HOMEOWNER: the water closet is a plain cylinder with a box for a tank that looks to float above and behind it. drawnw/house/07-model
- ESTIMATOR: every line it priced "has no division" (all 16 divisions read "No line items" while 7 lines exist). drawnw/house/01-sheet, garage/03-sheet
- BUILDER: zoomed on plan, the door is a bare gap with a jagged red "?" across it, no leaf or swing; a pale slab of the window shows outside the wall's line. drawnw/house/06-model

## Group 9, as sent 2026-12-28T04:17:33Z

RUNNER GROUP 9, round 28e. FINAL REPORT.
Commit: b572e588 (program as 6fb19b0b). Nothing committed or pushed; no script or program file changed.

README
- "Install on Linux" and the first three lines under "The checks" worked as written. No stumbles.
- Not done as written: rustup was already on the machine (step 2 not run); the clone line was not run (origin claude/nifty-tesla-qmn44n is at the same b572e588).
- First `cargo build`: 12m12s on 4 cores (README says about 15). `cargo run -p buildos-app` opened under xvfb-run (I stopped it with a 60s timeout).
- `pip install ifcopenshell` worked here on a /usr/local Python 3.13; this does not show what stock Ubuntu 24.04 pip does.
- Not run: cargo test, tools/check.sh.

RESULTS
pagesw      PASS (run 1) 02:59-03:05
partitionw  PASS (run 1) 03:05-03:10
teeoffw     PASS (run 1) 03:10-03:16
outinw      PASS (run 1) 03:17-04:16, alone
No failures.

FINDINGS (all pictures under demos/captured/)

== outinw (folder outin/) ==
BUILDER / HOMEOWNER
1. Tan bands show through the siding on the front wall at the second-floor line, in a different broken shape in each picture, like two surfaces fighting. The house looks broken. outin/a/01,02,03,04-model.png, d/01,02,03-model.png. My guess, NOT verified: the floor edge now sits flush with the outside face (6fb19b0b).
ESTIMATOR
2. The Open items say a prior estimate of 830 lines adding to $355,347.19 came in, while the box above says "No line items or allowances in this job." outin/b/04-sheet.png
PLUMBER / BUILDER
3. Copy-back panel: "Take all" and the one change both show only "job cost $355,397.19". The change's 4 EA and $50.00, and the cost without it, are in what the program says (d/said.txt) but not on the panel. outin/d/02-model.png
(This job's price is $422,152.46; it is the script's own `sixteen --assembled` house, not the brief's $468,909.98, which I did not check.)
Room: quiet; the model keeps most of the window. Longest thing is the opened Database list. Words: "Database", "Sample database" read as software words (outin/a/02, b/02-model.png).

== teeoffw ==
HVAC / ESTIMATOR
1. Duct 3 made 8 in round (was 6): surface goes 65.97 to 87.96 SF, but Cost stays $420.00 and All in $10.00/LF, with nothing said about the price. I did not check whether this is intended. teeoffw/10-model.png (before: 09-model.png)
ESTIMATOR / BUILDER
2. VIF rows are a long run-on: "...its connection 1 (duct), its connection 2 (duct), its connection 3 (duct) and its system. the pieces add to the run's length wherever the cut is" (lower-case sentence start). Open items add "connection 1 (duct): E 0' 0\", N 0' 0\", H 0' 3\"" and "2 figures are not worked out". teeoffw/01-sheet.png and the other sheets
HVAC
3. Ducts on the plan carry no size or system; all look alike until one is picked. teeoffw/02, 05-model.png
Room: the plan is quiet; duct 3's panel with "Where it came from" open is a tall dense column (10-model.png); the sheets are dense text. Words: nothing clearly software.

== partitionw ==
FRAMER
1. The partitions' lengths (15' 6\") stand in open floor with no dimension line or leader; with two partitions you cannot tell which wall each belongs to. partitionw/03, 04-model.png
ESTIMATOR
2. Open items read "order factor: 0.002088889 pail/SF", "0.00148 roll/SF"; not figures an estimator says. 97 to 142 open items under a four-to-seven-wall takeoff. partitionw/01, 04-sheet.png
ESTIMATOR / BUILDER
3. "Exterior wall ... total" 101.50 LF takes in wall 6, which stands inside the house marked "one face" (the script's kept own pick), and the total's note wraps to three lines ("outside walls at the outside face, partitions one face"). Nothing flags an exterior wall priced inside. partitionw/04-sheet.png
Room: quiet; the model keeps most of the window. In 04-model.png three strips stack above the dock at lower left. Words: none.

== pagesw ==
BUILDER / HOMEOWNER
1. The toast reads "The drawing made-up-set, page 3: its page is read." It does not say anything a person can use. pagesw/a/02-model.png
ESTIMATOR
2. Open items: "Made-up-set, page 3, corner on the plan: E 0' 0\", N 0' 0\"" with its reason cut off ("not yet lined up..."), and "Ground, elevation: 0 ft, and 1 more for the same reason" does not say what the other one is. pagesw/a/02-sheet.png
FINISH CARPENTER / BUILDER
3. "Door 1, hand: hand not said / its hinge is not said, and its swing is not said" says one thing three times. pagesw/b/02-sheet.png
Room: quiet, with room; first screens show few things. Words: none.

## Group 2, as sent 2026-12-28T04:17:40Z

ROUND 28e, WINDOW RUNNER GROUP 2: FINAL REPORT

Commit: b572e588. Run 2026-12-28 UTC.

README: no stumbles. Install lines, clone line (into a scratch folder, same commit; the build and runs were in the session's own clean clone), build (825 s wall, 4 cores), the window, the four command lines and the first three lines under "The checks" all worked as written. Running the README's commands leaves house.json in the repository root; I removed it, tree clean.

RESULTS (all on the first run, no .1 failure logs)
clashw PASS
d2 PASS
d4w PASS
d5w PASS
doorpickw PASS
draww PASS
dressw PASS
facew PASS
fieldw PASS
Failures: none.
Not run: cargo test, tools/check.sh, any demonstration outside group 2.

FINDINGS (worst first, at most three a script; picture paths under demos/captured/)

clashw (clash/)
1. HVAC: 07-model.png, in 3D the clash label box sits on the crossing and hides the clash marker.
2. HVAC, estimator: 04-sheet.png, 05-sheet.png, Open items read as machine text: "6 in round elbow, what it is: 6 in round elbow", "turned: 180 deg", "connection 1 (duct): E 0' 0", N 0' 0", H 0' 3"", "size: 6 x 6 x 6 in" for a round elbow.
3. Homeowner, builder: 01-model.png, "Clashes: See through is on until Clashes is off." is not understood.
Window: model quiet with room; the sheet's Open items wordy. Words: "values" ("105 values known"), "Selected".

d2 (d2/)
1. Estimator: 08-sheet.png shows quantity "Unknown" for "Copper standing seam panels", plane 1, while the model panel (07-model.png, 08-model.png) shows Quantity 283.9250 SF. Two answers for one thing (waste not entered).
2. Builder, homeowner: 01-model.png, "Next: Add level · 1 of 9" on a finished house with a roof and 34 things drawn.
3. Roofer: 02-model.png "Where it came from: Bare" is not understood; 07-model.png quantity to four decimals (283.9250 SF).
Window: model quiet with room; estimate window wordy (01-sheet.png, "the line has no cost type, so it is in no row of the recap"; its last row is cut under a blank strip).

d4w (d4/)
1. Roofer, homeowner: 03-model.png (also 04 to 06), selecting the hidden "east" plane draws its blue outline through the roof, over the south plane, with no "east" label.
2. Estimator, builder: 02-sheet.png shows a developer's note: "which cost code scheme this job is to follow is not settled".
3. Estimator: 06-model.png "North: allowance set to $28.00." has no /SF; 05-model.png long sentence with "~$7,924.06 ... its lines are in no total until they carry it".
Window: model quiet; messages long.

d5w (d5/)
1. Estimator: 11-sheet.png, the labor column "Off ($1,207.48)" is clipped (the O is cut).
2. Estimator: 04-sheet.png, 05-sheet.png, Tinners Yard total $6,714.91 covers 2 of 4 lines but stands bold beside full totals and reads cheapest (the "2 of 4" note is there, smaller).
3. Builder, roofer: 06-model.png panel heading "Roof: main-roof" reads as a file name; 07-model.png "461.1890 LB" to four decimals.
Window: model quiet; line item panel dense with stacked formulas; estimate sheet busy.

doorpickw (doorpickw/)
1. Finish carpenter, homeowner: 05-model.png, the entry door placed on the north outside wall swings out of the house by default (the south one swings in).
2. Estimator, builder: 01-sheet.png open items "order factor: 0.002088889 pail/SF", "0.00148 roll/SF".
3. Finish carpenter: 02-model.png, 04-model.png, the hover tag "Wall 5" / "Wall 1" lies over the door swing.
Window: quiet with room. No software word noted.

draww (draw/)
1. Plumber: 11-model.png, the lavatory snaps to the north outside wall's centerline and stands half outside the house with no warning on the plan (only the Clashes count in the other window).
2. Finish carpenter, homeowner: 09-model.png, the south exterior door swings out of the house; 09-sheet.png says it as "swing: out (right of the wall's line)", "hinge: left from outside (the wall's first end)".
3. Framer, estimator: 13-model.png "Where it came from: A frame" reads as an A-frame; sheet lines such as "Wall 5, wall line: W 2' 1", S 9' 3" to W 2' 1", N 6' 9"" are not read by anyone on site.
Window: quiet with room.

dressw (dress/)
1. Homeowner, mason, builder: priced/02-model.png, a torn, speckled pale band across the siding at the second floor line; fainter in priced/01-model.png; in bare/01-model.png stray picket-like marks across the walls at the floor line. Looks broken. The most visible defect in this group.
2. Roofer: close/01-model.png, close/04-model.png, the hip cap is a wide flat dark band off the hip line, ending in a block over the fascia corner.
3. Finish carpenter, homeowner: close/03-model.png, the door is a flat blank brown slab (no panels or hardware) and the window glass flat blue with no sash.
Window: quiet with room.

facew (face/)
1. Estimator, builder: 03-sheet.png and 04-sheet.png, "traced by its face over the plan plan" (word doubled).
2. Estimator: 04-sheet.png, 06-sheet.png, "West: 6 figures are not worked out" / "its outline counts on wall 1, wall 3, wall 4..." does not say what is missing or what to do.
3. Builder: 05-model.png, "Face is off: no wall of the plan lies under this point." does not say what to do (Centerline has already been switched on).
Window: model quiet with room; Open items wordy. Words: "figures", "values".

fieldw (field/)
1. Electrician, plumber, HVAC: 03-model.png, 04-model.png, 05-model.png, the duct and two pipes cross with no clash mark at all on the plan while the other window counts "Clashes 2" (marks show in 01-model.png with the VIF list up).
2. HVAC, plumber: 01-model.png the two clash tags are identical and headed "ground" (the level), and 06-model.png "Clash: 12 x 8 duct and 2 in pipe" does not say which pipe (the list calls them pipe 1, pipe 2).
3. Estimator: 01-sheet.png VIF list, "with ground" in the Cost impact column is not understood; 05-sheet.png "Not tested" is five long program sentences, one saying a door's "hand is not held".
Window: model quiet with room; the Clashes sheet wordy. Words: "values".

## Group 3, as sent 2026-12-28T04:18:11Z

WINDOW RUNNER, GROUP 3 — addendum, completes the final report sent just before (your two messages were read after it).

WHICH COMMIT EACH SCRIPT RAN ON
- b572e588: firstw, fixes209w, foundw, gablew, glassw, house, itemlibw, itemneww, drawnw — all PASS run 1. Every finding in the report is "on b572e588".
- a37ce1c5: house only, run again — PASS run 1 (04:13–04:18 UTC). a37ce1c5 is what the pull gave; its crates/library/demos/tools are the same as b3975d51's. Incremental rebuild took 20 s.

THE BAND
On a37ce1c5, house/01-model (sample house as opened, walls not priced) is clean: the brown/tan fragments across the two walls are GONE.
NOT checked: the pale band over the lap siding on the PRICED sample house (fixes209w/b/01-model). fixes209w was not rerun, since you asked for one script.
Of the other house pictures on a37ce1c5 I read only 01-model.
