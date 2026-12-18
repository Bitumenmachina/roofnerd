Judged: the pictures under demos/captured/ (quiet/, sheets/1600, sheets/1366, tools/, ways/, first/, price/, money/), the build of commit 79a3936, 2026-12-06, against VISUAL.md sections A and G and the owner's words. The judge ran on a model other than the builder's, did not build any of it, ran nothing, and read the pictures as a person opening the program for the first time.

## Findings

(written as each folder is read)

### quiet/ (r, w, a, n, s, l, m, x: all 26 model-window pictures read)

1. quiet/s/04-model.png (1366 wide, largest lettering, job menu open). The dock holds only "More tools", "Move", "Delete": not one drawing tool (Wall, Door, Window, Floor, Room, Roof) is on the screen. At 1366 the steps before it lose them one by one (s/02: Room and Roof gone; s/03: only Wall and Door left; l/03 and l/04 at 1600 lose Roof, then Window to Roof). Larger lettering is what a field man on a laptop will pick, and then the first thing he needs, Wall, is one step away behind a word that does not say what it holds. Against the owner's "a first screen shows the few things a person needs first". Blocks acceptance.
2. quiet/w/01-model.png against quiet/r/01-model.png. The same two groups are "Cabinets and items" and "Systems" at 1600 and one "More tools" at 1366; the "More tools" button wears the cabinets drawing (three boxes) that means cabinets at 1600. Same tools, two names, one picture meaning two things. "More tools" cannot be read at a glance for what is in it. Against "a tool can be read at a glance" and "two things that look alike mean different things". Should be fixed.
3. quiet/n/01-model.png (a new, empty job). The step offered first is "Next: Add a level · 0 of 10"; nothing on the first screen says "bring in the plans", which the mission makes the start of every job; it is two steps away (job menu, Bring in). The message "A new job, not yet saved. Next, at the top left, says where to start." is good. A first-time user would press Wall and draw on an empty grid. Against "a first screen shows the few things a person needs first" and the deliverable's start-from-a-PDF path. Should be fixed.
4. quiet/r/01, w/01, n/01 and every rest picture: "9 of 10" / "5 of 10" / "0 of 10" after the next step is not explained anywhere on screen (10 what? steps of a first job?). Note.
5. quiet/r/02-model.png, w/02-model.png, a/01-model.png: the panel's row "Where it came from" reads "Double-hung" (a window), "Lap siding" (a wall), "Bare" (a wall). Those are a kind and a finish, not a source. The known item names only "Bearing" in a wall's panel; the same fault is on every panel. Should be fixed.
6. quiet/r/02-model.png, w/02-model.png: "Move" and "Delete" appear twice on one screen, once in the dock and once on the thing's panel (with "Copy"). Two of each to press, same word. Against G2's intent (few things to press) and "two things that look alike". Note.
7. quiet/a/01-model.png: "Price ○ no figure" with an open red circle. Nothing on screen says why there is no figure (the demonstration's own note: no overhead is set) or where to set it. Against A9 "says what to do next" and the rule that a total that leaves something out says what. Should be fixed.
8. quiet/r/03-model.png, w/03-model.png (plan, Wall tool): the field writes lengths "8 in", "4 ft" while the plan's dimensions on the same screen write "40' 0"" and "28' 0"". Two ways of writing a length on one screen; the trades write 4'-0". Note.
9. quiet/r/03, w/03, a/01: the level is written in small letters ("foundation", "ground") beside "All levels", "Layers", "Plan" written with a capital; and on a/01 "wall 2", "new" (Work) likewise. Reads unfinished. Note.
10. quiet/r/03-model.png: on the white plan the shadow of the job card and the next-step card spreads as a grey cloud about 90 px below them and 300 px across (paper 255, cloud 228 at x 100, y 100; still 244 at y 120). On a plan it reads as a smudge on the drawing, not as depth. Note.
11. quiet/w/03-model.png (1366, Wall tool): the tool's hint breaks mid-phrase onto a second line, "Esc / cancels.", and the card grows to two lines. Not cut; untidy. Note.
12. quiet/a/01-model.png: the selected wall's tag "wall 2 ◐ 144.00 SF" is laid across the selected wall line itself (tag x 947 to 1090, wall at x 1010 to 1028), hiding a piece of the very thing selected. On the 3D pictures (w/02) the tag sits on the wall face too. If the tag counts as floating, G14 fails here. Should be fixed.
13. quiet/a/01-model.png: the walls on this plan carry no dimension strings, while the sample house's plan (r/03) has them on every wall. A traced job with no dimensions shown is the one a person most needs them on. Note.
14. Job menu (l/02 to l/04, s/02 to s/04, m/04, x/04): "Keys" has no line beside it when every other row has one; "Lettering  Smaller  Larger" gives no sign of the step it is at; "Ctrl+S" is drawn (menu open, not at rest, so not against G13). "models" in "plans, prices, models" is a designer's word; a builder says "3D model" or "BIM file". Note.
15. quiet/s/04, l/04, m/04: with the job menu open at the largest lettering it lies over the house's left side (menu right edge x 456, house's left eave at x 410). Not at rest, so not counted by G14; noted only.
16. Compass button in every rest picture (white disc with a red and black needle, no word): purpose not readable at a glance and it is the only control on the cluster without a word. Note.

