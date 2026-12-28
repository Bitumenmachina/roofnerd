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

## Group 4, as sent 2026-12-28T20:26:05Z

WINDOW RUNNER GROUP 4, ROUND 28g — FINAL REPORT

COMMIT: dd061aa7 (git log -1; checkout was already detached there). Nothing committed, pushed or edited.

README (Linux), run once: apt line rc 0; rustup line rc 0 (rustup was already there, stable updated); the clone line in an empty folder gives dd061aa7; cargo build rc 0 in 861 s on 4 cores (README says about 15 min); checks' apt line, tools/fetch-plans.sh and pip install ifcopenshell rc 0; `sixteen` and `estimate` ran (job cost $394,705.37); the app opened both windows under xvfb-run and was ended by my timeout. No stumble. Not verified: stock Ubuntu 24.04's system pip is likely to refuse the plain `pip install` (externally managed); here `pip` is a 3.13 in /usr/local, so it worked. cargo test and tools/check.sh NOT run.

RESULTS (tools/window-run.sh)
itemsw PASS (run 1)
jobcountsw PASS (run 1)
layoutsw PASS (run 1)
lettersw PASS (run 1)
lightw PASS (run 1)
moneyw FAIL (run 1 and run 2)
movew PASS (run 1)
navw PASS (run 1; about 44 min)
legendw PASS (run 1)

moneyw PARTICULARS
Both runs fail in the command-line stage, before any picture. Line: "FAIL: the eave at the walls is with it, counted once: not said: Main roof: eave at the walls [roof-0008] (roof): with Main roof: footprint and pitch (~$71.55, 1 line)".
The VIF list says "Main roof: eave at the walls [roof-0008] (roof): ~$512.55, 2 lines" and "Main roof: footprint and pitch [roof-0008] (roof): ~$71.55, 1 line" (plane 1 "with Main roof: eave at the walls"). Cause: dd061aa put demos/moneyw.sh lines 58-61 back to the text from before eaeec23's correction (git show dd061aa -- demos/moneyw.sh; eaeec23 is an ancestor). The program agrees with call 540 as corrected. The rest of moneyw was therefore NOT run.

PICTURES: 175 captured by the passing scripts; every one was opened or is a byte-for-byte copy of one opened. moneyw: none.

FINDINGS (worst first, at most three a script)

itemsw — quiet, room. Software words: none beyond "VIF".
- HVAC: the crossing ducts are cut off at the top edge of the view and no clash mark or count shows on the model, while the sheet says Clashes 1. items/two/01-model.png
- Estimator: "13 values known · 10 assumed" and "Open items 5" cannot be reconciled. items/02-sheet.png
- Builder: "2 drawn, no line" and "VIF" are not understood at a glance. items/02-model.png

jobcountsw — quiet except the bench, which is busy (two long panels and a message). Words: "blocks", "box", "Keep as a new shape".
- Estimator: "5 values known · 25 assumed · 2 unknown", "Open items 3", "4 VIF" and "Estimate 0" do not reconcile. jobcountsw/01-sheet.png
- Estimator: "Not in the job: 91 assumed, 177 unknown" cannot be read. jobcountsw/02-model.png
- Finish carpenter: the shape list ("1 enamel, box … 5 steel, box") says nothing about which part is which. jobcountsw/03-model.png

layoutsw — model window quiet, room. Words: file ids shown to the user.
- Estimator: compare and pick lists show file ids "(addition-12)", "(addition-12-ft)" under two alternates both named "Addition 12 ft"; the difference column heading is four lines of them. layoutsw/04-sheet.png, 07-sheet.png
- Estimator: one thing, two words: model says "needs overhead and profit", sheet says "needs markup". layoutsw/06-sheet.png
- Builder: Open items sentences are cut off ("wall 1 is cut to wall 5, whose line or…"). layoutsw/02-sheet.png

lettersw — at 720x520 busy; otherwise quiet. Words: none new.
- Plumber / homeowner: at the small window the room tags overlap each other and the walls; the plan cannot be read. letters/a/01-model.png
- Builder: Tool chest says "No items yet. Import the Sample catalog…" in a sample house full of fixtures. letters/b/03-model.png
- Estimator: at large lettering the "General conditions" row is half hidden under the pinned Price bar. letters/b/02-sheet.png

