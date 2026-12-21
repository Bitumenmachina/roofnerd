# Status

What is so now. One page, rewritten in place (`record/DECISIONS.md` call 238): nothing is
added below, and what is no longer so is taken out. How it came to be so is the calls
in `record/DECISIONS.md` (`record/DECISIONS-index.md` finds one). What this file held until
2026-12-18 is the last section of `record/STATUS-history.md`, whole.

**As of 2026-12-21, the lead. The work is stopped at Patrick's word (call 443); whoever
builds next starts at "Stopped here" below. It is not a release candidate and it is not tagged.**
The mark to reach is a real-world demo to a homeowner, an architect, a builder, a
supplier and a subcontractor (Patrick, call 395); the measure is a trade that opens
the job and finds its own work right (call 403). The model, the arithmetic and the
files written out hold. What a stranger opens is not ready to show.

## What works, what works in part, what does not

**Works.** A fresh copy builds and both windows run. A PDF plan comes in, is scaled
from one dimension and is traced (walls, doors, windows, floor, room, roof). The
sample whole house prices in all sixteen divisions. Clashes are found and marked
finding or verify, and the VIF list is by dollars. Each trade is shown alone with the
house as glass. A thing from a maker's sheet is carried and its clash lights and
clears. A field measurement makes a value Known and the price moves. The workbook
(live formulas), CSV, the BIM file (IFC4, passed by an outside checker), glTF, and the
sheets for the yard, a subcontractor, the PM and the field are written. The yard's
sheet comes back filled in and its prices land.

**Works in part.** The sample whole house made as a job is made (830 lines from the
starter's 47 assemblies: materials by the piece, the sheet, the roll, the gallon and
the bag, waste where an estimator puts it, the framer's and the finish trades' hours,
three yards side by side) is behind `sixteen --assembled`. Its yard's sheet asks for
whole rolls, gallons and bags; its estimate says, under the price, what buying whole
adds and which materials, and each line says the waste it includes. A yard's price
list comes back read by its headings, the reply names the materials that moved the
job cost, and a price far off the one it replaces is held and said. A floor says
what its joists bear on and they are cut and counted there. Judges from the trades'
seats found its money right to the cent each time and found what each trade still
misses (below). The house `sixteen`
writes is still the one with nothing behind its lines. A new job starts
with the starter's assemblies and each tool on a priced pick; what is drawn comes out
as lines with quantities, and a price list brought in puts dollars on them (contract
400A: a checkpoint, not accepted). Seen across the lot in 3D its walls still read plain. The window brings in seven kinds of file; the command
line reads every kind. A subcontractor's sheet goes out with no place for his number.

**Not yet.** A way for any party but the estimator to open a job. A copy brought back
with who changed what (`record/PROPOSALS.md` 51). Orders, stock on hand and billing
(`record/PROPOSALS.md` 50). An installer. Items 9 to 12 of the release candidate judged
again.

## What was run, and on which commit

- **The whole check, with nothing building beside it, on f4701458 (2026-12-20):**
  every test passed (1,718: world 960, command line 169, sheets 8, BIM 131, roofing
  122, plans 233, files 11, bodies 84), the four gates, the licences, the window lock,
  the sample whole house as it was (880d9fd3c364b5f7), and 82 of 86 command-line
  demonstrations. `drywall`, `gable`, `shingle` and `taper` failed on one thing: each
  held a line's sheets rounded up on the line, which call 423 ended. Call 439 moved
  them to the line's share and the whole sheets on the yard's sheet, and the four
  pass, run alone, on the same programs. The port map was not run: BIMCraft's source
  is not on this copy.
- **The commit's check on f91c1d21: PASS** (166 test runs, built from what is in
  the commit). That commit changes the four demonstrations and the record, and no
  code. The whole check has not been run whole on it; it is at the next acceptance.
- **Accepted on f4701458** (call 439), each judged by agents that did not build it:
  - *A floor says what its joists bear on* (calls 428, 431, 434, 435, 437, 438).
    Judged four times from the framer's, the estimator's and the engineer's seats
    (`record/research/judgment-bearing-1220.md`, `judgment-bearing-mends-1220.md`,
    `judgment-bearing-round2-1220.md`, `judgment-410y4-1220.md`). The count and the
    lengths held every time, on rectangles, an L, a U and skewed walls worked by
    hand; what broke was how sure a figure reads at an edge, narrower each time,
    and each is mended with a test.
  - *Rows a yard can pull, part one* (contract 411D, calls 429, 432, 433): sheets
    exact on the line and whole at the order, tape by the roll, compound by the
    pail, paper by the roll, ready-mix by the whole yard, a note said once. Judged
    from a drywall subcontractor's, a yard's, the estimator's and a concrete
    finisher's seats (`record/research/judgment-411d-1220.md`): every claim held.
  - *A far-off price is held* (contract 410Y4, calls 436, 437): a price from a
    yard's sheet at twice the one it replaces or more, or half or less, is held and
    said, not taken; `--take-far` takes it; a heading that prices by the hundred or
    the thousand is not read as a price for one; a cost beside a price is not read
    for the price. Judged as the estimator, a yard's desk and the bookkeeper
    (`record/research/judgment-410y4-1220.md`, `judgment-437-1220.md`). The four
    heading mends of call 438 are tested by the lead and not judged: they go to
    contract 410Y5's judge.
