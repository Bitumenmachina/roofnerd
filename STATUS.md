# Status

What is so now. One page, rewritten in place (`record/DECISIONS.md` call 238). How it
came to be so is the calls (`record/DECISIONS-index.md` finds one). What this file held
until it was cut on 2026-12-25 is the last section of `record/STATUS-history.md`, whole.

**As of 2026-12-28, the lead. It is not a release candidate and it is not tagged.** The
work runs without gates (Patrick, call 452), the glaring first (call 455). The mark is a
real-world demo to a homeowner, an architect, a builder, a supplier and a subcontractor
(call 395).

**Nothing has been accepted since f6bc88ed (2026-12-21).** Everything in since is a
checkpoint: built, tested in part, read by the lead, not yet run whole and not yet
judged. Patrick asked on 2026-12-27 why the work was not moving forward; that is
why. **No new piece is issued until the last piece out is in and one commit has
passed the whole check, the commit's check, every window demonstration and fresh
judges** (call 512). The one exception (call 515) was what the window runs of
2026-12-27 found against a ruling, the sample's slab at its walls' center lines:
both its pieces are in. **Everything out is in. The acceptance pass is what is
running now.**

**Who is working** (calls 459, 471, 476). Builders, runners and judges are cloud sessions
that hand a difference back to the branch (`record/handoff/diffs/`); the lead reads
it for what it takes away, joins it with the others, runs it, rules and commits.
- **In since 2026-12-26, as checkpoints, pushed** (calls 499 to 511 have each one's
  rulings): thirty-eight pieces. The six mends of what three fresh judges found (a
  bid back, a copy back, mounting heights, the homeowner's page, the plumber's and
  the architect's page, a roof and its walls); a partition taken off as one; a yard
  prices each size; the estimate window's figures, both parts; the next step and
  its count; everything out of the window and into it; a picked thing shows its
  figures; the bid request a subcontractor is sent; what a copy carries of the
  builder's costs and other parties' prices; drawn as it is priced; a door and an
  opening say their size; two window scripts a door's hand left behind; a wall's
  size on the drawing; a legend for every colour and mark; the command line's
  replies in the trades' words; one count of what the price leaves out; and **one
  wall, one length and one area** (call 511): an outside wall is read at its
  outside face on every list, a roof holds its overhang and its height above
  plate, the sample's roof meets its walls, a room says its clear size, the price
  names its builder. Since: **the window at a small size** (498S, call 514),
  **things drawn so a trade knows them** (500W piece B, call 515), and **one card
  for a tool, and what the program says** (490S, call 517). The lead's own: a
  room keeps its name before its size; a door nobody has said the hand of has no
  pull in 3D (call 516); a room's size on the plan reads as a dimension does
  (call 518); a card has a Work row only where something is under it (call 519);
  the window kit waits on frames where it waited on the clock (call 520).
- **In, 2026-12-27 and 28, checkpoints** (488F piece 2a, calls 521 and 522;
  piece 2, calls 523 and 531; 518W, call 530): an outside wall's lines read
  its outside face and its all-in rate is over the area its panel is headed
  by; a foundation wall's concrete, forms and bars stay on its center line,
  as published practice has it. **Every floor laid by its walls goes to their
  outside face**, slab or framed (Patrick, call 455): the sample's slab and
  second floor are 40.5 by 28.5 ft, 1,154.25 SF. The sample's own drawing
  mistakes are mended and its hard clashes are 5, each two trades in one
  place (11). A thing is **placed** on every screen (it was "set down");
  lumber and countertop (timber, worktop). The sample moved once: `sixteen`
  ea720735ebadb007, $468,909.98.
- **Out: nobody builds.** Nine runners have all 74 window demonstrations on
  the tip's code (6fb19b0b). The builder of piece 2 may still send a small
  difference from its own window runs.
- **Written, held until the acceptance:** what the window says (500W piece C,
  to C26); the estimate window as an estimator and a homeowner read it (508S,
  29 points); work to demolish taken off apart and priced (508D); 488F piece
  3; 464W (two pieces); 465W (three more). **To write:** the tables in the
  window.

## What works, what works in part, what does not

**Works** (the review ran each): a fresh copy builds and both windows run. A PDF plan
comes in, is scaled and traced (walls, doors, windows, floor, rooms, roof) and the
house stands in 3D, sided and roofed. A price list comes in and the estimate prices;
ten lines worked by hand matched to the cent. A typed field measurement makes a value
Known and the price moves in the second window. Clashes read finding or to verify and
the VIF list is by dollars. The workbook recalculates to the program's price in
another program; the BIM file passes an outside checker; every kind of file the rules
name comes in at the command line.

**Works in part.** The sample whole house made as a job is made stands behind
`sixteen --assembled` (830 lines from the starter's 47 assemblies); `sixteen` still
writes the older one (call 505 decides the move; 488F builds it). A new job starts
priced. A subcontractor's bid request goes out with whole quantities and his trade's
names, and his bid comes back beside the estimate, is awarded or declined. A yard's
sheet goes out by size and its prices come back by size. A party is sent the takeoff
alone unless the builder says costs or price go with it, and never another party's
price; its copy comes back with what it changed, who changed it and what it does to
the price. The window brings in and writes out every kind of file the command line
does. A picked wall, door, opening, footing, floor or roof shows its figures. All of
these are checkpoints, not judged since they changed.

**Not yet.** A way for any party but the estimator to open a job in the window.
Orders, stock on hand, billing. An installer. Items 9 to 12 judged fresh.

## What is not right, worst first (calls 452 to 508 have each ruling)

- **Nothing since f6bc88ed is accepted.** Everything since is a checkpoint.
  5ccf93c8 is the last commit that passed the whole check and the commit's
  check (call 499); the thirty pieces joined since were each run with the others
  they were joined with (below), and the tip has had neither check.
- **A wall's panel shows its all-in rate without naming the face it is worked
  on**, and explains a quantity as "face area is on its centerline" under a
  head that says "Outside face" (508S 24, held).
- **A refusal does not say what is wrong on its one line**: "Can't price it by
  that: wall 1 cost line ...", the reason behind More (calls 526, 528; 508S
  17, held).
- **A total does not add to its rows as written**: walls of 31, 17, 31 and 17
  LF total 95.99; a wall to demolish is in "Walls, total" unsaid (508S 18,
  19, held). The rooms' total is mended (call 531).
- **The top bar and the next step cannot be read**: "5 VIF, the whole price",
  "2 drawn, no line"; "Draw the walls" on a house with walls and a roof; one step
  at 3 of 9 and again at 4 of 9 (500W piece C, held).
- **Things drawn wrong** (500W piece C, held): a wire drops over a receptacle's
  face; eave and rake trim do not close at a corner and a bright stripe shows
  with Trim off; a clash shows only once a thing is picked; a "Saved" chip
  stands over a "Not saved" card.
- **The estimate window is a machine's**: open items cut mid-sentence and in
  coordinates, notes of what the program has not built, a recap of paragraphs,
  quantities to four and nine places; a new job's sheet has no Estimate, and
  a price that leaves something out does not say so at its head (508S, sixteen
  points; 465W; held).
- **Demolition**: a wall to demolish is counted in the takeoff's walls with no
  mark and nothing prices its removal (508D, held; published practice searched).
- **A small window**: at larger lettering and in a narrow window controls
  move, and the two windows overlap at 1920 and 1366 wide (500W piece C, held).
- **The bid and the copy are not judged since they changed** (501F, 499Y): not
  to be sent to a real party until a fresh judge has tried each. The window
  does not yet ask what goes with a copy; it sends the takeoff alone.
- **Left by today's builders** (calls 501 to 507): a yard's rows and the job's
  lines can differ by cents at four places; the window does not say "too tall"
  of a mounting height and counts an allowance with no figure; a roof and a level
  cannot share a name; the model holds no rough opening; a swing marked Known
  reads "not yet checked" and "checked on site" in one line; a three-tab roof is
  drawn as laminate.
- **Still so from call 490's reading:** the electrician has no panel or circuits
  to see and the framer a mass of studs: not taken.
- **A door's swing** is drawn on plan and its hand said two ways on its panel
  (not judged); no tool of the window draws an opening.
- **The window, by seat** (calls 472, 473, 475, 490). A reader would not open it
  on its looks; five of section G's sixteen lines fail. A picked thing does not
  show its figures, a picked window no width, height or sill (472F, 464W).
- **The words fail the deliverable's item 9** (calls 465, 490): 33 places speak
  the machine's words, 29 things have two names, 12 units are not the trades' way.
- **The sample is not believable.** `sixteen` is the older house with every figure
  Known; the assembled one is behind a flag; its labor and fabrication read
  "None" beside its price (508S 22). Its slab, its clashes, its rooms' total
  and its conduit elbow are mended (call 531).
- **The starter**: 110 material rows carry no waste; a typed count reads Known on
  a thing that is Assumed (452D). The sheet's "net area" is still center line
  where finishes are priced on the face.
- **Mounting heights and crew rates** are not in the window.
- **Left by the clash piece**: carrying a thing marks clashes without seeing
  through the house; the Clashes switch says "switched off" while marks stay on
  the Clashes tab; marks above a cut level still show.
- **The code**: 47 functions over 200 lines, files named for a call, no check on a
  push. The record is larger than a session can read.
- **The repository** is still called roofnerd; five old branches wait for
  Patrick's hand (call 404).

## What was run, and on which commit

- **Accepted, on f6bc88ed (2026-12-21):** the whole check PASS (1,728 tests), the
  commit's check PASS, each of the 58 window demonstrations has a pass (call 447).
  It is the last commit with all three.
- **The lead, on 5ccf93c8:** `tools/check.sh` whole, 2,019 tests and 116
  command-line demonstrations, none failed; the commit's check PASS (208 test
  runs). The last commit that passed both (call 499).
