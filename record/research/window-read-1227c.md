# Window demonstrations run again on fe244454, after 490S was joined (2026-12-27)

Three runners on Sonnet (C, D, E), each on a fresh machine from the
README, seventeen demonstrations: the ones 490S's change of words
touched and the one whose check call 517 mended. Reports as sent;
what was decided about them is calls 518 and 519.

| Runner | Demonstrations | Result |
| --- | --- | --- |
| C | navw, screensw, cabinetsw, vocab1w, itemneww | all pass, first run |
| D | moneyw, bringw, facew, carryw, gablew, allowancew2 | five pass first run; gablew fails twice |
| E | fixes197w, scanw, trimw, pagesw, turnw, quietw | see the end of this file |

## Runner C, final report

COMMIT fe244454. Nothing changed, committed or pushed; git status
clean at the end of the runs.

README: apt, rustup, cargo build (11.5 min, 4 cores; 1 future-incompat
warning, proc-macro-error2), sixteen/estimate/vif/clashes, bare verb
(exit 1 as said), app under xvfb-run (both windows open), checks' apt
list, fetch-plans.sh, pip ifcopenshell: no stumbles. Clone step not
repeated. NOT run: cargo test --workspace, tools/check.sh.

RESULTS (each run once, all first run): navw PASS | screensw PASS |
cabinetsw PASS | vocab1w PASS (25 lines, none red) | itemneww PASS.
No script was left behind by a change of words. navw part 2: the new
line "2  the eye at the end, ft from the receptacle's middle" is
GREEN: a 1.204 (want about 1.21: half the window at tilt 12.6, turn
-37.8), b 1.143 (want about 1.10: tilt 60.2, turn -37.8). The
receptacle fills 302 wide, 480 high (a) and 358 wide, 480 high (b);
under the pointer at every notch, worst 0.91 and 1.04 dots.

A CHECK THAT CANNOT FAIL: demos/navw.sh:423 passes True whatever the
count, so "clicks of the wheel ... 24 / 25 (want about 58 notches)"
prints ok.

PICTURES: every distinct picture looked at, many on contact sheets at
half size. Findings worst first.

navw. Quiet and roomy at a first screen; Layers open takes a full
column. Software words: "Tilt on zoom" (zoom); nothing else clear.
- Electrician: the purple wire drop runs down over the face of the
  receptacle, ends half way and hides a slot; would not trust how it
  is wired or drawn (a/10-model, b/02-model).
- Builder: on the first floor plan the room tags lie over the tub,
  vanity, water heater and runs; Utility and Bath cannot be read for
  what is in them (g/01-model).
- Finish carpenter: front door shows "Opening 20.01 SF", height
  6' 8 1/16", and "not said" three times over two buttons; no door
  size as it is ordered (e/11-model).
- Builder: the plan's red ? marks on every door carry no word on the
  picture (g/01-model).
- Homeowner: the "Selected front door." line jumps to the top middle
  of the window mid flight, elsewhere it is bottom left (strip-flight,
  e/05-model).

screensw. Quiet and roomy; the house keeps most of every window.
Software words: none seen.
- Builder: under a window manager at 1920x1080 and 1366x768 the sheet
  window lies over the model window: the price box and view controls
  are hidden, and at 1366 the tool dock is cut ("More too")
  (h2/desktop, h3/desktop). The script passes this by design (side by
  side asked only on 2560).
- Builder: narrow windows and text size 3 drop Walk, Whole job and the
  north arrow from the view cluster, narrower still Roof and Room from
  the dock; no sign where Walk and Whole job went (a/06-model,
  a/08-model, e/03-model). View menu not opened, so not verified that
  they are not there.
- Estimator: at text size 2 the dock folds to "More tools", at size 3
  it unfolds to Cabinets and items and Systems; the same controls move
  about with lettering size (e/02-model, e/03-model).
- Builder: the Recover / Discard card's explanations ("replaces this
  job", "keeps this job as saved") are very small, on the one choice
  that can lose work (f/01-model, g/01-model).