lightw — quiet, room. Words: none.
- Plumber / HVAC / electrician: coloured runs with no legend in view; room tags cover fixtures (Utility, Bath). light/04-model.png
- Homeowner: a red "?" on every door, unexplained. light/04-model.png
- Estimator: recap has Labor None and Fabrication None on a $203,748 material house; reads as labor left out. light/01-sheet.png

movew — quiet, room. Words: "Bare", "VIF".
- Homeowner: "Where it came from: Bare" means nothing. movew/02-model.png
- Estimator: after a 4 ft move "198 values known" becomes 75 known, 132 assumed, with no line saying why. movew/01-sheet.png against 04-sheet.png
- Estimator: "9 line items have no division" and all sixteen rows read None under a priced job cost. movew/02-sheet.png

navw — quiet, room; no jump seen in the flight strips. Words: "VIF … cost impact".
- Electrician: with See through, the wall all but vanishes, the receptacle floats with no height or distance given, and a purple cable is drawn down through its face. navw/a/04-model.png to 10-model.png, b/02-model.png
- Plumber: on the plan the room tags sit on the tub, the water heater and the runs. navw/g/01-model.png
- Finish carpenter: "hand not said / its hinge is not said, and its swing is not said" reads oddly, and "Where it came from: A panel door" is not a source. navw/e/02-model.png

legendw — quiet, room. Words: none software.
- Builder / homeowner: in 3D, "New" and "Existing to remain" look the same white, and the legend swatches look empty. legend/d/01-model.png, d/03-model.png
- Plumber: legend counts have no unit ("Cold water 24") and the vent on the plan is not in the legend. legend/h/02-model.png
- Homeowner: the clash note floats as bare text over a wall, and says "waste" where the legend says "Sanitary". legend/h/06-model.png

All runs have ended. I am stopping here.

## Group 1, as sent 2026-12-28T20:27:13Z

WINDOW RUNNER GROUP 1, ROUND 28g. FINAL REPORT
Commit dd061aa7. Nothing committed or pushed; tree clean.

README
No stumbles in "Install on Linux" or the three lines under "The checks". cargo build from no target/: 13m 44s on 4 cores. App window came up under xvfb-run (I closed it by timeout; no picture taken of it). "Try it" verbs ran; bare `cargo run -p buildos` ends exit 1 as README says. Not run: the git clone line (checkout already there; ls-remote has nifty-tesla-qmn44n at dd061aa7), cargo test --workspace, tools/check.sh, a command-line demo.

RESULTS (all passed on run 1, none rerun)
allowancew2 PASS
benchw PASS
boxesw PASS
bringw PASS
buildw PASS
builtw PASS
cabinetsw PASS
cardw PASS
carryw PASS

PICTURES
Read by Sonnet helpers (3 scripts each), who reported no old wording (timber, worktop, set down) anywhere. I opened only cabinetsw/01-sheet.png myself, to check the total below. Paths under demos/captured/.

ALLOWANCEW2 (26 read, 4 of them in roof/). Model window quiet with room; sheet crowded under Recap (six or seven sentences of prose before By division). No software words ("values known" in the header reads like data talk).
1. Estimator / floor layer, allowancew2/09-sheet.png: By item shows Oak, 2 places, 1,698.25 SF, $15,284.25, and Line items shows both Oak lines; neither says floor 1 and Den are the same floor, so oak gets ordered twice. The warning is only on the top chip, Recap and Not priced.
2. Roofer / homeowner, allowancew2/roof/01-sheet.png (also 02): every plane reads Roofing "Not priced" though the price carries an allowance on them ($10,733.12); the $10/SF and its dollars are not on this page.
3. Builder, allowancew2/09-sheet.png: a wall to demolish: each wall 1 line says "in no total: its allowance stands until its lines carry it", while Recap says the allowance itself is in no total. The line gives the wrong reason and never says "demolish"; the panel still offers "Carry lines" (06-model.png).

BENCHW (16 read). Busy and cramped: long item list and long item panel flank the model (about 40 item rows plus the "Drawn as" choices). Software word: "blocks" ("a starter shape: 3 blocks", "Click a block").
1. Finish carpenter / estimator, benchw/03-model.png, 05: width is now 48 in but the item is still named "Vanity, 36 in" in the panel title, list and message; its list line reads 48 x 21 x 34 1/2. Which to order?
2. Finish carpenter, benchw/04-model.png: zoomed and turned, size tags leave their dimension lines: "34 1/2 in" sits on the bowl, "48 in" on the narrow end so it reads as depth.
3. Finish carpenter / homeowner, benchw/02-model.png: "Shape" lists "1 lumber, box / 2 lumber, box / 3 countertop, box": no case, doors or toe kick to be told; sink and faucet in the picture are not listed.