Measured on quiet/: the model's share at rest is 92.6 % at 1600 by 960 (r/01: six boxes, 113,600 px of 1,536,000) and 89 % at 1366 by 696 (w/01); with the west window or south wall selected about 80 % at 1366 (w/02). Things to press at rest about 22 on r/01, 14 on the new job n/01. Grey lettering contrast, darkest stroke against its glass: "Saved" 4.8 to 1, "Price" 6.9, menu hints 7.2, a field's label 8.3. Lettering heights are the same pixels at 2560 as at 1600 (x/01 against r/01), so nothing shrinks on the large screen.

### quiet/ estimate window (r/01, l/02, l/04, s/04 sheet pictures read)

17. quiet/l/04-sheet.png and quiet/s/04-sheet.png (largest lettering): the recap's row words are cut off mid-letter where the figures' column begins: "Material 238 li", "Supervision 1", "Subcontract 1'" (a sliced "190"), "General conditi", "Job cost 432 l". The column for the words is fixed at about 220 px and the larger letters do not fit; there is room (the row is 820 px wide). Against G15 (0 controls or figures cut, at every step of lettering) and A5. Blocks acceptance.
18. quiet/l/04-sheet.png, s/04-sheet.png: "255 unknown" in the header runs into the bar's round end; the last "n" is clipped by the edge (crop at x 840 to 864). The job's name has gone from the header altogether at this step. G15. Should be fixed.
19. quiet/l/02-sheet.png: the job's name in the header is sliced through a letter, "Sample whole house (not a" with half an "a"; on r/01-sheet it ends "(not a..." in dots although the header has the room the name needs if "BuildOS" and the counts were not beside it. G15 and A5 (no ellipsis where room exists). Should be fixed.
20. quiet/r/01-sheet.png and every sheet picture: the estimate's tabs are ten (Estimate, Budget, Verify in field, Clashes, Layouts, Building, Roof, Mechanical, Electrical, Plumbing) and wrap to two lines at 880 wide even at the default lettering. G16 asks 5 or fewer on one line at the largest lettering. Fails (the demonstration prints G16 as "not yet: part C"; it is still the window a person sees). Should be fixed.
21. quiet/r/01-sheet.png: the tabs mix kinds: views (Estimate, Budget, Verify in field, Clashes), something called "Layouts 0" (no builder could say what it holds; with 0 it is an empty tab on the first line), and some trades by name (Building, Roof, Mechanical, Electrical, Plumbing) which are neither the sixteen divisions nor all the trades. The estimate itself does read division by division in "By division" (1 General Requirements to 16, MasterFormat names, lines and dollars), which is right. Should be fixed.
22. quiet/r/01-sheet.png and every sheet picture: an empty rounded bar with only a dot sits along the foot of the estimate window (the message line with nothing in it). It reads as an empty field or something unfinished. Note.
23. quiet/r/01-sheet.png header: how sure is shown as small coloured squares ("■ 3,575 known ■ 140 assumed ■ 255 unknown"), not the marks section G names (none for Known, half-filled amber circle, open red circle) which the model window's panel does use (a/01). Two ways to say how sure. Against A6 and G's "how sure a figure is, is a mark before it". Should be fixed.
24. quiet/r/01-sheet.png: "480.00 hr" for supervision; trades write HR or hours, and hours to two places reads like a computer's figure. Note.