cabinetsw. Model keeps the window until the Cabinets tool is out: then
a five line code list plus tool row plus readout stack over the bottom
third (busy). Words: "On no system / none" under Systems reads as a
program's row.
- Estimator: the message says "Set 6 boxes along wall 6" for five
  boxes and a dishwasher; the takeoff says "6 furnishings" (with the
  countertop) and "1 piece of equipment" (05-model, 05-sheet).
- Finish carpenter: at larger lettering the box codes are gone from
  the plan and the Kitchen tag covers the run (larger/01-model).
- Finish carpenter: the Boxes / Corner boxes / Appliances / Key list
  is small grey text in unbroken lines; hard to find a box in it
  (02-model, 04-model).
- Builder: larger lettering on the sample house plan: room tags lie on
  one another and on the walls, the plan cannot be read
  (larger-house/01-model).
- Estimator: takeoff open items are cut off mid sentence ("wall 1 is
  cut to wall 5, whose line or...") (01-sheet).

vocab1w. Quiet and roomy. Words: "Orbit", "Pan" in Keyboard shortcuts
are CAD words.
- Estimator: on a new job the sheet has only "More: Takeoff 0" and
  "No levels."; no Estimate to be found, though "Estimate" is lit at
  the top (w/01-sheet).
- Builder: Import > Drawing reads "Import" then "Import: Drawing"
  again under it (w/07-model).

itemneww. Left card plus a tall right panel: busy when an item is
picked (the "Drawn as" list fills the right side to "more below").
- Estimator: after the rename the open items show "Wall oven, single,
  size: 27 x 24 x 29 in" twice, one still saying "Wall oven, 27 in:
  typed in the window"; reads as a duplicate with the old name
  (04-sheet).
- Builder: while the New item fields are open, the same card still
  says "No items yet ... or make one with New item" (01-model).
- Homeowner: the placed oven is a speck with no name on the drawing
  (03-model, 05-model).
- Builder: the "Drawn as" list of forms is the biggest thing in an
  item's panel, above nothing about its price but "Not priced"
  (02-model).

No command was refused for permission.

## Runner D, final report

Commit fe244454. Tree clean; nothing committed or pushed.

README: steps 1-3 worked. `git clone` not run. First build 17m30s on
4 cores; README says about 15. rustup was already on the machine; the
pinned toolchain was fetched on the first cargo call. cargo warns that
proc-macro-error2 2.0.1 will be rejected by a future Rust. "The
checks" packages, tools/fetch-plans.sh and pip ifcopenshell installed.
Not run: cargo test, check.sh, the gates.

RESULTS: moneyw PASS (run 1) | bringw PASS | facew PASS | carryw PASS
| gablew FAIL (runs 1 and 2) | allowancew2 PASS.

FAILURE: gablew. Line, the same both runs: "FAIL: what went with the
plane: not said: 5 cost lines went with it: $82.28 is out of the job
cost (4 of them had no price yet)." What the window said: "...Selected
plane 2. Cancelled. Nothing selected. Saved." The assembly change
before it passed. Pictures: 03-model = plane 2 picked, card open with
Line items unfolded, "more below" (the Work row is scrolled out of
sight). 04-model (after `on "Gable"`) = hip roof unchanged, nothing
picked, card gone, "Nothing selected." Reading: the plane was never
made a gable. The log shows "the way to Gable is through Work"; a
click in that pair landed on bare ground and let go of the plane. NOT
a change of words. It passed on 9293dad7, before 490S.

FINDINGS (passed scripts; worst first)

moneyw
- Estimator: wall tag "24' 6\" outside · 220.50 SF"; the line on that
  wall takes 216.00 SF "net area (net area is on its centerline)". Two
  areas for one wall (04-model).
- Estimator: line shows "Production rate 40 SF/hr" then "Hours:
  quantity ÷ factor" (04-model).
- Estimator: VIF list: two rows both "Main roof (roof)", then four
  "plane N (roof plane)" rows, three "no dollars" (01-sheet).
- Builder: feet written two ways on one screen: card "9' 2\"", panel
  "9 ft 1/2 in ... top at 9 ft" (02-model).
- Homeowner: "Roof 1 1/2 in below the walls' top: 8 ft 10 1/2 in at
  the outside face, top at 9 ft." Reads as a fault, no action said
  (01-sheet).
Room: quiet, model keeps the window; busy only with a thing's card
unfolded (full-height right panel, 02-04).

bringw
- Estimator: "4 lines read, 4 kept to compare", and the Estimate tab
  says "No line items or allowances in this job." The four are not to
  be seen; same after the price list (05-sheet, 04-sheet).
- Estimator: "they are in no line and no total above": there is no
  total above (04-sheet).
- Estimator: "5 prices read, 3 set: 2 not used; 3 materials new"
  (colon then semicolon, hard to read) (04-model).
- Estimator: open items repeat the file name: "made-up-house.ifc,
  brought in on screen: made-up-house.ifc, \"South..." (03-sheet).
- Builder: "Great room 101: 6 figures are not worked out / its outline
  counts on South wall, East wall..." does not say what to do
  (03-sheet).
- Plumber/HVAC: pipe and duct drawn with no tag or size (03-model).
- Homeowner: "1 furnishing / Chair" listed; no chair to be seen
  (03-sheet, 03-model).
Room: quiet, has room.

facew
- Estimator: "traced by its face over the plan plan" (word doubled)
  (03-sheet, 04-sheet).
- Estimator: card says "Added wall 4, 25' 6\" long."; the drawing says
  26' 0\" and the takeoff 26.00 LF (03-model, 03-sheet).
- Estimator: tag "588 SF", takeoff 587.50 SF (05-model, 05-sheet).
- Builder: room tags "15 ft × 25 ft" beside dimensions "26' 0\""
  (05-model).
- Builder: walls tagged 1, 3 and 4; no tag on wall 2 (03-model).
Room: quiet; the tool's card stacks three strips over the lower left.

carryw
- Plumber: vanity and water closet overlap on opening with no mark on
  the model; only the "2 VIF" count (sheet: Clashes 1). Red appears
  once the vanity is picked (01-model, 02-model).
- Finish carpenter / homeowner: open items give "position: E 7' 0\",
  N 0' 10 1/2\"", which places nothing for a person in the room
  (01-sheet).
- Homeowner: the water closet reads as a box on a drum (01-model).
- Homeowner: clash tag is headed "ground", then "VIF" (03-model).
Room: quiet, has room.

allowancew2
- Estimator: "Can't carry lines: wall 1's lines cannot carry it yet,
  as a line would be in no total." Does not say which line or what to
  do (04-model).
- Estimator: Den's card: "Work" stands unfolded with nothing under it
  (09-model).
- Estimator: page headed "Not priced" shows "Oak ... $7,776.00, 1 of 2
  priced" (07-sheet), and later nothing unpriced at all, only Counted
  twice (10-sheet).
- Estimator: long machine sentences: "It leaves out 1 line, named
  below: it is the price of the lines in the job cost, not of the
  job"; "Left out of the job cost, and of everything taken on it: 1
  allowance" (01-sheet, 08-sheet).
- Estimator: "wall 1's allowance ... stands" begins in lower case
  (01-sheet).
- Homeowner: pendant light and the two other placed things are plain
  grey squares, unnamed until picked (01-model).
Room: model window quiet; the estimate Recap is crowded with
paragraphs under Price so far.

Software words: none found. Trade-doubtful: "carried by its
lines"/"Carry lines", "figures are not worked out", "quantity ÷
factor".

## Runner E, final report

Commit fe244454. Changed nothing, pushed nothing; tree clean.

README: steps 1-3 (apt, rustup, cargo build) worked as written on
Ubuntu 24.04. First build 20m07s on 4 cores (README says about 15);
one future-incompat warning (proc-macro-error2 v2.0.1). The check
packages, pip ifcopenshell and tools/fetch-plans.sh also worked. Not
run: README's git clone line, its Try-it commands, cargo test,
check.sh.

RESULTS (tools/window-run.sh, one a call, UTC): fixes197w PASS run 1
(13:32-14:04) | scanw PASS run 1 (14:05-14:17) | trimw FAIL run 1,
PASS run 2 (14:17-14:49) | pagesw PASS run 1 (14:49-14:55) | turnw
PASS run 1 (14:55-15:01) | quietw PASS run 1 (15:01-15:26).

FAILURE (trimw run 1), whole lines:
"  FAIL no casing at the door-head-west, 03 against 10: mean difference 3.02 of 255 (3.0 at most)"
"  FAIL no casing at the door-head-east, 03 against 10: mean difference 3.03 of 255 (3.0 at most)"
Run 2 read 2.84 and 2.93. Neither a change of words nor casing drawn:
the check sits at its limit.

ONE FINDING FROM A PASSING SCRIPT, checked by the runner: quiet
a/01-model: the wall panel reads "Outside face 148.50 SF", "Length
16.50 LF", "Cost $432.00", "All in $3.00 /SF". 148.50 x 3 = 445.50.
The line's quantity is face_area = 144 SF, "face area is on its
center line", while the panel leads with the outside area 148.5.
quietw.md M1 still says 144.00 SF and 16.00 LF; the script passes
because M1 checks only the marks.

PICTURES, read by Sonnet helpers (all pictures of each passing run);
the runner reopened some.

fixes197w (64)
- Finish carpenter: c/06-model "from 1' 0" to 7' 6"... 6' 3" left":
  the 1' 0" is from the corner of the wall's center line; on screen
  the first box stands about 9 in off the inside corner, while "left
  to the corner" is to the inside face. The message also breaks
  "6' / 3"".
- Estimator/mason: d2/03-model: only "Corner boards now stops at a
  3 ft wainscot." Cost stays $792.00; nothing visible says the typed
  quantity was kept.
- Builder: c/08-model: "Door 1 carries 5 cost lines, and what comes
  down is not built." is all that shows; the question is behind
  "More"; buttons "Take its lines off"/"Keep its lines" sit under
  Work "new".
- Plumber: a/07-sheet: "Set in place", "2 places", Quantity "Unknown"
  under a row reading "2 EA".
- Homeowner/supplier: b/03: "Vanity, 36 in" listed at 48 x 21 x
  34 1/2 in.
- Quiet on first screens; busy with item list and item panel both
  open (a/04-06, b/01-03). Software/coined: "values known",
  "Selected", "Import", "Delete item", "Bench", "Drawn as", "Keep as a
  new shape", "2 drawn, no line", "4 VIF, the whole price".

scanw (30)
- Builder: 13-model: "not likely the size of a house" for a house
  read as meters, and the button offered is "It is lying on its side:
  stand it up".
- Estimator: 11-model: "Can't import the scan: ... no point of it is
  at that height." names no height, no fix in view; 13 hides the size
  it read.
- Builder: 10-model: two scans overlaid in the same grey, no names.
- Framer: 04/06-model: scanned walls pale, lost on the grid; an
  unlabelled grey square at the NW corner reads as a post.
- Estimator: 08-sheet: "1 value known" after a wall traced by eye;
  nothing shows which.
- Quiet, with room. Software: "On a middle", "drop it on this
  window", "folder", "Redone: imported a scan."

trimw (27)
- Roofer/framer: 04-model: eave and rake trim do not close (square
  stub past the rake, grey sliver on the gable).
- Homeowner: 07-model (05 too), Trim off: a bright stripe along the
  siding under the eave that reads as a fault.
- Estimator: 01-sheet "Bought whole": "1 has a line with no quantity,
  not in this" names neither.
- Estimator: 01-sheet "Labor": "143.28 hr more on 22 lines with no
  price": more than what.
- Quiet and roomy; the open Layers list covers much of the window in
  04. Software-leaning: "Pin", "Layers", "Tilt on zoom", "On the
  model".

pagesw (10)
- Builder: b/01-model: chip says "Saved" while the card says "Not
  saved, 12 minutes ago: 1 level, 4 walls, 1 door."
- Builder: a/02-model: "The drawing made-up-set, page 3: its page is
  read."
- Estimator: b/02-sheet: "Walls, total" leaves Openings blank though
  738.00 nets to 717.00.
- Estimator: b/02-sheet: "Estimate" lit at top on the takeoff page,
  beside an "Estimate 0" tab.
- Homeowner: a/02-sheet: open item "corner on the plan: E 0' 0",
  N 0' 0"", explanation cut at "not yet lined up...".
- Quiet, with room. Software: "its page is read", "values known",
  "More:".

turnw (8)
- Electrician: 02-model: panelboard set into the east wall, message
  only "Set one down on Ground."; nothing visible says which wall or
  how far in.
- Electrician: 04-sheet: "position: E 23' 5 7/8", N 8' 0"" cannot be
  laid out from any wall; height "3.5 ft" beside feet-inches.
- Estimator: 04-model: "57 items read, 1 set on the job" does not say
  the width went 15 to 20 in.
- Estimator: 04-sheet: "size: 20 x 4 x 30 in" still says "a typical
  size; the product is not chosen".
- Builder: 04-sheet: "maker: unknown, and 1 more for the same reason"
  does not name the other.
- Quiet, with room. Software: "values" ("71 values known").

quietw (74)
- Estimator: a/01-model: 148.50 SF beside $432.00 at $3.00/SF (above).
- Plumber/HVAC/electrician: w/03-model, e/03-model (f/03, r/03): room
  cards lie over fixtures, equipment, pipe, duct and a red "?"; runs
  have no key.
- Estimator: r/01-sheet: header "264 unknown", "Price $468,084.30"
  marked only Assumed; nothing says whether it leaves any out.
- Framer: w/03-model, e/03: 40' 6" and 28' 6" outside, "13 ft 6 3/4
  in" in room cards; inner "12' 0"" and "40' 0"" with no dimension
  lines.
- Builder: n/01-sheet: new job's estimate window is blank under
  "More: Takeoff 0", "No levels.", with "Estimate" lit.
- Also seen: l/04 and m/04-sheet, a row sliced through above an empty
  band at the largest lettering.
- Model window quiet with room, also at 720; the plan with runs is
  crowded inside the house; sheet dense, at 880x420 only one to five
  recap rows. Software: "Activity log", "Shortcuts", "Ctrl+S",
  "Layers: 1 off".

## Runner E, what differs at trimw's two door heads

Passing run's pictures, with the script's own measure (per dot the
largest of the R, G, B differences, then the mean) and its boxes:
west x780-794 y537-549, east x827-840 y526-538.

1. West, 15x13 = 195 dots: mean difference 2.84, largest 36, 13 dots
   over 8. East, 14x13 = 182 dots: mean 2.93, largest 33, 11 dots
   over 8.
2. Not an even shift of shade (signed means +0.2 to +0.9 of 255).
   Gathered at the bottom of each box, the door's head edge. West
   rows, top to bottom: 3.9 3.9 2.5 0.8 0.3 0.5 0.5 1.2 2.7 2.3 3.7
   6.5 8.2. East rows: 4.1 4.1 2.0 0.4 0.5 0.4 0.7 1.2 2.5 2.5 2.5
   5.1 12.2. The few big dots lie on the line where the light head
   meets the brown door: in 10 the light edge reaches a fraction of a
   dot further into the opening. The dots over 8 account for about
   1.0 of each mean; without them 1.90 and 2.05. The rest is mostly
   the lap-siding shadow line across the top rows.
3. Bare wall, same size of box, two places: mean difference 1.03 and
   1.05, largest 7 and 8, none over 8. So about 1.0 is the two
   openings' own wobble (it gathers along the lap lines, up to 3.1 a
   row).
4. Enlarged, nothing different to the eye at either head: no casing
   or board in one and not the other.
5. 03 is taken after "strike Tab; park; sleep 6", 10 after the second
   house opens, Tab, park, sleep 6; neither calls view_rest. The
   script's own check reads the two views 0.0000 apart in both runs.
