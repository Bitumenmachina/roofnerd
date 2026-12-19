# Status

What is so now. One page, rewritten in place (`record/DECISIONS.md` call 238): nothing is
added below, and what is no longer so is taken out. How it came to be so is the calls
in `record/DECISIONS.md` (`record/DECISIONS-index.md` finds one). What this file held until
2026-12-18 is the last section of `record/STATUS-history.md`, whole.

**As of 2026-12-18, the lead. It is not a release candidate and it is not tagged.**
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
no price. The yard's prices come back on a job made from the starter's assemblies and
not on the sample whole house, whose lines have no materials behind them. The window
brings in seven kinds of file; the command line reads every kind. A subcontractor's
sheet goes out with no place for his number. Electrical runs have no wire size.

**Not yet.** A way for any party but the estimator to open a job. A copy brought back
with who changed what (`record/PROPOSALS.md` 51). Orders, stock on hand and billing
(`record/PROPOSALS.md` 50). An installer. Items 9 to 12 of the release candidate judged
again. One name through the repository and the code.

## What was run, and on which commit

- **The whole check** (`tools/check.sh`) passes on the tree of call 397 (2026-12-18,
  the program at the root): 1,614 tests, 82 command-line demonstrations, the three
  gates, licences, the window's lock; the sample whole house is 880d9fd3c364b5f7. It
  passed with the same counts on ce4d336c, the commit before the move, and each
  demonstration's output is the same before and after. The port map was not run:
  BIMCraft's source is not on this machine.
- **The commit's check** (`tools/committed.sh`) passes on 8ba37c0e, the commit of the
  move (154 test runs). The commit after it changes documents and one path in
  `tools/index.sh` (call 398).
- **2026-12-18, a fresh copy at e1fae889**: both programs build; the sample house's
  checksum is as it has been; the command line was walked verb by verb.
- **Window demonstrations of 2026-12-18**, each alone, by `tools/window-run.sh`:
  on the build of e1fae889 `firstw`, `buildw`, `dressw`, `tradesw`, `carryw`,
  `fieldw`, `pricew`; on the build of cb7fcdbf `bringw`, `clashw`, `d4w`,
  `layoutsw`, `itemsw`, `foundw`, `twoplansw`. All fourteen passed on a first run.
  The other window demonstrations were not run that day.
- The other window demonstrations have not been run since the move.
- The last run of every window demonstration, and every acceptance before call 396,
  are in `record/STATUS-history.md` and in the calls.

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
- **The sample whole house is not made as a job is made now**: no materials, no price
  list, no labor split; the yard's sheet from it cannot come back (point 3).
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
  `buildos` since call 405. Not yet accepted: the commit's check and the window
  demonstrations on the renamed tree are owed. What a written file says of the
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

## The order of work (call 396)

1. The tree and the record cleaned (contract 395N, N2): done (calls 397, 398) but for
   the window demonstrations on the moved tree, which are running.
2. One demo house everything works on: the sample remade from the starter's
   assemblies.
3. The first job ends in a dressed, priced house.
4. The seven faults; the estimate says what rides on questions.
5. A subcontractor's number comes back.
6. The words of the lists and the sheets written out.
7. The name through the code (N1), once Q44 is answered.
8. The five seats judged again; then call 379's order where it was left (M5c on),
   and items 9 to 12.

## What only Patrick can give (nothing waits on it)

Answers to Q44 (the name), Q45 (a repository of its own), Q46 (a job written out as
one page any party opens), Q47 (the other branches). A sanitized hand estimate in
`refs/` (item 13); a sanitized PDF with his own measured marks (Q36); a real LAZ and a
real E57, sanitized; the production ruling, after the tag.

## How the work is run

`CLAUDE.md` has the rules and the seats. `record/handoff/README.md` has how a worker and a
judge are briefed. Two working copies at most are built in at once, and never while a
window run holds the lock.