### sheets/1600 and sheets/1366 (22 model-window pictures read; the 20 estimate-window pictures are two images repeated, read once each plus 1600/11 and 1366/11)

25. sheets/1366/01 to 11 (lettering "one step larger", per the message on 1366/08): the dock is "More tools", "Move", "Delete" in every picture; no drawing tool anywhere on the screen. Confirms finding 1 at a second setting. (Same weight as 1.)
26. sheets/1600/05-model.png (Keys): "F2 Save the job", while the job's menu (sheets/1600/01) says "Save  Ctrl+S". One action, two keys told; a person who learned one from the menu finds the other on the sheet of keys. Should be fixed.
27. sheets/1600/02-model.png and 1366/02 (Bring in): ten buttons in a block with no order and no grouping: "Add drawing", "Starter assemblies", "Starter tool chest", "Price list", "Assemblies", "Prior estimate", "Designer's model", "Maker's sheet", "Tool chest file", "Scan file". The menu row promised "plans, prices, models" but the plans button is called "Add drawing" (and "Add" is not "Bring in"); "Scan file" does not say a scan of what (a scanned plan? a laser scan?); "Starter assemblies" beside "Assemblies" and "Starter tool chest" beside "Tool chest file" are pairs a new user cannot tell apart. Against "a tool can be read at a glance" and "two things that look alike mean different things". Should be fixed.
28. sheets/1600/03-model.png (Write out): "Estimate workbook" beside "Estimate list" (which is the spreadsheet with formulas and which the plain list is not said); "Tool chest, to keep" reads oddly; "BIM model" is the one software-flavoured name on the sheet (owner and builder both say IFC or BIM file; "model" doubles it). Note.
29. "Tool chest" (sheets/1600/02, 03, 04; Bring in, Write out, the panel): a builder's tool chest holds his tools; here it is the library of items (cabinets, fixtures, equipment) to place. A coined name for something that has one (item library, catalog, "items"); the dock itself says "Cabinets and items". Against "Speak construction" and "do not invent what already has a name". Should be fixed.
30. sheets/1600/08-model.png (Layers): the row of quick buttons "Plumbing", "Electrical", "Framing" sits above switch rows of the same names ("Framing 16", "Electrical 25", "Plumbing 94") that do a different thing (show one trade only versus switch that one on or off). Same word, two meanings, one panel. "Architecture 26" is a designer's word, and it is not said what in the house it is (doors and windows?). "Pin" at the top right does not say what it pins. The panel is 825 px tall at 1600 by 960 (y 70 to 895) and lists 29 rows: busy. Should be fixed.
31. sheets/1600/09-model.png and 1366/09 (View): the row "Sun" has a note "the light on the house" but no control to press: what it does or how to change it cannot be read. "Tilt as I dive" is the program's own word for how the wheel moves the view; a builder does not "dive". Should be fixed.
32. sheets/1600/11-model.png and 1366/11 (Move in hand, plan): three glass strips stack over the dock, saying near the same thing twice: "Move: from here. Click where it goes." and "Move  Click a point on it, then where that point goes; or press on it and drag." with the strip of where the pointer is between them ("Plan E 33' 6" S 2' 0" H -4' 0" On the angle"; "H" for elevation and "On the angle" are not explained). Busy; one sentence would do. Should be fixed.
33. sheets/1366/11-model.png: those three strips lie over the plan's south foundation wall and its dimension: the bottom "40' 0"" is half hidden under the strip (x 405 to 460, y 440 to 460), and the cards cover the wall's south-west corner. A figure under glass while a tool is in hand; against G15 (a figure cut) and the spirit of G14. Should be fixed.
34. sheets/1600/11 and 1366/11: what is in hand with Move is a small blue shape outside the foundation (1600: x 812 to 868, y 722 to 735) with no name anywhere on screen; a person cannot tell what he is moving. Against A9. Note.
35. sheets/1600/10-model.png (Levels): "second floor", "first floor", "foundation" in small letters beside "All levels" and "Add level" with capitals. Same as 9. Note.
36. sheets/1600/07-model.png (The first job): this is where "9 of 10" is explained, but it is reached only from Help in the job menu; the next-step card does not open it when pressed as far as the pictures show. The ticked steps are drawn in grey like rows that cannot be pressed. Note.
37. sheets/1366/05, 07, 08 (Keys, The first job, Layers at the larger lettering): each sheet covers a third to a half of the house (Keys and The first job x 24 to 594, Layers x 832 to 1342) and shows a "more below" strip. Acceptable for a sheet opened on purpose; noted because on a 1366 laptop at larger lettering almost every sheet hides the house. Note.

