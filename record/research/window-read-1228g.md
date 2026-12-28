# The window read, round g of 2026-12-28: all 74 demonstrations, nine runners

Nine runners (Sonnet, each on its own clean clone, built from the README
as written) ran `tools/window-run.sh` on their group on dd061aa7, the
commit of the third acceptance pass, and read the pictures from the
seats of call 286. Each report is below as it was sent, in the order
they came. Nothing here is ruled; the ruling is a call.

## Group 2, as sent 2026-12-28T19:48:13Z

WINDOW RUNNER GROUP 2, ROUND 28g — FINAL REPORT

Commit: dd061aa7. Tree unchanged; nothing committed or pushed.

README
- No step failed. Step 1 (apt) and step 2 (rustup) ran as written; rustup was already in this container, so the installer warned and updated it.
- The clone line (claude/nifty-tesla-qmn44n) cloned and was at dd061aa. I built in the provided checkout, not in that clone.
- First cargo build: 13 min 38 s by cargo (831 s wall) on 4 cores, against "about 15 minutes". One future-incompat warning (proc-macro-error2).
- Check lines (apt, tools/fetch-plans.sh, pip install ifcopenshell) worked; pip warned about running as root.
- Try it: sixteen, estimate, vif, clashes ran (rc 0); bare verb list ended "exit 1" as documented; the built app opened both windows under xvfb-run and was running after 45 s.
- Not run: cargo test --workspace, tools/check.sh, demos/d1.sh.

RESULTS (tools/window-run.sh, each PASS on run 1; no failures, no reruns)
clashw PASS | d2 PASS | d4w PASS | d5w PASS | doorpickw PASS | draww PASS | dressw PASS | facew PASS | fieldw PASS
I read the model pictures and sheets that show the steps, not every file: sheet pictures that repeat the one before were sampled.

FINDINGS (worst first; paths under demos/captured/)

clashw
- HVAC/ESTIMATOR: one clash has two names, "6 in supply duct and 1 in cold water" on the model and "duct 1 and pipe 1" on the sheet (clash/05-model.png, 05-sheet.png).
- PLUMBER: the clash label sits over the air handler and, in 3D, over the clash itself (clash/05-model.png, 07-model.png).
- HVAC: Open items read as machine text: "6 in round elbow, what it is: 6 in round elbow", "connection 1 (duct): E 0' 0\", N 0' 0\", H 0' 3\"", cut off at "put where..." (clash/03-sheet.png, 04-sheet.png).
Window: quiet, room. Words: "what it is", "connection 1".

d2
- ROOFER/ESTIMATOR: message says 'Plane 1 is now "Standing seam copper roof": 2 line items added', but all six planes turn copper, lines with no cost type go 6 to 18 and unpriced things 35 to 29: 12 lines went on (d2/07-model.png, 07-sheet.png).
- ESTIMATOR: plane 1 panels quantity reads "Unknown" on the sheet while the model panel shows Quantity 283.9250 SF (d2/08-sheet.png, 08-model.png).
- BUILDER: "Next: Add level · 1 of 9" on a house already standing with walls and a six-plane roof (d2/01-model.png).
Window: model window quiet; the open line-item panel is long and, once scrolled, loses the thing's name (d2/08-model.png). Words: none of software.

d4w
- ROOFER: the selected far-side plane (east, north) shows its blue outline and lengths through onto the near faces, reading as a shape on the south plane (d4/04-model.png, 07-model.png).
- ESTIMATOR: recap and Budget are paragraphs: "south's allowance of $11,739.36 stands: ... its lines are in no total until they carry it", "the detail is not whole: its one line cannot be extended" four times (d4/01-sheet.png, 02-sheet.png).
- BUILDER: "Where it came from" shows "Standing seam" (a finish, not a source); "Bare" likewise in d2 and dressw (d4/04-model.png).
Window: model quiet; sheet busy with prose. Words: "Carry lines", "things".

d5w
- ESTIMATOR: the struck labor amount is clipped at the left, ")ff ($1,207.48)" for "Off (...)" (d5/11-sheet.png).
- ESTIMATOR: after the material change the panel lists Harbor and Ridge extensions and drops Tinners Yard with no "No quote"; "with waste × factor" never shows the factor (d5/12-model.png).
- ROOFER: quantities to four decimals: 861.5955 LB, 419.2627 SF, 26.8328 hr (d5/03-sheet.png, 07-model.png).
Window: model quiet; sheet and open panel dense. Words: none of software.