BOXESW (6 read, folder boxes/). Model has room, first screen quiet; with Cabinets in hand the lower left is crowded. No software words.
1. Builder, boxes/01-model.png: closed row "Where it came from" shows "Bare": a finish, not a source. (Same row shows "Lap siding" in allowancew2/03-model.png.)
2. Cabinetmaker, boxes/02-model.png: code list is five rows of small grey type, all boxes run together in one unbroken line, stacked with the red card and instruction bar; appliances must be typed with brackets ([Range, 30 in]).

BRINGW (12 read). Model quiet with room; sheet after import crowded with Open items. No software words.
1. Estimator, bring/05-sheet.png: price list says "5 rows read, 3 set ... 3 materials new", old estimate says "4 lines read, 4 kept to compare", but the sheet shows neither; still "No line items or allowances in this job". 05 differs from 04 only in two counts (131 assumed, 19 open items).
2. Builder, bring/04-sheet.png: Open items cannot be acted on: nearly every second line is "made-up-house.ifc, brought in on screen: made-up-house.ifc..." repeated and cut off; "Great room 101: 6 figures are not worked out" does not say which six, and its reason is not understandable.
3. Plumber / HVAC, bring/03-model.png: sheet says "Clashes 2" but the model, pipe and duct showing, lights nothing and shows no clash count, only "23 VIF".

BUILDW (12 read). Quiet, model keeps the window; takeoff sheet clear above Open items. No software words.
1. Architect / estimator, build/05-model.png (also 01 to 05): the program's 30' 0" wall dimension prints on top of the plan's title, reading "FLOOR 30' 0" /4" = 1'-0"": the plan's scale note is destroyed.
2. Builder, build/03-sheet.png: Open items leads with "West room: 6 figures are not worked out" directly under a table showing that room's figures; receptacle rows give the same reason.
3. Roofer / homeowner, build/06-model.png: finished roof is a flat grey slab with bright orange, green and purple edge lines; Legend shut, so colors mean nothing and it does not read as a house.

BUILTW (26 read). Model quiet with room; sheet's first screen busy with empty rows (six "None" cost rows, divisions "No line items / None").
1. Finish carpenter / builder, builtw/11-model.png (also 09, 13): door panel "Where it came from" reads "A frame and a plain leaf", which names no source.
2. Estimator / mason / roofer, builtw/01-sheet.png: no quantity on the first sheet screen (no SF of brick or stucco, no LF of fascia), only "Unknown", "None" and long sentences; measured work is below the fold or under Takeoff.
3. Framer / homeowner, builtw/05-model.png: small green triangles (eave line) poke through the rake board at the far gable end.
Also: door panel "hand not said" (builtw/13-model.png) is not how a door schedule reads; level button reads "ground" here and "Ground" elsewhere; takeoff rows "wall 1" vs Open items "Wall 1".

CABINETSW (26 read, 4 of them in larger/ and larger-house/). First screen quiet with room; with Cabinets in hand the code key, card, dock and two messages fill the lower third. "no cabinet rule reads Q" reads like a program talking.
1. Estimator, cabinetsw/01-sheet.png (also 02-04, 10, 11): rooms show 368.12 SF and 182.12 SF; "Rooms, total" shows 550.26 SF. The rows add to 550.24. Checked by me on the picture; I did not trace the unrounded areas.
2. Finish carpenter, cabinetsw/larger/01-model.png: at the larger text size every box code (B18, DW, SB36...) is gone from the plan: blank grey boxes, Kitchen tag against them.
3. Builder, cabinetsw/05-model.png, 05-sheet.png: "Set 6 boxes" counts the dishwasher as a box (5 boxes and an appliance); the takeoff then says "6 furnishings" and counts the countertop (27.62 SF) among them: two different sixes.

CARDW (30 read, card/c d f s t w). Quiet with room at 1600x960; cramped at 1024 with large text and at 720x520 (card, dock, price, job name and "Next" leave a small middle patch; unfolded Cabinets covers half, d/02). No software words.
1. Framer / plumber / HVAC, card/f/01-model.png, card/s/01-model.png: small and large-text windows: room tags pile over the house, hiding walls, doors, pipes and ducts under Bath, Utility, Kitchen, Living (in f/ some tags are dropped while Bath and Living room still cover the middle).
2. Builder, card/t/01-model.png: the "Wall · 1" tip sits on the Wall card's hint, which then reads "ab to the next..." with its start covered.
3. Estimator, card/f/01-sheet.png (also 02, 03): pinned Price bar slices the "Job cost" row and "432 line items" is cut through the letters; Overhead and Profit out of sight.

