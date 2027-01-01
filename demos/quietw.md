# Quiet, with room: a demonstration, written before it is built

Calls 239 and 240. Patrick: "it still seems quite busy and the tools look a bit
cramped". `VISUAL.md` section G has sixteen lines with a number each. This
demonstration measures them on the real window, from what the program writes of
itself (the map: every control's place and size, every card's box, every piece of
text), so that "busy" and "cramped" are figures and not an opinion. It is `demos/quietw.sh`.

It is proved red first: run on the window as it is today, before anything is changed,
it must fail the lines below at the figures the design judge measured by hand from
the pictures (`research/judgment-design-1126.md`, "Measurements").

## The job and the views

The sample whole house (`buildos sixteen`), opened cold.

- **At rest**: 3D, nothing selected, no tool in hand. At 1600 by 960 and at 1366 by 768.
- **At work**: a wall of the first floor selected and the Wall tool in hand. At 1600 by 960.
- **A new job**: a job whose file is not there yet. At 1600 by 960.
- **A job entered Assumed** (call 248): the box house `demos/movew.sh` makes (24 by
  16 ft, walls 9 ft, every value entered Assumed from a made-up survey, no overhead
  or profit set), its east wall selected, on plan. At 1600 by 960.

## What is measured, the figure today, and the figure it must reach

"Today" is the judge's measurement of the pictures; the script must agree with it to
within what is said, or the script is wrong and is put right before it is trusted.