- **Between them** (calls 515 to 520): 9293dad7, b3bf87fe, fe244454 and
  de00d3b9 were each run in parts, none failing at the end, and three rounds
  of runners read the window demonstrations; the kit every window
  demonstration uses changed on the way (call 520).
- **On the join of 488F piece 2a, 635f00ce** (calls 522, 525): 281 steps,
  none failed, after one mend (`crew`, hand figures the piece left behind):
  the build; the window's tests, 399; every other crate's; the model's whole
  suite; every command-line demonstration; the four gates, the licences, the
  port map. In parts, not as one run. **Nine runners, all 74 window
  demonstrations on it** (calls 529, 531;
  `record/research/window-read-1227d.md`): the README built nine times as
  written; **70 pass**, two of them only on a second run (`gablew`,
  `screensw`: cause not proven, watched). The four that failed twice were
  scripts two joins left behind, not the program (`boxesw`, `quantityw`,
  `pricew`, `shapebenchw`: calls 524, 526 to 528); mended, and the first
  three pass here on their first run, with `twoplansw`.
- **On the join of 518W and 488F piece 2, 6fb19b0b** (calls 530, 531):
  before the commit, 42 steps, none failed: the build; the window's tests;
  the command line's and the other crates'; the pieces' own tests; every
  demonstration that carries a checksum. The model's whole suite, the rest of the
  command-line demonstrations, the gates and the port map are running here
  as this is written. The window demonstrations are with nine runners. **Neither the whole check as one run nor the
  commit's check has been run on it.**
