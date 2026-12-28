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

## Group 2, as sent 2026-12-28T04:30:34Z

GROUP 2 ADDENDUM (your two messages reached me after my final report went).
All nine results and all findings in that report are on b572e588 ("on b572e588").
Then pulled and rebuilt (HEAD a37ce1c5; no difference from b3975d51 in crates, library, demos or tools) and ran dressw only, on that commit: PASS run 1, 04:18-04:30 UTC.
The pale band across the siding at the second-floor line is GONE: not on dress/priced/01-model.png, dress/priced/02-model.png or dress/bare/01-model.png (the stray marks on the bare walls are gone too). So dressw finding 1 is closed. The other dressw pictures were not re-read on this commit. Nothing committed or pushed.

## Group 5, as sent 2026-12-28T04:41:10Z

WINDOW GROUP 5, FINAL REPORT
Commit b572e588. Nothing committed or pushed; no tracked file changed.

README, from the top: apt line, rustup, clone, cargo build, the checks' first three lines and the four buildos verbs worked as written. cargo build took 13m23s on 4 cores (one future-incompatibility warning, proc-macro-error2). Stumbles: Rust was already on this machine (the rustup line updated it to 1.101.0), so a truly bare machine was not tried; "the first cargo run builds a few minutes more" did not happen, cargo build had built it all. buildos-app under xvfb-run ran until my 420 s timeout, no panic. NOT run: cargo test --workspace, tools/check.sh.

SCRIPTS (all run 1; no second runs, no failures)
pagew PASS | planw PASS | pricedw PASS | quantityw PASS | quietw PASS | renow PASS | roadw PASS | roofw PASS | onewallw PASS

FINDINGS, worst first within each script (files under demos/captured/)

pagew: model keeps the window, quiet.
- BUILDER pagew/02-model: thumbnails of pages 2-4 are blank white and page 1 illegible; pages are told apart only by "no title read"/"reading".
- HOMEOWNER pagew/03-model: the message "its page is read." says nothing.
- ESTIMATOR pagew/02-model: "usda-7213.pdf, 1" (file name, comma, page) stands in the type box.

planw: model keeps the window; the Drawing panel on the right is wordy.
- FRAMER/BUILDER plan/07-model: walls labelled 41' 9" and 24' 5" over a sheet dimensioned 41'-3" x 23'-11". The demo presses Centerline (call 487) though its header says the sides are typed as the sheet dimensions them.
- ESTIMATOR plan/made-up/03-model (also 02): 30' 6" sits on the drawing's own dimension line just above its 30'-0", two figures stacked, and a label overprints the sheet's title.
- HOMEOWNER plan/01-model: the Drawing panel is paragraphs ("it is a scan (1 picture and no drawn lines)...").

pricedw: model window quiet; estimate window dense and wordy.
- BUILDER/HOMEOWNER pricedw/a/07-model: doors on the plan are a large red "?" circle filling the opening; they do not read as doors (same in onewallw/04-model).
- ESTIMATOR pricedw/a/01-sheet: Open items in machine talk ("by what its type is called, as laid").
- ESTIMATOR pricedw/a/06-sheet: the recap is prose ("12 materials sold whole have a line with no price; 1 has a line with no quantity, not in this").

quantityw: quiet.
- ESTIMATOR quantityw/03-model: panel says Outside face 180.00 SF while the line's formula says "(face area is on its centerline)" (same in onewallw/05-model: 195.00 against Face area 211.50).
- ESTIMATOR/BUILDER quantityw/03-model: refusal "Can't price it by that: wall 1 cost line "Lap siding"." gives no reason, and says "cost line" where the panel says "line item".
- BUILDER quantityw/01-model: "Next: ... N of 9" counts steps done, not the step's place. The same "Add doors and windows" reads 3, 4 or 5 of 9 in different jobs; roadw/07-model calls the fifth item in the list "4 of 9".

quietw: first screen quiet, model keeps the window.
- HOMEOWNER/BUILDER quiet/m/01-model (every 3D picture of the sample house: e, f, l, m, p, r, s, w, x): a ragged pale band across the siding at the second-floor line on both visible walls, its shape changing between pictures. Looks like two surfaces in one plane; my guess, unchecked, is the floor edge now being on the walls' outside face. Not seen on the one-level cottage.
- PLUMBER/HVAC quiet/e/03-model (also f, r, w): room tags cover the bath and utility fixtures, ducts and walls on the plan.
- HOMEOWNER quiet/f/01-model: "90 VIF, $26,766.89 cost impact" means nothing to an owner.

renow: window quiet; the side panel gets very long.
- ESTIMATOR renow/multi/09-model: Takeoff in the side panel is about 15 formulas plus "the detail is not whole: its one line cannot be extended".
- BUILDER renow/05-model: "Wall 1 carries 1 cost line, and what stands is not bought again." with buttons "Take its lines off"/"Keep its lines" and no question; "cost line" against "Line items".
- BUILDER renow/multi/02-model: a paragraph of instructions ("Work (...) and Delete act on all that are selected. Every other button acts on this one only....").

roadw: model quiet with room; estimate window dense.
- BUILDER/HOMEOWNER roadw/01-model: the price chip reads "2 drawn, no line   74 lines, no price"; "line" twice, neither meaning a drawn line.
- ESTIMATOR roadw/08-model: putting brick on wall 1 drops "Price so far" from $4,244.84 to $3,280.42 (the priced lap siding leaves, the brick has no price) with only "Saved." said.
- ESTIMATOR roadw/01-sheet: "There is no job cost: no line with a cost type and no allowance comes to a figure".