| G | What the script works out | Today | Must be |
|---|---|---|---|
| 1 | At rest, the window's area less the area covered by every floating thing's box (boxes that overlap counted once), over the window's area | 56 % (give or take 3) at 1600 by 960 | at least 90 % at 1600 by 960, 85 % at 1366 by 768; at work at least 75 % |
| 2 | At rest, the count of things that can be pressed and are in view (a control on the map, not scrolled off) | 62 (give or take 4), with 18 tools among them | at most 24; on the new job at most 16 |
| 3 | The smallest lettering in view, and the smallest that is a sentence or a control's only word | about 10 to 11 px; controls at 11 to 12.5 | 11 at the least; a control's word 13 (a tool's 12) |
| 4 | The count of different sizes of lettering in view at rest | 6 or more in view (15 in the code) | at most 4, and the tools' 12 |
| 5 | Each tool's box, and its word's width against it | 48 by 44; "Equipment" wider than its box | at least 56 by 52, the word inside by 6 px each side |
| 6 | The gap between each tool and the next in its group, and between groups | 3 to 4 px | at least 6; at least 16 between groups |
| 7 | The count of groups in the tools | 3 | at most 3 |
| 10 | The tallest floating thing at rest | about 845 px (the two side panels) | at most 64 |
| 11 | The count of places the price's figure is written on the model window | 2 | 1 |
| 12 | The most red words in any one panel or card, on the new job | 9 or more | at most 2 |
| 13 | The count of key labels drawn at rest (a key's name beside or on a control) | 25 (7 as buttons, 18 on tools) | 0 |
| 14 | At work, the area of any floating thing over the selected wall's box on screen | more than 0 (a message lies on it) | 0 |
| 15 | At each of 1366 by 768, 1600 by 960, 1920 by 1080, 2560 by 1440 and each step of lettering: controls or figures whose box runs past their card or the window | at 1366 the count of unknowns is cut | 0 |
| 16 | The estimate window at 880 wide, largest lettering: the count of tabs and of lines they take | 10 tabs on 2 lines, one cut | at most 5, on 1 line |

## What call 248 added, after part A's first hand-back (figures by hand)

| | What the script works out | Must be |
|---|---|---|
| M1 | On the job entered Assumed: the east wall is 16 ft long and 9 ft tall, so its face is 16 x 9 = 144.00 SF, its length 16.00 LF, its cost on its outside face (call 511) 16.5 x 9 = 148.50 SF x $3 = $445.50. Each is Assumed in the model. The marks the map says stand before those three figures in the wall's panel | 3 at the least, each the half-filled amber circle, each within 16 px to the left of its figure; the builder lists the model's status of every figure the panel shows, and every Assumed or Unknown one has its mark |
| M2 | In the picture of that screen, inside each mark's box: dots of the mark's colour; in each figure's own lettering: dots of amber or red | more than 0 in every mark; 0 in every figure |
| M3 | On the same job the price has no figure (no overhead or profit is set): what stands before "needs overhead and profit" in the top bar (call 290; it read "no figure") | the open red circle of Unknown |
| M4 | On the sample house at rest: what the top bar says beside the price | "90 VIF, $29,586.20 cost impact" ($30,546.20 before call 564, $26,766.89 before call 550, 93 and $27,003.44 before contract 488F2, 84 and $17,683.44 before call 485; the figures `buildos vif` gives), and the word Price before the price |
| M5 | The count of places a message stands, at rest, at work and on the new job; and any run of four words or more written in two places in view | 1 place at the most; 0 runs written twice |
| M6 | At work at 1366 by 768 as at 1600 by 960: line 14 | 0 |
| M7 | The job's name in the top bar | whole (no ellipsis) where it is narrower than two fifths of the window |
| M8 | In the pictures at rest and on the new job: the contrast of each piece of lettering against the glass beside it, by its own dots | 4.5 to 1 at the least (3 to 1 at 24 px or more); 0 dots of green in any lettering |

Part A owes M1 to M8.

Lines 8 and 9 are not measured on the screen but in the colours themselves, by a test
in `crates/app/src/theme.rs`, written first: every colour used for lettering on the
glass, against the glass at its lightest, gives at least 4.5 to 1 (today Assumed
amber `#A9690A` gives 4.09 to 1 and fails; `#8A5508` gives 5.7 to 1); and no trade's
colour is within the hue of assumed or of unknown.

## In two parts

The layout is built in two parts (call 240, point 6), and the script says which lines
each part owes. A line not yet owed is printed with its figure and the words "not
yet: part B"; it is never printed as passed.

- **After part A**: lines 3, 4, 5, 6, 7, 8, 9, 11, 12, 13 and 14 pass. Line 1 reaches
  at least 74 % at 1600 by 960 (the panel for a thing is gone at rest and the two top
  bars are small; the Job panel still stands). Line 15 passes for what part A touches.
- **After part B**: every line passes at the figure in the table.

## What the program must say for this to be measured

New lines on the map only; nothing already there changes: the size of the lettering
of each piece of text in view; which controls are key labels; which control is a
tool, and its group; whether a box floats. The builder says in its report what it
added.

Since call 263 the map also gives each control's box as the program laid it out
(`rect`: left, top, width, height, to a hundredth of a dot), and the rows above to a
hundredth. Every line here is measured from those and with no allowance: a gap of 6
is 6.00 or more, and a thing is inside its panel when its box is.

## What call 264 added

Three lines, written before the mend (call 264, points 1, 5 and 6; printed as N1 to N3 with M1 to M8).

- **N1, the dock is one line.** At every screen and every step of lettering, every tool on the dock has the same top (to the hundredth of a dot the map
  writes, so equal) and the dock's box is one tool high: 52 (the tool) + 5 + 5 (the dock's padding) + 2 (its edge) = 64 units, times the lettering's step.
  Worked by hand for 1366 wide at the largest lettering (x1.50): the window is 1366 / 1.5 = 910.7 units wide; what the tools have is that less two margins
  of 16, the view's cluster of 540 and 12 between: 910.7 - 32 - 540 - 12 = 326.7. Six dots are kept clear, so 320.7 is the room for a line. A tool is its
  word at 6.9 a letter plus 13, never under 56, and a tool that opens a list 20 more for its caret. All the dock: 366 (the six) + 246 (Cabinets and items
  158, Systems 82, 6 between) + 118 (Move 56, Delete 56, 6 between) + 34 (two gaps of 17) + 18 (edges) = 782: over. More tools (102) in place of the two:
  638: over. Fewer of the six: with one of them 328, over; with none, 102 + 118 + 17 + 18 = 255, which fits. So at 1366 and x1.50 the line holds
  More tools, Move and Delete, and the six and the two groups are in More tools. At 1366 and the default lettering the room is 1366 - 32 - 540 - 12 = 782, and six are kept clear: 776. The
  whole dock (782) is over, so Cabinets and items and Systems are in More tools, and the six, More tools, Move and Delete (638) stand. At the first step (x1.15) the
  room is 603.8 less 6 = 597.8: 638 is over, and the six less Roof (304 + 102 + 118 + 34 + 18 = 576) fit.
- **N2, the dollars riding stay.** Where the price cluster at the default lettering holds a figure of dollars riding ("$17,683.44 riding"), it holds the same
  figure at each step of lettering. The cluster gives up its words and its counts as the room narrows; it does not give up a figure of dollars, and takes a second
  line where one line is too short.
- **N3, one wording in the view cluster.** The level control reads the same at every screen and every step for the same state of the job (the sample house: the
  words are "All levels"), and the layers control too ("Layers", or "Layers: 2 off" with the count when any is off).

- **N4, the job's menu shows every row.** At every screen and step of lettering where quietw has the job's menu open, the menu has no "more below" strip and its last
  row, Text size, stands whole inside the sheet. Exact. Worked by hand for 1366 by 696 dots at the largest lettering (x1.50), the menu's rows (seven rows of 24 units,
  the rule, the Text size row and the sheet's own padding, about 247 units) come to about 370 dots; the room under the next-step line (156 dots from the top) down to the
  dock (96 dots high, the margin 24 and 8 clear: 696 - 24 - 96 - 12 = 564) is 408 dots when the card of what was said stands aside, and 408 - 84 = 324 when the card is
  drawn: the rows do not fit with the card, and do without it.
- **N5, no word of a message is cut with dots.** No piece of lettering of the card of what was said, of the control that brings it back, or of the next-step line ends in
  "..." or in the one-character ellipsis. Exact. Worked by hand: the job's first words were "A new job. Next steps, at the top left, says where to start. Save keeps it as
  Elm Court house." 92 letters, more than the 80 the control that brings the message back holds, so it ended "...as" and an ellipsis; the new words, "A new job, not yet
  saved. Next, at the top left, says where to start." are 68.
- **N6, no panel stands for a thing that is not drawn** (call 264, point 7; the judge's L13). In the view quietw takes with the west window selected and then the Wall tool in
  hand (r, "work"), nothing is selected and no thing's panel stands (no "Copy it" or "Delete it" control on the map). Exact. Worked by hand: the Wall tool puts the plan
  at the foundation level; the west window stands on the ground level, so it is not drawn there; before the mend the map held `selected west window` and the panel's
  Copy it and Delete it (2 controls); after it, 0 and 0.

## What call 265 changed

Line 14 (nothing floats over the thing selected) is measured in the view taken when the thing was picked, its panel standing, and in the
view with the tool in hand too when a thing is still selected there. A thing the tool's plan does not draw is let go (call 264, point 7; line
N6), so that view may hold nothing to measure over, and that is not a failure. Nothing selected when picked still is. The figure wanted is 0.
Worked by hand for the sample house at 1600 by 960: the thing's panel stands at the right margin, about 300 wide; a thing picked on the
near face of the house lies left of the middle of the window; its box and the panel's do not meet, and the figure is 0.

## What call 267 added

- **N7, no two floating things lie over each other** (call 267, point 1; the judge's M30, M31, M49, P43). At every view quietw takes (every screen, every step of
  lettering, at rest, picked, at work, with the job's menu open), the boxes of the floating things (the map's `float` rows) are pairwise apart: no area in common.
  Boxes that only share an edge do not overlap. Exact. Each box is named by a control standing in it (Job menu: the job's cluster; VIF: the price cluster;
  Getting started: the next-step line; Copy it: a thing's panel; Levels or Layers: the view cluster; Wall, Move or More tools: the dock; the mark that puts the card
  away: the card of what was said), and a sheet by its own name on the map. **Not counted:** a sheet against the cluster it opens from (the job's menu, Import,
  Export, Getting started, Activity log, Shortcuts and the tool chest against the job's cluster; the Layers, Levels and View sheets against the view's
  cluster), because they are that cluster's own and stand flush to it. Nothing else is left out: a sheet IS counted against the next-step line, the dock, the
  card of what was said and a thing's panel; what the program stands aside on purpose (the card and the pointer chip while a job sheet is open) is not drawn
  and so not on the map. Worked by hand at 1366 at the largest lettering (x1.50): the dock's line is 782 units, 1173 dots; the room beside the view cluster is
  1366 - 2 x 24 - 12 - the cluster's real width; where the dock is wider than the room by 25 dots, its box and the cluster's share a strip 25 dots wide and the full
  height of the dock: area 25 x 96 = 2400 dots2, and the line names the pair and 25.00 x 96.00. A price cluster 40 units high over a panel that starts at 64 units
  on one line: 64 - (16 + 40) = 8 apart; on two lines the cluster is 40 + 17 = 57 high and the panel must start at 16 + 57 + 8 = 81.


## What call 278 added

- **N8, the dock keeps its drawing tools before the view's cluster keeps its extras** (call 278; the judge's findings 1 and 25 of 2026-12-06). At both
  screens and every step of lettering, with the sample house at rest:
  (a) **Wall, Door and Window stand on the dock by name**: each has a `model` row on the map with a box inside the dock's, not a `way` row. Wanted: 3 of 3, in
  each of the eight views.
  (b) **Where fewer than six building tools stand by name, the view's cluster is folded**: it holds no Walk, no Zoom to fit and no north arrow on its line (no
  `model` row for them inside the cluster's box), and each of the three has a `way` row through **View**. Wanted: no view where a drawing tool is in More
  tools while the cluster still shows one of the three.
  (c) **At the first step of lettering nothing is folded that was not**: at 1600 by 960 the cluster shows all it has and the dock all it has, as before.
  Worked by hand at 1366 at the largest lettering (x1.50): the window is 1366 / 1.5 = 910.67 units. The dock with Wall, Door, Window, More tools, Move and
  Delete is `dock_line(3, false, true)`: 3 x 56 + 2 x 6 = 180; More tools 82 + 20 = 102; Move and Delete 56 + 56 + 6 = 118; two joints of 17 = 34; the sides
  and edges 2 x 8 + 2 = 18; in all 452, and it asks a room of 452 + 6 = 458. The room is 910.67 - 2 x 16 - 12 - (the cluster's real width + 20), so the
  cluster's real width may be no more than 910.67 - 44 - 458 - 20 = 388.67 units (first written with margins of 24, which is the margin in dots at
  x1.50, not in units, and gave 372.67; corrected 2026-12-07, and the folded cluster measures 370). The cluster as it stood (level, Layers, 3D, Plan, Walk, Zoom to fit, north
  arrow, View) measures about 550 in the pictures of 2026-12-06: the room was 910.67 - 44 - 570 = 296.67, and the dock held More tools, Move and Delete only (it asks 261; one building tool more asks 334): **(a)
  fails on the program as it was, 0 of 3, and must** (red). At x1.30 (1050.77 units) the room was 436.77 and the dock held Wall and Door (two ask 396, three 458): 2 of 3, red too.

