# Status

What is so now. One page, rewritten in place (`record/DECISIONS.md` call 238). How it
came to be so is the calls (`record/DECISIONS-index.md` finds one). What this file held
until it was cut on 2026-12-28 is the last section of `record/STATUS-history.md`, whole.

**As of 2026-12-28, late, the lead. The work is stopped at Patrick's word ("Get to a
stopping point"). It is not a release candidate and it is not tagged.** The mark is a
real-world demo to a homeowner, an architect, a builder, a supplier and a subcontractor
(call 395).

**Nothing has been accepted since f6bc88ed (2026-12-21).** Everything in since is a
checkpoint. Nothing new is built until one commit has passed the whole check, the
commit's check, every window demonstration and fresh judges (call 512). That pass has
been run three times on 2026-12-28 and has failed at the judges three times:

| Pass | Commit | The whole check | Window demonstrations | Judges |
|---|---|---|---|---|
| 1 | b3975d51 | PASS, 2,723 tests | 72 of 74 (two stale checks) | five seats, each broke it (call 533) |
| 2 | a0682a87 | PASS, 2,802 tests | 74 of 74 | five seats, each broke it on new faults (calls 538, 539) |
| 3 | dd061aa7 | PASS, 2,918 tests, 140 demonstrations (call 545) | 72 of 74 on the runners' machines with one runner cut short: the two failures were the kit's and a script's, and both pass now; one line of `vocab4w` failed twice and is not traced | five seats and five further roads, each broke it on new faults (calls 542 to 544) |

What a round breaks is mended and has held every time it was judged again: seven mends
after the first pass, nine after the second, none came back. The money a judge works by
hand comes out to the cent. Each round the judges go further and find faults of the
same weight somewhere new. **Nothing is to be shown to a real party from this tip.**

## Where the work was stopped

The third pass broke in nineteen places; each is one contract
(`record/handoff/contracts/`) with its check written and failing first, built by a
cloud session that hands a difference back (`record/handoff/diffs/`). The lead reads
each for what it takes away, joins them on the branch's tip, proves the join and
commits one checkpoint.

| Mend | What a judge met | Where it stands |
|---|---|---|
| 542A | a second roof over the first is priced again | back, read, takes nothing away; in join A |
| 542B | a moved outside wall leaves the partition that ended on it short | back, read, takes nothing away; in join A |
| 542C | corner boards where a wall runs on past a corner | back, read, takes nothing away; in join A |
| 542D | a count typed by hand reads Known | back, read, takes nothing away; in join A |
| 542F | a receptacle raised comes off its circuit unsaid | back, read, takes nothing away; in join A |
| 542H | the owner's page after a change says figures that cannot be added | back, read, takes nothing away; in join A |
| 542S | the sample's own yard sheet, filled in, prices nothing | back, read, takes nothing away; in join A |
| 543P | a maker's sheet's "W x D x H" is read wrong; a placed item takes no price | back, read, takes nothing away; in join A |
| 543A | a plain house with one partition is refused a floor | back, read, takes nothing away; not joined |
| 542E | the field finds another thing than the one drawn | back whole after the stop (points 1 to 6, one gap in the sixth, in its notes); not read |
| 542G | a bidder's two added rows are in no figure of the bid | back, all points; not read; two slow test programs not run to their end |
| 543I | a BIM file with a wall's line cut opens as though whole | back whole after the stop; not read; its notes ask for rulings on the drawing-scale check |
| 543K | `check` says "checks out" of a roof 12 ft above its walls | back whole after the stop; not read; it moves the sample's printed estimate (a level on 44 headings) and warns on both samples' first-floor walls: to rule |
| 543L | taking the stud line off a wall drops its plates too | back whole after the stop (the command line; the window side not done); not read; it applies on 542D |
| 543Q | a prior estimate loses lines and takes markup as cost | back after the stop, point 6 in part; not read; its later tests were not run |
| 543R | a builder's own assembly sheet is not taken | back, all points; not read |
| 544T | `take` with the two files the wrong way round writes costs into a party's copy | back whole after the stop; not read; it adds two things to the saved job beyond its contract: to rule |
| 543M | a roof's measured eave height is thrown away by the next reading | written, not issued (it builds on 542E, which is back) |
| 543V | $3,779.31 of Assumed lines is on no row of the verify list | written, not issued (it builds on 542E, which is back) |

**Join A** is the eight marked so, staged on the branch's tip with one conflict
resolved and three edits of the lead's (`record/handoff/diffs/joinA-lead.md` says how
to make it again). It builds and the port map passes on it. Its tests were running
when the work stopped, so **it is not committed**: the branch's code is dd061aa7's.
Rulings the hand-backs asked for are in call 546. Every builder is stopped. The eight
marked "not read" came back at or after the stop and wait to be read for what they
take away (542E joins over join A with two small conflicts, its notes say).

**Written and not issued, for after the join** (call 545): **545N**, the window says
the figure, the count and the mark the sheet says (two prices on two windows, "Not
priced" on a roof the price carries an allowance for, "2 line items added" where
twelve went on); **545C**, seven figures the pictures caught that the model makes.
`record/research/window-sort-1228.md` sorts every window finding of the last two
rounds: 215, of which 99 are covered by a contract already written and 116 by none.

