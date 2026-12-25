# Every word on every screen (cloud judge, 2026-12-25)

As it arrived, whole, from the judge's session. The judge finds; what is decided is call 465.

```
JUDGE OF THE WORDS: REPORT
Commit 72105b06 (72105b0), branch claude/hopeful-cannon-kng8eo; the README's branch, claude/nifty-tesla-qmn44n, is at the same commit. Read 2026-12-25 UTC. Nothing in the repository was changed; git status is clean.
Marks: [seen] = read in a picture or in the map of the running window. [cli] = printed by a verb I ran. [file] = read in a file I wrote out. [source] = grepped only, not reached on a screen.
Surveys cited: EST = survey-words-estimating-1208.md; TRD = survey-words-trades-1208.md; CNF = survey-words-confirm-1208.md; CLA = survey-words-clash-1211.md; VOC = docs/VOCABULARY.md. "Mine" = no survey word found; the choice is my own.

==== 1. THE README, ONE PASS ====
- System packages, the checks' packages, rustup, the clone line and cargo build all finished with exit 0. The build took 13 min 8 s with one future-incompatibility note. cargo test --workspace: exit 0, 170 suites, 1,908 passed, 0 failed.
- One stumble, of words: line 46 says "the model window and the sheet window", line 68 says "the model window and the estimate window". Same window.
- Limits of this check. rustc and cargo were already on the machine, so step 2 was not proved on a bare one. The build and tests ran in the session's own copy at the same commit, not in the fresh clone. I started the window as the built program on a virtual display, not with the README's two "cargo run -p buildos-app" lines as typed.

==== 2. COVERED, AND NOT ====
WINDOW, covered [seen]. Empty job: level, wall, door, window, fixture, pipe, duct, room and roof cards; wrong typing; undo, redo, delete, save, save as. Sample house (sixteen --assembled): job menu, Import, Export, Activity log, Shortcuts, Getting started, Levels, Layers, View, Sun, every tool card; every estimate tab; one plan and two plans; panels of a wall, door, roof plane, pipe, cable and receptacle; a drawing added and Set scale opened; five kinds of wrong file refused; the exports in the Export menu. Sample house with the sample catalog: catalog, cabinets card, item panel, bench, one vanity placed.
WINDOW, not reached (I looked at the source for these): a room's panel (my click took a cable, then a pipe); a window's panel; a level's own panel; Line item, Allowance and Assembly entry fields; a drawing scaled and traced; a 3D scan; a good spec sheet; a good IFC model, price list or prior estimate imported; an alternate saved and compared; the recovered-work notice; Repeat and Rotate on a placed item; text sizes 2 to 4. In the empty job one lavatory was placed over another, and I did not see a message at that moment; the Clashes tab did appear.
Some steps in my own scripts missed their control. None of those is counted as a fault of the program.
COMMAND LINE: all 76 verbs in the usage text were run, or refused, at least once. Verbs that need a real plan, scan or marked-up PDF were mostly read by their refusals and by the source.
FILES: estimate xlsx and csv, supplier, subcontractor (whole and Division 16), PM, field sheet, verify list, assemblies, items, prices, shapes, connections, cabinet codes, the all-tables workbook, IFC and BCF. The plan-set PDF was written and its reply read; the words on its page were not read. DXF and the glTF model were not read for words.
One run note: I set the kit's own BUILDOS_LOCK to a file in my scratch folder so that /tmp/buildos-window.lock was never touched by my window runs. A background queue hit its two-hour limit once; what it cut off was run again.

==== 3. COUNT ====
Figures are folded to # (so "24 ft" and "16 ft" are one phrase), and thing numbers are folded on the command line.
  Model window, lettering                791 phrases
  Estimate window, lettering             834
  Window messages                        118
  Window, all together, no repeats     1,505
  Command line, replies and refusals   4,746 lines (many are data rows: a name and its figures; three late verbs not counted)
  Files written out, text cells        1,274
  All three places, no repeats         7,004 phrases, made of 1,539 different words
  Window crate's source, for comparison 1,335 literal phrases, screens reached or not
These include names in the sample job (walls, runs, materials). Wrapped lines on screen count more than once. Read them as sizes, not exact totals.

==== 4. SOFTWARE TERMS AND MACHINE'S WORDS (worst first) ====
A. On screen
1. Bench, a cabinet's Shape block. "Up from   height - min(40 mm, 0.06 * height)", "Across from   -width / 2" [seen]. A programmer's formula, in millimeters, on a US cabinet. Expect: "Top 1 1/2 in thick", "Full width".
2. Import, IFC model, wrong file. "Can't import the IFC model: it is not an IFC file this can read (not a STEP file: it has no HEADER section)" [seen]. Expect: "Can't import: not an IFC model."
3. Import, any table, wrong file. "within its first rows it has no row of headings with a column for…", "its headings have to be, in order: Assembly, Goes on, … Code: how sure, Code: where from…" [seen]. Expect: "Can't import: no Material and Price columns."
4. Export, IFC. "332 connections… 147 joints… Not in it: 830 x cost line… the name of its type stays among its values" [seen]. Expect: "Exported IFC. Prices not in the model."
5. Estimate, foot of the tabs, Open items. "10 % for cuts: a tile maker's guidance read from a search extract, not opened" [seen]. This tells the client how the figure was looked up, and that nobody read the source. Expect: "Allowance, not verified."
6. Empty job, Open items. "Wall 1: 2 figures are not worked out / its ring of walls is not closed: wall 1 ends free" [seen]. Expect: "Wall 1: walls don't close."
7. A wrong length. "'2x' is in 'x', which is not a unit this program knows" [seen]. "This program", in the third person, is also in the wrong-file refusals. Expect: "Not a length. Try 25' 6 1/2"."
8. Estimate (Excel) exported. "885 of its figures are formulas"; Estimate (CSV): "the estimate's lines as values, 830 lines under their headings" [seen]. Expect: "Exported estimate."
9. Wall panel, Where it came from. "the opening area of each of the 3 openings in this wall, added up", "never less than nothing, added up", "elevation of its top level − elevation of its level" [seen]. Expect: "3 openings", "Floor to floor".
10. Wall panel, Line items. "quantity × (1 + waste ÷ 100), rounded up to a whole number", "with waste ÷ factor", "order × unit cost" [seen]. Showing the working is right. The names are not a builder's. Expect: "51 + 10% = 57 EA", "498 SF ÷ 32 = 16 sheets".
11. Item panel. "Drawn as: What its name says", "Form: box", "There when: always", "Block 3", "At its sizes: worktop: across -18 in to 18 in; back 0 in to 21 in; up 32.925 in to 34.5 in." [seen]. Expect: Shape (VOC), "By name", "Countertop, 36 x 21 x 1 1/2 in".
12. Clashes tab, heading "LOCATION (E, N, UP)" over "18' 6", 22' 0", 8' 4 13/16"" [seen]. A coordinate. Expect: "First floor, bath wall".
13. The strip over the tools. "E 10' 0"  N 0' 0"  H 0' 0"" [seen]. Survey-style coordinates; a homeowner will ask what E is. Expect it off until a tool is picked up, or shown as a distance from the last point.
14. Receptacle panel. "Power (power, in)", "Connection 1   E 0' 0", S 0' 0 5/8", H 0' 2 3/8"", "where the plan shows the run arriving" [seen]. Expect: "Power connection", 18 in AFF.
15. Drawing added. "its page is read (8 drawn lines to snap to); 2 things not read from it" [seen]. Expect: "Drawing added. Set its scale."
16. Import list. "< Up to the folder above", "Or type its name", "broken.pdf, 1" [seen]. The ", 1" is the page. Expect: "Back", "File name", a Page field.
17. "Opened. Figures in the file did not match its geometry for {…}" [source, main.rs:214]. Expect: "Takeoff updated for {…}."
18. "no element {path}", "{path} is not in the job" [source, tools.rs:1225, bench.rs:87, 173]. Expect: "Not in this job."
19. "{n} points, measured in {…}", "Left off the sheet: {n} stray points" on a 3D scan [source, bring.rs:445, 485]. Expect: "Scan imported. Scale assumed."
B. In files a client, architect or supplier opens
20. IFC model. The retired program name is in the file 241 times: 238 "Plumbline_Values" sets, one "Plumbline_Roof", and the author line "plumbline" [file]. Any model browser shows it with the properties of a wall, pipe or duct. Expect: "BuildOS".
21. Same file, value names. "height above its level, second end", "a point inside it", "line on the plan", "center, along the wall" [file]. Expect: "End elevation", "Location", "Wall line".
22. Field sheet, last column "Reference": "equipment-0096 what it is"; bid request, column "Ref": "equipment-0255 "Electrical equipment, set and connected"" [file]. Expect: a short number, Item 1, 2, 3. If the return trip needs the long one, hide the column.
23. Assemblies table, headings "Code scheme", "Code: how sure", "Code: where from", "Made of the element's material", "Off", "Figure 1"; values "plan_area", "$?/EA" [file]. Expect: Status, Source, "Uses wall material", "Not used", "Floor area", "Not priced".
24. BCF issues. "above the datum", "a measurement turns it into a finding or clears it" [file]. Expect: "above first floor", "Verify in field."
25. Workbook Estimate tab, under the title: "Each amount is a formula: change a quantity or a price here and the amounts, the recap and the price follow." [file]. Expect: "Change a quantity or price; totals update."
C. Command line
26. buildos show, first line: "plumbline/sample-whole-house-not-a-real-job", then "job-0001  job-0001  [job]" [cli]. The retired name again.
27. Many verbs with a missing word (check, lines, trim, lineup, structure) print the whole usage text; others, like layer, print their own line. The whole text is 138 lines, 5,512 words, one line 3,070 characters long [cli]. Expect that verb's own line.
28. "[duct-0100]", "on plane-0073 and plane-0074", "wall-9999 is not in the job", "a thing is given by its path" [cli]. Expect names: "first-floor trunk, west".
29. "cannot read none.json: No such file or directory"; "a PLY file begins with the word ply" [cli]. Expect: "File not found", "Not a scan file".
30. "base.json: reads, its figures agree with what is drawn, and saving it back writes the same file" [cli]. Expect: "Job checks out."
31. "the house of c.json as 236 parts in one glTF file, in metres, up as the format has it" [cli]. Expect: "Exported 3D model, 236 parts."
32. "net_area", "gable_area", "stretch_out", "foo_area" with underscores in replies [cli]. Expect: net area, gable area, girth or stretch-out.
33. ""Sure" is not a status; use Known, Assumed or Unknown" and "--status is required: say whether what is drawn is Known or Assumed" [cli]. Expect: "Known, Assumed or Unknown?"

==== 5. ONE THING, TWO WORDS (worst first) ====
1. CATALOG / TOOL CHEST. Panel title "Tool chest", and the messages after an import or export; menus "Catalog", "Sample catalog" [seen]. The same panel says "Tool chest" at the top and "Import the Sample catalog" beneath it. The way in is a third word, "All items". Keep Catalog (VOC; EST lists Tool chest under "Words none of them use").
2. EXPORT / WROTE. Menu "Export"; every message says "Wrote “house”, beside the job" [seen]. Keep Exported (EST).
3. IMPORT / BRING IN. Title "Import: scan"; hint "click the file in the list to bring it in" [seen]; also "bring it back in with Catalog". Keep Import (EST).
4. PLACED / SET DOWN / STANDS. "Every one of this item already placed"; "Set one down on Foundation"; "what is set down from it"; "click where one stands" [seen]. Keep Placed (CNF).
5. VIF LIST / FIELD LIST / FIELD SHEET / VERIFY IN FIELD / TO VERIFY. Menu and tab "VIF list" [seen]; the exported file is named "house field list" and its tab is "Field list"; the PM workbook tab is "Verify in field"; the other sheet is "Field sheet" [file]. Keep VIF list on all of them, and spell VIF out once for the homeowner.
6. HARD CLASHES / IN THE SAME SPACE / IN EACH OTHER BY. Tab "Hard clashes", "Overlap"; the VIF list of the same window "In the same space, by 3 1/2 in" [seen]; command line and BCF "in each other by 3.50 in" [cli, file]. Keep Hard and Overlap (CLA).
7. WITHIN TOLERANCE / SET AGAINST; PENETRATIONS / THROUGH A WALL OR A FLOOR; EMBEDDED / LAID IN. First of each on the Clashes tab, "Set against the other" in the same window [seen]; the second of each on the command line [cli]. Keep the first (CLA).
8. TOTAL / COMES TO / ALL IN / DETAIL, ALL IN / COST / EXTENSION / AMOUNT. Budget tab heads one table TOTAL and another COMES TO; a wall's panel has "Cost", "All in", "Detail comes to", "Detail, all in"; the line says "Extension"; the workbook says "Amount" [seen, file]. Keep Total for a sum, Amount or Extension for a line, and "Cost per SF" for "All in".
9. LINE ITEM / COST LINE / LINE. Button "Add line item"; beneath it "its 21 cost lines' extensions, added up" [seen]; export "830 x cost line" [seen]; tab "Lines" in the PM workbook [file]. Keep Line item (VOC).
10. ZOOM TO FIT / WHOLE JOB. Shortcuts list F as "Zoom to fit"; the button beside it reads "Whole job" [seen]. Keep Zoom to fit (CNF).
11. MECHANICAL / HVAC. The Layers panel has a chip "HVAC" and, ten rows lower, a switch "Mechanical"; the estimate tab is "Mechanical" [seen]. Keep HVAC for the trade and "15 Mechanical" for the division.
12. ELBOW / BEND. "1/2 in elbow" with "Bend" beside it in the SIZE column [seen]. Keep Elbow (mine; plumbers and tinners both say it).
13. GYPSUM BOARD / BOARD / CEILING BOARD / SHEETROCK. "Gypsum board, inside face", "Hang and finish the board", "Board screws", "Ceiling board" [seen]. Keep Drywall (TRD: The EDGE and STACK say drywall) or Gypsum board, one of them, never "board" alone.
14. ASSEMBLY / PRICED AS / PRICE IT / CONDITION. Tool card label "Priced as"; panel button "Assembly"; item panel "Price it" and "Priced as" [seen]; command line and IFC "condition" [cli, file]. Keep Assembly (VOC).
15. MODEL AND ESTIMATE WINDOWS / SHEET. Window title "BuildOS: sheet" [source, main.rs:316]; hint "On the sheet's Estimate tab" [source]; "switched on the estimate sheet"; Getting started "in the Estimate window" [seen]. Keep Estimate window.
16. WALK / ON FOOT. Button "Walk"; the strip and message "On foot"; then "Back outside" [seen]. Keep Walk.
17. SHAPE / DRAWN AS / FORM on one item panel [seen]. Keep Shape.
18. SAMPLE / STARTER / MADE-UP. "Sample catalog", "a starter shape", "made-up price book" [seen]; command line "starter" [cli]. Keep Sample.
19. CANCEL / LET GO / PUT AWAY. "Cancelled.", "Let go. Click a new start, or Esc again to put the tool away.", "Tool put away." [seen]. Keep Cancel (VOC; EST has Put away as unseen).
20. SOURCE / WHERE IT CAME FROM / WHERE FROM. Panel row [seen]; table headings [file]. Keep Source (VOC).
21. STATUS / HOW SURE. Heading in every workbook and table: "How sure" [file]. The window says Known, Assumed, Unknown with no heading. Expect Status.
22. PRIOR ESTIMATE / ESTIMATE. Import, "Estimate" and Export, "Estimate (Excel)" sit in like menus and mean different estimates [seen]. Import: Prior estimate.
23. NOT ENTERED / UNKNOWN / NOT CODED / NO FIGURE / NOT WORKED OUT / NOT SAID / NONE for an empty value [seen, file, cli]. See section 9.
24. ROOM LINE / ROOM DIVIDER; LINE UP / ALIGN; TURN A QUARTER / ROTATE. First of each on the button; Shortcuts says Rotate [seen]. Keep the second (CNF).
25. SUBCONTRACT / GENERAL. Estimate column "SUB, GENERAL" [seen]; printed column "GENERAL", with site clearing by a sub under it [cli]. Keep Sub, general in both.
26. ALTERNATES / LAYOUTS. Tab "Alternates" [seen]; verb options "sets two or three layouts side by side" [cli]. Keep Alternates (CNF).
27. DOMESTIC COLD WATER / COLD WATER as heading and subheading of one table [seen]. Keep Cold water.
28. WATER CLOSET / TOILET. "Water closet" on the plan; "Toilet and bath accessories" in the estimate [seen]. Water closet is right for the plumber; toilet is what the homeowner reads.
29. SIZES / DIMENSIONS. Layers switch "Sizes" [seen]. Keep Dimensions (VOC).

==== 6. THE 40 WORST, IN FULL, EACH WITH A SHORTER LINE ====
1. [seen] Export, IFC. "Wrote “house”, beside the job: the building as a BIM model (IFC4, lengths in feet). In it: 16 cables, 2 conduits, 332 connections, 9 doors, 23 ducts, 41 fittings, 22 fixtures, 2 floors, 4 footings, 147 joints, 3 levels, 5 pieces of equipment, 63 pipes, 4 roof planes, 1 roof, 10 rooms, 9 systems, 20 walls, 17 windows. Not in it: 830 x cost line (the estimate is not part of a building model: it is written out as a workbook (Estimate (Excel), under Export)); 80 x material (its price and how it is ordered are the estimate's); 47 x assembly (its cost lines are the estimate's); 31 x wall, door, window or run type (each wall, door, window and run is written with its own size, and the name of its type stays among its values)."
   -> "Exported IFC model. Estimate not included."  (The list belongs in the Activity log.)
2. [seen] Import, Sample catalog. "Imported 57 sample items, trade by trade, at typical sizes: each size is Assumed until the product is chosen. They are in the tool chest (Cabinets and items, then All items): click one, then click where one stands; Change opens it to be changed."
   -> "Imported 57 sample items. Sizes Assumed."
3. [seen] Import, Assemblies, wrong file. "Can't import the assemblies: junk.csv: this is not an assembly library this program wrote: its headings have to be, in order: Assembly, Goes on, Cost code, Code title, Code scheme, Code: how sure, Code: where from, Line, Cost type, Quantity, Stretch-out, Stretch-out: how sure, Stretch-out: where from, Waste %, Waste: how sure, Waste: where from, Ordered by, Ordered at, Whole ones only, Ordered at: how sure, Ordered at: where from, Unit cost, Unit cost: how sure, Unit cost: where from, Made of the element's material, Off, Division, Made of"
   -> "Can't import junk.csv: not an assembly list."
4. [seen] Import, Price list, wrong file. "Can't import the price list: junk.csv: this is not a price list this program can read: within its first rows it has no row of headings with a column for what is priced (Material, Item or Description) and one for the price (Price, Unit price or Cost)"
   -> "Can't import junk.csv: no Material and Price columns."
5. [seen] A mistyped length. "Can't use that length: "2x" is in "x", which is not a unit this program knows; it takes feet (25.5 ft), inches (306 in) or feet and inches (25' 6 1/2") and reads nothing else as feet"
   -> "Not a length. Try 25' 6 1/2"."
6. [seen] Export, VIF list. "Wrote “house field list”, beside the job: 89 VIF, the most dollars first, each with where it is, what to do, a box to tick and a blank for what was found. Print it, take it to the job, and type what was measured back in here."
   -> "Exported VIF list, 89 items."
7. [seen] Open items. "10 % for cuts: a tile maker's guidance read from a search extract, not opened; the tile and its layout decide"
   -> "10% waste, not verified."  (Then open the source, or call it the estimator's allowance.)
8. [seen] Estimate, floor joists. "its quantity: joists usually span the short way: say which way these run; blocking, hangers and doubled members are not in this count"
   -> "Joist direction assumed. No blocking or hangers."  (It is printed twice, under joists and under rim joist.)
9. [seen] Wall panel. "the ends of this wall that are outside corners of the ring of walls it is in, a corner that points out of the house: counted on both its walls"
   -> "Outside corners, each counted on both walls."
10. [seen] Wall panel. "for each outside corner, the corner board's length less the height the line enters, never less than nothing, added up"
   -> "Corner boards above wainscot."
11. [seen] Export, Catalog (CSV). "Wrote “house items”, beside the job: the job's tool chest, 0 items under their headings. Open it, change a size or add an item, and bring it back in with Catalog, under Import."
   -> "Exported catalog, 0 items."
12. [seen] A length typed or shot with no field open. "A reading came in with no value picked to take it, and was not used. Click the value first (in the panel on the right), then shoot or type."
   -> "Click a value first, then measure."
13. [seen] Bench. "On the bench: Vanity, 36 in, 36 in wide (Assumed), 21 in deep (Assumed) and 34 1/2 in high (Assumed). Nothing of the house is drawn here. Type a size on its panel and everything set down from it follows. Back to the house, or Esc, goes back to where you were."
   -> "Editing Vanity, 36 in. Esc returns."
14. [seen] Plan. "On plan: First floor, north is up. A plan is of one level: Page Up and Page Down go to the others, and All levels shows the roof from above."
   -> "First floor plan. Page Up/Down changes level."
15. [seen] Bench, typing on a sample shape. "Can't change that block: "base cabinet" is a starter shape, and a starter shape is not changed (every job's items may be drawn as it): keep it as a new shape first, then change that"
   -> "Sample shape. Copy it to edit."
16. [seen] Item panel. "Not priced: what is set down from it is in no line and no total until it is priced as an assembly."
   -> "Not priced. Not in total."
17. [seen] Labor on or off. "Can't switch labor: south wall has 5 labor lines. One of several is switched on the estimate sheet."
   -> "5 labor lines. Switch each in the Estimate."
18. [seen] Door over a door. "Can't add the door: the new door and door 1 lie over each other: an opening is clear of every other opening in its wall"
   -> "Can't add door: overlaps door 1."
19. [seen] Window too high. "Can't add the window: the new window goes up 12 ft from the floor and its wall is only 9 ft high: an opening lies within the height of its wall"
   -> "Can't add window: head at 12 ft, wall is 9 ft."
20. [seen] Import, IFC model, wrong file. "Can't import the IFC model: it is not an IFC file this can read (not a STEP file: it has no HEADER section)"
   -> "Can't import: not an IFC model."
21. [seen] Export, Estimate (Excel). "Wrote “house estimate”, beside the job: the estimate, its amounts, recap and price as formulas. 4 sheets: Estimate, Recap, Divisions, Suppliers; 885 of its figures are formulas."
   -> "Exported estimate to Excel."
22. [seen] Clashes, foot. "walls and floors are not tested against each other, nor wall against wall, nor floor against floor; a footing is tested against neither, nor against another footing"
   -> "Walls, floors and footings not checked against each other."
23. [seen] Clashes, foot. "a joint is not a clash: each run is left out a little way either side of where it is joined"
   -> "Joints not checked."
24. [seen] VIF list. "Set against the other, not in its way. Where it stands is still to verify."
   -> "Within tolerance. Verify location."
25. [seen] VIF list. "One passes through the other: a hole to cut. Where is still to verify."
   -> "Penetration. Verify location."
26. [seen] VIF list. "Measure its connection 1 size and its connection 2 size; check what it is and its size."
   -> "Verify fitting and both ends."
27. [seen] Cabinets card. "Click a wall's face, on the room's side. The run starts where you click; type another start in Starts at. Then type the boxes, like B18 SB36 B24. Esc ends."
   -> "Click a wall, then type B18 SB36 B24."
28. [seen] New item. "New item: type what it is called, its kind (equipment, fixture or furnishing), and its width, depth and height."
   -> "New item: name, type and size."
29. [seen] Levels. "Add level: The elevation of its floor is still to be typed. Enter adds the level once all three are in."
   -> "Enter an elevation."
30. [seen] Drawing added. "The drawing made-up-plan: its page is read (8 drawn lines to snap to); 2 things not read from it: select the drawing to see what"
   -> "Drawing added. 2 items not read."
31. [seen] After a wall. "Let go. Click a new start, or Esc again to put the tool away."
   -> "Click the next start. Esc ends."
32. [seen] Open items, 40 rows of it. "Extension: Studs, 2x6 at 16 in of wall 1 is Unknown / its material, "Stud, 2x6", has no price (no price entered)"
   -> "Stud, 2x6: no price."  (Once for each material, not each line of each wall.)
33. [seen] Wall panel and Open items, drywall. "USG, Sheetrock finishing handbook, fastener, compound and tape table, per 1,000 SF of board: 9.4 gal of lightweight ready-mixed compound; the room's joints and corners decide; bought by the 4.5 gal pail: USG Sheetrock Brand Plus 3 Joint Compound (lightweight), interior finishing products catalog J1424 (usg.com): "4.5 gal. pail"…"
   -> "9.4 gal per 1,000 SF (USG)."
34. [source, panels.rs:3122] Add line item. "Priced by is one of its own figures (below), a formula, or a measure you type, like 60 SF, which is Assumed until it is measured. A cost type is material, subcontract or general; or in-house work with how fast it goes: labor at 40 SF/hr, fabrication, supervision. Tab or Enter to the next; Enter on the last adds the line. Esc cancels."
   -> "Quantity: net area, or 60 SF. Labor: 40 SF/hr."
35. [source, main.rs:1517] Assembly changed. "{…}: left as it was, {…} ({…}): the new assembly's quantity comes out in another unit than this line is priced and ordered in, and a price does not carry from one to the other; the new assembly writes {…}, which comes to {…}"
   -> "{…}: units differ, price kept."
36. [source, main.rs:462] Roof edge moved. "The roof's footprint was Known ({…}). With an edge moved here it is Assumed: what was measured is no longer what is drawn. Measure it again, or undo."
   -> "Roof outline now Assumed. Measure again."
37. [source, main.rs:523] Closing. "Not closed: the job has changes that are not saved. Save ({…}), or close again to leave without saving them."
   -> "Unsaved changes. Save, or close again to discard."
38. [cli] trim, for each eave. "eave 1 [eave-0077]: 42 LF long; overhang 0.75 ft, the outside face of wall-0045; its soffit and eave 2 [eave-0078]'s lie over one another at the corner at (41, -1): 0.5625 SF is in both runs when soffit is taken as length times overhang; its soffit and eave 4 [eave-0080]'s lie over one another at the corner at (-1, -1): 0.5625 SF is in both runs when soffit is taken as length times overhang"
   -> "Eave 1: 42 LF, 9 in overhang. Corners counted twice: 1.1 SF."
39. [cli] A wrong quantity. "wall-0010 cost line "Paint2": its quantity "foo_area" uses "foo area", which is not a figure of this thing (a wall has plan length, height, face area, opening area, net area, thickness, studs, plate length, header length, sill length, net length, outside corners, corner board length, gable area) and is not a value entered on the line. A count is typed as a plain number"
   -> "No "foo area" on a wall. Try net area."
40. [cli] No allowance. "? no allowance entered on 248 elements with cost lines: job-0001, floor-0009, wall-0010, wall-0011, …" One line of 3,066 characters that names all 248.
   -> "Allowances: none."
Near misses: "Wall: type each value, Tab to the next. Enter, then click on the plan." is said for eleven tools whose card already says it. "Vanity, 36 in in hand: click where one stands. Click it here again to put it away." -> "Click to place. Esc cancels."

LABELS OVER TWO WORDS, or that explain themselves (worst first)
 "Known, Assumed, Unknown" (Layers) -> "Status". "Where it came from" -> "Source". "Labor on or off" -> "Labor". "Size L x W x H, ft" -> "Size". "Detail, all in" -> "Cost per SF". "Corner board length above wainscot" -> "Corner boards". "Net area below wainscot" -> "Wainscot area". "Center, along the wall" -> "Location". "Select all on this level" -> "Select similar". "Keep as a new shape" -> "Copy shape". "Back to the house" -> "Done". "What its name says" -> "By name". "Marks on the plan" -> "Plan tag". "Month before / Month after" -> two arrows. "Worked for a site 40 degrees north: the job holds no site yet." -> "Latitude 40° N, assumed". "Import a drawing (optional: walls are drawn)" -> "Import a drawing". "Which trade's item it is: where it is listed, and in a tool chest written out." -> delete it. "89 · $17,316.62 cost impact · 64 lines of the estimate, each counted once" -> "89 items, $17,316.62 impact". "Extension at Cedar Flats Lumber (made up)" -> the yard's name.

==== 7. UNITS NOT WRITTEN THE TRADES' WAY (worst first) ====
1. Doors and windows. "Door 3 ft × 6.67 ft", then "Height 6' 8 1/16"" on its panel [seen]. A framer reads 3-0 x 6-8, and 1/16 in is an error from the rounding, on a value marked Known. Windows: "Window 5 ft × 5 ft" is 5-0 x 5-0.
2. Decimal sheets, rolls and pails. "15.5651 sheet", "11.25 sheet", "0.381 roll", "1.8826 bag" [seen, cli, file]. A yard sells 16 sheets. The supplier list rounds and then says "0.381 roll worked out" in the Note.
3. Factors no one can read. "0.002088889 pail/SF", "0.00148 roll/SF", "0.0027 LB/SF" [seen]. Expect "480 SF/pail", "675 SF/roll", "2.7 LB per 1,000 SF".
4. Singular units. "35.00 sheet", "9.00 piece", "81 sheet", "3 EA" under a LENGTH heading [seen]. Expect sheets, pcs.
5. Metric. "40 mm" in a cabinet's shape [seen]; "metres" in a 3D export reply [cli]; Import, 3D scan offers "Measured in meters", which is right.
6. Decimal feet and inches. "at (18.5, 22, 8.4)", "0.75 ft" overhang, "8 ft 4.8 in", "3.50 in", "Sill 2.5 ft" [cli, file]. Expect 9 in, 8' 4 3/4", 3 1/2 in, 2' 6". The window rounds the same clash to 3 1/2 in.
7. Duct and pipe. "Duct 16 in × 8 in", "6 in round", "Pipe 1/2 in round" [seen]. Expect 16x8, 6" round, and plain 1/2 in for pipe.
8. Cable size. The field's hint is "like 3/4 in" [seen]. An electrician types 12-2 or 14-3. The sample cable is "0.4 in round".
9. Hours and yards. "~480.0000 hr", "13.8272 CY" beside "14 CY" [cli, file]. Expect 480 hr, 14 CY.
10. "Size L x W x H, ft" takes bare numbers, "2 x 1.5 x 3" [seen]; every other field takes a unit, and a fixture is given in inches.
11. "10 %" and "12.5 %" with a space, "(1 + waste ÷ 100)" [seen]. Expect 10%.
12. "0.88 in round" holes [seen]. Expect 7/8 in.

==== 8. WRONG TRADE, WRONG REGION (worst first) ====
1. "worktop" for countertop, in the bench's Made of [seen] and in the usage text [cli]. The same window's Cabinets card says "Countertop".
2. "timber" for wood, same place [seen, cli]. "Wood" (mine).
3. Kitchen cabinets listed as "furnishing", with nothing to say what W3018 is: "furnishing, 30 × 12 × 18 in" [seen]. Expect "Wall cabinet, 30 x 18".
4. "Wardrobe" [seen]. US: armoire, or closet.
5. A receptacle and a smoke alarm are kind "Fixture" [seen]. To an electrician a fixture is a light; a receptacle is a device. The estimate line under it does say "Device".
6. "Hang and finish the board", "Board screws", "Ceiling board" [seen]. Drywall, drywall screws (TRD).
7. "Panelboard, 200 A" [seen]. Correct in the code book; on a house it is the panel, or load center.
8. "A frame and a plain leaf" [seen]. US residential: slab, or panel door. "Leaf" is commercial.
9. "Culls, corners and blocking" [seen]. A framer knows culls; a homeowner does not.
10. "metres", "coloured", "plain colour" in the 3D export's replies and the usage text [cli]; "light grey", "dark grey" [source, finish.rs:466]. None met on a screen.
11. "On an end", "On a middle", "On the angle" where the pointer snaps [seen]. CAD users read Endpoint, Midpoint (mine; the survey has no word for these).
12. "Furnishings" for built-in cabinets [seen]. Division 12 for them is an estimator's quarrel, not a wording fault.

==== 9. KNOWN, ASSUMED, UNKNOWN BY ANOTHER WORD OR BY COLOR ALONE ====
Color alone
1. Estimate tab. A row with something Assumed gets a brown dot, one with something Unknown gets the same round dot in red, a Known one gets none; no word [seen; the red from sheet.rs]. Assumed and Unknown differ by color alone. Which figure in the row is the Assumed one is told only by brown lettering against black.
2. Open items, every tab. Red dot or brown dot, same shape. The empty job's rows happen to say "is Unknown"; the sample house's Assumed rows say nothing [seen].
3. Estimate window on Plan. PRICE $425,982.21 in brown with no mark or word [seen]. The model window's Price has a half-filled circle, which works without color.
4. Catalog. Each item has a round dot colored by its kind. Furnishings are brown, close to the color Assumed has elsewhere [seen]. It reads as Assumed and is not that mark.
For comparison, these work without color: the half-filled and open circles in the model window, and the words beside the marks on the Plumbing tab.
Another word
5. "not said ■ Unknown", "size unknown ■ Unknown" [seen]. Says it twice, once in a coined word.
6. "2 figures are not worked out", "no production rate (no production rate entered)" [seen]. Unknown.
7. "finding", for a clash between Known things [cli, file]. Known.
8. "no figure", "none", "not worked", "no dollars", "Unknown", "not coded" as cell values in the files [file]. Pick two: Unknown, and None.
9. "~" and "?" on the command line [cli]. Explained at the top of each reply; bearable there.
10. "assumed" inside names: "Cable 0.4 in round, assumed (type)", "Duct 6 in round, assumed (type)" [seen]. The status is in the name, so the name will still say assumed after it is measured.
11. "How sure" as the heading [file]. Status.
12. "as written: Assumed, $112164.34 of it rests on something assumed" in the workbook's Recap [file]. "Assumed: $112,164.34". It also lacks the comma.

==== 10. SEEN ON THE WAY, NOT WORDS ====
Reported only because they were in front of me; I did not dig into them.
- Getting started went from "9 of 10" back to "8 of 10" after Import, Sample catalog.
- Undo repeats the whole message: "Undone: Added level "Ground". It is the level drawn on."
- "import shapes <job> starter" is refused with "cannot read starter: No such file or directory", while other tables take that word.
- "import items" refuses --status, while "import prices" asks for it when the list has no columns for it.
- plan-set replies "4 things are not right on the pages as written: … the lettering "UTILITY" has a line drawn through it". The file is still written.
END
```