- Earlier runs are in calls 474 to 522.

## The release candidate: the thirteen

None is complete with evidence on one commit. The review's finding, then the lead's.

| # | Item | Where it stands |
|---|---|---|
| 1 | A clean clone installs from the README | Twenty-one cloud runners followed it line by line: each line worked; the machines were not bare (rustup was there). Not yet a pass of the whole check from a clean clone. |
| 2 | Every import | So at the command line (the review) and from the window (498X, a checkpoint; `outinw` failed two lines, mended, not rerun). An aerial image not tried. |
| 3 | A real plan traced; the house builds | `firstw` passes on a public-domain plan. The review traced its own plan and met W3. |
| 4 | Clashes show certainty; VIF by dollars | So (the review). |
| 5 | A measurement makes a value Known; the price moves | So (the review, in the window). |
| 6 | A price per SF grows into line items | In as a checkpoint (an allowance is carried by choice, call 462 A); not judged. |
| 7 | The estimate sheet; three suppliers | So (the review; `d5w`'s picture read). |
| 8 | xlsx, CSV, IFC4, three lenses | So, but the PM's lens has W7; not all from the window. |
| 9 | No software term on any screen | Not judged since 2026-11-16. |
| 10 | A veteran completes a takeoff cold | Passed once, 2026-11-16. To judge again; B1 to B3 stand in the way. |
| 11 | The visual judge passes every screen | Not judged since 2026-11-16; five lines of section G fail. |
| 12 | A fresh judge cannot break the money path | **Not so**: the review broke it at W1, W5, W6, W7, W8. |
| 13 | A hand estimate reproduced | Pending: only Patrick can place one. |

## The order of work (calls 452 and 455)

By what a person would see wrong first. Each mend is proved red first, and each
hand-back is read for what it takes away before it is committed.

1. Read the nine runners' reports on 6fb19b0b and mend what fails; run the
   whole check as one run and the commit's check on that commit; fresh judges
   from the five seats.
2. **Nothing else is issued** (calls 512, 515) until one commit has passed the
   whole check, the commit's check and every window demonstration, and fresh
   judges have read it from the five seats. What fails is mended first.
3. Then the held pieces, one accepted before the next is issued.
4. The samples' one move, in three pieces (call 505): `sixteen` becomes the
   assembled house.
5. Fresh judges of the bid, the copy, the allowance and the pages; then items 9 to
   12 judged fresh on one commit; the tag; the production ruling.

## What only Patrick can give (nothing waits on it)

A sanitized hand estimate in `refs/` (item 13). The five other branches deleted on
the repository's branches page (call 404). A sanitized PDF with his own measured
marks (Q36). The production ruling, after the tag.

## How the work is run

`CLAUDE.md` has the rules and the seats. `record/handoff/README.md` has how a worker
and a judge are briefed. Two working copies at most are built in at once, and never
while a window run holds the lock. The whole check and the commit's check are run with
nothing building on the machine and not beside the window demonstrations (call 415).