doorpickw
- BUILDER/HOMEOWNER: the south door swings in and the north door swings out of the house (doorpickw/05-model.png).
- ESTIMATOR: order factors to nine decimals, "0.002088889 pail/SF" (doorpickw/05-sheet.png).
Window: quiet, plenty of room. Words: none.

draww
- BUILDER/HOMEOWNER: the front door on the south wall swings out; the sheet words it "out (right of the wall's line)", hinge "from outside (the wall's first end)" (draw/05-model.png, 09-sheet.png).
- PLUMBER: the lavatory sits through the north outside wall, half outdoors, with nothing on the plan marking it (draw/07-model.png, 09-model.png).
Window: quiet, room. Words: "wall's first end", "wall's line".

dressw
- FINISH CARPENTER/HOMEOWNER: the priced entry doors are flat slabs or bare panels with no knob or hardware (dress/priced/02-model.png, close/03-model.png, one-each/04-model.png).
- MASON: a strip of stone veneer pokes out past the corner beside the plain west wall (dress/one-each/01-model.png).
- ESTIMATOR: a $468,909.98 house shows "Labor None" and "Fabrication None" (dress/priced/02-sheet.png); may be the sample's subcontract pricing.
Window: quiet, the house has the window. The priced house reads well. Words: none.

facew
- ESTIMATOR: "traced by its face over the plan plan" (the word twice) (facew/04-sheet.png).
- BUILDER: Open items "West: 6 figures are not worked out / its outline counts on wall 1, wall 3, wall 4..." does not say what is wrong or what to do (facew/06-sheet.png).
Window: quiet, room. Words: "its outline counts on".

fieldw
- HVAC/PLUMBER: the duct's panel shows two identical lines "Clash, VIF: 12 × 8 duct and 2 in pipe" with nothing to tell which pipe; the sheet calls them "duct 1 and pipe 2" (field/06 model picture, field/06-sheet.png).
- HOMEOWNER: clash labels open with "ground" (the level) and end in "Known" or "VIF"; "Known" does not read as a confirmed clash, and "5 VIF, the whole price" is unclear (field/01-model.png, 02-model.png, 07-model.png).
- ESTIMATOR: VIF list says "no cost impact yet: nothing here is priced" beside a priced job; it means the one row left (field/07-sheet.png).
Window: quiet, room. Words: none of software.

Not seen as a fault: the sample slab figure and clash count in the brief were not checked by these nine beyond price $468,909.98 (dress/priced) and "Clashes 5" on that sheet. End of report.

## Group 2, as sent 2026-12-28T19:48:29Z

WINDOW RUNNER GROUP 2, ROUND 28g — FINAL REPORT, correction to picture names only (findings unchanged):
- d4w: where the report (and my first interim note) says d4/04-model.png, it is d4/03-model.png (selected "east" plane showing through; "Where it came from: Standing seam"). 07-model.png is right.
- fieldw, two identical "Clash, VIF" lines on the duct panel: field/05-model.png with field/06-sheet.png.
- fieldw, "ground ... VIF/Known" labels: field/01-model.png and 07-model.png (not 02).

## Group 5, as sent 2026-12-28T20:05:12Z

WINDOW RUNNER GROUP 5, ROUND 28g — FINAL REPORT

COMMIT: dd061aa7 (working tree clean after the runs; nothing changed, committed or pushed).

README: the install and check-setup lines ran as written, nothing to work around. First cargo build 12m38s on 4 cores (README says about 15). Notes, not failures: Rust was already on the machine (the rustup line re-ran fine); pip warned about running as root; the README's clone line works (tried in scratch; that branch's tip was cba0178, later than the pinned commit) and I built in the session's own checkout. NOT run: "cargo run -p buildos-app" by itself, the "Try it" lines, cargo test, tools/check.sh.

RESULTS (tools/window-run.sh; every one passed on run 1, so no failure particulars and no retry logs)
pagew PASS | planw PASS | pricedw PASS | quietw PASS | renow PASS | roadw PASS | roofw PASS | onewallw PASS

