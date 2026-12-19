# Status

What is so now. One page, rewritten in place (`record/DECISIONS.md` call 238): nothing is
added below, and what is no longer so is taken out. How it came to be so is the calls
in `record/DECISIONS.md` (`record/DECISIONS-index.md` finds one). What this file held until
2026-12-18 is the last section of `record/STATUS-history.md`, whole.

**As of 2026-12-19, the lead. It is not a release candidate and it is not tagged.**
The mark to reach is a real-world demo to a homeowner, an architect, a builder, a
supplier and a subcontractor (Patrick, call 395). The program was walked that day on a
fresh copy and read from those five seats (call 396). The model, the arithmetic and
the files written out hold. What a stranger opens is not ready to show.

## What works, what works in part, what does not

From the walk (`record/research/walk-1218.md`) and the two judges of the five seats
(`record/research/seats-1218-A.md`, `record/research/seats-1218-B.md`).

**Works.** A fresh copy builds and both windows run. A PDF plan comes in, is scaled
from one dimension and is traced (walls, doors, windows, floor, room, roof). The
sample whole house prices in all sixteen divisions. Clashes are found and marked
finding or verify, and the VIF list is by dollars. Each trade is shown alone with the
house as glass. A thing from a maker's sheet is carried and its clash lights and
clears. A field measurement makes a value Known and the price moves. The workbook
(live formulas), CSV, the BIM file (IFC4, passed by an outside checker), glTF, and the
sheets for the yard, a subcontractor, the PM and the field are written.

**Works in part.** A first job from a plan stands up as a bare box, outline only, with
no price. The sample whole house is priced as a job is, with materials, labor hours
and three yards side by side, only behind `sixteen --assembled`; the house `sixteen`
writes is still the one with nothing behind its lines. The window
brings in seven kinds of file; the command line reads every kind. A subcontractor's
sheet goes out with no place for his number. Electrical runs have no wire size.

**Not yet.** A way for any party but the estimator to open a job. A copy brought back
with who changed what (`record/PROPOSALS.md` 51). Orders, stock on hand and billing
(`record/PROPOSALS.md` 50). An installer. Items 9 to 12 of the release candidate judged
again.

## What was run, and on which commit

- **The whole check** (`tools/check.sh`) on 80bab027 (2026-12-19, the crates and
  commands named buildos, the assembled sample house in): 1,621 tests, 83
  command-line demonstrations, the four gates, licences; the sample whole house is
  880d9fd3c364b5f7. One line was red in that run, the window lock's own check; run
  alone straight after, it passes (two workers were building beside the first).
  The port map was not run: BIMCraft's source is not on this machine.
- **Before and after the rename** (call 405): the whole check on 4b49ccc4 and on the
  renamed tree, built from nothing, give the same counts in every suite; with the
  name normalised 72 of 83 demonstration logs are the same bytes and 11 differ only
  in padding or a timing. One kept record moved, for a reason written down
  (`demos/sheetroad.sh`).
- **The commit's check** (`tools/committed.sh`) passes on 4af28221 (155 test runs).
  The commits after it change the record only.
- **Window demonstrations.** On the tree of call 397, before the rename, built at
  a056ef0e: fourteen passed on a first run (`benchw`, `boxesw`, `bringw`, `buildw`,
  `cabinetsw`, `carryw`, `clashw`, `d2`, `d4w`, `d5w`, `draww`, `dressw`, `fieldw`,
  `firstw`) and `cardw` failed twice (call 406; a fault of 2026-12-17). The run was
  stopped there for the rename. **On the renamed tree none has been run yet: every
  one is running now**, and that run is the proof still owed for the move and the
  rename both.
- **The assembled sample house** (`buildos sixteen <file> --assembled`, contract
  399D): the lead's own run of its test (7 of 7) and its demonstration (every point)
  passes; a judge that did not build it found the arithmetic right and fifteen
  faults, ruled in call 402; three were mended in two more rounds.
- Every acceptance before call 396 is in `record/STATUS-history.md` and the calls.

## The release candidate: the thirteen

None is complete with evidence on one commit.

| # | Item | Where it stands |
|---|---|---|
| 1 | A clean clone installs from the README | A fresh copy built on a fresh machine on 2026-12-18. The README's steps were last followed line by line on 2026-11-22. |
| 2 | Every import, each file picked from a list | Every kind at the command line. Seven kinds in the window. |
| 3 | A real plan PDF traced; the 3D house builds | `firstw` passes on a public-domain plan. The house it builds is a bare box (call 396, point 2). |
| 4 | Clashes show their certainty; VIF by dollars | So: 11 in the sample house, 5 findings and 6 to verify. A fixture is said to clash with its own run (call 396, point 5). |
| 5 | A measurement makes a value Known; the price moves | `fieldw` passes. |
| 6 | A price per SF grows into line items | `d4` passed in the whole check; `d4w` passes. |
| 7 | The estimate sheet; three suppliers side by side | `pricew` passes. Three suppliers side by side was not looked at on 2026-12-18. |
| 8 | xlsx with live formulas, CSV, IFC4, three lenses | So at the command line. Not all of it from the window. |
| 9 | No software term on any screen | Failed three times on 2026-11-16. Not judged since. The seats of 2026-12-18 found more. |
| 10 | A veteran completes a whole-house takeoff cold | Passed once, on d20ac60 (2026-11-16). To judge again. |
| 11 | The visual judge passes every screen | Failed three times on 2026-11-16. Not judged since. |
| 12 | A fresh judge cannot break the money path | No wrong money found since 2026-11-16; not judged whole since. |
| 13 | A hand estimate reproduced | Pending: only Patrick can place one. |