roofw: model quiet; side panel long.
- ROOFER roofw/05-sheet: types 2 hr/SQ, the message says "set to 2 hr/SQ", the line then shows "at 0.02 hr/SF"; the unit typed is not shown back.
- ESTIMATOR/ROOFER roofw/04-sheet: order quantities "13.1187 bundle", "13.0711 sheet" (panel: "418.2750 SF"); nobody buys four decimals of a bundle.
- ROOFER roofw/eaves/02-model: the plan dimensions the walls (40' 6" x 26' 6") but no eave, hip or ridge length of the dashed roof.

onewallw: model quiet; side panel long.
- FRAMER/ESTIMATOR onewallw/05-model: "Wall line E 0' 3", N 0' 3" to E 23' 9", N 0' 3"" is coordinates; no framer reads a wall that way.
- HOMEOWNER onewallw/01-sheet: VIF list is mostly "no dollars", with "wall 1 (wall)", "Main roof (roof)" and "with wall 1" for a cost.
- FINISH CARPENTER onewallw/03-model (also 01): the lap courses stop short of the eave, leaving a plain band under it on the sided wall; may be only the eave's shade, but it reads as siding missing.

Software words seen: "values known / values assumed" (estimate header), "cost type" (roadw, roofw recap), "Activity log" (job menu, onewallw/03-model), "a scan (1 picture and no drawn lines)" (planw).

## Group 9, as sent 2026-12-28T04:41:19Z

RUNNER GROUP 9, round 28e: ADDENDUM AND CLOSE.
The final report I sent earlier stands: all four of its results and findings are "on b572e588" (pagesw, partitionw, teeoffw, outinw: PASS, run 1). Its outinw finding 1 (tan bands on the siding) is the one your call 532 mends.

Band check: pulled to a37ce1c5 (no change from b3975d51 under crates/, demos/, library/, tools/), rebuilt, and ran OUTINW_ONLY=d tools/window-run.sh outinw. THE BAND IS GONE: no pale band at the second-floor line on any of the three house pictures (outin/d/01, 02, 03-model.png), same view as before. That is one view of the house from one side only.

results.txt for this partial run reads FAIL twice. That is by design of the script, not a finding: a one-session run ends "only sessions d were run" with exit 1; both runs showed "lines red: 0". It is NOT a whole outinw pass on b3975d51, and no other script was run on it.
Nothing committed or pushed.

## Group 1, as sent 2026-12-28T04:42:53Z

FINAL REPORT, round 28e, window runner group 1
Commit: b572e588. Nothing committed or pushed; git status clean.

README STUMBLES (install steps 1-2, the checks' first three lines, cargo build, sample-house verbs, two-window run under xvfb-run -a)
- No failure in any step as written. First cargo build: 12m31s on 4 cores (README says about 15).
- Not done: the git clone line (the repository was already checked out; I made no request naming it). So "clean clone from the README's line" is not proven by this run.
- Container already had rustup; the rustup line updated it, harmlessly. pip printed its usual run-as-root warning.
- My own slip, not the README's: one window start from outside the repo root picked up stable Rust and began a rebuild; rerun from the root as written, the windows opened.

RESULTS (all on run 1; no reruns, no failures)
allowancew2 PASS | benchw PASS | boxesw PASS | bringw PASS | buildw PASS | builtw PASS | cabinetsw PASS | cardw PASS | carryw PASS
Pictures: most read singly; repeats of the estimate window and many of the later ones read as half-size contact sheets, so fine print on those got less scrutiny.

FINDINGS (worst first; at most three a script)

allowancew2 (quiet, room to spare; recap notes are long paragraphs)
- Builder, 05-model: "Can't carry lines: wall 1's lines cannot carry it yet, as a line would be in no total." Does not name the line (Hang) on its face; only More might.
- Estimator, 01-sheet / 09-sheet: lines under an allowance shown as ($1,170.00), ($1,440.00), ($270.00). Parentheses read as a credit or negative.
- Homeowner, 01-sheet: the price is followed by a stack of long sentences ("It leaves out 1 line... not of the job", "Nothing is priced on 8 things that could be...") with a lowercase "wall 1's allowance" starting one; what the price covers is hard to find.

benchw (model window busy when the item list and item panel are both open: about 40% of width; bench view itself is clean)
- Builder / homeowner / mason, 01-model, 05-model, 06-model, 08-model: the sample house's siding breaks up in comb-like pale patches in a band at the second-floor line, front and left walls. Looks like two surfaces fighting. Still there with Trim off (08). Worst thing seen in this group.
- Estimator, 03-model, 05-model: after width is set to 48 in, the item is still named "Vanity, 36 in" (list reads "Vanity, 36 in ... 48 x 21 x 34 1/2").
- Finish carpenter, 02-model: the shape reads "1 lumber, box / 2 lumber, box / 3 countertop, box"; which part is which cannot be told without clicking.

boxesw (quiet)
- Finish carpenter, 02-model: the code list (Boxes, Corner boxes, Appliances, Key) is small grey text in a long strip; hard to read at a glance.
- Builder, 02-model, 03-model: "No run is started yet, so the boxes typed were not set." stays up; the next step (click a wall's face) is only in the card's hint.
- Electrician, 01-sheet: "for the rooms NEC 210.52(A) covers (kitchen, family room, dining..." is cut off.

bringw (model quiet; sheet's open items are a wall of repeats)
- Estimator / architect, 02/04/05/06-sheet: open items repeat "made-up-house.ifc, brought in on screen: made-up-house.ifc, ..." truncated on every row; "South wall, type: 6 in wall". "brought in on screen" and "type" read as software words.
- Supplier / estimator, 04-model: "5 prices read, 3 set: 2 not used; 3 materials new to the job." Does not say which two, and the punctuation reads garbled.
- Estimator, 05-model: "4 lines read, 4 kept to compare." Nothing on screen says where to compare them.

buildw (quiet, roomy)
- Builder / architect, 01-05-model: the traced dimension label "30' 0\"" is drawn on top of the plan's own title, garbling "FLOOR PLAN ... 1/4\" = 1'-0\"" (the scale note).
- Estimator, 03-06-sheet: "West room: 6 figures are not worked out / its outline counts on wall 1, wall 3, wall 4..." cannot be read: not which figures, nor what to do.
- Framer, 03-05-model: the partition's "19' 6\"" floats inside West room, not plainly tied to any wall.

builtw (quiet)
- Finish carpenter, 11-model (and 09/10 panel): door panel shows "Hardware hand LH" and "Yard hand left hand"; two hands to reconcile, and "Yard hand" is not explained beyond a line.
- Builder, 13-model: "hand not said", "not said", "its hinge is not said, and its swing is not said". Not how a builder says it (not given / not set).
- Homeowner, 12/13-model: a large red "?" sits over the doorway with nothing on the drawing saying it means the swing is not given.

cabinetsw (plan quiet; the cabinet card with its five lines of codes takes a lot of the foot of the screen)
- Finish carpenter, 08-model: "Can't set the run: Q99 is not in the tool chest, and no cabinet rule reads Q." "Tool chest" and "cabinet rule reads Q" are program words.
- Estimator, 01/11-sheet: "wall 1 is cut to wall 5, whose line or..." and "6 figures are not worked out": truncated and unreadable.
- Homeowner, 09-model: see-through 3D leaves only faint wall outlines; hard to tell which side of the demolished wall is the kitchen (no room names in 3D).

cardw (quiet and roomy at 1600x960; cramped at 1024x696 large text and at 720x520)
- Estimator, f/01-03-sheet (large text): the pinned "Price" row covers the lower half of "Job cost ... 432 line items".
- Builder, t/01-model: the "Wall · 1" tooltip covers the start of the card's hint ("Tab to the next...").
- Builder / homeowner, d/02-model (720x520, More open) and c/01-model: the cabinet card hides most of the plan, and room labels (Kitchen, Utility, Bath, Office) pile on each other over the walls and fixtures.

carryw (quiet)
- Homeowner / builder, 03-model: the clash tag reads "ground / Water closet and Harbor Vanity 36 / VIF" and sits over the vanity; "VIF" is not spelled out for a homeowner.
- Plumber, 02-05-model: the water closet and vanity show no clearance figure on the model; only the toast's "1 11/16 in into each other" (03), gone after moving.
- Estimator, 01-05-sheet: placed fixture and furnishing are "not priced", and the open items are six rows about one vanity's maker sheet; no row for the clash itself in this view.

Software words seen across the group: "tool chest", "cabinet rule", "type:", "brought in on screen", "entered on screen", "values known", "the model has no level above this one" (bringw sheet).
Done; stopping.

## Group 1, as sent 2026-12-28T05:01:50Z

Group 1, last word (follows my final report sent earlier).
THE BAND IS GONE: benchw PASS (run 1) on 02c47d6d (contains b3975d51; rebuilt with cargo build). Pictures 01, 05, 06, 08: no pale band or comb patches on the siding at the second-floor line, front or left wall, Trim on and off. I looked only at those four; no other script rerun, no other picture of this run read.
WHICH COMMIT: all nine results and every finding in the final report are on b572e588 (allowancew2, benchw, boxesw, bringw, buildw, builtw, cabinetsw, cardw, carryw: all PASS, run 1). Only the benchw rerun is on 02c47d6d. The benchw siding finding is therefore "on b572e588", fixed at 02c47d6d.
Nothing committed or pushed (the checkout was fast-forwarded with git pull --ff-only). Done.

## Group 4, as sent 2026-12-28T05:04:42Z

Window runner group 4, FINAL: 9 of 9 PASS on the first run, on b572e588. Worst finding: the sample house's siding is torn by a ragged band at the second-floor line.

COMMIT b572e588. Nothing committed or pushed; tree clean.

README, as followed
- apt line, rustup-provided Rust 1.97.1, tools/fetch-plans.sh, pip install ifcopenshell, the checks' apt line: all worked (pip warns about running as root).
- NOT run as written: rustup's curl line (rustup was already there) and step 3's git clone (used the given checkout, on claude/hopeful-cannon-kng8eo, not the branch the README names).
- First `cargo build`: rc 0, 11m52s (README: about 15). First `cargo run -p buildos` 132 s more. `cargo run -p buildos-app` from the root then started with no rebuild, under xvfb-run, until my 90 s timeout. `sixteen`, `estimate`, `clashes`, bare `buildos` ran. `vif`, cargo test, check.sh not run.
- My own error, not the README's: running from outside the repo picks Rust 1.100.1 and rebuilds.

RESULTS (all run 1; no .1 failure logs)
itemsw PASS | jobcountsw PASS | layoutsw PASS | lettersw PASS | lightw PASS | moneyw PASS | movew PASS | navw PASS (40 min) | legendw PASS
lightw wrote only pictures 01-04: its 05-10 (the sun) run only with SUN set, which the runner does not set, so they were NOT run.
Pictures: all opened, many as reduced contact sheets (fine print on those not checked; navw's 37 second-window pictures looked identical).

FINDINGS (paths under demos/captured/)

lightw
- Homeowner/builder: a ragged pale band, surfaces fighting, runs all round the siding at the second-floor line. light/01-, 02-, 03-model.png; also letters/d/01-model, navw/d, e, f, navw/h/01, legend/h/01-model. My guess, NOT verified: the upper floor, now laid to the outside face of the walls, lies flush with the siding.
- HVAC/plumber: on the plan, room name cards sit on top of the bath fixtures, ducts and pipes. light/04-model.png
- Estimator: header reads "3,717 values known, 140 assumed, 264 unknown"; nothing says what a "value" is. light/01-sheet.png
Room: quiet, the house has the window. Word: "values".

itemsw
- HVAC: the two crossing ducts hang at the very top edge, cut off behind the header; only their shadows are in view, over bare ground. items/two/01-, 02-, 03-model.png
- Homeowner/builder: second window counts "8 values known" on a job holding one bare floor. items/01-sheet.png
- Estimator: "Open items 5" for one vanity opens with its hand-placed position (E 5' 2 7/16\") and "1 more for the same reason". items/02-sheet.png
Room: quiet. Words: "values"; file endings in messages (".glb", ".bcfzip").

jobcountsw
- Finish carpenter/homeowner: tool chest names cabinets B12, B15, BLB36 with no plain words, and every row carries a "Change" button. jobcountsw/02-model.png
- Anyone: group heads "11 Equipment", "12 Furnishings" are division numbers but read as counts (five items under "11"). 02-model.png
- Homeowner: bench shows shape rows "enamel, box / steel, box", "blocks", with two long panels squeezing the refrigerator between them. 03-model.png
Room: 02 and 03 are busy; 01 quiet.

layoutsw
- Estimator/builder: one thing, two words: model window "needs overhead and profit", compare table "needs markup", and its difference column says "not worked". 06-model.png, 03-, 06-sheet.png
- Builder: model says "5 VIF, the whole price" where there is no price yet. 06-model.png
- Homeowner: compare columns and buttons headed by file names, "(addition-12-ft)". 04-, 05-sheet.png
Room: quiet. Words: file names, "VIF".

lettersw
- Builder/plumber, smallest screen: room cards cover most of the plan and overlap one another (Utility over Bath over fixtures). letters/a/01-, 02-model.png
- Homeowner: with Tools open, a "Nothing selected." toast and the Room/Roof buttons' panel stack over the plan and header area. letters/b/02-model.png
- Estimator: tool chest says "No items yet. Import the Sample catalog" on a fully priced sample house. letters/b/03-model.png
Room: cramped at 720x520 (to be expected), fine at 900 and up.

moneyw
- Roofer: "Roof 1 1/2 in below the walls' top: 8 ft 10 1/2 in at the outside face, top at 9 ft" takes several readings; what to do is not said. money/01-model.png, 01-sheet.png
- Estimator: "Hang the board" (labor the script typed on a wall) lands under "NO DIVISION", while its gypsum board is in 9 Finishes; nothing on the line offers a division. 04-sheet.png
- Builder: "6 VIF, the whole price" does not read as English. 01-model.png
Room: quiet; the roof card with 'Where it came from' open is a long column. Words: "VIF".

movew
- Builder/framer: a heavy dashed line crosses the middle of the plan with no label or legend open (I take it for the ridge); it reads as a wall or beam through the room. movew/01- to 08-model.png
- Estimator: "needs overhead and profit" in the model window, "needs both" in the recap. 02-model.png, 02-sheet.png
- Estimator: By division reads None on every row under a $7,856.50 job cost (its 9 lines carry no division; only a small note says so). 02-sheet.png
Room: quiet. The refusal 'Can't move wall 2: it would run into wall 4.' reads well (07-model).

navw
- Electrician: the purple cable is drawn in front of the receptacle's face, down to its middle, covering the slots; it should stop at the box. navw/a/07- to 10-model.png, b/02-model
- Electrician/builder: seen through, the walls fade to nearly nothing, so the receptacle and sink float with no wall to place them by, and the drain ends in air. navw/a/04-, 06-model.png
- Homeowner: the siding band (see lightw). navw/d/02-model, f/01-03-model, e/11-model
Room: quiet; model keeps the window. Strips (dive, tilt off, flight): no jump seen at their reduced size.

legendw
- Framer/builder: in 3D the Legend's "New" and "Existing to remain" swatches are both blank white, and the walls look the same; only Demolish can be told. legend/d/03-model.png
- Plumber: the clash card on the plan is tiny text with no panel behind it, lost over the grid, and says "2 in waste" where the legend says "Sanitary". legend/h/06-model.png
- Estimator: "No size" is a black dash in the legend normally and red with Known/Assumed on; the plan there turns grey all over. legend/h/02- against 04-model.png
Room: quiet; in the second window the legend covers a good part of the plan (h/07-sheet).

## Group 5, as sent 2026-12-28T05:07:28Z

WINDOW GROUP 5, closing note to the final report above (your two messages reached me after I sent it).
COMMITS: pagew, planw, pricedw, quantityw, renow, roadw, roofw, onewallw ran on b572e588 only, all PASS. quietw ran twice: PASS on b572e588, and PASS (run 1) on 02c47d6 (its code is b3975d51's; only STATUS.md and the manual differ). Every finding in the report above is "on b572e588"; the others were not re-run on the new commit.
THE BAND: GONE. All the sample house's 3D pictures from quietw on 02c47d6 show clean lap siding at the second-floor line; eight compared side by side with the b572e588 ones, which had it. So the quietw first finding is closed; its other two (room tags over fixtures, "90 VIF ... cost impact") are from b572e588 pictures.

## Group 4, as sent 2026-12-28T05:08:33Z

Window runner group 4 addendum: the siding band is GONE. lightw PASS (run 1) at HEAD 353e2a80 (crates/demos/tools/library identical to b3975d51), incremental build 22 s; light/01-, 02-, 03-model.png show unbroken siding all round, no band. My FINAL report stands: all nine scripts ran on b572e588 (itemsw, jobcountsw, layoutsw, lettersw, lightw, moneyw, movew, navw, legendw, all PASS run 1); lightw alone was run a second time, on 353e2a80, and the group was not rerun. Your two messages reached me only after I had finished.

## Group 7, as sent 2026-12-28T05:28:49Z

WINDOW GROUP 7, ROUND 28e: FINAL REPORT. Commit b572e588. Tree left clean; nothing committed or pushed.

README
- apt line and rustup line ran. Rust was already on the machine; the pinned 1.97.1 fetched itself.
- git clone line NOT run (the checkout was already here).
- cargo build: 10m02s on 4 cores (README says about 15).
- cargo run -p buildos-app under xvfb-run -a opened; I stopped it at a time limit. Warnings only (XSETTINGS; software rendering).
- The five cli lines: rc 0,0,0,0 and 1 for the bare one, as stated.
- Checks, first three lines, ran (pip gave its run-as-root warning). tools/check.sh and demos/d1.sh not run.
- No place where a line failed.

RESULTS (all first run, no reruns)
thingsw PASS (15 min) | toolsw PASS | tracew PASS (28 min) | tradesw PASS (16 min) | turnw PASS | vocab1w PASS | vocab4w PASS (39 min) | waysw PASS | wholejobw PASS
9/9 PASS. No script failed on a changed expectation.

WHO READ THE PICTURES
wholejobw: me. The other eight: Sonnet helpers asked to read every picture. I checked myself: the siding streaks, the two walls after the delete, the Export/Import menus. The rest is the helpers' reading, not rechecked.

FINDINGS (at most three a script, worst first)

Seen across thingsw, tradesw, vocab4w, waysw (listed under each): pale ragged streaks across the lap siding of the sample house between floors. Cause not looked into. I saw it in thingsw/roof/01-model.

THINGSW (pictures thingsw/)
- Homeowner/mason: torn-looking siding, roof/01-model.
- Estimator: Recap reads "Labor None", "Fabrication None" on 432 lines at $468,909.98; would not trust the price. roof/01-sheet.
- Plumber: kitchen sink and faucet sit on the floor before a bare wall; nothing says no cabinet or height. 05-model, 06-model.
Room: quiet mostly; 09-model crowded (long item list left, full panel right, both in sentences). Words: "bench", "3 blocks", "starter shape", "enamel, box / porcelain, box" (09-model).

TOOLSW (tools/)
- Finish carpenter: door 2's 2' 8" appears nowhere (folded into "and 9 more for the same reason"); no door list; no door number or size on the plan. 05-sheet, 05-model.
- Finish carpenter: handing reads "left from the push side (the wall's first end)", "to the north (left of the wall's line)"; expects LH/RH/LHR/RHR. 05-sheet, 06-sheet.
- Builder: "Nothing was placed: the door's sizes are still open." while the boxes show 3' 6", 6' 8", 0 ft; cannot tell what is open. 04-model.
Room: quiet; message, position, door fields and tools stack four high lower left. Words: none.

TRACEW (tracew/)
- Framer/builder: after Delete on wall 3 the message is only "Deleted wall 3.", but walls 2 and 4 go from 16.00 LF to 15.75 LF (total also loses them). Nothing says two other walls changed. more/04-sheet against more/05-sheet (checked; the run log has only "Deleted wall 3.").
- Estimator: Open items says "Hall: 6 figures are not worked out" while the Hall row shows perimeter and both areas; cannot tell which six, or whether 457.21 SF holds. 05-sheet.
- Framer: sheet lists walls 1-5 (Ground) and 1-4 (Upper) but the plan shows no wall numbers to match a row to. 08-model, 08-sheet.
Room: quiet; four bars stacked lower left with the Wall tool open. Words: "points" in "198,325 points" (02-model).

TRADESW (layers/)
- Homeowner/builder: streaked siding, reads as damaged. 04-model, 12-model ("the house as it will be built"), smaller in 01-model.
- Electrician/plumber: in the see-through trade views the house is near white, runs hair-thin, fixtures and devices barely there, panelboard cannot be picked out; 11 of 13 tags say "size not known" (09-model); plumbing tags stack over the pipes they name (07-model).
- Finish carpenter: pressing Inside turns Trim off, so no casing or base in the one view meant for inside work. 13-model.
Room: quiet as it opens; with Layers open busy (8 buttons, 20+ switches down the right; list runs off the bottom with Clashes on, 16). Words: none.

TURNW (turnw/)
- Electrician/builder: panelboard stands through the wall; model window says only "Placed on Ground.", a small red sliver; the clash count is on the other window. 02-model, 02-sheet.
- Estimator: after catalog import the size is 20 x 4 x 30 in but its source still reads "a typical size; the product is not chosen". 04-sheet.
- Electrician: "57 items read, 1 set on the job" does not say the panelboard grew from 15 to 20 in wide. 04-model. ("set on the job": check against the "placed" wording.)
Room: quiet. Words: none.

VOCAB1W (vocab1/)
- Builder: Import Drawing shows "This job's folder" without naming it, then "No drawing here."; only "Up to the folder above" or typing a name. Cannot find the PDF. w/07-model.
- Builder/homeowner: Import lists "Sample assemblies" and "Sample catalog" beside real files (w/02-model); Export has "Estimate (Excel)" at top and a group "Estimate" below (w/03-model).
- Estimator: the "Estimate" button is lit but the page is "More: Takeoff 0", "No levels."; nothing on this window to start with. w/01-sheet.
Room: quiet, small window too (s/01-model). Words: "Database" (Import and Export menus).

VOCAB4W (vocab4/)
- Homeowner/mason/finish carpenter: streaked siding. h/01-model, h/06-model, h/07-model, f/01-model, f/02-model.
- Estimator: VIF list puts $945.00 cost impact on each interior door (front $2,705.00) for "Check its hand"; rows read "door (door)", "west door (door)". h/02-sheet.
- Plumber: lavatory's lines read "the element does not say what it is made of", "quantity × factor", "order × unit cost"; a 20' 0" (the wall) sits under the lavatory and reads as its offset. u/06-model.
Room: quiet; item panel and Layers sheet long. Words: "element" (u/06-model), "no shape to test" (h/05-sheet), "entered on screen" (u/04-sheet).

WAYSW (ways/)
- Homeowner/mason: streaked siding. a/01-model, c/01-model, d/01-model.
- Electrician/plumber/finish carpenter: on the small window room-name boxes cover walls and runs while the tool says "Click a wall's face"; with the key open most of the plan is gone. e/01-model, e/02-model.
- Homeowner/HVAC: walking a finished room, a blue duct runs exposed under the ceiling with nothing to say whether it is to be hidden. c/03-model.
Room: quiet at full size; cramped at small sizes (d/02-model, e/02-model: panels take half or more). Words: none.

WHOLEJOBW (wholejobw/)
- Estimator: the sheet shows "VIF list 2" above "Open items 3" (01-sheet), "VIF list 7" above "Open items 4" (02-sheet); cannot tell how the two differ.
- Builder: at Whole job the plan lies flat and faint; the note and the 30'-0" cannot be read. 01-model.
Room: quiet. Words: "entered on screen; not yet checked against a drawing" (01-sheet, 02-sheet).

## Group 8, as sent 2026-12-28T05:34:49Z

RUNNER GROUP 8, round 28e: FINAL REPORT
Commit b572e588 (tree clean; nothing changed, committed or pushed).

README
- No step failed. Steps 1 and 2 ran as written, except rustup was already on the machine so its installer was not re-run (1.97.1 was fetched on first use).
- git clone not run: the repo was already checked out. origin's claude/nifty-tesla-qmn44n (the README's clone line) is at the same commit.
- cargo build: rc 0, 801 s on 4 cores (README says about 15 minutes).
- cargo run -p buildos-app (under xvfb-run) opened both windows; my 90 s timeout ended it.
- The three "installed once" lines all succeeded. tools/check.sh, demos/d1.sh, cargo test: not run.

RESULTS (each passed on run 1; no failures, no reruns)
pricedcardw PASS | gableendw PASS | trimw PASS | pricew PASS | startw PASS | fixes197w PASS | twoplansw PASS | doorhandw PASS
No script's expectation was left behind by calls 499-531.

PICTURES: model shots read mostly singly or in half-size sheets; many sheet-window shots read reduced to thumbnails. Paths are under demos/captured/ (pricew writes to price/).

FINDINGS (worst first, at most three a script)

twoplansw
1. HOMEOWNER, BUILDER, SIDING: the sample house's lap siding is torn by a ragged pale band at the second-floor line, both visible faces, every 3D picture (b/03-model.png, a/06-model.png, d/01-model.png, e/open-model.png). Looks like the second floor's edge showing through; fits 6fb19b0b (floors to the outside face). Cause is my inference: no earlier commit built or compared.
2. HVAC, PLUMBER, ELECTRICIAN: first-floor plan in the second window with everything on: ducts, pipes and wires lie on each other; the utility end cannot be read and nothing on the drawing names a run (a/02-sheet.png, b/01-sheet.png).
3. BUILDER, HOMEOWNER: the red "?" circles are bigger than the doors and sit on them; reads as errors, and the picture does not say what "?" means (b/07-model.png, a/02-sheet.png).
Window: 3D quiet with room (narrow too); the plan with all trades on is crowded.

gableendw
1. ESTIMATOR, SIDING: the wall's label counts the wall to its plate only. A wall standing 17 ft 6 in reads "24' 6\" outside · 220.50 SF"; the 208.25 SF above is only in the panel, which these clean shots do not show (07-shed-north-selected.png). Same on the gable end: label 148.50, gable 40.22 apart (03-west-selected.png, 04-west-bare.png).
2. FRAMER: on that shed wall the selection outline's top is at the roof but a second line cuts it at 9 ft, so it reads as two walls or a part selection (07-shed-north-selected.png).
3. ROOFER: eave, rake, ridge and hip colours (green, brown, purple, orange) are unexplained on the picture (01-home.png, 08-hip-home.png).
Window: quiet, roomy.

trimw
1. ROOFER: with trim off, eaves and rakes show a broad dark slate band that reads as a painted fascia that is still there (11-model.png).
2. HOMEOWNER: the View menu has a row "Sun" with nothing beside it: no time, no control visible (08-model.png).
3. FINISH CARPENTER: the Layers panel covers much of the window casing side of the house in the close trim on/off shots (04-model.png, 05-model.png).
Window: quiet; model keeps most of it. "3 drawn, no line" at top is program talk.

pricedcardw
1. ESTIMATOR: Open items lists order factors as "0.002088889 pail/SF", "0.00148 roll/SF", "0.0027 LB/SF"; no estimator reads those (03-sheet.png, 04-sheet.png).
2. BUILDER: with walls priced three ways and one not priced, the plan draws all four alike; the top says "1 drawn, no line" without showing which (05-model.png, 07-model.png).
3. NEW USER, BUILDER: with nothing priced, the recap is a column of "Unknown" and sentences ("There is no job cost: no line with a cost type...", "Nothing is priced on 5 things that could be...") (13-sheet.png).
Window: model quiet and roomy; the sheet is dense text. Words: "drawn, no line".

pricew
1. BUILDER, HOMEOWNER: the top bar reads "2 VIF, the whole price"; I could not tell what it says (07-model.png, 08-model.png).
2. ESTIMATOR: the line item panel repeats an explanation under every figure ("quantity × (1 + waste ÷ 100), rounded up to a whole number", "its price is the material's, in the price list"); under two lines of 19 fit (04-model.png, 05-model.png).
3. BUILDER: the message after changing assembly is a long three-clause line (05-model.png).
Window: quiet until a wall is picked; then the panel is tall and wordy.

startw
1. BUILDER: the price-list message lies over the door on the plan (opened/01-model.png).
2. NEW USER: the second window of a new job says only "No levels." with nothing to press there (01-sheet.png).
3. ESTIMATOR: rows of "0.00 LF ... $0.00" each with "the line's quantity is 0, so it comes to nothing" (opened/01-sheet.png).
Window: quiet, roomy.

fixes197w
1. BUILDER: "Door 1 carries 5 cost lines, and what comes down is not built." cannot be understood (c/08-model.png).
2. FINISH CARPENTER, ESTIMATOR: the item still named "Vanity, 36 in" is 48 in wide (b/03-model.png).
3. BUILDER: words. "Corner boards now stops at a 3 ft wainscot." (d2/03-model.png); cabinets still say "Set 3 boxes", "Enter sets the run", "were not set" where the rest now says placed (c/03-model.png, c/05, c/06).
Window: busy with the Items list and an item panel both open (a/05-model.png, b/01-model.png) and with the Cabinets card's code key (c/02-model.png). Words: "(type one with its brackets)" for appliances; wordy bench paragraph ("A starter shape is kept as the job's own before it is changed...").

doorhandw
1. FINISH CARPENTER: the door panel shows opposite-reading hands together, "Hardware hand RHR" and "Yard hand left hand" (04-model.png; 05 has LHR / right hand). The explanations are very small; I would not order from it at a glance.
2. ESTIMATOR: the recap says "1 line item has no division" without saying which (again/06-sheet.png).
3. BUILDER: "hand not said", "its hinge is not said, and its swing is not said" is not how a trade says it (again/11-model.png).
Window: quiet, roomy.

Report ends. Stopping.

## Group 7, as sent 2026-12-28T05:43:34Z

Window group 7, addendum (I read your two messages after my final report had gone).
- Everything in that report, all nine scripts and every finding, is ON b572e588.
- Then pulled to f6a5f33b (no diff from b3975d51 under crates, library, demos, tools), rebuilt, ran waysw only: PASS (run 1) on f6a5f33b.
- The pale band across the siding at the second-floor line is GONE: ways/a/01-model, c/01-model, d/01-model show clean siding on the two faces in view (I read these three). I did not look at the face that thingsw/roof/01-model showed, or any other script's pictures, on the new commit.
- The siding findings listed under thingsw, tradesw, vocab4w and waysw are that band (same place and look): treat as mended for the views above.
Done; stopping.

## Group 8, as sent 2026-12-28T06:05:54Z

Runner group 8, after your two notes. The pale siding band is GONE at 340d8ab3 (has b3975d51): twoplansw PASS on run 1 there, and the 8 house pictures I checked (a/01, a/04, b/01, b/03 also at 2x, d/01, e/open, e/narrow, e/tabs3) show unbroken siding at the second-floor line. Only twoplansw ran on 340d8ab3. My final report sent earlier stands: all 8 rows and findings are on b572e588, including twoplansw finding 1 (the band), now mended. Stopping.

## Group 6, as sent 2026-12-28T06:26:01Z

WINDOW RUNNER GROUP 6, ROUND 28e: FINAL REPORT

COMMIT: b572e588 (claude/hopeful-cannon-kng8eo; claude/nifty-tesla-qmn44n is at the same commit). Nothing committed, pushed or changed.

README: every install line worked as written (apt, rustup, clone, fetch-plans, pip ifcopenshell). Small notes: pip warned about running as root; first cargo build took 17m54s on 4 cores (README says about 15); target/ 6.0G.
NOT RUN: cargo test, tools/check.sh, the README's cargo run / "Try it" commands. The build and runs were in this session's own checkout, not the README clone.

SCRIPTS (8)
roomlinew     FAIL (both runs)
saidw         FAIL (both runs)
scalew        PASS
scanw         PASS
screensw      PASS
shapebenchw   PASS
sheetsw       PASS
shinglew      PASS
None failed once then passed.

FAILURES

roomlinew, both runs, one line: "the line lies over the pink of the wall that came down (red over blue by 20 at its sides): FAIL" (check wants more than 20). Every other picture line was as wanted. Last picture roomlinew/06-model.png: the wall that came down is a red dashed outline, white inside, no pink wash, with the dark blue room line down its middle; Living 368 SF, Kitchen 182 SF, Den with no area; strip says room line 2 "does not run from wall to wall".
Seen in the same run, not a failed line (builder, estimator): 06-sheet.png lists "wall 2, 16.00 LF, 144.00 SF, one face", the wall marked to demolish, and counts it in "Walls, total 122.00 LF 1,098.00 SF" with no word that it comes down.

saidw, both runs, the same two lines:
"LINE w-S7 FAIL: the Clashes tab has eleven rows, by pair 2, 3, 3, 2, 1 as the table: 5 rows: duct and pipe 2; fixture and pipe 1; pipe and cable 1; two pipes 1"
"LINE w-S7near FAIL: from near: 3 marks stand, for at least 7 clashes, each mark of one its row's pair and nothing else: 4 marks for 5 clashes: duct and pipe; fixture and pipe; two pipes; 2 clashes; not a row's pair: none; more than the rows: none"
Both expectations look left behind: the sample has 5 hard clashes now. The lines are worked out at the end from saved screen maps (session w, m-W-K and m-W-Kn), and no picture shows that tab; the last picture of session w (said/w/08-model.png) is Vanity, 36 in on the bench.

PICTURES OF THE SIX THAT PASSED (worst first, three a script; "a_01" = a/01)

scalew. Window: quiet, has room. No software words noted.
1. Builder, estimator: after the second level's drawing both are "made-up-plan"; open items read "scale: none" and "scale dimension: 30 ft" under that one name, and the unscaled plan looks like the scaled one (05-model, 05-sheet).
2. Homeowner, builder: Layers headings "Building" and "Systems" have nothing under them and no sign they open (04-model).
3. Homeowner: "corner on the plan: E 0' 0", N 0' 0" / lower-left corner put at the plan's corner" and the readout "Plan E 77' 4" S 4' 6" H 0' 0"" cannot be read (01-sheet, 02-model).

screensw. Window: model keeps most of it; quiet. No software words noted.
1. Homeowner, builder, roofer, finish carpenter: a ragged pale band runs across the sample house's siding at about the second floor, a different shape in nearly every shot, like two faces fighting (a/02 to a/14, g/01). Also in every sheetsw picture.
2. Builder, estimator: on one screen the sheet window over the model hides the Price card and much of the model (h2/desktop, h3/desktop).
3. Builder: recovery asks "Not saved, 1 minute ago: 1 level, 1 wall, 1 door." while the job chip says "Saved" and the sheet says "No levels." (d/01; also e/01, f/01).

shapebenchw. Window: the item is clear, but the item list and item panel are long, wordy, and take much of the model window.
1. Finish carpenter: block figures read as formulas in millimetres, "height - min(40 mm, 0.06 * height)", "up 32.925 in", where everything else is feet, inches and fractions (a/02).
2. Finish carpenter: a refused figure says only "Can't change that block: shape "vanity with a panel", block 4.", with no reason without More (b/03).
3. Estimator, builder: changing the assembly puts up an eight-line amber paragraph with 'where the assembly writes "outside net area + gable area"' (d/02).

sheetsw. Window: quiet with room at 1600; cramped at 1366 with text size 4.
1. All trades: 1366 plan at size 4: room cards and the selected wall's label cover most of the plan; walls cannot be read (1366/11-model).
2. Estimator: at 1366 size 4 the Recap's "Job cost, 432 line items" row is cut in half under the pinned Price, about six rows showing (1366/01-sheet to 10).
3. Finish carpenter, homeowner: tool chest says "No items yet. Import the Sample catalog" on a house whose estimate lists 17 Furnishings line items and Equipment (1366/04-model, 1600/04-model).

scanw. Window: quiet, has room, first screen shows few things. No software words.
1. Builder, estimator: a scan far too big says "not likely the size of a house" and the one button offered is "It is lying on its side: stand it up". The trouble is size (perhaps meters against feet) and nothing offers that (13-model).
2. Builder, framer: two and three scans lie over one another as like grey outlines, none named on the plan, no switch in view for one; with the big one in, the drawn 24 ft wall and the rooms are a thumbnail in a corner (09, 10, 13-model).
3. Builder: "Can't import the scan: made-up-room: no point of it is at that height." names no height and no next step (11-model, 12-sheet).

shinglew. Window: quiet with room until Line items opens; then a tall, wordy roof panel fills the right side. No software words.
1. Estimator, builder: Recap reads "80.35 hr more on 2 lines with no price" and "1 material sold whole has a line with no price; 1 has a line with no quantity, not in this"; cannot be followed (04-sheet).
2. Roofer: under Roof sheathing, "the starter's size: the drawings decide" ("starter" is a shingle course to a roofer), and waste is put to "cuts at the hips and valleys" on a roof that shows Valley none (04-model).
3. Homeowner, builder: a house with its roof drawn still says "Next: Import a drawing and set its scale, 2 of 9", and the price card says "Not priced, 13 drawn, no line" (01-model).

END OF REPORT.

## Group 6, as sent 2026-12-28T06:26:44Z

GROUP 6: the failure details you asked for (all from b572e588; logs identical in runs 1 and 2 unless said). Your three messages reached me only after my final report, so that report's eight results and findings are all on b572e588 (I saw the siding band there). The one rerun on the mended commit follows.

(a) saidw, word for word:
LINE w-S7 FAIL: the Clashes tab has eleven rows, by pair 2, 3, 3, 2, 1 as the table: 5 rows: duct and pipe 2; fixture and pipe 1; pipe and cable 1; two pipes 1
LINE w-S7far PASS: from far: 3 marks stand, for at least 5 clashes, each mark of one its row's pair and nothing else: 3 marks for 5 clashes: duct and pipe; 2 clashes; 2 clashes; not a row's pair: none; more than the rows: none
LINE w-S7near FAIL: from near: 3 marks stand, for at least 7 clashes, each mark of one its row's pair and nothing else: 4 marks for 5 clashes: duct and pipe; fixture and pipe; two pipes; 2 clashes; not a row's pair: none; more than the rows: none

By eye, said/w/01-model (far, house whole): 3 marks. (1) orange VIF, "second floor, in the wall of bath / 12 x 8 supply duct and 2 in vent / $334.55" (duct and pipe), no count. (2) orange dot "2 clashes". (3) red dot "2 clashes".
said/w/02-model (near): 4 marks. (1) the same duct and vent, orange VIF $334.55, no count. (2) orange "2 clashes". (3) red Known, "first floor, kitchen / 1 in cold water and 2 in waste / $171.00" (two pipes). (4) red Known, "first floor, utility / Return grille, 20 x 20 and 3/4 in cold water / $152.45" (fixture and pipe). Far's red "2 clashes" has come apart into (3) and (4). 1 + 2 + 1 + 1 = 5.

(b) roomlinew ink check, run 1:
    the room line (03) is dark blue          0.51 of the rows blue on the line; the wall beside it reads red over blue by 20: as wanted
    with Kitchen (04), still                 0.51 of the rows blue on the line; the wall beside it reads red over blue by 20: as wanted
    before the tool (01): no blue            0.00 of the rows blue on the line; the wall beside it reads red over blue by 9: as wanted
    6 ft west of the line (03): no blue      0.00 of the rows blue on the line; the wall beside it reads red over blue by -0: as wanted
    the line lies over the pink of the wall that came down (red over blue by 20 at its sides): FAIL
Run 2 differs in two figures only: Kitchen (04) reads 21, before the tool (01) reads 10.
The log prints no plan scale that I found. From picture 03 it is about 24 dots to the foot (36' 6" spans about 876 dots).

By eye and by pixel values, 03-model full size: NO. There is no pink fill on either side of the blue line. The blue dash is about 4 dots wide (x 777-780); each side of it is pure white (255,255,255) for about 2 dots; then the red dashes of the demolished wall's outline, about 4 dots wide each (x 771-774 and 783-786), pale at their edges. The "red over blue" the check reads at its sides comes from those outline dashes' soft edges, not from a wash.

Neither script was changed.

## Group 6, as sent 2026-12-28T06:52:13Z

GROUP 6, last item: THE SIDING BAND IS GONE. Ran sheetsw on 5b4bc08c (crates, library, demos and the Cargo files unchanged since b3975d51): PASS, run 1, 06:35 to 06:51. Looked at models 01 to 08 at both 1366 and 1600: no pale band or patch at the second-floor line. For comparison, the b572e588 picture 1600/01 has the pale patches there and the same shot now is clean. All my other results and findings stand as sent, on b572e588. Nothing committed or pushed. This ends my round.