HOW THE PICTURES WERE READ: pagew, plan and pricedw mostly full size (some sheets tiled); quietw, renow, roadw, roofw, onewallw mostly as reduced tiles, with a few full size. Very fine print in the tiled ones may be under-reported.

FINDINGS (at most three a script, worst first)

pagew
1. [estimator] The page picker cannot tell pages apart: thumbnails of pages 2-4 are blank white, pages 1-2 say "no title read", page 4 (the floor plan) still says "reading". pagew/02-model.png
2. [builder] The next line says "Set the drawing's scale" while the only note says "its page is read." with a More button; it does not say what was done or what to do. pagew/03-model.png
3. [homeowner] A file string "usda-7213.pdf, 1" sits in the name box under the page list. pagew/02-model.png
Room: quiet, with room. Software words: none seen.

plan (planw)
1. [builder] The traced house reads 41' 9" x 24' 5" over a drawing that says 41'-3" x 23'-11": the demonstration typed the drawing's overall figure with Set by = Centerline (Face was selected when the tool opened). On the made-up plan "30' 6"" sits directly above the drawing's own "30'-0"". Nothing on screen says the two differ or why. plan/07-model.png, plan/made-up/03-model.png
2. [estimator] A wall already listed changes length when a later wall closes the loop (41.50 to 41.75 LF, 41' 6" to 41' 9"), with nothing saying so. plan/06-sheet.png then plan/08-sheet.png
3. [builder] A traced wall's size label prints over the drawing's title text and hides it. plan/made-up/02-model.png, 03-model.png
Room: the drawing keeps most of the window; with the Wall tool open, its bar, the position strip and the note cover the lower left of the sheet (foundation plan). plan/02-model.png. Software words: none; "Nothing on it to snap to" is borderline.

pricedw
1. [estimator] Open items reads as a machine's: "Living: 6 figures are not worked out / its outline counts on wall 1, wall 3, wall 4...", "Floor 1, edge: outside face / by what its type is called, as laid", "Main, elevation: 0 ft, and 47 more for the same reason / made-up". pricedw/a/01-sheet.png
2. [homeowner] Doors on plan are big red "?" circles and roof lines cross both rooms as heavy dashes; neither says what it is on the picture. pricedw/a/07-model.png, 08-model.png
3. [estimator] Recap shows order quantities to four decimals ("31 sheets, 30.1218 worked out", "2 rolls, 1.0535 worked out") under 200-odd "Unknown"s, ending "and 200 more, each marked below". pricedw/a/05-sheet.png, 08 and a/06
Room: model window quiet; estimate sheet busy (a column of "Unknown"). Software words: "boundary" (Floor 1, boundary: 4 corners).

quiet (quietw)
1. [estimator] Two prices for one job: the larger-text/small window shows "$468,910", every other shows "$468,909.98". quiet/f/01-model.png against quiet/e/01-model.png
2. [plumber / electrician / HVAC] The plan draws teal, pink, purple and blue runs with no key in view and no Legend button on that bar (Legend is there in quiet/w/03). Room tags sit over the runs and fixtures in Utility and Bath. quiet/e/03-model.png, f/03
3. [builder] In the 420-high sheet window the header and tabs take most of it: one recap row (Material) shows above the pinned Price. quiet/p/04-sheet.png
Room: model window quiet with room, at every text size; sheet cramped in the short window. Software words: "Activity log" (job menu); "VIF" ("90 VIF, $26,766.89 cost impact") is jargon to a homeowner.
Also seen, offered to the lead only: the wall panel's row "Where it came from" has the value "Lap siding" / "Bare" / "Double-hung", which answers a different question from its label. quiet/w/02-model.png, a/01-model.png

renow
1. [builder] With several walls selected the panel carries a three-sentence instruction ("Work (Existing, To demolish, New work) and Delete act on all that are selected. Every other button acts on this one only. Esc lets go of them all.") and still shows one wall's figures and takeoff. renow/multi/02-model.png, multi/09, multi/10
2. [estimator] After walls are deleted the room label is just "Living": its area vanishes with no Unknown mark or reason on the plan. renow/multi/11-model.png
3. [estimator] The Takeoff in the panel is a long list of derived rows with their formulas, ending "the detail is not whole: its one line cannot be extended". renow/multi/09-model.png
Room: plan views quiet; busy once the wall panel is open on Where it came from / Takeoff. Software words: none clear; "detail is not whole ... cannot be extended" reads as a program's.

road (roadw)
1. [estimator / framer] Sheets and rolls to fractions in the item list and wall panel ("24.2158 sheet", "0.86 roll", "18.00 piece"), singular units. road/06-sheet.png, road/02-sheet.png
2. [framer] The wall panel explains every figure in prose under it ("quantity x (1 + waste / 100), rounded up to a whole number", "with waste x unit cost (its material, "Stud, 2x6", has no price)"); two lines of 19 fit in the panel. road/08-model.png
3. [homeowner] "Price so far $3,669.49" stands at the top with "70 lines, no price" beside it in much smaller grey; the large figure is what is read. road/04-model.png
Room: model quiet until the wall panel opens; sheet dense. Software words: none ("Key U" tip is a keyboard hint). road/09-model.png

roofw
1. [roofer / estimator] A rate typed as 2 hr/SQ (the note says "set to 2 hr/SQ") shows on the line as "at 0.02 hr/SF": the trade's unit is gone and the figure does not look like what was typed. roofw/05-sheet.png, 05-model.png
2. [roofer] Shingles and sheathing to order read "13.1187 bundle", "13.0711 sheet", "0.42 roll"; the cost $459.15 is on the fraction of a bundle while the recap rounds to whole ones. roofw/05-sheet.png, 03-model.png, 02-sheet.png
3. [builder] Next line says "Import a drawing and set its scale · 2 of 9" on a job whose roof is already drawn and being priced. roofw/01-model.png
Room: model quiet until the line-item panel opens; then the panel is long and tight. Software words: none ("Order factor" is borderline).

onewallw
1. [builder / estimator] VIF list: 11 of 13 rows say "no dollars", each row repeats its kind ("wall 1 (wall)", "Living (room)"), and a room's question is only "Check where it is." onewallw/02-sheet.png
2. [framer] The roof note "Roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft" cannot be read at once; which top is which is not said. onewallw/01-model.png
3. [homeowner] The note after measuring reads "height above plate is 6 in, measured (it was 0 ft, Assumed: none said, taken as 0 ft)". onewallw/02-model.png
Room: model quiet; VIF sheet is a dense repeated list. Software words: none.

END OF FINAL REPORT

## Group 9, as sent 2026-12-28T20:06:42Z

WINDOW RUNNER GROUP 9, ROUND 28g: FINAL REPORT

COMMIT: dd061aa7. Tree clean after the runs. Nothing pushed or committed.

README
- "cargo build" worked as written: 13m57s reported by cargo (850 s wall), 4 cores.
- Not run: the git clone line (session started on an existing checkout). ls-remote shows nifty-tesla-qmn44n, the branch the README clones, at dd061aa7.
- The rustup line updated a toolchain already in the image, so a fresh install of it is not proven here.
- "The first cargo run of each program builds a few minutes more": for buildos-app it built nothing after cargo build (0.33s). Only the app was tried. Its window was started under xvfb-run and stopped by my timeout after 420 s; I took no picture of it.
- "pip install ifcopenshell" worked, but into this image's /usr/local Python 3.13, so it is not proven on a stock Ubuntu 24.04 python.
- apt lines and tools/fetch-plans.sh worked as written.

RESULTS (all on first run)
pagesw      PASS (6 min)
partitionw  PASS (6 min)
teeoffw     PASS (6 min)
outinw      PASS (65 min, alone)
No failures.

FINDINGS (worst first, at most three a script; all pictures read)

pagesw
- Estimator: the message after picking page 3 is "The drawing made-up-set, page 3: its page is read." It does not say what was read. The page letters SCALE: 1/4" = 1'-0" while the sheet says "scale: none" (I did not open Set scale to see whether it is offered there). a/02-model.png, a/02-sheet.png
- Estimator: walls total row has no figure under Openings (the rows hold 21.00 SF), though face and net are totalled. b/02-sheet.png
- Homeowner: "Door 1, hand: hand not said / its hinge is not said, and its swing is not said" cannot be understood. b/02-sheet.png
Quiet, with room: yes. Words: "its page is read", "values known".

partitionw
- Framer: partitions show their own length (15' 6") but no dimension says where they stand along the house; they cannot be laid out from this plan. 03-model.png, 04-model.png
- Estimator: "Exterior wall, 2x6, lap siding, 6 in, total 913.50 SF" includes wall 6, which is inside the house (picked by hand, as the script intends), counted at one face; nothing marks it as inside, and the total's note reads "outside walls at the outside face, partitions one face". I would not trust the siding area. 04-sheet.png
- Homeowner: an unpriced shell opens with 82 known / 326 assumed / 127 unknown and 97 open items, among them "order factor: 0.002088889 pail/SF". 01-sheet.png
Quiet, with room: model window yes; estimate window dense. Words: "order factor", "values known".

teeoffw
- HVAC: duct 3 changed from 6 in to 8 in; cost stays $420.00 at $10.00/LF and neither the card nor the message says the price is still the one carried for 6 in. 10-model.png
- HVAC / estimator: a tee's VIF row is a small-type run-on ("Measure its height above its level; check what it is, where it is, which way it faces, its size, its connection 1 (duct), ... and its system. the pieces add to the run's length wherever the cut is"), second sentence uncapitalized, with $540.00 on a fitting. 01-sheet.png
- HVAC: the plan shows no size or length on any duct; 6 in and 8 in differ only by a few pixels of width. 01-model.png, 10-model.png
Also seen: "Next: Import a drawing and set its scale · 3 of 9" (step text and number disagree), 01-model.png.
Quiet, with room: yes; the picked duct's card is long and covers its own name tag (09-model.png). Words: "connection 1 (duct)", "figures are not worked out".

outinw
- Estimator: after a prior estimate is brought into the empty job, the sheet says "No line items or allowances in this job." and the 830 lines ($355,347.19) show only as one open item; it reads as a failed import. b/04-sheet.png
- Builder: between d/01-sheet.png and d/02-sheet.png five lines appear with no cost type; Price becomes "Price so far ... leaves out 5 lines", listed as 'the job: "South wall": the line has no cost type, so it is in no row of the recap'. Nothing on that screen says where the lines came from or what to do. d/02-sheet.png
- Builder: the job copy's change list shows "job cost $355,397.19" beside Take all and beside the one change, never the change's own amount ($50.00) or the cost as it is now. d/02-model.png
Also seen: the export message is cut off at "... written to a." so where the file went cannot be read (a/04-model.png).
Quiet, with room: yes; with Database open the menu is 18 rows but the model keeps most of the window. Words: "Database", "Sample database".

## Group 3, as sent 2026-12-28T20:15:48Z

WINDOW RUNNER GROUP 3, ROUND 28g: FINAL REPORT

COMMIT: dd061aa7 (detached; nothing changed, committed or pushed).

README, "Install on Linux" and the first three lines under "The checks": every command worked (apt, rustup line, fetch-plans.sh, pip ifcopenshell). First `cargo build`: 16m53s on 4 cores (README: about 15).
Stumbles: (1) the clone line takes branch claude/nifty-tesla-qmn44n, not this commit, so the given checkout was used; (2) on a machine that already has rustup, the rustup line also updates stable to 1.101.0 (the build still uses the pinned 1.97.1). The four `sixteen/estimate/vif/clashes` commands ran; `cargo run -p buildos-app -- house.json` under xvfb-run opened and stayed up until my 90 s timeout. NOT run: `cargo test --workspace`, tools/check.sh, demos/d1.sh, pricew, the bare `cargo run -p buildos`.

RESULTS
firstw PASS (run 1)
fixes209w PASS (run 1)
foundw PASS (run 1)
gablew FAIL (run 1 and run 2)
glassw PASS (run 1)
house PASS (run 1)
itemlibw PASS (run 1)
itemneww PASS (run 1)
drawnw PASS (run 1)
No script failed and then passed.

FAILURE: gablew, both runs alike.
Line: "FAIL: what went with the plane: not said: 5 cost lines went with it: $82.28 is out of the job cost (4 of them had no price yet)." (demos/gablew.sh:114)
Messages, in order, after the brick assembly: "Selected plane 2." / "Cancelled." / "Nothing selected." / "Saved." The plane was never made a gable.
Picture 03 (gablew/03-model.png, run 1): plane 2 selected, its panel open with Line items expanded and "more below"; the Work row, which holds Gable, is not in view. The script says "the way to Gable is through Work".
Last picture (gablew/04-model.png, both runs): panel gone, roof still a hip with four planes, message "Nothing selected." I read this as a click meant for Work or Gable landing on empty ground; I did not confirm why.

FINDINGS (passed scripts only; pictures under demos/captured/ on this machine)

firstw. Window quiet, with room.
- Estimator, first/06-sheet.png: Open items "House: 19 figures are not worked out / its outline counts on wall 1, wall 2, wall 3..." cannot be read.
- Framer, first/03-model.png: "The walls just laid by Face / Other side" does not say what will change.
- Homeowner, first/01-sheet.png: the first sheet is "More: Takeoff 0" and "No levels.": no word of an estimate or what to do.

fixes209w. Quiet in 3D; the plan with all runs and tags, and the item list plus item panel, are crowded.
- Builder, fixes209w/c/01-model.png: the item shows Price $1,850.00/EA and just below "Not priced: what is placed from it is in no line and no total...".
- Estimator, fixes209w/a/01-model.png: top right says "2 drawn, no line"; the sheet says one of the two cannot be drawn, and one is on screen.
- Plumber, fixes209w/b/05-sheet.png: a Hot water row reads "not said / Bend / 2 EA".

foundw. Quiet, with room.
- Concrete, foundw/01-model.png: "Next: Draw the walls · 2 of 9" with an "Add level" button, on a job whose walls and footings are drawn.
- Estimator, foundw/07-model.png: the wall card says outside face 162.67 SF; the forms line reads 320.00 SF = 2 x 160 on the centerline. Two face areas on one card.
- Builder, foundw/08-sheet.png: "no line item with a cost type is priced" and "no line with a cost type and no allowance comes to a figure": long, and not how an estimator says it.

glassw. Quiet, with room.
- Finish carpenter, glass/08-model.png: the door panel says "not said" over and over (Hand "hand not said", a sentence repeating it, Hinge, Swing).
- Estimator, glass/01-model.png: "19 drawn, no line" on four walls, one door, one window and a roof: the count matches nothing a person sees.

house. First screen quiet; with Layers and a system card open the right side is crowded.
- HVAC and plumber, house/03-model.png, 04-model.png: the system's card opens underneath the open Layers panel; only its top two figures show.
- HVAC, house/08-model.png: on foot, a duct hangs in the open room below the ceiling and its register sits apart from it.
- Plumber and HVAC, house/06-model.png: on plan the room name tags cover the water heater, air handler and bath fixtures.

itemlibw. Cramped when the item list and item panel are both open (two full-height columns); otherwise quiet.
- Homeowner and builder, itemlib/03-model.png: the list mixes codes (B36, BLB36, DB18, F3, LS36, SB30) with plain names.
- Finish carpenter, itemlib/03-model.png: cabinets are listed as "furnishing".
- Builder, itemlib/05-model.png: "bench items.csv written to job." does not say where "job" is.

itemneww. Quiet; the item panel's long "Drawn as" list fills the right side.
- Estimator, itemnew/05-sheet.png: after the rename, Open items has two lines "Wall oven, single, size: 27 × 24 × 29 in", one still naming "Wall oven, 27 in": reads as two ovens.
- Builder, itemnew/02-model.png: "Not in the job: 1 assumed, 2 unknown" and "No trade said" about an item just added cannot be understood.

drawnw. Quiet, with room.
- Roofer, drawnw/house/03-model.png: no hip cap; the shingle courses of two planes meet at the hip in stacked points, like steps.
- Plumber and homeowner, drawnw/house/07-model.png: the water closet's tank box hangs clear above the bowl; it does not read as a toilet.
- Homeowner, drawnw/house/05-model.png, 06-model.png: a large red "?" sits over the door with no word of what is asked.

SOFTWARE WORDS: none plainly a software word on the screens read. Nearest: "cost type" (foundw/08-sheet.png).
