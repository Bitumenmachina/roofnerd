# Status

What is so now. One page, rewritten in place (`record/DECISIONS.md` call 238): nothing is
added below, and what is no longer so is taken out. How it came to be so is the calls
in `record/DECISIONS.md` (`record/DECISIONS-index.md` finds one). What this file held until
2026-12-18 is the last section of `record/STATUS-history.md`, whole.

**As of 2026-12-19, the lead. It is not a release candidate and it is not tagged.**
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

**Works in part.** The sample whole house made as a job is made (709 lines from the
starter's 43 assemblies: materials by the piece, the sheet, the roll and the gallon,
the framer's and the finish trades' hours, three yards side by side) is behind
`sixteen --assembled`. Three judges from the trades' seats found its money right to
the cent each time and found what each trade still misses (calls 410, 413, 414,
below). The house `sixteen` writes is still the one with nothing behind
its lines. A first job from a plan stands up as a bare box with no price. The window
brings in seven kinds of file; the command line reads every kind. A subcontractor's
sheet goes out with no place for his number.

**Not yet.** A way for any party but the estimator to open a job. A copy brought back
with who changed what (`record/PROPOSALS.md` 51). Orders, stock on hand and billing
(`record/PROPOSALS.md` 50). An installer. Items 9 to 12 of the release candidate judged
again.

## What was run, and on which commit

- **The whole check, with nothing building beside it, on 3f6820a2 (2026-12-19): PASS.**
  Tests 1,642 passed and none failed (the model 891, the command line 162, the
  workbook reader 8, the BIM file 131, roofing 122, plans 233, files 11, bodies 84);
  85 command-line demonstrations, none failed; the four gates; the licences; the
  window lock; the sample whole house as it was (880d9fd3c364b5f7). The port map was
  not run: BIMCraft's source is not on this machine.
- **The commit's check on 3f6820a2: PASS** (159 test runs, built from what is in the
  commit).
- **Accepted on that commit** (call 417): the sample house priced from the starter
  (399D), rows a yard can quote (402L), the tool card whole in every window (406C),
  the finish trades' labor and the ceilings (410B), a unit price on the yard's sheet
  and its mend (410Y, 410Y2). Each was judged by an agent that did not build it; what
  each judge found past its contract is in "What is not right".
- **The window demonstrations on the renamed tree: 16 of 57 passed, on the programs of
  75aec31c, and the run was stopped there** (`benchw`, `boxesw`, `bringw`, `buildw`,
  `cabinetsw`, `carryw`, `clashw`, `d2`, `d4w`, `d5w`, `draww`, `dressw`, `fieldw`,
  `firstw`, `fixes197w`, `fixes209w`). `cardw` passed on the programs of 649db394 (the
  lead's run; its pictures read by a judge). **No window demonstration has been run on
  the programs of 3f6820a2**: the window's price-list import changed in c6fe0524
  (`bringw` owed), and the starter's rows changed in 31a4452e (`pricew` and the
  demonstrations that count the starter's rows owed). The whole of the window run on
  one commit is the next evidence owed, and the move (call 397) and the rename (call
  405) are accepted on it.
- **Judged, not yet accepted** (call 418): contract 411A (the yard's sheet buys
  whole) is merged at 1a2af596: tests of the model, the command line, the workbook
  reader and the files crate, 1,078 passed and none failed; seventeen command-line
  demonstrations, none failed. Its judge found every claim to hold
  (`record/research/judgment-yardwhole-1219.md`). It is accepted when the whole check
  and the commit's check pass on a commit that holds it, with nothing building beside
  them. What the judge found past the contract is two contracts: 411C (the Note says
  what of a row is on work that is not new; a row quotes the lines that have a
  quantity and says what it left out; a counter's spellings of a unit; out with a
  worker) and 411B (the estimate says what buying whole adds, and does not add it to
  the price; written, issued after 411C).
- **Every window demonstration is being run on the programs of 1a2af596**, one at a
  time, each waiting for any build on the machine to be gone. Seven have a result and
  all seven passed: `benchw`, `boxesw`, `bringw`, `buildw`, `cabinetsw`, `cardw`,
  `carryw`.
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
| 6 | A price per SF grows into line items | `d4` passes in the whole check; `d4w` passes. |
| 7 | The estimate sheet; three suppliers side by side | `pricew` not yet run on this tree. Three suppliers side by side was not looked at on 2026-12-18. |
| 8 | xlsx with live formulas, CSV, IFC4, three lenses | So at the command line. Not all of it from the window. |
| 9 | No software term on any screen | Failed three times on 2026-11-16. Not judged since. The seats of 2026-12-18 found more. |
| 10 | A veteran completes a whole-house takeoff cold | Passed once, on d20ac60 (2026-11-16). To judge again. |
| 11 | The visual judge passes every screen | Failed three times on 2026-11-16. Not judged since. |
| 12 | A fresh judge cannot break the money path | Two judges of 2026-12-19 broke it where a yard's sheet comes back (a row's total taken as a unit price, silent; then a rounded total on a small row, silent). Both mends are in and accepted; a third judge found the five things they do hold at their limits and six more ways past them (call 416; contract 410Y3). Not judged whole since 2026-11-16. |
| 13 | A hand estimate reproduced | Pending: only Patrick can place one. |

