# Pictures read, 2026-12-25 (b): road, first, layoutsw, thingsw, navw, quiet

A judge of pictures that built none of it. Read only: no build, no demonstration run.
Every name in the pictures is made up. Severity: bad / middling / small.

## road (demos/roadw.sh), all 24 pictures

1. **Pictures 04, 06, 08, 10, 12: the message each step promises is not in the picture** (homeowner, estimator). The script's comments and roadw.md say the window "says how many lines took it" (r2), "2 line items added. 2 not priced ... $720.00 is out" (r6) and how many prices came in (r8). `said-r*.txt` has them; the pictures show "Saved." or an empty bar, because F2 runs before the shot. So nobody has seen these messages as drawn (how long, cut or not). bad (of the evidence).
2. **12-sheet, 12-model: the price list comes in and nothing on either window says so** (estimator). Expected: "Imported ... 16 prices read, 1 set". Weather barrier just leaves the list. The text in `said-r8.txt` is very long: "16 prices read, 1 set", "15 rows have no price", six "Not read:" notes including "how its cells are shown (dollar signs, decimals, color, bold)". That is a software person's report, not a yard's. middling.
3. **09-model: the brick the picture is meant to let you pick is not in it** (estimator, mason). Comment: "the wall's lines not priced, under the field". The list starts at Studs and is cut at "Insulate the wall", "more below". Brick veneer and Brick ties, the two lines just added, are below the fold. Expected: the new lines first. bad.
4. **09-model: the field does not say what the dollars are per** (estimator). "Unit cost of 'Studs, 2x6 at 16 in'"; "Dollars for what the line is priced in, like 31.50". No EA, LF or SF. A yard never quotes without the unit. Same on the sheet: "$20.00" beside "22.50 sheet" and "$24.00" with no "/SF". bad. ("U" badge over "Labor on or off": known.)
5. **10, 11, 12-model: the wall panel is scrolled so its own head is gone** (builder, homeowner). "wall 1", Move, Copy, Delete are off the top and the word "Cost" is sliced in half at the panel's top edge (section G line 15). bad.
6. **08 to 12-model: the wall just priced reads "Cost Unknown" and nothing shows the $4,320** (homeowner, builder). After brick at $24 the panel still says Unknown in big type; no "so far" figure for the wall. The Job price moved from $2,929.61 to $8,061.77 but the thing clicked gives no sign. middling.
7. **06-sheet, 10-sheet: a price once typed has no box** (estimator). "$20.00" and "$24.00" are bare text beside "Not priced" fields, so a wrong price looks as if it cannot be changed here. middling. A priced item also leaves the "Not priced" list, so the list offers no way back to it.
8. **08, 10, 12-model: the brick corner** (mason, architect, homeowner). A thin strip of brick sticks out past the white corner board on the siding side; a white corner board stands on a brick corner; the door and window in brick have no lintel, no rowlock sill, no threshold. middling.
9. **08 to 12-model: the tag "wall 1 180.00 SF" floats over the far wall**, well away from wall 1 and over the house (homeowner). small.
10. **03-model: a press that failed opens the Job panel** with "Open items" reading "Extension: Studs, 2x6 at 16 in of wall 1 is Unknown" / "its material, "Stud, 2x6", has no price" and "Wall 1: 5 figures are not worked out" (builder). A machine's sentence; "no price for studs" is what a builder says. middling.
11. **01-sheet, 05-sheet: Recap wording** (builder, homeowner). "there is no job cost: no line with a cost type and no allowance comes to a figure"; "Nothing is priced on 2 things that could be (1 door, 1 window)"; button "Priced as"; header "237 values known / 99 assumed / 167 unknown". "Cost type", "things that could be", "values" are not a builder's words. middling.
12. **02-sheet: labor lines offer a unit cost though their quantity is Unknown** ("Frame and sheathe the wall", "Hang the siding", "Production rate not entered") (estimator). Typing a price cannot give a total, and there is no field for the rate here. middling.
13. **02-sheet: lumber is not named enough to order** (framer, yard). Studs with no length, "Headers, two plies" with no size, sheathing with no thickness or sheet size, "Plates 18.00 piece" (known) with the 16 ft length only on the wall panel. middling.
14. **07-model: Getting started** (homeowner). Says "Export, Supplier report" and "Import, Price list" but no Export or Import is on the window (they are inside the job's name menu). "Import a drawing (optional: walls are drawn)" is ticked though none was imported. small.
15. **Every sheet picture: the job's name is cut**, "The road to a price (not a..." (all). small.
16. **All model pictures**: door a brown slab, no swing (known). No roof, open box (the house has none drawn; correct). Roofer, plumber, electrician: nothing here but "No line items" for Mechanical and Electrical on the sheet.

Shows what it says: 01-07 and 11 yes, apart from messages; 09 does not show the brick to pick; 08 and 12 do not show what the window said.

## first (demos/firstw.sh), all 12 pictures

1. **03, 04, 06: the house is built 6 in too big each way** (estimator, builder, architect). The plan's 41' 3" x 23' 11" are outside dimensions. The walls are drawn centred on the outside face (03-model, the heavy line straddles the drawn wall face), and labelled 41' 3" and 23' 11". 04-sheet then gives the slab 1,019.40 SF (that is 41' 9" x 24' 5"), where outside to outside is 986.56 SF, shown instead as "TO WALL CENTERS". The script clicks the outside corner and types the overall figures; nothing on the screen says which face of the wall the clicks are. Expected: walls inside the drawn outside face, or the tool saying "outside face / center". Patrick's ruling: a slab is measured to the outside of the wall. bad.
2. **05, 06: the roof has no overhang and sits inside the walls** (roofer, architect, homeowner). No eave, rake, fascia, soffit, gutter or drip edge; the wall tops stand up as a white rim round the shingles, like a low parapet. The roof tool took the wall corners as eaves and nothing asked for an overhang. bad.
3. **03, 04, 05-sheet: the Takeoff tab is buried in price complaints** (framer, estimator). "Open items 85 / 119 / 148", screen after screen of "Extension: Studs, 2x6 at 16 in of wall 1 is Unknown / its material, "Stud, 2x6", has no price", each with a red ring. A takeoff reader wants quantities; one line "Not priced: 80" says it. Far over section G line 12. bad.
4. **05, 06-sheet: six tabs** (Estimate, Budget, VIF list, Alternates, Takeoff, Roof), where section G line 16 allows five. The Takeoff page shows nothing about the roof just drawn (roofer). middling.
5. **06-model: the 3D house** (homeowner, architect). No slab or foundation showing, the house sits flat on the paper plan; window is one pane in a flat frame though the schedule says double hung and casement; an inside edge shows through the glass as a stray diagonal line; door a brown slab (known). middling.
6. **01-model, 01-sheet: where to start** (homeowner). "Next: Add a level" and the message "Next, at the top left, says where to start", but no "Add level" is in view on either window; the estimate window says only "No levels." with tabs "Alternates 0" and "Takeoff 0". Expected: the empty sheet or the Next chip offers the thing to press. bad.
7. **02-model: the sheet is crowded over** (estimator). The Next chip and job chip cover the sheet's top left; a two-line message ("usda-7213, page 4: 41' 3" between the two points; the drawing is 87' 6 13/16" wide"), a coordinate bar ("Plan E 55' 8" N 20' 1" H 0' 0"") and the dock cover the foundation plan. The message does not say "Scale set" or 1/8" = 1'-0". middling. (The sheet can be slid; still the first view of it.)
8. **03 to 05-model: length tags lie on the drawing's own words** (estimator). "41' 3"" over the bathtub and the entry, "House 954 SF" over the interior walls. small.
9. **02-sheet: Open items before anything is drawn** (builder, homeowner). "Ground, elevation: 0 ft, and 1 more for the same reason / entered on screen; not yet checked against a drawing"; "usda-7213, page 4, corner on the plan: E 0' 0", N 0' 0"" / "its lower-left corner put at the plan's corner; not yet lined up with anything"; "VIF list 2". A software log, not a list a builder works. middling.
10. **03 onward, sheet: feet as decimals** (framer). "23.92 LF", "41.25 LF" beside a plan and tags that say 23' 11". Columns "FACE, ONE SIDE", "NET, ONE SIDE". small.
11. **05-model: the roof message** (homeowner). "priced as "Asphalt shingle roof, whole roof", as every roof is": lower-case start, odd tail. small.
12. **04-model: openings do not match the sheet** (architect). Door and windows land where the plan shows casements (the script's choice of places); the program drew a door through them without remark. One room "House" over nine drawn rooms. small (of the demonstration).
13. Plumber, electrician: the plan carries fixtures and a whole electrical plan; nothing on these screens says they were not taken off except the Next chip. small.

Shows what it says: yes, each step is there (01 to 06). What it does not show is that the takeoff is right: the walls are offset by half a wall from the drawing.

## layoutsw (demos/layoutsw.sh), 01-09 and 11 sheet, 01 and 09 model

1. **01 to 09-sheet: a paragraph of electrical code under Open items** (homeowner, electrician, builder). "Receptacles of Living: 6 EA" is followed by five lines: "... for the rooms NEC 210.52(A) covers (kitchen, family room, dining room, living room, sunroom, parlor, library, den, bedroom, recreation room and the like): fireplaces, stationary appliances ... (210.52(D), (H), (I), (C)), not worked here", twice on the screen, on the Alternates tab. Also "wall 1 is cut to wall 5, whose line or thickness is assumed". Wordy and a machine's (call 297). The electrician cannot find a plain "6 receptacles, Living: check at cabinets". bad.
2. **03, 04, 06, 11-sheet: areas to three decimals** (estimator, everyone). "368.125 SF", "182.125 SF", "244.125 SF". No trade writes it. bad.
3. **09-sheet: the list is not grey** (estimator). The script says refused and "the list grey"; the four names look as they do in 07, with only the line "Unsaved changes. Save first (Ctrl+S)." above. 09-model says it another way, "Save first, then open the alternate." middling.
4. **03 to 11-sheet: row names in lower case and two words for one thing** (builder, architect). "all rooms", "job cost", "price", "walls, new (with temporary)"; "needs markup" here and "needs overhead and profit" on the model window. "not worked" in the difference column. middling.
5. **04-sheet: "This job and 2 alternates is the most."** and the columns told apart by file names, "(addition-12-ft-b)"; the difference heading runs four lines. (homeowner). small to middling.
6. **01 to 09-sheet: "Wall 5, cost code: unknown ... not coded"**, "Wall 5, type: wall 6 in" (builder). Database rows, not questions. middling.
7. **01, 09-model: new, existing and to-demolish walls** (architect, builder). Only the demolished wall is marked; the 8 ft difference between new and existing cannot be seen, all plain grey boxes with no floor, no openings. middling.
8. **01-model: "5 VIF, $5,777.00 cost impact"** equals the whole job cost (homeowner reads it as $5,777 more). small.

Shows what it says: yes, except 09's grey list.

## thingsw (demos/thingsw.sh), 01 to 06 model, 01 and 06 sheet

The things read as what they are: base cabinets with drawers and pulls, dishwasher, vanity with faucet, oven, water heater with its copper, air handler, panel, condenser, receptacle. 06-sheet is the same view as 01-sheet (the script did not move it).

1. **02 to 05-model: the kitchen sink is a loose tray lying on the ground** (plumber, homeowner), with its faucet, no cabinet, no counter. Placed at the floor with no warning. The panelboard likewise stands on the floor like a little door (electrician), and the wall oven like a range with no cooktop. These are the script's places, but nothing in the window says "sink below the counter height" or "not on a wall". middling.
2. **02, 03-model: the countertop carries a sink of its own** over SB36 (plumber, estimator): a basin and faucet that are on no list (2 fixtures: "Kitchen sink, double bowl, receptacle"), while the listed sink lies 24 ft away. If the basin is drawn from the sink base, the house shows a thing the takeoff does not count. middling.
3. **01-model: "Whole job" leaves the whole row a sixth of the window wide** (homeowner). Nothing in it can be told apart; most of the window is bare ground. middling.
4. **02 to 06-model: the message "The whole job, in view." stays up over close views** (homeowner). Stale. small.
5. **06-model: the receptacle** (electrician) is a thick white block with no cover plate, hot and neutral slots the same width, hanging in the air 1 ft up. Reads as a receptacle all the same. small.
6. **01-sheet: cabinets are "5 furnishings"** and the water heater is "equipment" (finish carpenter looks for cabinets, plumber for his heater); "receptacle" in lower case; "B36, DB18, SB36" with no word "cabinet" (homeowner). small to middling.
7. **01-sheet: "Nothing drawn on this level."** above a list of 13 things on it. small.

Shows what it says: yes, all six.

## navw (demos/navw.sh): a/01, 02, 11; a/02-sheet; b/01, 02; c/01; d/01, 02; e/10, 11; f/02, 04; g/01; h/01, 02; strip-dive, strip-dive-tilt-off, strip-flight

1. **h/02: the dive on bare ground ends in a blank grey window** (everyone, homeowner first). Half sky, half flat grey, a sliver of wall at the right; no house, no ground lines near, nothing to say where one is. It passes the check (the eye is over the ground) and reads as broken. h/01 likewise is bare wall filling the window. Both carry the stale message "The whole job, in view." bad.
2. **a/02-sheet: ten tabs on two lines** (Estimate, Budget, VIF list, Clashes, Alternates, Takeoff, Roof, Mechanical, Electrical, Plumbing), at the ordinary lettering. Section G line 16 says no more than 5 and one line. Every whole house has this window. bad.
3. **a/01 and the others: "Price $468,050.22" carries no mark** (builder, homeowner), nor does any Recap figure, beside "84 VIF, $17,683.44 cost impact", "140 assumed 255 unknown". If any priced quantity is assumed the figure is owed its amber mark. Not proven from pictures: for the lead to check on the job. bad if so.
4. **a/11, strip-dive, b/02, c/01: the receptacle's tag says "0.03 SF"** (electrician). A receptacle is 1 EA; its face area means nothing. c/01 puts that blue tag over the whole house from far out. bad.
5. **a/11, b/02: the end of the dive** (electrician, homeowner): a block nine tenths of the window high, hanging in grey with no wall or box, the purple wire run down the front of its face, the name label laid across its slots (section G line 14). One cannot tell which room or wall it is on. middling.
6. **f/02, f/04: a green stub and a blue duct end come up through the standing seam roof** (roofer, HVAC). No boot, no flashing, no cap. middling.
7. **g/01: the plan does not read as a plan** (architect, builder). Doors are brown bars with no swing; length tags stand in the middle of rooms and on equipment ("40' 0"" in the utility room and by the bath, "10' 0"", "12' 0""); room tags cover fixtures; ducts, pipes and wire cross everything; no cabinet or receptacle can be picked out. The message is three lines of instruction ("A plan is of one level: Page Up and Page Down go to the others, and All levels shows the roof from above. T again for 3D."). middling.
8. **e/10, e/11, f/02: the outside** reads well (panel door, divided lights, trim, lap siding, stone). Still: no water table or cap where the stone stops and siding starts (mason); door with no step or threshold; "Where it came from: A panel door" answers another question (homeowner). small.
9. **a/02: Layers list** is clear; trade dots and run colours are many but in the open list only (allowed). small.

Shows what it says: the flights, dive strip, north arrow and plan/3D show it. h's two pictures show the eye outside the wall and above the ground, and nothing a person could use.

## quiet (demos/quietw.sh): r/01 to 03, w/02, 03, w/01-sheet, s/04, x/04, m/04, a/01, n/01

1. **s/04-sheet: at the largest lettering and 1366 wide the sheet's head breaks** (homeowner, older estimator). "Sample w", "3,575 / values / known" on three lines, ten tabs on two lines. Section G lines 15 and 16. The script lists line 16 as still owed (`OWED = {16: "C"}`), so it passes with this on screen. bad.
2. **s/04-model: at the largest lettering Floor, Room, Roof, Walk, Whole job and the north arrow leave the window** (builder). Floor, Room, Roof go into "More tools"; where Walk and Whole job went cannot be seen. middling.
3. **r/02, w/02, a/01: "Where it came from" answers with the type** (homeowner, builder): "Double-hung", "Lap siding", "Bare". A person reads it as the source of the figure. "Bare" says nothing. middling.
4. **w/02 (and navw e/10): a 3-0 x 6-8 door is "20.01 SF" and the wall "329.99 SF"** (framer, finish carpenter, estimator). 6'-8" has been rounded to 6.67 before multiplying. 20 SF and 330 SF. bad.
5. **w/02, a/01: the blue tag lies over the work** (estimator). On a/01 "wall 2 144.00 SF" sits across the selected wall itself (section G line 14); on w/02 it sits on the upper windows, above the wall it names. middling.
6. **r/03, w/03: taking the Wall tool from the 3D house lands on the foundation plan** (homeowner), with "8 in, 4 ft, Priced as Not priced". The house vanishes; only "foundation" in the corner says why. middling.
7. **x/04, m/04, s/04: these pictures are taken with the job menu open** (the script leaves it so after "Larger text"), so none of them is the quiet first screen at that size. small (of the evidence). "Activity log" in that menu is a software person's phrase. small.
8. **n/01, a/01: a new job gives bare ground and "Next: Add a level"** with no control of that name in view (as first, 6). Counted there.
9. **r/01**: the first screen is quiet and the house reads well (all seats). No finding beyond the unmarked price (navw 3).

Shows what it says: the rest, picked and work states are shown; the larger-lettering pictures show a menu as well.

Added to first, finding 1: r/03 shows the Wall tool has "Set by: Centerline | Face" with Centerline chosen. The first-job script types outside dimensions with Centerline left as it was: the default is what a new user would get.

## The ten worst, worst first

| # | Demonstration, picture | Seat | What |
|---|---|---|---|
| 1 | first 03, 04-sheet | estimator | House and slab 6 in too big each way: outside dimensions traced as wall centerlines (Centerline is the default) |
| 2 | navw h/02 | homeowner | A dive on bare ground ends in a blank grey window |
| 3 | layoutsw 03, 06-sheet; quiet w/02 | estimator | "368.125 SF", "20.01 SF" door, "329.99 SF" wall |
| 4 | first 03 to 05-sheet | framer | Takeoff tab buried under 85 to 148 red "Extension: ... is Unknown" lines |
| 5 | navw a/02-sheet; quiet s/04-sheet | builder | Ten tabs on two lines; head broken at large lettering; the check exempts it |
| 6 | first 05, 06-model | roofer | Roof with no overhang, set inside the walls, white rim round it |
| 7 | road 09-model | mason | "Unit cost" list does not show the brick just added; field gives no per-unit (nor does the sheet) |
| 8 | layoutsw 01 to 09-sheet | electrician | Paragraph of NEC 210.52 text, twice, under Open items |
| 9 | first 01; quiet n/01 | homeowner | "Add a level" with nothing of that name in view |
| 10 | navw a/11, b/02, c/01 | electrician | Receptacle tagged "0.03 SF"; tag laid over its face and over the whole house |

To be checked by the lead, not proven from pictures: navw 3, "Price $468,050.22" with no amber mark beside 84 VIF and 140 assumed (bad if any priced quantity is assumed).

## One line per demonstration

- road: shows what it says, except 09 (brick not in the list) and the messages of r2, r6, r8, which are in no picture.
- first: shows what it says; the takeoff it shows is half a wall out all round.
- layoutsw: shows what it says, except 09's "the list grey".
- thingsw: shows what it says.
- navw: shows what it says; h's two pictures show nothing a person could use.
- quiet: shows what it says at rest and at work; the larger-lettering pictures have the job menu open.