## What contract 473L added (call 473, point 2)

- **S15, nothing is cut on the estimate window** (VISUAL.md G15), read from the program's own account at every screen and step of lettering this
  demonstration runs: no `cut sheet` row (a word or figure whose side is outside what holds it), no control's box past the window's side, and no
  table with the "Material" column heading whose "Sub, general" heading is gone from the window. The job's name in the title card and the foot
  line belong to contract 472S and are not counted here. A word whose middle is past the window's edge is in no row of the account at all, so the
  title card's "unknown" tag is also asked for by name wherever its "assumed" tag stands. Wanted: none, in every view. As the program stood the sheet cut "255 un",
  "General conditi", "238 li", "Subcontract 1", "480.0 hr" at the larger lettering (window group 4, 2026-12-25): it **must fail on the base**.

## What contract 473L2 added (call 487, point 5)

- **Line 16 is owed now.** The `OWED` allowance that printed it "not yet: part C" is out. Five tabs at most on one line, at 880 wide at the largest lettering.
  Worked by hand for the sample whole house: the row is Estimate, Budget, VIF list, Clashes and More. A tab is 22 units, 7 a letter and 6.2 a digit of its count
  (`sheet::tab_lines`): Estimate with three digits 96.6, Budget with two 76.4, VIF list with two 90.4, Clashes with two 83.4, More with none 64: 410.8 in all. The room at
  880 wide and x1.50 is 880 / 1.5 - 24 = 562.7 units: one line. With Mechanical and its caret on the fifth tab in place of More: 346.8 + 132.4 = 479.2: one line.