- **Accepted before it:** on 5bf1aac5 (call 426) the estimate says what buying whole
  adds and a line its waste (411B), the price list coming back (410Y3); on ad0bab44
  (call 422) the yard's sheet buys whole (411A), its notes (411C), the roof's wood,
  waste and what a finisher buys beside the board (410C); on 3f6820a2 (call 417) the
  sample priced from the starter (399D), rows a yard can quote (402L), the tool card
  (406C), the finish trades' labor and the ceilings (410B), a unit price on the
  yard's sheet and its mend (410Y, 410Y2). What each judge found past its contract
  is in "What is not right".
- **Run by the lead on 3e919232:** `startw` whole (s1 to s10), the model's test of
  call 400, the window's 144 tests. No whole check.
- **Otherwise nothing after f91c1d21 has been run by the lead.** Two checkpoints rest on their
  workers' runs: 1a7b06de (contract 410D's starter rows: 1,135 tests of the model and
  the command line, 47 command-line demonstrations) and the commit of call 443
  (contract 400A: every test of the workspace, 1,872, passed on the worker's copy;
  `bringw` and `firstw` passed; `startw` passed s1 to s10 on its first script and s1
  to s7 on the script as it stands, whose last three points have no run).
- **The window demonstrations:** all 57 are owed on one commit. On the programs of
  b57f392d 28 of 57 passed and `gablew` failed twice (the Gable click did not take;
  not looked into); the run was stopped there (call 443). The move (call 397) and the
  rename (call 405) are accepted when all 57 have a result on one commit.
- Every acceptance before call 396 is in `record/STATUS-history.md` and the calls.

## The release candidate: the thirteen

None is complete with evidence on one commit.