CARRYW (10 read). Quiet, with room. No software words.
1. Plumber, carry/03-model.png: at the moment of the clash the "Water closet and Harbor Vanity 36 / VIF" tag sits over the overlap, hiding it.
2. Homeowner / builder, carry/02-model.png: vanity turns solid red but the only words are "Selected Harbor Vanity 36."; neither message nor panel says it is in the water closet.
3. Builder, carry/05-model.png: after Undo it is red and in the water closet again; message says only "Undone: Moved ... 2' 0" east, 0' 2" north.", not that the clash is back.

## Group 3, as sent 2026-12-28T20:31:02Z

WINDOW RUNNER GROUP 3, ROUND 28g: FINAL REPORT, supplement on gablew (your four questions; this replaces my guess that the panel was never scrolled to Work).

How got: one more gablew call (two runs, both FAIL on the same line at :114), from a copy of the script outside the repository (WINDOW_RUN_FROM) that keeps its temp folder and logs each click with the map's Gable/Work rows before and after. Kit, script and program unchanged; repository clean. The click numbers below came out the same in both runs.

(1) gablew/03-model.png: plane 2's panel is open. Shown: header (Roof plane, plane 2, rises from edge 2 of Main roof; Move, Copy, Delete), Surface / Pitch, Cost / 4 lines no price, Measure, "Line items: 5" open (Assembly, Allowance, Unit cost, Add line item, Material, Labor on or off), Roof sheathing in full, the head of Underlayment, and "more below". "Work" is NOT on screen.

(2) At the end of the run map.txt has no row named Gable or Work (nothing selected by then). Along the way:
- just before the click meant for Work: "model Work 1424 843", "way Gable Work". Panel box 1264,64 320x808 (bottom 872).
- after it: "away Work down", "away Gable down", "keyof Gable G": the Work section DID open.
- just before the click meant for Gable: "away Gable down 1424 419" (no "model Gable" row), "model Work 1424 747", "model More below 1424 778". Panel box now 1264,64 320x732 (bottom 796).

(3) map.txt.said, whole: "Opened." / "Selected wall 1." / "Cancelled." / "Pick an assembly for this wall from the list." / "Wall 1 is now ... $970.20 is out of the job cost (2 of them had no price yet)." / "Selected plane 2." / "Cancelled." / "Nothing selected." / "Saved." No missing.txt.

(4) "Cancelled." was not said by a click: it is the script's `esc` after the sheet click that selected plane 2. The next two clicks, both from `on "Gable"`:
- (1424, 843): on Work; the section opened.
- (1512, 818): meant for Gable; it is 22 dots BELOW the panel's bottom (796), on the ground; said "Nothing selected." and the panel went.
My inference, not seen: `found` read Gable at 1512 818 while the panel was still 808 tall (or before it settled), the panel then stood 732 tall with Gable scrolled away, and `found` keeps its last non-empty reading (demos/window.sh, `[ -n "$again" ] &amp;&amp; at="$again"`).

New row since 28f: I have no 28f picture and cannot compare. "Line items: 5" is the count. From a0682a87 to dd061aa7, demos/gablew.sh and demos/window.sh are unchanged; crates/app/src changed only panels.rs (a "lines under the allowance" label and one allowance condition), sheet.rs and tools.rs. I saw no new row on this panel.

## Group 4, as sent 2026-12-28T20:36:32Z

WINDOW RUNNER GROUP 4, ROUND 28g — FINAL REPORT, addendum: moneyw on the corrected script

PASS, run 1 (20:26 to 20:32 UTC). Script: demos/moneyw.sh from FETCH_HEAD 85fc74a (the only file under crates, demos, tools, library that differs from dd061aa7). Binary: the one built from dd061aa7, not rebuilt. Read all 12 pictures, money/01 to 06, model and sheet. This replaces the FAIL in my table; the other eight are unchanged.

Model window quiet with room, except the wall's line-item panel in 04-model.png, which is long and busy. Words: "VIF".