- **N9, the title card's marks stand on one line.** The box round the three marks ("values known", "assumed", "unknown") is 26 units high or less at every screen and step
  of lettering. Worked by hand: a mark is 11 px lettering in one line, under 20 units; broken as the picture of 2026-12-25 showed it ("3,575 / values / known") it is
  three lines, over 40.

## What contract 498S added: the window at a small size

Two sessions: **e**, a screen of 1024 by 792 (the window is 1024 by 720), and **f**, 720 by 792 (the window is 720 by 720), the first step of lettering; and
**p**, the estimate window made the least it is let be, 880 by 420, at the four steps of lettering.

- **F1, the house is fitted to the room the panels leave.** In e and f, in four views: as the job opens, after the key F, on the plan as it is come onto, and on
  the plan after F. The free rectangle is worked from the map's boxes (`float`), the card of what was said, its strip and the pointer's chip left out (they come
  and go). By hand at the first step: the clusters at the top are 40 high from 16, 8 clear, the next step's line 32 and 8 clear, so the room begins at 16 + 40 +
  8 + 40 = 104, less 8 = 96 at the line's own foot; the dock is 64 high and 16 from the foot, so the room ends at 720 - 80 = 640 (632 with 8 clear). At 1024 the
  rectangle is 16 to 1008 by 96 to 640, its middle 512, 368, and 5 in the hundred of it 49.6 by 27.2; at 720 it is 16 to 704 by 96 to 640, its middle 360, 368,
  and 5 in the hundred 34.4 by 27.2. On the plan the room for the card of a tool's fields is kept, with or without a tool in hand (call 250 point 3), and it is
  part of what the panels take: 104 units and 8 over the dock, so the plan's room ends at 640 - 112 = 528.
  The house's box is worked from the sample house by hand and not from the program: walls 40 ft by 28 ft from the job's zero, on the ground
  at 0; the hip roof's eaves 1 ft out all round at 19 ft, 6 in 12, so half of 30 ft in and 15 x 6 / 12 = 7.5 ft up its ridge is at 26.5 ft from (14, 14) to
  (26, 14); each corner put through the view the program says it has. Wanted: the box whole inside the rectangle, and its
  middle within 5 in the hundred of the rectangle's width and height of the rectangle's middle.
