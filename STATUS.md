# Status

What is so now. One page, rewritten in place (`record/DECISIONS.md` call 238). How it
came to be so is the calls (`record/DECISIONS-index.md` finds one). What this file held
until it was cut on 2026-12-28 is the last section of `record/STATUS-history.md`, whole.

**As of 2026-12-29, the lead. Not a release candidate and not tagged.** The mark is a
real-world demo to a homeowner, an architect, a builder, a supplier and a subcontractor
(call 395).

**The finish line is fixed (call 547).** Three rounds of fresh judges on 2026-12-28
each broke the money path somewhere new, and "judges cannot break it" never closed.
There are no more open rounds and no new contracts. The line is `demos/five.sh`: one
made-up house, one job file, taken through the five parties at the command line, every
figure worked by hand in `demos/five.md`. **It passes: 80 checks, none failed.**

| Party | What the demonstration proves |
|---|---|
| Architect | The BIM file goes out (IFC4, no fault by IfcOpenShell) and comes into an empty job with the same walls, doors, windows and rooms, every value Assumed. A plan set as a PDF. Five clashes, two Known. |
| Builder | A thing found as drawn leaves the list to verify with exactly its dollars ($26,766.89, then $18,966.89, then $18,698.44). A clash turns from a question into a finding. The workbook's formulas come to the job cost. The database goes out and comes back and the job file is byte for byte the same. |
| Supplier | The sheet to quote has 42 rows and none of our prices. The yard's two quotes land beside ours on their lines; the builder takes one and the job cost moves $14.00. |
| Subcontractor | A plumber's copy carries no cost and no price. Her price comes back named and dated, is left for the builder, is taken, and moves the job cost $19.65. An electrician's one Total is $442.91 over ours; awarded, it is in the price. |
| Homeowner | The price is every party's work added to the cent: $469,476.13. Its parts add up to it. No cost, overhead or profit is on the page or the PDF. |

## What is in the program now

**All seventeen mends of the third round are joined** (checkpoint d2f5a2f4, call 547):
542A to 542H and 542S, 543A, I, K, L, P, Q, R, 544T. On that tree: 285 test programs,
3,093 tests, none failed; 157 command-line demonstrations, none failed; the four gates,
licences and the port map pass; the sample house is ea720735ebadb007, as it was.

**A reading is not changed by the next reading** (call 551, 543M's first ruling): a
roof's eaves taped on site stay as taped when the overhang is taped after them, and
the reply says how much higher or lower the roof then is at the walls.

**The list to verify holds every dollar the estimate marks for its thing** (call 550,
543V's first ruling): the sample's ducts and cable, $3,779.31 on 36 lines, were marked
Assumed in the estimate and on no row. The list is 90 items, $30,546.20 on 116 lines.

**Window figures mended, each with its picture read** (calls 548, 549): the model
window says the price to the cent at every width (it read "$468,910" beside the
estimate window's "$468,909.98"); a roof plane under an allowance reads "Allowance
$3,756.59", not "Not priced"; the second window's price and a roof plane's tag carry
the Assumed mark, not colour alone; the window's reply after Carry lines has the
allowance, what is chosen and the difference.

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

- **Not accepted.** Everything since f6bc88ed (2026-12-21) is a checkpoint. Seven of
  the 74 window demonstrations and no commit's check have been run on the joined tree.
- **The five-party road is proven at the command line, not in the window.** The window
  has no way for a party other than the estimator to open their own work first.
- **Open money faults, known:** 543M's rulings 2 to 4 and its other pairs (a wall's
  ends, an opening's place and size); three of 543V's rulings (a door's hand carries all five of its
  lines; rows that do not say where; Unknown called Assumed at the recap); 542E's one gap (a window of
  another type where both are priced as one assembly asks no field question); an
  awarded bid's own line on the estimate does not say what is on rows of their own
  (542G); the window's side of 543L, 543R and 543I; the picture readers' list in
  `record/handoff/contracts/contract-545N.md` and `contract-545C.md`.
- **Both samples are told, truly, that their first-floor walls stand into the floor
  above**: `check` finds 2 things on the house we show.
- **The plan set's lettering overlaps** in 12 places on the sample's first floor.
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

| What | On | Result |
|---|---|---|
| Every crate's tests | the tree of d2f5a2f4 | 285 programs, 3,093 passed, none failed |
| Command-line demonstrations | the tree of d2f5a2f4 | 157, none failed |
| Gates, licences, port map | the tree of d2f5a2f4 | pass (669 items: 148 ported, 521 ours) |
| `demos/five.sh` | the tree of call 553 | 80 checks, none failed |
| Every crate's tests again | the tree of call 551 | 287 programs, 3,101 passed, none failed |
| Command-line demonstrations, gates, licences, port map again | the tree of call 553 | 160, none failed; pass |
| The window crate's 400 tests | 690581fd with call 548's change | pass |
| Window demonstrations, seven of 74 | eabe819f and the fix after it | `twoplansw`, `roofw`, `moneyw`, `outinw`, `fieldw`, `firstw`, `allowancew2` pass (the last after a mend to the window's reply) |
| Window demonstrations, the other 67 | dd061aa7 (before the join) | 65 pass on nine runners' machines; `gablew` passes here since. `quietw` and `vocab4w` each failed one line here on b50eec60, and both were the check's (call 552); their runs on the mended checks are owed |
| The commit's check (`tools/committed.sh`) | f6bc88ed | last pass; not run since |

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
| 12 | A fresh judge cannot break the money path | **Not so, and no longer the bar (call 547): `demos/five.sh` is.** Three passes, fifteen judges from the five seats, each broke it (calls 533, 538, 542); five more, on other roads, each broke the third (calls 543, 544). What a round breaks has held when judged again; each round finds new. |
| 13 | A hand estimate reproduced | Pending: only Patrick can place one. |

## The order of work (call 547)

1. The window figures a person sees first (contract 545N, by the lead, a point at a
   time, each with its picture read). Points 1 to 3 are done (calls 548, 549). Left:
   counts that are the count of what they head, one figure for the field's money, a
   rate's unit in its message, what was just drawn on the Takeoff view.
2. The rest of 543M and of 543V, and 542E's gap, by the lead (the first ruling of
   each is done, and `show` marks money as the estimate does: calls 550, 551, 553).
3. The window demonstrations and the commit's check on one tip. What fails is mended.
4. The samples mended so that `check` finds nothing on the house we show.
5. Then: accept that tip, tag the release candidate, ask Patrick for the ruling.
   What is held (533H, 533Z, 538Y, 500W piece C, 508S, 508D, 464W, 465W) stays a list.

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