## What is not right

- **The first job ends in a bare, unpriced box** (call 396, point 2).
- **The sample whole house `sixteen` writes is not made as a job is made**; the one
  that is stands behind a flag and waits for what the trades miss in it (next
  lines) before `sixteen` is switched to it, once.
- **What each trade misses in the assembled sample** (call 410, from five seats):
  - the yard: rolls and gallons as fractions and two columns that are ours (contract
    411A); studs, joists and rafters with no length, one header row for every wall,
    windows of six sizes as one row, one kind of gypsum board everywhere;
  - the finish trades: no tape, compound, bead or screws; no primer; no waste on
    flooring, no thinset, grout or paper under it (contract 410C); hardwood is laid
    on the first floor's slab with nothing between; an outside wall's inside face is
    boarded floor to floor though the ceiling is a foot lower (about 155 SF, $450);
    trim, doors and the outside of the siding are not priced as painted;
  - the roofer and the insulator: a hip roof with a steel ridge beam and no hip
    rafters, no ice barrier (contract 410C); no drip edge or pipe boot; no attic
    insulation and no ceiling joists over the second floor; the sheet gives SF, not
    squares;
  - the framer: second-floor joists span 28 ft in one piece; no stair;
  - electrical is two receptacles and two lights; pipes have no size; ducts have
    no size (call 407; contracts 407A, 407E, 407P and 407H written, not issued).
- **The estimate is under what is bought by less than one roll or gallon of each
  such material** ($368.26 on four materials when it was measured, call 408) and
  does not say so yet (call 411 point 5).
- **A wrong price can still land quietly from a yard's sheet** (call 416): where the
  sheet heads its column "Unit price ($)" or "Each" beside a "Price" column, the
  total is read; a total on a row that had no price, a price just under twice the
  old one on a big row, and a total on a row of two give no note. Contract 410Y3:
  headings by rule, and the reply names the three materials that moved the job cost
  most. A quantity the yard changed on the sheet is said only as a column not read.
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

## The order of work (calls 396, 403 and 410)

1. The tree, the record and the name cleaned: done (calls 397, 398, 405).
   Owed to it: every window demonstration run on one commit of the renamed tree.
2. One demo house everything works on, believable trade by trade, each judged from
   its seat. Done: priced from the starter (399D), rows a yard can quote (402L), the
   finish trades' labor and ceilings (410B), a price brought back that is far off is
   said (410Y, 410Y2). Now (call 410 point 5): the yard's sheet buys whole (411A,
   judged; 411C out, 411B written); the price list's headings and where the money moved (410Y3);
   the roof's members, waste and what a finisher buys beside the board (410C, out); the
   ceiling under the roof, framed and insulated, and joists that bear; rows a yard
   can pull. Then rooms, electrical, plumbing and HVAC (call 407). Then the words inside
   written files (call 409) and `sixteen` is switched to it, once.
3. The first job ends in a dressed house with its lines (call 400; contract 400A).
4. The seven faults; the estimate says what rides on questions.
5. A subcontractor's number comes back.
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
