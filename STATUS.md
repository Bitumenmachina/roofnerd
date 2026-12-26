# Status

What is so now. One page, rewritten in place (`record/DECISIONS.md` call 238). How it
came to be so is the calls (`record/DECISIONS-index.md` finds one). What this file held
until it was cut on 2026-12-25 is the last section of `record/STATUS-history.md`, whole.

**As of 2026-12-26, the lead. It is not a release candidate and it is not tagged.** The
work runs without gates (Patrick, call 452), the glaring first (call 455). The mark is a
real-world demo to a homeowner, an architect, a builder, a supplier and a subcontractor
(call 395).

**Who is working** (calls 459, 471, 476). Builders, runners and judges are cloud sessions
that hand a difference back to the branch (`record/handoff/diffs/`); the lead reads
it for what it takes away, joins it with the others, runs it, rules and commits.
- **In today, as checkpoints, pushed** (calls 499 to 502 have each one's rulings):
  seven forms compared with BIMCraft's (493F); a partition taken off as one (475W);
  a yard prices each size, both parts (469Y2, 469Y2b); the estimate window's figures
  (490E); a run's fitting picked and a run given a size (496T); and all six mends of
  what three fresh judges found: a bid back (499B), a copy back says what it changed
  (499C), mounting heights (499M), the homeowner's page (499O), the plumber's and the
  architect's page (499P), a roof and its walls (499R).
- **Handed back, to join next** (three window pieces): the next step and its count
  (473M); the estimate window's second part (490E2); everything out of and into the
  window (498X).
- **Out, building:** a picked thing shows its figures (472F); drawn as it is priced
  (496D); what a copy carries of the builder's costs and other parties' prices
  (499Y); the bid request a subcontractor is sent (501F).
- **Written, held for a file to come free:** what the program says (490S); a wall's
  size on the drawing (495L); a legend (495K); one count of what the price leaves out
  (495N); a small window (498S); what a runner read in the window (500W, three
  pieces); 464W (two pieces), 465W (four). **To write:** 488F with the samples' one
  move; the tables in the window.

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
writes the older one. A new job starts priced. A subcontractor's bid request goes out
and his bid comes back beside the estimate, is awarded or declined. A yard's sheet
goes out by size and its prices come back by size. A party's copy comes back with
what it changed, who changed it and what it does to the price, and what both changed
is left for a hand. The window brings in seven kinds of file and writes out fewer
than the command line. All of these are checkpoints, not judged since they changed.

**Not yet.** A way for any party but the estimator to open a job in the window.
Orders, stock on hand, billing. An installer. Items 9 to 12 judged fresh.

## What is not right, worst first (calls 452 to 502 have each ruling)

- **Nothing since f6bc88ed is accepted.** Everything since is a checkpoint.
  5ccf93c8 is the last commit that passed the whole check and the commit's
  check (call 499); the nineteen pieces joined since were each run with the
  others they were joined with (below), and the tip has had neither check.
- **The whole check did not run the command line's and the window's own tests**
  (call 500): it asked each crate for a library, cargo refused the two that have
  none, and the check hid the refusal. Mended (6a9da9ef); the whole check has not
  been run since. The commit's check did run them. One test was red on the branch
  from 54d764e6 to 3a4920fe for that reason (a name spelled in a string).
- **The window demonstrations**: twelve were run on 4c000a9d's program and passed
  (call 500). No full pass on one commit since f6bc88ed; `teeoffw` and
  `allowancew2` have expectations moved today and have not been run.
- **What a runner read in the window** (`record/research/window-read-1226b.md`,
  contract 500W): a door's and an opening's size is not said where it is picked;
  things are drawn that the estimate does not price the same way; messages cut
  short.
- **What the eight runners read from the seats** (call 495): messages cut
  mid-sentence and two that disagree; two counts of what is not priced in one
  window; a length on the drawing that is not the length typed; shingles that read
  as speckle, a copper roof drawn grey, a window on plan a solid bar; no legend;
  Import on an empty folder says to look in a folder and lists none. Each is a
  piece out or held.
- **A copy sent to a yard holds the builder's costs and the other yards' quotes**
  (call 499; 499Y, out). Not to be sent to a real party until it is in.
- **The bid request** carries the builder's working notes, quantities to four
  places and names a roofer does not use; a fixture piped to two systems would be
  priced on two requests (501F, out). Not to be shown to a subcontractor until it
  is in and the bid is judged a seventh time.
- **Left by today's builders** (calls 501, 502): a yard's rows and the job's lines
  can differ by cents at four places; a size typed twice at two certainties makes
  two types; the window does not say "too tall" of a mounting height, counts an
  allowance with no figure, and its Roof tool does not name the sides with no
  wall; a roof and a level cannot share a name; the job holds no builder's name
  for the homeowner's page; a thing moved in a copy does not bring what is joined
  to it.
- **Still so from call 490's reading:** the electrician has no panel or circuits
  to see and the framer a mass of studs: not taken.
- **A door's swing** is drawn on plan (not judged); in 3D which way a door opens
  is weak, and no tool of the window draws an opening.
- **A first job in the window**: a drawn wall's tag gives its center line's length
  where the face's was typed. The count of steps goes down when work is added
  (473M, handed back).
- **The window, by seat** (calls 472, 473, 475, 490). A reader would not open it
  on its looks; five of section G's sixteen lines fail. A picked thing does not
  show its figures, a picked window no width, height or sill (472F, 464W).
- **The words fail the deliverable's item 9** (calls 465, 490): 33 places speak
  the machine's words, 29 things have two names, 12 units are not the trades' way.
- **The sample is not believable.** `sixteen` is the older house with every figure
  Known; the assembled one is behind a flag; rooms sum a cent off their total; a
  conduit elbow is priced under division 15. One move of the samples, last, with
  the roof's height taken at the plate (call 499).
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
- **The lead, in a second copy, each join of today** (calls 499 to 502): the
  build; the port map (622 public items); every test of the model, the command
  line, the files and the window's own; 16 to 27 command-line demonstrations a
  join. All pass, after one expectation moved by a written call each time. Not
  the whole check, not the commit's check, no window run.
- **Window demonstrations on 4c000a9d's program:** three here and nine by a cloud
  runner, twelve of twelve passing (calls 499, 500).
- **Three cloud judges on 11250c65** (call 499): the bid a sixth time, four
  command-line pieces, one file for every party. Notes in
  `record/research/judgment-*-1226.md`. Their findings are the six pieces now in.
- **Eight cloud runners on clean clones of dd192515** (call 495): the README
  installed as written eight times; 66 window demonstrations, 60 passed first
  run, one on its second, five failed on their own stale lines (all since mended).
- Earlier runs are in calls 474 to 495.

## The release candidate: the thirteen

None is complete with evidence on one commit. The review's finding, then the lead's.

| # | Item | Where it stands |
|---|---|---|
| 1 | A clean clone installs from the README | Twelve cloud runners followed it line by line: each line worked; the machines were not bare (rustup was there). Not yet a pass of the whole check from a clean clone. |
| 2 | Every import | So at the command line (the review); seven kinds from the window (498X, handed back). An aerial image not tried. |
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

1. Join the pieces out as they come, each built and tested with the others.
2. Issue each held piece as its files come free.
3. The whole check, the commit's check and every window demonstration on one
   commit; a second reading of the pictures by seat.
4. The samples' one move: `sixteen` becomes the assembled house.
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