### tools/ (01, 03, 05, 06 read), ways/a (01, 02 read; ways/b is empty)

38. tools/01-model.png (Door in hand): the Width field shows "like 3 ft" while Height shows "6' 8"" and Sill height "0 ft": three ways of writing a length in one card (see 8). A door has no sill height; a builder says threshold or nothing. Note.
39. tools/03, 05, 06 (plan): a door placed in a wall is drawn as a brown box in the wall, with no swing and no width written. On a plan a door reads by its swing; section E's "the plan still reads like a drawing". Should be fixed.
40. tools/01 then tools/03 and 05 then tools/06: the next-step count goes 4 of 10, 3 of 10, 4 of 10 as the person adds doors (the save step is counted, and un-counted by any change). A count that goes backwards while the person works reads as something lost. Note.
41. ways/a/01 and 02: the same first screen and the job menu; nothing beyond findings 2, 14. ways/b holds no pictures (empty folder). Note.

### first/ (01, 03, 05, 06 model and 06 sheet read)

42. first/01, 03, 05, 06: no price cluster at all at the top right while walls, a door, a window and a roof are drawn; quiet/a/01 shows "Price ○ no figure" in the same state of an unpriced job. The price is sometimes there saying "no figure" and sometimes absent. Should be fixed.
43. first/06-model.png and price/01: the roof's edges are drawn orange (hips), green (eaves) and magenta (ridge) with no word anywhere saying what each colour is. Note.
44. first/06-sheet.png (Building tab): the plan's file name is shown as the source on screen, with its extension, twice in one line: "traced from usda-7213, page 4 (usda-7213.pdf, page 4)". Against A8 (no file name; ".pdf" is a computer word). Should be fixed.
45. first/06-sheet.png: "Receptacles of House: 11 EA" carries a five-line paragraph of code sections ("NEC 210.52(A) ... (210.52(D), (H), (I), (C)), not worked here"). Depth that belongs one step away, laid open on the list. Against "depth without overwhelming field guys and new users". Should be fixed.
46. first/06-sheet.png: this job's tabs are "Verify in field, Layouts, Building, Roof" with no "Estimate" tab, while the header's "Estimate" button is lit. The tab row changes from job to job (compare 20 and price/08's five tabs). Note.
47. first/06-model.png: the message "In 3D." after pressing 3D tells nothing a person did not just see. Note.

### price/ (01, 03, 05, 07, 08 model and 08 sheet read)

48. price/01-model.png, price/03, money/01 to 06: each roof plane's tag is "4 97 SF 8:12" and "1 184 SF 8:12": the plane's number stands one space before its area, so it reads "497 SF" and "1184 SF". A wrong figure read off the model. Against "it says what it is at a glance"; on the money path. Blocks acceptance.
49. price/05, 07, 08-model.png (a wall with its cost lines open): under each figure a grey sentence at about 11 px (cap height 8 to 9 px: "culls, corners and blocking: the estimator's allowance", "quantity × (1 + waste ÷ 100), rounded up to a whole number"). G3: a sentence is 13 px or more. Fails. The panel runs 804 px (y 64 to 868) of 960, just inside G10's 824. Should be fixed.
50. price/05 and 07: the price cluster says "Price ○ no figure ○ 18 not priced 12 lines unpriced": two counts, "not priced" and "unpriced", that a reader cannot tell apart. Should be fixed.
51. price/05, 07: each cost line has a button "Take off". To an estimator "takeoff" is measuring quantities from the plans; here it appears to remove the line. A builder's word used for the opposite of what it means to him. Should be fixed.
52. price/05: "Extension ... (the line has no price (no price entered))": brackets inside brackets saying the same thing twice. Note.
53. price/08-sheet.png ("The sheet"): every unpriced line carries a red dot, a red "no price" and a red "no figure"; in the one card visible there are 16 red words (8 "no figure", 7 "no price", 1 division total). G12: no more than 2 red words in any card; A6: what is not yet priced is said once, not on every row. Fails. Blocks acceptance.
54. price/08-sheet.png: quantities "32.00 EA" studs, "5.00 piece" plates, "7.00 sheet" sheathing: counts written to two places, "piece" where the trades write EA or PCS, "sheet" singular where the rule's unit is "sheets". The model window's panel gives the plates as "72.00 LF" while the sheet gives "5.00 piece". Against "units are written the way trades write them". Should be fixed.
55. price/08-sheet.png: every line carries a "Div 6" or "Div 4" button under its name although the division's header bar is directly above; "SUB, GENERAL" as a column head does not say subcontract and general conditions. Busy. Note.

### money/ (01, 03, 05, 06 model and 06 sheet read)

56. money/06-sheet.png: "Underlayment 143.1084 SF": a quantity shown to four places. Nowhere else on the sheets; roofing is written in SQ (1.43 SQ) or whole SF. Against "units as the trades write them"; on the money path. Should be fixed.
57. money/03-model.png (a roof's "Where it came from"): the same grey sentence "scaled off a made-up plan; found as drawn (checked on site)" is written five times, once under each edge, at about 11 px; the "Check" and "Measure" buttons are blue words at about 11 px (cap height 8 px). G3: a control's only word is 13 px or more. Fails. A6: said once, not on every row. "Eave height 9' 2" measured on site" is offered a "Measure" button, and edges "checked on site" are offered "Check": a person cannot tell what is left to do. Should be fixed.
58. money/03-model.png: the message "Main roof solved again: its 4 planes and the eaves, hips, valleys and ridges between them follow": "solved" is the program's word, not a builder's. Note.
59. money/05 and 06: messages are written in the amber-brown of Assumed (title in 03, whole line in 05 and 06: "Deleted wall 1 ...", "The job: overhead set to 200.00 %"). A warning dressed in the colour that means "assumed" gives that colour a second meaning. Against G8. Should be fixed.
60. money/06-model.png: "overhead set to 200.00 %. That is more than what it is a percentage of. If 20.00 % was meant, enter it again." The figure is taken and the price moves to $236.12 on it; the sentence is hard to read. Note.
61. money/01-model.png: the roof tags end in a small black square ("6:12 ■") that is explained nowhere. Note.

## Section G, line by line

| Line | Verdict | Where, and the figure |
|---|---|---|
| 1 Model keeps the window | Pass | Rest 92.6 % at 1600x960 (quiet/r/01), 89 % at 1366x696 (quiet/w/01); selected about 80 % (quiet/w/02). |
| 2 Few things to press | Pass | About 22 at rest (r/01), 14 on a new job (n/01); counted by eye, "Saved" and the price taken as pressable. |
| 3 Lettering | Fail | 11 px sentences under cost lines (price/05) and under sources (money/03); "Check" and "Measure" buttons at about 11 px (money/03). Rest screens pass. |
| 4 Four sizes | Pass at rest by eye | r/01: about 11, 12, 13, 15. The wall's panel in price/05 shows at least five (11, 12, 13, 15, panel title). Cannot be told exactly from pictures. |
| 5 Tool can be read and hit | Cannot be told | Tools have no box at rest; word centres 62 px apart in the dock (r/01), words whole on one line. |
| 6 Tools have room | Cannot be told | Group divider visible between Roof and Cabinets; gaps between tools not drawn. |
| 7 Three groups | Pass | Draw, place (Cabinets and items, Systems), Move/Delete. |
| 8 Three colours carry meaning | Fail | Messages in Assumed's amber-brown (money/05, 06); roof edges orange, green, magenta in the model with no key (first/06). The Layers list's trade colours are allowed. |
| 9 Text can be read | Pass | "Saved" 4.8 to 1, "Price" 6.9, grey hints 7.2, labels 8.3 (darkest stroke against its glass). |
| 10 Nothing tall at rest | Pass | Dock 64 px. A thing's panel 804 px of 960 (price/05), inside 824. |
| 11 A figure once | Pass | Price appears once on the model window in every picture. (It is absent altogether in first/: finding 42.) |
| 12 Red is rare | Fail | 16 red words in one card of the estimate (price/08-sheet). On the model window's glass: pass (2 red marks at most, words in ink). |
| 13 No key labels at rest | Pass | 0 at rest; "Ctrl+S" only in the open menu, "Delete · Del" only on the pointer's rest (money/05). |
| 14 Nothing over the work | Fail (likely) | The selected wall's tag lies over the selected wall (quiet/a/01, x 1010 to 1028); the three strips with Move in hand lie over the foundation wall and its dimension (sheets/1366/11). Whether the tag counts is the lead's call. |
| 15 Nothing cut | Fail | Recap words cut (quiet/l/04-sheet, s/04-sheet, sheets/1366 sheet); "255 unknown" clipped; job name sliced (l/02-sheet); a dimension half under glass (sheets/1366/11). |
| 16 Estimate tabs | Fail | 10 tabs on two lines at 880 wide at the default lettering (quiet/r/01-sheet). Owed by part C. |

Unnumbered: "a control at rest has no box of its own unless it is a field": pass in the dock and the clusters; the Bring in, Write out, Layers and cost-line sheets are blocks of boxed buttons (sheets/1600/02, 03, 08; price/05), which are not at rest. "How sure is a mark before the figure, and the figure in ink": pass on the model window (a/01, price/05); fail in the estimate window's header, which uses coloured squares and coloured words (finding 23), and on the sheet, where "no figure" is red text (finding 53).

## First screen, as a first-time user

On the sample house (quiet/r/01) I would press the house or "Next: Verify in field"; the step is clear once Help opens "The first job", which says what to do in a sentence. On a new job (quiet/n/01, first/01) I would press Wall: the card says "Add a level", which is not on the dock and not near the card (it is "Levels" at the bottom right), and the plans I came with are two steps away (job menu, Bring in, "Add drawing"). The window is quiet and roomy at rest at the default lettering; it is at larger lettering, on the estimate window and on the open panels that it becomes cut, red and dense.

## Count

61 findings. Blocks acceptance: 5 entries, 4 distinct faults (1 and 25 are one fault; 17, 48, 53). Should be fixed: 28. Note: 28 (15 is "noted only").
