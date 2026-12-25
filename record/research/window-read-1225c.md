# Window pictures read by seat, on 92bd5591 (2026-12-25, evening)

Three Sonnet runners on clean clones of the tip, each given five or six
window demonstrations to run through `tools/window-run.sh` and to read
from named seats. They pushed nothing; their reports are filed here as
they arrived. What is decided about them is a call.

All three: the README's install (apt line, rustup line, `cargo build`)
worked as written; first build 13 min 30 s to 13 min 48 s on 4 cores
(the README says about 15). One warning, an import used only by a test
in `crates/app/src/map.rs`: mended the same evening.

## Runner A: startw foundw tradesw sheetsw moneyw

All five PASS on the first run (14, 4, 16, 16 and 6 min). Also run from
the README: the window on a new job stayed up 90 s with no panic; the
sample-house verbs ran. Not run: `tools/check.sh`, `cargo test`.

### startw
1. ESTIMATOR: the price bar reads "15 VIF, $21,232.65 cost impact",
   which is the whole job cost: reads as every dollar in question.
   `startw/opened/01-model.png`
2. ESTIMATOR: "Bought whole 11 materials sold whole; not in the price
   $622.81", then "Wall sheathing 31 sheet, 30.375 worked out $13.37":
   $13.37 reads as the cost of 31 sheets. `startw/opened/02-sheet.png`
3. BUILDER (first time): four walls drawn and the sheet is a long run of
   "Extension: ... of wall 1 is Unknown / its material has no price",
   Open items 78; the header says "82 values known, 274 assumed, 127
   unknown". "Values" is a data word; the wall table is buried above a
   list of faults. `startw/03-sheet.png`, `04-sheet.png`
4. ESTIMATOR: "Imported the price list: 128 prices read, 130 set on the
   job": more set than read, no reason given. `startw/opened/01-model.png`
5. ROOFER/SIDING, HOMEOWNER: on pressing 3D the walls are flat white
   with no lap siding to be seen; after Whole job the courses are very
   faint and the open-topped box, seen low, shades like a low hip roof
   that is not there. `startw/06-model.png`, `07-model.png`

Quiet, with room: yes. Words: "values"; "Extension: X of wall 1 is
Unknown" reads as a machine's.

### foundw
1. CONCRETE: on Takeoff, "Footings, 4 ... 7.00 CY" sits in the column
   headed NET, ONE SIDE under wall SF: a volume under an area's heading.
   `foundw/02-sheet.png`, `05-sheet.png`
2. CONCRETE/HOMEOWNER: as opened the whole foundation is a faint white
   rectangle on the ground; nothing says it is below grade or how to
   see it. `foundw/01-model.png`
3. BUILDER: a foundation-only job says "Next: Add doors and windows";
   the count reads 4 of 10 saved and 3 of 10 once something changes
   (Save is one of the steps): looks like going backwards.
4. ESTIMATOR: quantities to four places (66.6667 SF, 2.0576 CY) and
   "Concrete 7 CY, 6.3086 worked out" under "Bought whole", with no
   plain order quantity on the footing's own panel.
5. ESTIMATOR: the price bar "7 things not priced 5 lines not priced":
   "things" and "lines" side by side, no telling them apart.

Quiet, with room: yes; the footing's panel is long and dense.

### tradesw
1. ELECTRICIAN: the Electrical view is ten tags, most "power, size not
   known" / "lighting, size not known", over faint thin purple lines;
   no panel, circuits or devices can be made out. `layers/09-model.png`
2. PLUMBER/HVAC: clash marks are drawn on top of the finished siding and
   roof, labelled only "two pipes", "duct and pipe", crosses stacked on
   one another; no depth, no room. (The script's comment at line 181
   still says each says its room; check 16 asserts it does not: a stale
   comment.) `layers/16-model.png`
3. PLUMBER: on the list, "Water closet (water closet 1) and soil stack
   ... outside any room"; the Location column's "(E, N, UP)" figures are
   no use on site. `layers/17-sheet.png`