- Estimator: the price shows with no Assumed mark while the same bar says "1 VIF, the whole price" and the roof panel marks the eave-at-walls note Assumed. money/03-model.png, 03-sheet.png
- Estimator: at 200 % overhead the message shows only "overhead set to 200.00 %." and More; the "If 20 % was meant" sentence the script checks for is not on the screen. money/06-model.png
- Builder / framer: after every Check and the eave measurement, 1 VIF remains and the roof panel's main button is "Price it"; nothing in view says how to clear the last one. money/03-model.png

## Group 6, as sent 2026-12-28T21:11:12Z

WINDOW RUNNER GROUP 6, ROUND 28g — FINAL REPORT

COMMIT dd061aa7. Nothing committed, pushed or changed; tree clean.

README, "Install on Linux" + first three lines of "The checks": all ran, none failed. Notes:
- Step 3's git clone not run: I used the session's checkout. claude/nifty-tesla-qmn44n, the branch the README names, was at dd061aa7 when I looked.
- rustup was already on the machine; the install line updated stable to 1.101.0; the build used the pinned 1.97.1.
- First cargo build 13m32s on 4 cores (README: about 15).
- pip install ifcopenshell printed the run-as-root warning only.
- xvfb-run cargo run -p buildos-app opened both windows (I killed it by timeout). sixteen, estimate and bare buildos ran as said; vif, clashes, cargo test, check.sh, d1.sh NOT run.

RESULTS (all on run 1, no reruns)
roomlinew PASS 4 min | saidw PASS 51 min | scalew PASS 6 | scanw PASS 12 | screensw PASS 27 | shapebenchw PASS 21 | sheetsw PASS 16 | shinglew PASS 4
No failures.

FINDINGS (271 pictures, all viewed, mostly as 2x2 sheets at reduced size)

roomlinew — quiet, roomy.
- Estimator: Rooms total does not add up: 550.26 SF over rows 368.12 + 182.12 (06-sheet.png); 368.13 over a single row of 368.12 (03-sheet.png); it was 550.25 as one room.
- Estimator: wall 2, red dashed on the plan (to be demolished), is listed like any wall and counted in Walls total 122.00 LF / 1,098.00 SF; the sheet never says demolish (06-sheet.png).
- Builder: the Room tool's card reads "Room line  Room line", title and button the same words (02-model.png).

saidw — mostly quiet; lower left stacks three cards (message, pointer readout, tool card), and the item panel's long "Drawn as" list takes the right side.
- Homeowner/builder: room labels cover each other and the small house plan; rooms and runs under them can't be read (s/02-model.png, t/02-model.png, f/02-model.png).
- Concrete: in 3D the foundation walls are a faint white outline, barely told from the ground (g/01-model.png, g/02-model.png).
- Estimator/finish carpenter: the bench panel talks of "a starter shape", "3 blocks", "lumber, box", "countertop, box" (w/08-model.png).
Words: "Activity log", "starter shape", "blocks", "drop it on this window".

scalew — quiet, roomy.
- Estimator: after the Upper level gets the same drawing, Open items has "Made-up-plan, scale: none" and "Made-up-plan, scale dimension: 30 ft" with nothing saying which level is which (05-sheet.png).
- Builder: the same step "Set the drawing's scale" reads "1 of 9", later "2 of 9" (01-model.png, 05-model.png).
- Homeowner: the message on import says "8 drawn lines to snap to" and shows nothing about scale without More (01-model.png). "snap" is a CAD word.

scanw — quiet, roomy.
- Builder: big-house says "not likely the size of a house", gives no size, and the only button offered is "It is lying on its side: stand it up" (13-model.png).
- Estimator: two or three scans lie over each other in the same grey with no name on any (09-, 10-, 13-model.png).
- Builder: "The walls just laid by Face / Other side" stays on screen long after the wall tool is put away (08- through 15-model.png).

screensw — quiet, roomy at every size.
- Builder/homeowner: on the 1366x768 desktop pictures the sheet window lies over the model window; the price and most of the house are hidden (h3/desktop.png, h2/desktop.png).
- Homeowner: job menu item "Builder" does not say what it opens (e/02-model.png, e/03-model.png).
- (nothing else)