- **F2, the price keeps its word.** In every view of e, f and p's model window, a word "Price" or "Price so far" stands in the price's cluster on the figure's
  own line, and the figure has its dollar sign and its cents at every width (call 548: under 900 units wide it was in whole dollars, and the two windows read
  as two prices): the sample house's is "$468,909.98".
- **F3, the price is on the estimate's first screen.** In p at each step the lettering "Price" (or "Price so far") with the figure the recap has at its right
  edge is whole inside the sheet, above the foot line, with nothing scrolled; once the recap's own Price line is scrolled into view it is written once, not twice.
- **G at 1024 and at 720.** Lines 1 to 7, 10 to 13 and 15 are held in e and f as the job opens, and N7 in each of their views, at the figures the table has
  (line 1 at 85, as at 1366). At 720 the dock is its opener with Move and Delete, three things in place of the five or more line 5 looks for, and the opener reads
  "Tools" at a tool's 12; the size and the room of each are held as they are. What cannot be held: **N8 (a)** at 720, where Wall, Door and Window do not stand by
  name: the dock has 720 - 32 - 371 (the folded cluster) - 20 - 12 = 285 units beside the cluster and one tool by name asks 334 (`demos/waysw.md` point 5).
  Lines 8 and 9 are the colours, the same at every size; line 14 is held at 1366 and 1600, where a wall is picked; line 16 at 880 wide, in l and m.