4. PLUMBER/HVAC: in the see-through view the pipes nearly vanish under
   their tags (three "1 in cold water" stacked); duct shadows on the
   ground through the house read as ducts lying in the yard.
5. FRAMER: the framing view is one dense mass of studs, walls not
   separable; only the LVL and posts are tagged; "joists: direction not
   said" reads as a machine's. `layers/10-model.png`

Also: with one level in, the supply and return risers stand in the air
above the walls with no cut mark; "Finishes off" shows plain pale walls
a roofer cannot read as barrier or flashing. Words: "Architectural";
"Mechanical" beside "HVAC", "Sanitary" beside "waste".

### sheetsw
1. BUILDER (first time): one thing, several names: the dock's "Cabinets
   and items", the panel's "Tool chest", its button "New item", its text
   "Import the Sample catalog", Export's "Catalog (CSV)".
2. BUILDER: with Move up, the thing picked is a small unnamed blue mark
   off the house; the card says "Click a point on it" without saying
   what it is.
3. ESTIMATOR: at the largest lettering the sheet's header cuts the job
   name to "Sample w" and "3,575 values known" breaks over three lines.
4. HOMEOWNER: the View panel's "Sun" is a bare word with no switch or
   value.
5. BUILDER: Export offers both "IFC" and "3D file" with nothing to tell
   them apart.

At 1366 with the largest lettering the open panels cover much of the
house. Words: "Activity log", "3D file", "Orbit", "Pan".

### moneyw
1. ESTIMATOR: the VIF list shows $71.55 on "Main roof" and again $71.55
   on "plane 1"; a reader adds $143.10. `money/01-sheet.png`
2. ESTIMATOR: the labor line "Hang the board" files under "No division",
   unit cost "Not priced" with no $/hr asked. `money/04-sheet.png`
3. ROOFER/FRAMER: after the eave is measured 9 ft 2 in the roof lifts
   off walls still 9 ft, leaving a dark gap under the eave with nothing
   saying the walls are now short. `money/02-model.png`
4. BUILDER: the wall panel's "quantity ÷ factor" for hours: the row
   above calls it Production rate.
5. ESTIMATOR: the markup warning ends "If 20.00 % was meant, enter it
   again": enter what again is unclear.

Also: the recap's "No line items in General Requirements, ..." repeats
the By division table under it. Words: "factor", "solved again".

## Runner B: quietw bringw pricew pricedw pricedcardw

quietw, bringw, pricew, pricedw PASS on the first run (16, 4, 5 and
14 min). **pricedcardw FAIL, both runs**, on its one failing check:
"FAIL p4: the Estimate's list (call 378 point 4, beside c5): 5 counts
of line items, lap siding's 13". The check wants "Priced as" open with
at least 8 "N line items" texts on the sheet's map; it got 5. The last
picture, `pricedcardw/06-sheet.png`: "Priced as" is open at the very
foot of the estimate window, under the Recap; five counts are in view
(one half hidden behind the "Saved." bar) and the other assemblies are
below the window's edge. The runner's reading: the list opens off the
screen and is not brought into view; a person sees about half of it.
Also: the check's message says "lap siding's 13" where the check asks
for 20.

The README, as followed: no place where a step did not work as
written; the clone line gives the same commit; `tools/fetch-plans.sh`,
`pip install ifcopenshell`, `demos/d1.sh` exit 0. Not run: `cargo
test`, `tools/check.sh`, `tools/installs.sh`.

### quietw
1. ESTIMATOR: the job's name is cut mid-word with no mark at larger
   lettering: "Sample w", "Sample whole hous". The script's S15
   ("nothing is cut on the estimate window") passes: the check does not
   see it. `s/04-sheet`, `s/03-sheet`, `s/02-sheet`
2. FINISH CARPENTER: a selected window gives "Opening 25.00 SF" and no
   width, height or sill. `r/02-model`
3. BUILDER: "Where it came from" is answered "Double-hung", "Lap
   siding", "Bare": none says where anything came from.
4. BUILDER: the selected south wall's tag "south wall 329.99 SF" sits
   on the storey above, over another window. `w/02-model`
