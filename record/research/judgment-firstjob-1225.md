# A first takeoff, cold, in the window (cloud judge, 2026-12-25)

As it arrived, whole, from the judge's session. The judge finds; what is decided is call 464.

```
COLD FIRST TAKEOFF, PART 1 OF 2 (README, then the empty job through walls, doors and windows). Steps 3 to 6 follow in part 2.

COMMIT: 72105b06 (both branches point at it; I built and drove a clean clone of claude/nifty-tesla-qmn44n made by the README's own line).
HOW DRIVEN: virtual display, demos/window.sh sourced, with my own shorter waits (still waiting on drawn frames; about 1 frame a second). No tracing script or its page read. No source read so far.

README
- Both apt lines, the clone and tools/fetch-plans.sh worked as written. Rust was already on the machine, so step 2's rustup line was NOT exercised; the pinned 1.97.1 did fetch itself.
- cargo build: clean, 19 min 9 s on 4 cores.
- cargo test --workspace: DID NOT FINISH in the 60 minutes I allowed; it was stopped by my limit, not by a failure. At the stop: 1,547 passed, 0 failed, inside tests/call410y4. The README puts this line between the build and the first run and does not say it takes over an hour. A stranger thinks it has hung.

HOW FAR
1. Plan in, scale set: done alone, two stumbles.
2. Outside walls, partitions, 10 doors, 10 windows: done alone, with the stuck places below.

STUCK PLACES, WORST FIRST
1. A door cannot be moved. The door's own panel has a Move button. It takes both clicks, then: "Can't move it: a door is not moved this way; a wall, a run, a fixture, equipment, a fitting, a room or a room line is". It does not say which way a door IS moved. I deleted it and placed another. Needed: the move, or no Move button and a message that says delete and place again.
2. "Face" does not work on this scanned plan. The estimator picks Face because plan dimensions run to the outside of the wall. First click: "Wall: the plan's walls are still being found. Click again in a moment." Then, twice, clicking on the drawn outside wall: "Face is off: no wall of the plan lies under this point. Click again to lay the wall by its centerline." So every outside dimension has to be reduced by a wall thickness by hand (41'-3" typed as 40' 9 1/2"). I first typed 41-3 as printed: it was taken, one thickness too long, with no remark.
3. A small move fails with a nonsense message. Moving a partition 5 in. by two clicks: "Can't move it: wall 12 is moved by nothing". Typing "5 in" after the first click worked and the joining wall followed, but the Move prompt never says a distance can be typed; I only tried it because Wall allows it.
4. "click Set scale": the message after import names a button that is not on the screen. It is inside Layers, lower right, shut. About a second later the message is replaced by a three-line one about the scan. Getting started has the right path; that is what got me there.
5. The same scan message says "2 things not read from it: select the drawing to see what". Clicking the drawing on the plan does nothing and says nothing.
6. The page list is "Page 1 / 2 / 3 / 4" with no picture or sheet title, and Enter takes page 1. On this file that is an index card: a blank white window. The floor plan is page 4.

DONE DIFFERENTLY FROM WHAT I ASKED, WITHOUT SAYING SO
- The bedroom partition was started on the plan's partition line at the east wall; it was placed 5 in. south, at that wall's midpoint. The stub joining it came out 5' 0" instead of 4' 7". Nothing said.
- Changing "Priced as" from Exterior wall 2x6 to Interior partition 2x4 left the thickness at 5 1/2 in. I caught it by looking.
- An Entry door went into a closet partition with no remark.
- Setting the scale threw away my zoom and went back to the whole sheet.

LENGTHS TYPED
- Taken: 8-0, 41-3, 40' 9 1/2", 23-5 1/2, 3-6, 5 1/2 in, 4 1/2".
- Refused: 5-1/2 as a wall thickness, and 3068 as a door size: "...has no unit: is it 5-1/2 ft or 5-1/2 in? Type the unit with it. A number with no unit is never read as feet (a laser has to be set to send its unit with the reading)". Right to refuse, far too long, and no reader here has a laser in hand.
- A greyed "like 6 in" / "like 3 ft" is an example, not an offer: Enter is refused, in clear words, and the cursor goes to the field still owed. That part worked.

FIGURES, BY HAND AGAINST THE PROGRAM
- Overall 41'-3" x 23'-11" outside. Walls laid at 40' 9 1/2" and 23' 5 1/2" on centerline: agree.
- Outside walls: hand 130.33 LF to the outside face, 1,042.7 SF gross at 8'-0". Program 128.50 LF, 1,028.00 SF. The takeoff is on the centerline, 1.83 LF and 14.7 SF (1.4%) under the outside face, and the sheet does not say which it is. I will check what the siding and sheathing lines use.
- Partitions 112.92 LF before I corrected the one above; each length agrees with the plan to about an inch.

THE PLAN AGAINST THE LISTS
- The plan is a 2x4 outside wall; the list has 2x6 only. Doors are "Entry door" or "Interior door": no bifold, folding partition or pair (the plan has five of those). Windows are just "Window": no double hung or casement.

WORDS
- "Let go." when a wall run is ended; "by its type"; "moved by nothing"; "0 in shorter"; "Layers: 1 off", when I had turned nothing off; "Work: new"; "Where it came from: A partition". "Next" went to "Add doors and windows, 3 of 10" after ONE wall.
- Over one short line: every "Added wall..." message (three lines), the scan message, the no-unit message, the Move refusal.

FEEL SO FAR
Quiet, with room. I knew what to do first without reading ("Next: Add a level"). With the wall tool in hand, up to four stacked strips cover the lower left of the plan.
```