**Held until the acceptance:** a wall's inside face stops at the ceiling (533H); 71
smaller points (533Z); the yard's sheet as a yard can fill it (538Y); what the window
says (500W piece C); the estimate window (508S); demolition (508D); 488F piece 3;
464W; 465W; the tables in the window.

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


## What is not right, worst first

- **The money path breaks** wherever a fresh judge goes next (the table above). The
  nineteen mends are the known places; the fourth pass will say what is left.
- **The window is a machine's in places** (held: 500W piece C, 508S, 464W, 465W): a
  wall's panel does not name the face its rate is worked on; a refusal's reason is
  behind More; totals that do not add to their rows as written; a top bar and a next
  step that cannot be read; a wire over a receptacle's face, trim that does not close
  at a corner; open items cut mid-sentence; controls that move at larger lettering.
- **The words fail the deliverable's item 9** (calls 465, 490): 33 places speak the
  machine's words, 29 things have two names, 12 units are not the trades' way.
- **The look**: five of section G's sixteen lines fail; a reader would not open it on
  its looks (calls 472, 473, 475, 490).
- **The sample**: `sixteen` is still the older house with every figure Known; the
  assembled one is behind a flag (call 505 has the move, after acceptance).
- **Demolition** is counted in the takeoff's walls with no mark and no price (508D).
- **No verb changes a wall's type, length or height by design**; a room cannot be
  renamed (533Z point 59).
- **The electrician has no panel or circuits to see, the framer a mass of studs.**
- **The code**: 47 functions over 200 lines, files named for a call, no check on a
  push. The record is larger than a session can read.
- **The repository** is still called roofnerd; five old branches wait for Patrick's
  hand (call 404).

## What was run, and on which commit

- **Accepted, on f6bc88ed (2026-12-21):** the whole check, the commit's check and each
  of the 58 window demonstrations (call 447). The last commit with all three.
- **The first and second passes** are the table above (calls 533 and 538 have each
  count; `record/research/window-read-1228e.md` and `-1228f.md` the pictures read).
- **On the nine mends joined, before the checkpoint dd061aa7** (call 541): every test
  of every crate, 2,918, none failed (the model 1,553, the command line 305, the
  window 400, the plans 241, the BIM file 185, the files 16, the sheets, roofing and
  the bodies 218); sixty demonstrations; the gates, the licences, the port map.
- **The third pass, on dd061aa7** (calls 542 to 545). The whole check with the
  window's crate: PASS, 2,918 tests, 140 command-line demonstrations, the four gates,
  licences, the port map, the sample house unmoved. The commit's check: not run. Ten
  judges read (`record/research/judgment-*-1228c.md`, `-1228d.md`), each broke it.
  Nine window runners (`record/research/window-read-1228g.md`): groups 1 to 6, 8 and
  9 whole, 63 of 65; group 7 passed 7, failed one line of `vocab4w` twice (the Quotes
  table's title not seen) and was stopped with two not run. `gablew` failed for the
  kit (it clicked where a control had been; mended in `demos/window.sh`) and `moneyw`
  for a script a join had put back (call 544); both were run here after and pass.
- Earlier runs are in calls 474 to 541.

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
| 12 | A fresh judge cannot break the money path | **Not so.** Three passes, fifteen judges from the five seats, each broke it (calls 533, 538, 542); five more, on other roads, each broke the third (calls 543, 544). What a round breaks has held when judged again; each round finds new. |
| 13 | A hand estimate reproduced | Pending: only Patrick can place one. |

## The order of work (calls 452, 455 and 512)

1. Make join A again from its eight hand-backs and the lead's part, prove it (every
   crate's tests, the mends' demonstrations, the gates, the port map), and commit it
   as one checkpoint. Read 542G, 543R and whatever else came back; reissue what did
   not come back whole (the table above), 543M and 543V after 542E. Join those the
   same way. Then issue 545N and 545C on that tip.
2. The acceptance pass a fourth time: the whole check, the commit's check, all 74
   window demonstrations, fresh judges on the five seats and the five further roads.
   What a judge breaks is mended before anything else. **Nothing else is issued.**
3. Then the held pieces, one accepted before the next is issued.
4. The samples' one move (call 505): `sixteen` becomes the assembled house.
5. Items 9 to 12 judged fresh on one commit; the tag; the production ruling.

## What only Patrick can give (nothing waits on it)

A sanitized hand estimate in `refs/` (item 13). The five other branches deleted on
the repository's branches page (call 404). A sanitized PDF with his own measured
marks (Q36). The production ruling, after the tag.

## How the work is run

`CLAUDE.md` has the rules and the seats. `record/handoff/README.md` has how a worker
and a judge are briefed. The whole check and the commit's check are run with nothing
building on the machine and not beside the window demonstrations (call 415). A join is
staged on the branch's own tip, and every file it changes outside its hand-backs is
explained before it is committed.