5. MASON: the selected wall shows a stone band in its lower part and
   the panel names it only "Lap siding". `w/02-model`

The model window is quiet with room at every size; the estimate window
is dense but ordered; its tabs take two or three lines at larger
lettering. Words: "All in", "Bare".

### bringw
1. ESTIMATOR: "5 prices read, 6 set on the job" (more set than read);
   "4 lines read, 1 set on the job" beside "it is no part of this job's
   price". `04-model`, `05-model`
2. ESTIMATOR: after the price list comes in neither window shows a
   price anywhere: the sheet stays on Takeoff, the same before and
   after; the rows not used, and why, are behind "More".
3. ESTIMATOR: walls all "Not priced" and the sheet says VIF list 23,
   but the model window has no price or VIF box at all.
4. BUILDER: "it was taken as the distance to the floor of the level
   above, 8 ft, which is the height and the floor's depth" cannot be
   followed. `03-model`
5. BUILDER: the pointer's "Ctrl+S" tag lies over the Next line and its
   close mark. `06-model`

### pricew
1. ESTIMATOR: the unit cost being typed is at the foot's edge, its row
   half cut off. `06-sheet`
2. ESTIMATOR: "Next ... 6 of 10" drops to "5 of 10" after assemblies
   are brought in: the unsaved state counts as a step.
3. MASON: after the change to brick the panel still opens on studs and
   plates; the brick line and its $24 are not in view on the model
   window. `05-model`, `07-model`
4. ROOFER: only planes 1 and 4 are tagged; the eave, hip and ridge
   colours have no key on the model.
5. FRAMER: "Wall sheathing 7 sheet, 6.75 worked out": "7 sheet" for 7
   sheets; the half circle before "5.00 piece" is clipped by the
   field's box. `04-sheet`, `08-sheet`

With a wall's line items open the right panel is busy and cramped.