shapebenchw — NOT quiet on the bench: item list left and long panel right, small text, cramped.
- Finish carpenter: the refusal reads only "Can't change that block: shape "vanity with a panel", block 4." with no reason, for a height + 1 in typed (b/03-model.png).
- Finish carpenter: block figures are formulas, "-width / 2", "height - min(40 mm, 0.06 * height)": millimetres and "min(" on a US screen (a/02-model.png, c/01-model.png).
- Homeowner: back at the house the two vanities stand outdoors on the ground beside it (c/03-model.png; may be only where the script's job puts them).
Also: d/02-model.png's assembly-change message is a seven-line paragraph.

sheetsw — quiet at 1600; at 1366 with text 4 of 4 the plan is crowded.
- Builder: at 1366, the selected wall's blue label and the room labels cover the plan; kitchen and bath are gone under them (1366/11-model.png).
- Estimator: at 1366 the "Job cost" row's line-item count is cut in half under the pinned Price strip on the first screen (1366/01-sheet.png).
- Builder: "Text size: 4 of 4." stays in the sheet's strip through every later step (1366/02- to 10-sheet.png).

shinglew — quiet, roomy.
- Roofer: the roof panel gives "To order 48.4248 sheet" and "Quantity 1,408.7228 SF": four decimals on a sheet count, while the recap says 49 sheets (04-model.png).
- Builder: with walls and roof drawn, Next still says "Import a drawing and set its scale · 2 of 9" (01-model.png to 05-model.png).
- Roofer: the orange, green and purple edge lines stay on top of the shingled roof, hiding the hip and ridge caps (05-model.png).

## Group 8, as sent 2026-12-28T21:12:25Z

WINDOW RUNNER GROUP 8, ROUND 28g: FINAL REPORT

COMMIT: dd061aa7 (git log -1 matched; no detach needed). Pushed and committed nothing.

README: apt line (install), rustup line, cargo build, the checks' apt line, tools/fetch-plans.sh and pip install ifcopenshell all ran as written. pip warns about running as root, nothing else. First cargo build 13m53s (846 s wall) on 4 cores, Ubuntu 24.04.5. NOT run: step 3's git clone (used the session's checkout), cargo run, cargo test, tools/check.sh. rustup was already on the machine.

RESULTS (all passed on run 1, none rerun)
pricedcardw PASS 18:35-18:50
gableendw PASS 18:50-19:02
trimw PASS 19:02-19:21
pricew PASS 19:22-19:27
startw PASS 19:27-19:41
fixes197w PASS 19:41-20:11
twoplansw PASS 20:12-20:42
doorhandw PASS 20:42-21:11

No failures, so no failure particulars. Pictures were read as reduced contact sheets, with crops at full size where a finding needed it; not every picture was opened one by one at full size. Paths are under demos/captured/.

FINDINGS (worst first, at most three a script)

pricedcardw
- Estimator: pricedcardw/05-sheet.png: wall 3's condition line is cut off, "...brick veneer, 6 in, outside fac".
- Builder: 03-model.png, 10-model.png: the message after drawing reads only "Added wall 1, 20' 0" long." / "Added door 1 in wall 1."; what it was priced as is not in sight (there is a More button).
- Framer: 11-model.png, 12-model.png: door 1's swing is drawn over wall 1's "20' 0"" size.
Window: quiet, model keeps nearly all of it. Words: "order factor" (sheet, Open items), with figures like "0.002088889 pail/SF" nobody will read.

gableendw
- Estimator/mason-siding: gableendw/07-shed-north-selected.png: the chip on the picked wall reads 220.50 SF while the wall as drawn goes on up to the roof (the script's gable there is 208.25 SF); 03-west-selected.png the same, 148.50 SF with 40.22 SF of gable not in the chip.
- Estimator: 04-west-bare.png: panel says "Line items: 20" and, just above, "18 lines, no price", with none priced; the other two are not accounted for on screen.
- Builder: 04-west-bare.png: the row "Where it came from" shows "Lap siding", which reads as an assembly, not a source.
Window: quiet. No software word seen.

trimw
- Homeowner/roofer: trimw/11-model.png to 14-model.png (and 05, 09 with Trim off): with no fascia drawn the roof edge is a broad dark slate band and dark slot under the eave; reads as metal fascia or a hole, not as "not priced" or "switched off".
- Builder: 08-model.png: in the View card "Sun" is a bare word with no chevron, switch or value; nothing says it opens.
Window: quiet; Layers card covers about a fifth at the right when open. No software word.

pricew
- Estimator: price/07-model.png, 08-model.png: the price box reads "18 drawn, no line · 18 lines, no price" (two different 18s side by side) and "2 VIF, the whole price", which does not say what it means.
Window: quiet until the wall's panel is open with its line items; then a tall dense column of small grey text at the right. No software word.

startw
- Estimator: startw/opened/01-model.png: the price list message "128 rows read, 109 set: 19 already in the job; 15 materials new to the job; 6 line items of the same name priced by it." cannot be added up, and the job cost and the 31 lines left out are only behind More. "rows" is a spreadsheet word.
- Builder/homeowner: 04-model.png, 05-model.png: the entry door is drawn swinging OUT. I did not check whether the script's pointer side caused that.
- Estimator: 04-sheet.png: "Great room: 19 figures are not worked out" / "its outline counts on wall 1, wall 2, wall 3..." does not say what is wrong or what to do.
Window: quiet. Software word: "rows".

fixes197w
- Builder: fixes197w/c/08-model.png: "Door 1 carries 5 cost lines, and what comes down is not built." is not understandable; "cost lines" here, "line items" everywhere else.
- Estimator: d2/03-model.png: "Corner boards now stops at a 3 ft wainscot." (number wrong: "now stop").
- Finish carpenter: b/03-model.png: the item still named "Vanity, 36 in" shows width 48 in.
Window: quiet in a, d, e. Busy in c/02 to c/06 (the Cabinets card is five lines of small codes plus a sentence, with appliances typed "with its brackets") and in a/04 to a/09 (Items list and item panel both open, long explaining sentences such as "Click one. Every one of this item already placed is drawn that way, inside the box of its sizes."). Words: "brackets" typing is a computer habit.

twoplansw
- Framer/builder: twoplansw/a/02-sheet.png, b/01-sheet.png, c/01-sheet.png: the second window's plan has no sizes and no room names at all; the model window's plan of the same house has both.
- Estimator: a/02-sheet.png (every Plan view): "PRICE $468,909.98" carries no Assumed mark, only an amber colour; the estimate and the model window mark it.
- Homeowner: e/narrow-model.png: the price reads "$468,910" where everywhere else it is $468,909.98.
Window: model window quiet; second window's plans have room but every door is a red "?" (hands not said in the sample house), which a homeowner reads as errors. No software word.

doorhandw
- Builder/finish carpenter: doorhandw/05-model.png: after Swing is marked Known its note still reads "entered on screen; not yet checked against a drawing; found as drawn (checked on site)", which contradicts itself.
- Estimator: again/01-sheet.png: "By division ... 1 line item has no division".
- Homeowner: 05-model.png: "Hardware hand LHR" sits directly over "Yard hand right hand" for one door; a non-trade reader takes it as a contradiction.
Window: quiet; the door panel is long but readable. No software word.

END OF FINAL REPORT

## Group 7, as sent 2026-12-28T22:43:07Z

WINDOW RUNNER GROUP 7, ROUND 28g — FINAL REPORT

COMMIT: dd061aa7 (git log -1 shows dd061aa). Nothing pushed, committed or changed in the tree.

README
- First `cargo build`: 17m02s on four cores (README says about 15).
- apt lines, tools/fetch-plans.sh, `pip install ifcopenshell`, the four `cargo run -p buildos` sample-house verbs: ran clean. `xvfb-run -a cargo run -p buildos-app` started both windows (stopped by my timeout at 420 s).
- Not run: the `git clone` line (already checked out), the rustup install line (rustup already present), check.sh, cargo test.
- No stumble found.

RUNS
thingsw PASS (run 1, 19 min)
toolsw PASS (run 1)
tracew PASS (run 1, 28 min)
tradesw PASS (run 1)
turnw PASS (run 1)
vocab1w PASS (run 1)
vocab4w FAIL (run 1 and run 2, 40 min each)
waysw PASS (run 1)
wholejobw PASS (run 1)
My own slip, not the program's: all nine first went in one background call, which hit my harness's 2 h limit during vocab4w. That run was discarded; the last three were run one per call with WINDOW_RUN_KEEP=1.

FAILURE: vocab4w
Failing line, the same on both runs (46 lines, only this one red):
"LINE d10 FAIL: Quotes stands on job u (a line item made of a material): its title reads "Quotes" and its first column "Item": title not seen; first column not seen; over 7 maps"
Last picture before it (vocab4/u/07-sheet.png, "the foot of the Estimate tab: Quotes"): the tab ends with Totals, Open items, "Line items on Lavatory". There is no Quotes table. "The item itself" reads "Unknown ... the line is made of the element's material, and the element does not say what it is made of". Job q's sheet (q/01) does show Quotes, with a material and a supplier's price. My guess, not diagnosed: job u's line has no material, so no table is made.

FINDINGS (at most three a script, worst first)

thingsw — quiet and has room, except 09 (bench: two long panels).
- Electrician: the bench's size marks (1/2 in, 2 3/4 in, 4 1/2 in) float on the floor and air, well away from the receptacle; cannot tell what each measures. thingsw/09-model.
- Electrician: its shape list reads "enamel, box / porcelain, box / porcelain, box" for a duplex receptacle. thingsw/09-model.
- Roofer: flashing under the vent and hood is a flat white square laid across the standing seam ribs; would not trust it as a detail. thingsw/roof/02-model.

toolsw — quiet and has room.
- Framer/builder: the "24' 0"" figure floats well above the wall with no dimension or extension lines, a grid line through it. tools/01-model.
- Finish carpenter: with the tool down or up, no door on the plan carries a width or mark; cannot read 3' 6" from 2' 8" except by eye. tools/05-model.
- Builder: the readout "Plan E 21' 8"  S 9' 0"  H 0' 0"" reads as survey coordinates. tools/02-model.

tracew — quiet with the tool down; with the Wall tool up the lower left stacks message, readout, tool card and dock (four tiers).
- Framer: the partition's length is under the "Wall 5" name tag; only "16'" shows. tracew/again/01-model.
- Builder: import says "198,325 points, measured in meters, Assumed." — points and meters are not the builder's. tracew/02-model (same words under Open items).
- Estimator: a traced scan is given to sixteenths and opposite walls differ (31' 0" / 30' 11 15/16"; 16' 11 15/16" / 17' 0 1/16"). tracew/again/03-model.

tradesw (pictures in demos/captured/layers) — model keeps room; the Layers panel is long but clear; HVAC and Electrical tags crowd the house.
- Electrician: 10 of 12 tags read "power, size not known" / "lighting, size not known"; no device can be told in the see-through house, the runs are faint. layers/09-model.
- Framer: a tag on the frame reads "joists: direction not said"; reads as the program talking to itself. layers/10-model.
- Concrete: eight near-identical tags for one rectangle; "24 in x 12 in" (letter x) beside "36 × 36" with no unit. layers/11-model.

turnw — quiet, has room.
- Electrician/builder: the panel stands into the wall and the line on screen reads only "Placed on Ground." with an amber dot; that it is in the wall and by how much (said.txt: "4 3/8 in into each other") is behind More (More not pressed by the script). turnw/02-model.
- Builder: no wall carries a length on the plan in any of the four pictures; cannot judge the room. turnw/01-model.
- Estimator: "57 items read, 1 set on the job." — cannot tell what "1 set on the job" means. turnw/04-model.

vocab1w — quiet, has room.
- Homeowner: Import: Drawing shows "Import" then "Import: Drawing", "No drawing here", and a field "Or type its name" (the fixed rule says nobody types where a file lies; this asks for a name). vocab1/w/07-model.
- Builder: Activity log of a new job is mostly "Text size: 1 of 4". vocab1/w/04-model.
- Roofer: at 720 wide the Roof tool drops off the dock into More tools. vocab1/s/01-model.

vocab4w (failed; what I saw while reading its pictures)
- Estimator: wall panel says "Outside face 180.00 SF"; the line item under it says "Quantity 180.00 SF — face area (face area is on its centerline)". Would not trust which face was measured. vocab4/u/02-model.
- Builder: software word "element" ("the element does not say what it is made of"). vocab4/u/07-sheet, u/06-model.
- Estimator: Price reads "needs both" with no word of what "both" is on that row. vocab4/u/05-sheet.

waysw — quiet at default size; busy and cramped at largest lettering, 1024×768, on plan.
- Builder: room labels are bigger than the rooms; they cover walls and runs and each other; the plan cannot be read. ways/e/01-model, ways/d/02-model.
- Estimator: at text size 4 the Recap's "Job cost / 432 line items" row is sliced in half under the fixed Price bar. ways/c/01-sheet.
- Estimator: one price shown two ways side by side: "$468,910" in the model window, "$468,909.98" on the sheet. ways/d/01-model, ways/d/01-sheet.

wholejobw — quiet, has room.
- Homeowner/builder: with nothing built, "Whole job" shows the drawing small and faint; its title and dimension cannot be read. wholejobw/01-model.
- Builder: "Made-up-plan, corner on the plan: E 0' 0", N 0' 0"" is not a builder's way of saying where. wholejobw/01-sheet.

SOFTWARE WORDS seen: "element" (vocab4w), "points"/"meters" (tracew, scan import).