## What is not right

- **The first job ends in a bare, unpriced box** (call 396, point 2).
- **The sample whole house `sixteen` writes is not made as a job is made**; the one
  that is stands behind a flag (399D, calls 399 and 402) and waits for the starter's
  rows (402L) and the three trades (call 407) before `sixteen` is switched to it. Its
  electrical is two receptacles and two lights; its pipes have no size.
- **The Wall and Door cards run past the edge of a small window** since "Priced as"
  went on them (call 406; contract 406C is out).
- **The yard's sheet has rows a yard cannot quote**: windows of six sizes as one row,
  studs and joists with no length, allowances sent as stock (call 402).
- **A rafter count is shown with no mark** though it rests on what is assumed, where
  a stud count is marked (found in 399D's round 2).
- **A subcontractor cannot give a number back** (point 4).
- **Seven faults to look at and mend** (point 5): a fixture clashing with its own
  run; an electrical fitting in Division 15; one line with two quantities on one
  sheet; the Layers count; the count in "Next"; rows of 0 LF on the yard's sheet;
  a wall priced at $24.00 in the dress demonstration.
- **The estimate does not say what rides on questions still to verify** (point 6).
- **Words** (calls 297 and 396, point 7): part numbers in brackets, positions in
  decimal feet, runs in pieces, long messages; and on the screens, what the seats of
  2026-12-11 found and V2, V3, V5 and V6 still owe.
- **The BIM file** carries no materials and the program's old name, and loses how
  sure a value is when read back (point 8).
- **The name** is BuildOS (Patrick, call 403) and the crates and commands are
  `buildos` since call 405. Not yet accepted: the window demonstrations on the
  renamed tree are owed. What a written file says of the
  program that wrote it still carries the working name (call 246 point 5). The
  repository is still called roofnerd.
- **The repository**: the program is at the root and the record in one folder (call
  397); history is 1.76 GB and is not rewritten
  (call 237).
- **The window is behind the command line**: it does not bring in DXF, TIFF, LAS, LAZ,
  E57, marks on a PDF, a maker's model, the database or the field's sheet, and does
  not write out BCF, glTF, the field's sheet, the database or the cabinet rules.
- **The look**: section G of `docs/VISUAL.md` still fails by the judge's eye at lines 3,
  8, 12, 15 and 16; the estimate window is red on every unpriced line and cuts words
  at the largest lettering (layout part C); the layout's judge left 28 lesser
  findings (call 274). Patrick has not seen this layout judged.
- **Each trade reads too little of its own work**: no wire size, no devices to find,
  no stud or joist size on the frame (call 295; piece R).
- Three of the window's files are over 2,000 lines (`panels.rs`, `scene.rs`,
  `tools.rs`); five warnings of code never used.
- `roomlinew` passes only on a second run; its figure is at its edge (owed: measure
  inside the wall's width).
- Neither wall finder turns a phone scan or a crowded plan into walls by itself.
- The fuller list as it stood on 2026-12-17 is in `record/STATUS-history.md`.

## The order of work (calls 396 and 403)

1. The tree, the record and the name cleaned: done (calls 397, 398, 405), not yet
   accepted: every window demonstration on the renamed tree is running. What a
   written file says of the program that wrote it follows (call 246 point 5).
2. One demo house everything works on. The sample is priced from the starter's
   assemblies behind a flag (399D). Now: the starter's rows a yard can quote
   (contract 402L, out); then the house believable trade by trade, electrical,
   plumbing, HVAC (call 407), each judged from its seat; then `sixteen` is switched
   to it, once.
3. The card that says "Priced as" whole in every window (contract 406C, out).
4. The first job ends in a dressed house with its lines (call 400; contract 400A
   after 402L).
5. The seven faults; the estimate says what rides on questions.
6. A subcontractor's number comes back.
7. The words of the lists and the sheets written out.
8. The five seats judged again; then call 379's order where it was left (M5c on),
   and items 9 to 12.

## What only Patrick can give (nothing waits on it)

The five other branches deleted on the repository's branches page (he said delete,
call 404; this session's access cannot). A sanitized hand estimate in
`refs/` (item 13); a sanitized PDF with his own measured marks (Q36); a real LAZ and a
real E57, sanitized; the production ruling, after the tag.

## How the work is run

`CLAUDE.md` has the rules and the seats. `record/handoff/README.md` has how a worker and a
judge are briefed. Two working copies at most are built in at once, and never while a
window run holds the lock.