### pricedw
1. ROOFER: plane tags carry a black square after the pitch ("224 SF
   6:12 ■"); nothing on the model says what it is, VISUAL.md G says
   Known has no mark, and pricew's tags have none. `a/01-model`
2. ELECTRICIAN: each "Receptacles of ..." open item is a four-line
   paragraph of the code's exceptions, the same twice. `a/01-sheet`
3. ESTIMATOR: "Living: 6 figures are not worked out" does not say
   which six; "Floor 1, edge: centerlines / by what its type is called,
   as laid" cannot be understood.
4. ESTIMATOR: after "Priced as" picks lap siding the price box says
   "Unknown ... 80 lines not priced" and the Recap is a wall of Unknown;
   nothing points to where a first price is typed.
5. HOMEOWNER: a wall to be demolished is only a pale ghost; no word or
   key says demolish. `b/01-model`

## Runner C: trimw dressw builtw movew saidw thingsw

All six PASS on the first run. The README's steps worked as written.
Not read: some sheet pictures were sampled, not all; of saidw's model
pictures f/01, t/01 and s/02 were not read.

**A check that is blind (trimw, "Trim off is the job with no trim line
priced: 0 patches differ").** `trimw/03-model.png` (Trim off) has bare
frames; `trimw/10-model.png` (the job said to have no trim line priced)
has full wide casing round the door and the window. The check counts
only differences over 24 of 255, and white casing on light siding is
mostly under that: 3,337 dots differ at over 16, 1,759 at over 24, and
none survive the 3 by 3 filter. The runner's inference, the job file
not opened: that job strips only "Exterior casing", so the casing lines
by the each remain and draw casing, while the Trim switch hides them.
Either the comparison job is wrong or the switch hides more than "not
priced".

### trimw
1. FINISH CARPENTER: casing in the job said to have no trim priced, and
   not in Trim off (above). `10-model.png`, `03-model.png`
2. HOMEOWNER/ROOFER: roof edges are drawn purple, brown and green with
   no key on screen. `02-model.png`
3. HOMEOWNER: the line at the foot says "The whole job, in view." over
   a close-up of one window. `06-model.png`
4. ESTIMATOR: "Weather barrier 1 roll, 0.8499 worked out" and "there is
   no job cost: no line with a cost type and no allowance comes to a
   figure" do not say what to do. `01-sheet.png`

### dressw
1. ROOFER: two loose marks on the roof, a blue flat bar and a green
   stub, no boot, flashing or label: read as debris.
   `priced/03-model.png`
2. ROOFER: where hips and ridge are not priced, seams run into bare
   joints with no cap, and nothing on the model says which six things
   are not priced. `one-each/01-model.png`
3. MASON: the stone wainscot has no cap or water table; at outside
   corners a thin end of the next wall's brick or stone shows past the
   corner.
4. ESTIMATOR: the picture the script labels "its Finish, in the panel"
   shows no Finish; only "Where it came from: Brick veneer".
5. HOMEOWNER: "84 VIF, $17,683.44 cost impact" and "Clear the VIF list"
   never say what VIF is.

### builtw
1. ESTIMATOR: "Where it came from: A frame and a plain leaf" is a
   shape's description; its chevron is clipped past the panel's edge.
2. FINISH CARPENTER: window and door casing are white on white with
   almost no edge or shadow. `07-model.png`, `08-model.png`
3. BUILDER: plan dimensions read 24' 0" / 16' 0" (center line) over
   walls drawn 24 ft 6 in by 16 ft 6 in outside; nothing says which
   face. `03-model.png`, `10-model.png`
4. ROOFER: the hip cap stops blunt short of the corner with an open
   dark end under it. `04-model.png`
5. FINISH CARPENTER: at the gable corner a small tab of the rake fascia
   hangs below the eave fascia; on the plan a stray tick sits under the
   door. `06-model.png`, `10-model.png`

### movew
1. BUILDER: right after the move a wide grey band shows inside all four
   walls (reads as walls about 1 ft thick); not in 01, nor in 08 after
   the drag. `04-model.png`
2. ESTIMATOR: the floor follows "384.00 SF now 448.00 SF" (24 by 16, 28
   by 16: center line); no screen says so. `04-model.png`
3. ESTIMATOR: "0 of 16 with work; 9 line items in no division" with the
   nine nowhere on the first screen.
4. FRAMER: the refusal is two lines of red prose ("Can't move it: wall
   2 would run into wall 4, a wall it does not meet, if moved 30 ft
   west: ..."). `07-model.png`
5. BUILDER: "Where it came from: Bare" is a type's name.

### saidw
1. FINISH CARPENTER: two cards contradict at once: "Click the wall's
   face ... then type the boxes, like B18 SB36 B24" and "This job has no
   cabinet boxes to set. Import the sample catalog first". Taking
   Cabinets from All levels also lands on the foundation's plan.
2. HOMEOWNER/BUILDER, small screens: three or four cards stack over the
   plan; at 1024 by 768 the house is nearly gone behind them.
3. ESTIMATOR: the long-name message reads as a broken sentence ("pick
   it under Trade, on the More in Activity log."); the sheet window's
   strip cuts the message at "on the..." with nothing to open it,
   against the script's own title.
4. PLUMBER/HVAC: clash marks float on the outside siding for things
   inside; "two pipes" / "fixture and pipe" do not say which, where, how
   much or what money.
5. ESTIMATOR: the new-item message says "pick it under Trade, on the
   right" and "It is under Items, on the left": neither is on screen. On
   the bench the shape reads "timber, worktop" where the tool says
   "Countertop".

Words: "Activity log", "3 blocks", "Click a block", "timber",
"worktop", "values known".

### thingsw
1. HOMEOWNER and the trades: no thing carries a name in the view; water
   heater, air handler, panel and sink are guessed by shape.
2. ELECTRICIAN: the receptacle's close-up has nothing to give scale;
   the panelboard stands on the floor like a small door.
3. FINISH CARPENTER: "Wall oven, 27 in" stands on the floor as a range
   would; the kitchen sink's faucet lies flat across the bowl.
4. HOMEOWNER: "The whole job, in view." stays up over views of part of
   the job or of one receptacle.
5. ESTIMATOR: the sheet says "Nothing drawn on this level." above a
   list of 13 placed things. `01-sheet.png`