```
COLD FIRST TAKEOFF, PART 2 OF 2
Commit 72105b06, clean clone built by the README. Same job as part 1: the USDA 7213 two-bedroom farmhouse, a scan, from an empty job. Prices are invented. Picture names are mine; the pictures are only in this session's scratch folder. Nothing in the repository was changed.

1. HOW FAR

1 Bring the plan in, set the scale: done alone (part 1).
2 Walls, doors, windows: done alone (part 1). A door cannot be moved; I deleted it and placed it again.
3 Floor, rooms, roof: done alone, with stumbles.
4 Price: MATERIAL ONLY. I got a price by a road nothing on screen points to (2c). 129 labor lines and 2 subcontract lines are still unpriced. I changed a wall's type and deleted a door, and watched the price.
5 Verify in field: the list was found at once. The measurement took four tries.
6 Write out: done alone. Excel, CSV, field list, supplier report and subcontractor report.
Not drawn: carport and its roof, storage, patio, stoop. Not tried: ducts, pipes, wiring, cabinets, clashes, IFC, PM report, Alternates, Walk, reopening the saved job.
No crash, no hang.

2. STUCK PLACES, WORST FIRST

a) MEASURE ON A WALL (pictures 113 to 118).
- I clicked wall 1 in the VIF list; the view flew to it and selected it. I clicked the big Measure button. It turned blue and nothing else happened: no field, no message.
- Line items was open from the wall before. The field had opened far below it, out of sight.
- I typed 40' 10" and Enter. It said: "Can't use that reading: wall 1's type is not one length, so one measurement does not give it; move it to where it is, then say "same"". Measure had asked for the wall's TYPE first.
- Folding Line items showed what was going on. I tried Wall line, 41' 3": "Can't use that reading: wall 1's wall line is not one length, ..." and the rest as before.
- Only Height takes a reading. The Length printed at the top of the panel (40.79 LF) cannot be taped in by anything I found.
- A stranger needed: Measure to open a field he can see, asking for a length or a height.
- Could a person without my tools do it? Only by folding the list by luck.

b) LABOR CANNOT BE PRICED IN ANY PRACTICAL WAY (092 to 095, 123, 124).
- Each labor line wants a production rate and a dollar rate, on each wall, door, window and room.
- 30 SF/hr and then $55 on wall 4 set wall 4 only. A material price typed on one wall had gone to all four. 129 lines are left, about 258 entries.
- I made a crew rate list and brought it in as a price list: "6 prices read, 0 set on the job", "Not used, row 2: Frame and sheathe the wall: the new material price: a material is not bought by the hour". Honest, but it names no other way.
- None of the reports I wrote lists labor to fill in (the PM report was not opened).
- A stranger needed: one place for crew rates by kind of work, applied to the whole job.

c) GETTING ANY PRICE AT ALL (076 to 091).
- Floor, rooms and roof done: 540 lines, all Unknown.
- The Price pill and "540 lines not priced" do nothing when clicked.
- Getting started will not open "Price it" until "Run the ducts, pipes and wiring" is done.
- The By item table reads like a real estimate, but its "Not priced" cells are dead. Typing 6.25 gave "A reading came in with no value picked to take it, and was not used. Click the value first (in the panel on the right), then shoot or type."
- The cells that take a price are far below, wall by wall. I saw no way to search 540 lines.
- My own 10-item yard list: "10 prices read, 20 set on the job", and not one line was priced. The truth was behind More: "10 of this list's items price nothing on the job yet (no cost line is named as one, and nothing is made of one)". No matching was offered.
- What worked: export the Supplier report, type prices in its blank Unit price column, bring it back as a price list. One import: 46 prices read, 112 set, $32,982.20. I guessed that.
- A stranger needed: one line saying "send this to the yard, bring it back priced".

d) CHANGING A WALL'S TYPE (098 to 106).
- "Where it came from" shows Type with a Check button. I typed "brick veneer" there and got the "is not one length" message again.
- The control is under "Line items: 20", called Assembly. Third try.
- The list itself is clear: "Click one to change to it. Lines the two share keep their prices; the rest of the old one's come off."

e) UNIT COST ON A WALL'S PANEL (107).
- With brick just put on, I clicked Unit cost. It asked for "Unit cost of "Studs, 2x6 at 16 in"", the first line, with no way there to pick the brick. The label does name the stud; a man in a hurry puts his brick price on it.

f) ROOMS (059 to 066).
- Enter on an empty name is refused and the picked spot is forgotten. Typing "Living room" then gave the same "A reading came in..." message.
- The open kitchen took 503.29 SF with the living room: "If that is more than the room, a wall round it does not close: draw it to meet...". The cure is the Room line button beside it, which the message does not name. Room line worked well.
- A click inside a room selects the slab. Labels for some rooms vanish when crowded, and then the room can only be picked from Takeoff.

g) ROOF (070 to 074).
- The fields are Pitch and Eave height. I found no overhang, no gable or hip choice, no truss.
- Eave height is not offered from the 8'-0" walls.
- A typed length for the outline is refused: "Roof is in hand: click where it goes. A number typed now is not another tool...". I judged the 2'-6" overhang by eye.
- The plan has trusses; it priced 2x8 rafters.

3. SILENT, OR SAID WHERE IT IS NOT SEEN

- BRICK MADE THE HOUSE CHEAPER. Lap siding to brick veneer on wall 4: $39,182.85 fell to $38,701.37. The message names the $405.29 that came off, but of the brick says only "2 line items added", not that both have no price. The only sign was 133 lines not priced becoming 134. With my brick prices in: $41,632.64.
- The pill shows a bold $39,182.85 with a small "133 lines not priced". That is a house with no labor in it. The Recap does say it plainly: "it is the price of the lines in the job cost, not of the job".
- Mechanical and Electrical read "None", and the count of lines not priced does not include them. Nothing by the price says the house has no plumbing, heat or wiring.
- The price carries 32.23 sheets and 12.79 CY, not whole ones. The Excel recap says so: "Bought whole", $270.54, "not in the price". I did not see that on screen.
- Window unit is one row, 10 EA, one price, no sizes, in the supplier report. The 10'-0" x 5'-0" and the 2'-4" x 3'-4" get the same dollar. Interior door the same, 8 EA.
- Every room, the bath included, is priced as hardwood floor. The message says so once.
- Deleting door 5: "$295.00 is out of the job cost". The job cost fell $297.06. The rest I take to be the wall's own lines changing; it is not said.
- Measuring wall 1 to 8' 1" leaves its neighbors at 8' 0", and the message does not say what the price did.
- Bringing in a list that set nothing lights Save again, and the next Undo took back my wall height, not the import. It did say so.
- Steps tick themselves: one room ticks "name rooms". The count went 5 to 4, and later 6 to 7, on editing and saving.

4. FILES WRITTEN OUT

- Excel: Estimate, Recap, Divisions. Totals match the screen: $35,060.32 job cost, $41,651.66 price. I changed the studs to 100 and overhead to 15 and recalculated in LibreOffice: $43,839.89, my hand figure. The formulas are live.
- Excel Recap, rows 32 to 163: the left-out lines are called "wall-0117", "door-0139", "room-0175". The Estimate sheet calls them wall 1 and so on, and nothing ties the two.
- CSV: 539 lines, sums to $35,060.32.
- Field list: box, dollars, where, what, what to do, blank for what was found. It does NOT give the size as drawn, so the man with the tape has nothing to compare. "Main floor, wall 3" is on no drawing I could find to print for him.
- Supplier report: on about ten rows the Note runs to some 2,500 characters of walls with their inside numbers. It asks for quotes on rows of 0 LF (2x4 sill, valley flashing, headwall flashing).
- Subcontractor report: brick, excavation, concrete. "wall-0120" shows in Ref. No roofer, drywall or painter, because those are held as labor.

5. FIGURES, BY HAND AGAINST THE PROGRAM

Slab, outside of walls, 41.25 x 23.917: 986.56 SF / 986.56.
Concrete 4 in, 5% waste: 12.79 CY / 12.79. Gravel: 12.18 CY / 12.18.
Exterior wall: 130.33 LF and 1,042.7 SF outside / 128.50 LF and 1,028.00 SF. The program is on the centerline.
Exterior openings: 205.89 SF / 205.89. Interior: 177.22 / 177.22.
Siding: 836.8 SF net on the outside face / 822.11. Short 14.7 SF (1.8%), and no waste carried.
Wall sheathing: 32.6 sheets outside / 32.12. No openings out, no waste.
Drywall with 10%: 110.03 sheets / 110.03.
Roof from my clicks, 46.33 x 29.00 at 3 1/2:12: 1,399.65 SF / 1,399.65, 14.00 SQ. From the plan's own sizes: 1,393 SF.
Rooms: living and master agree with the plan; all rooms 883.33 SF.
Studs at $6.25: 188, $1,175.00 / $1,175.00.
Overhead 10%, profit 8% on $32,982.20: $39,182.85 / $39,182.85.
Brick at $14.50 and ties at $1.10: price $41,632.64 / $41,632.64.
Wall 1 at 8' 1": 216.40 SF / 216.40. Price $41,651.66 / $41,651.66.
Labor, wall 4, 30 SF/hr at $55: $344.06 / $344.06.
The one real difference is the centerline: the slab goes to the outside of the wall, the siding and sheathing do not.

6. WORDS

Not an estimator's: "A reading came in with no value picked to take it"; "is not one length"; "move it to where it is, then say "same""; "wall line" given as "E 20' 11", N 51' 8 1/2" to E 20' 11", N 28' 3""; "is moved by nothing"; "Let go."; "the detail is not whole: 20 of its 20 lines cannot be extended"; "Labor 6.26 hr more on 1 line with no price"; "as written: leaves out"; "roof (roof)", "wall 1 (wall)"; "its edge 1, its edge 2".
One thing, several names: VIF list on screen, "job field list" as a file, "cost impact" on screen and "Riding on it" in the file. Assembly in one place, "Priced as" in another, Type in a third.
Figures: 25.6666 LF, 0.3356 roll, 5.00 piece. "10.1979 sheet" is cut off at its left edge in the Quantity column. The brick read 158.17 SF before it was priced and 158.1667 SF after.
Longer than one short line: the scan message, "priced as", the refused thickness, the open-room message, the assembly change, the measured height (it prints the plan's file path twice), and most of the import message.
"Price: needs both" is followed by a line that names overhead only.

7. LOOK AND FEEL

The first window is quiet and "Next:" told me what to do first. It stops helping at step 6, where it sends me to ducts and pipes when I want a price. The plan view reads as a drawing. The 3D house wore the brick on the one wall I changed; it opened low and to the right with half the window empty. The estimate window is the busy one: the summary at the top is clear, and below it is a very long scroll of small rows. Going from 3D to Plan loses the zoom each time.

8. CAN A VETERAN ESTIMATOR DO A FIRST TAKEOFF HERE WITHOUT A MANUAL TODAY?

The takeoff, yes, in an afternoon and with some swearing: plan, scale, walls, openings, slab, rooms and roof can all be reached from what is on screen, and the quantities hold up by hand except that siding and sheathing are figured on the centerline. The estimate, no. Most would stop at 540 unpriced lines, because the way to price material is not shown, and the way to price labor is some 258 separate entries. One who did get a number would have a material price in bold type that he could mistake for the price of the house. The field step would lose him at the Measure button.

9. DONE AND NOT DONE

- README: the rustup line was not exercised (already on the machine). The build took 19 minutes on 4 cores and passed.
- cargo test --workspace did not finish in my 60-minute limit: 1,547 passed, 0 failed, stopped inside call410y4. I am running call410y4 and the buildos-world test files after it now, with the window closed. The documentation tests are not being run. One line follows with that result.
- A stray room in my first pass I put down to my own driver pressing too soon; I do not report it as a fault.
- I drove the window with a scripted pointer on a slow software display, so I make no claim about smoothness. I read control names from the program's map to click them; where a person could not have seen the control, I have said so.
- I did not read the source, a plan-tracing demonstration or its page.
```