| # | Item | Where it stands |
|---|---|---|
| 1 | A clean clone installs from the README | A fresh copy built on a fresh machine on 2026-12-18. The README's steps were last followed line by line on 2026-11-22. |
| 2 | Every import, each file picked from a list | Every kind at the command line. Seven kinds in the window. |
| 3 | A real plan PDF traced; the 3D house builds | `firstw` passes on a public-domain plan (a worker's run on the checkpoint). By its reading the traced house is sided and its roof priced whole; not yet read by the lead or a judge. |
| 4 | Clashes show their certainty; VIF by dollars | So: 11 in the sample house, 5 findings and 6 to verify. A fixture is said to clash with its own run (call 396, point 5). |
| 5 | A measurement makes a value Known; the price moves | `fieldw` passes. |
| 6 | A price per SF grows into line items | `d4` passes in the whole check; `d4w` passes. |
| 7 | The estimate sheet; three suppliers side by side | `pricew` not yet run on this tree. Three suppliers side by side was not looked at on 2026-12-18. |
| 8 | xlsx with live formulas, CSV, IFC4, three lenses | So at the command line. Not all of it from the window. |
| 9 | No software term on any screen | Failed three times on 2026-11-16. Not judged since. The seats of 2026-12-18 found more. |
| 10 | A veteran completes a whole-house takeoff cold | Passed once, on d20ac60 (2026-11-16). To judge again. |
| 11 | The visual judge passes every screen | Failed three times on 2026-11-16. Not judged since. |
| 12 | A fresh judge cannot break the money path | Four judges of 2026-12-19 and 20 worked where a yard's sheet comes back. What each mend claimed holds; the last still landed a yard's row totals, and prices by the thousand, as prices for one, on a note (call 425; contract 410Y4: such a price is held, not taken). Not judged whole since 2026-11-16. |
| 13 | A hand estimate reproduced | Pending: only Patrick can place one. |

## What is not right

- **What the judge of the first job found** (`record/research/judgment-400a-1221.md`,
  call 445), to mend before contract 400A is accepted: corner boards are counted on
  both walls of each corner (72 LF on a box that takes 36); every line of a room says
  its quantity rests on assumed wall heights, the flooring's too; a new job with
  nothing drawn opens its sheet on the starter's own unknown prices as open items.
  Left for the pass of words and look: a dozen words and messages, the open box read
  as a roof from low down, what a framer would add to the starter's rows.
- **Stopped by a worker for a ruling, and not ruled:** contract 410D's joist no yard
  stocks, the sample's own ceiling, and its roof priced with the new rows (call 441).
- **The sample whole house `sixteen` writes is not made as a job is made**; the one
  that is stands behind a flag and waits for what the trades miss in it (next
  lines) before `sixteen` is switched to it, once.
- **What each trade misses in the assembled sample** (calls 410, 418, 419 and 421,
  each from its seat's judge):
  - the framer and the roofer: no ceiling joist ties the rafters and nothing
    insulates over the top floor ("I would not send a truck"); second-floor joists
    span 28 ft in one piece; no drip edge, ice barrier or pipe boot; no stair
    (contract 410D, written: the ceiling, the roofer's rows, and a joist longer than
    lumber is stocked becomes a question);
  - the yard: studs, joists and rafters with no length, one header row for every
    wall, windows of six sizes as one row, one kind of gypsum board; screws by the
    lb and primer by the gallon where a counter pulls boxes and pails (no maker's
    page sells a box of board screws by weight: call 432);
  - the finish trades: no corner bead; solid hardwood on the first floor's slab over
    paper, where it wants a vapor retarder and plywood; tile on the framed floor
    with no backer board (contract 407A); an outside wall's inside face boarded
    floor to floor though the ceiling is a foot lower; trim, doors and the outside
    of the siding not priced as painted;
  - electrical is two receptacles and two lights; pipes have no size; ducts have
    no size (call 407; contracts 407A, 407E, 407P and 407H written, not issued).
- **What buying whole adds is said under the price and is not in it** (call 424: the
  makers of estimating programs round at the order, not on the estimate's lines); a
  job typed at the command line still rounds each line unless `exact` is written,
  and the reply does not say so.
- **Joists** (calls 431, 434 and 435): no figure gives the pieces by the length a
  yard stocks, and the lengths leave out the lap over a bearing (they say so); a
  joist of 28 ft or 40 ft in one piece is said with no word (contract 410D); a wall
  that ends free bears one joist it may not (its line is taken 6 in past its end);
  a wall that runs with the joists, named as a bearing, leaves the count Assumed
  though it is right; `carries` says no wall is drawn where a level has no
  elevation, in place of which walls it could not place; a refusal measures from
  the floor's level, not its underside; a 2 ft joist is counted at a jog in the outline, and a joist
  on a notch's edge as two; a joists line with no spacing or no "joist" in its
  name has no quantity and gives no reason; `measure` or `remove` that changes
  what a floor bears on does not name the floor; a Known figure's note prints
  under a priced line and not in `show`; the list to verify in the field has
  nothing on a bearing; no verb redraws a floor's outline; nothing names a
  bearing in the window.
- **What the judge of the yard's rows found past them** (call 433): the slab's
  concrete and gravel still round on the line, and a roof plane's sheathing has
  no waste (both in contract 410D); one row for two pours, rows with no size
  (the yard's rows, part two); a drywall subcontractor has no sheet, and the PM's
  sheet budgets the worked-out sheets against the whole ones bought (order of
  work, step 5); the finisher would order more compound than the maker's rate.
- **Marking a wall to come down while keeping its lines moves that wall's own
  figures and the rooms beside it, and the reply does not say so** (call 419: the
  sample's price moved by $13,659.64).
- **A yard's sheet coming back** (calls 425 and 436): a far price is now held
  (410Y4, not yet accepted). A first price with nothing to compare is still taken
  on a note. One yard's quote is compared only with that yard's last, so it can
  creep. Common spellings of a unit (SHT, RL, "sq ft") are refused, semicolons and tabs are
  not read, and a yard is told to write the sheet again (contract 410Y5, written, after 410Y4). A
  row of the yard's sheet made of no material cannot come back as one yard's quote.
- **A subcontractor cannot give a number back** (call 396, point 4), and a finish
  trade cannot be sent its scope: its lines are labor and material, and the
  subcontractor's sheet takes only lines of that cost type (call 414, B3).
- **Seven faults to look at and mend** (point 5): a fixture clashing with its own
  run; an electrical fitting in Division 15; one line with two quantities on one
  sheet; the Layers count; the count in "Next"; rows of 0 LF on the yard's sheet;
  a wall priced at $24.00 in the dress demonstration.
- **The estimate does not say what rides on questions still to verify** (point 6).
- **Words** (calls 297 and 396, point 7): part numbers in brackets, positions in
  decimal feet, runs in pieces, long messages; and on the screens, what the seats of
  2026-12-11 found and V2, V3, V5 and V6 still owe.
- **The BIM file** carries no materials and the program's old name, and loses how
  sure a value is when read back (point 8). What any written file says of the
  program that wrote it still carries the working name; call 409 changes it in one
  commit, just before `sixteen` is switched.
- **The tool card** is whole in every window (call 412). At 1024 by 696 with the
  largest lettering it and the dock cover a third of the plan; its hint wraps
  mid-phrase at the wide window; one tip of the dock is cut at one size.
- **The repository** is still called roofnerd; history is 1.76 GB and is not
  rewritten (call 237); five old branches wait for Patrick's hand (call 404).
- **The window is behind the command line**: it does not bring in DXF, TIFF, LAS, LAZ,
  E57, marks on a PDF, a maker's model, the database or the field's sheet, and does
  not write out BCF, glTF, the field's sheet, the database or the cabinet rules.
- **The look**: section G of `docs/VISUAL.md` still fails by the judge's eye at lines 3,
  8, 12, 15 and 16; the estimate window is red on every unpriced line and cuts words
  at the largest lettering (layout part C); the layout's judge left 28 lesser
  findings (call 274). Patrick has not seen this layout judged.
- **Each trade reads too little of its own work in the window**: no wire size, no
  devices to find, no stud or joist size on the frame (call 295; piece R).
- Three of the window's files are over 2,000 lines (`panels.rs`, `scene.rs`,
  `tools.rs`).
- `roomlinew` passes only on a second run; its figure is at its edge (owed: measure
  inside the wall's width).
- Neither wall finder turns a phone scan or a crowded plan into walls by itself.
- The fuller list as it stood on 2026-12-17 is in `record/STATUS-history.md`.

## Stopped here (2026-12-21, call 443)

The work goes gate by gate (Patrick, call 444): at the end of each step below the lead
says what is so and waits for his word. The work is narrowed to the demo (call 441): the sample is not deepened until the
first job is dressed and priced. Next, in order, one piece accepted before the next:

1. Contract 400A. Done at gate 1 (calls 444, 445): the drawn wall is sided and reads
   so with the house in view; a type says its size once; `startw` passes whole, run
   by the lead on 3e919232; judged from the homeowner's, the builder's and the
   framer's seats. Owed before it is accepted: the judge's three mends (above).
2. The whole check and the commit's check with nothing beside them, then every
   window demonstration on that one commit. That accepts 410D's rows, 400A, the
   move and the rename together.
3. Contract 440S1 (a subcontractor's bid request and his bid), which is written.
4. `sixteen` switched to the assembled sample, once; one pass of words and look.

## The order of work (calls 396, 403 and 410)

1. The tree, the record and the name cleaned: done (calls 397, 398, 405).
   Owed to it: every window demonstration run on one commit of the renamed tree
   (stopped at 28 of 57: see "What was run").
2. One demo house everything works on, believable trade by trade, each judged from
   its seat. Done and accepted: priced from the starter (399D), rows a yard can
   quote (402L), the finish trades' labor and ceilings (410B), a price brought back
   that is far off is said (410Y, 410Y2), the yard's sheet buys whole and says what
   is on work not new (411A, 411C), the roof's wood, waste and what a finisher buys
   (410C), the estimate says what buying whole adds and a line its waste (411B), the
   price list read by its headings (410Y3), a floor says what its joists bear on
   (calls 428 to 438), rows a yard can pull, part one (411D), a far-off price is
   held (410Y4). A checkpoint, not accepted: the ceiling under a roof and the
   roof edges in the starter (410D; three of its points wait for a ruling, call 441). Then names with sizes and a material on
   every row; the sample names its bearing. Then rooms, electrical,
   plumbing and HVAC (call 407). Then the words inside written files (call 409) and
   `sixteen` is switched to it, once.
3. The first job ends in a dressed house with its lines (call 400; contract 400A):
   a checkpoint, not accepted (calls 442, 443). **This is the next work.**
4. The seven faults; the estimate says what rides on questions.
5. A subcontractor's number comes back: decided (call 440: a bid request goes out, a
   bid stands beside the estimate; award is the part after). Contract 440S1 is
   written and is issued when a worker's seat is free.
6. The words of the lists and the sheets written out.
7. The five seats judged again; then call 379's order where it was left (M5c on),
   and items 9 to 12.

## What only Patrick can give (nothing waits on it)

The five other branches deleted on the repository's branches page (he said delete,
call 404; this session's access cannot). A sanitized hand estimate in
`refs/` (item 13); a sanitized PDF with his own measured marks (Q36); a real LAZ and a
real E57, sanitized; the production ruling, after the tag.

## How the work is run

`CLAUDE.md` has the rules and the seats. `record/handoff/README.md` has how a worker and a
judge are briefed. Two working copies at most are built in at once, and never while a
window run holds the lock. The whole check and the commit's check are run with
nothing building on the machine, a worker's build included, and not beside the
window demonstrations (call 415).
