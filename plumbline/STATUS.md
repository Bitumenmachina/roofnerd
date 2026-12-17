# Status

What is so now. This file is short and is rewritten in place (DECISIONS.md call 238):
nothing is added below, and what is no longer so is taken out. How it came to be so
is the calls in `DECISIONS.md` (`DECISIONS-index.md` finds one). Everything this file
held before 2026-11-26 is `STATUS-history.md`.

**As of 2026-12-11, the lead. It is not a release candidate and it is not tagged.**
Parts A and B1 of the window's layout are accepted (call 275). Of the four faults owed on them two are mended and accepted (the dock at larger lettering, call 282; the roof plane's tag, call 284), and so are the smallest windows (the lettering, call 285; the card of the tool in hand, call 289), the first piece of the wording pass, W1 (call 294), and piece S (call 298: what was said is never cut; a clash's mark says what meets what). **Patrick's ruling of 2026-12-08 (call 297) is the work now**: the screens were wordy and read as a machine's; the words are to be construction's, short, and confirmed against existing construction software. Of that work the job's menu (V1, call 306), Import's buttons (V1b, call 308) and four pieces of words (V1c, V4a, V4b, V4c: Import's order and its list, VIF list and cost impact, Alternates and Compare, the Takeoff tab; call 315) are accepted, and so is the first import of the second lane: a maker's OBJ or STEP file as an item, at the command line (call 317). "Where it stopped" below is the first read and the next work.

## Where the work is

Patrick's ruling of 2026-11-26 (call 237): the repository was not acceptable as it
stood. It is cleaned, in the nine steps below, before any new function is built; then
the build goes on without asking him, and what he is sent is the manual, changed.

| Step | What | Where it stands |
|---|---|---|
| 1 | The lead's checks in the repository | **Done.** `tools/check.sh`, `tools/window-run.sh`, `tools/quiet.sh`, `tools/index.sh`. |
| 2 | Window demonstrations made sure; all forty-five run with nothing beside them | **Done.** The kit is in (20a15ea): a press waits until the window has drawn. The lead's own run of all forty-five, one at a time with nothing beside it, has ended: all forty-five pass ("The window" below). Two had failed on their own stale expectations, were put right (call 241) and pass. |
| 3 | The manual; `demos/captured/` let go | **Done, and it goes on**: `manual/index.html` (written by `tools/manual.py` from `manual/manual.md`, this file and `manual/pictures/`) is published to Patrick as one artifact, `https://claude.ai/artifact/DTAkAoTGMcTYEkVAXdHLYt` (to change it: `tools/manual.py take` the new pictures, `tools/manual.py build`, `tools/manual.py page <file>`, and publish that file with the pictures to the same address). Twenty-three pictures, each stamped with the commit it is of (`manual/taken.tsv`, which is the count: seven are of 87ff592 today, the rest older than V1's words and being retaken); each was read from the seat of the trade on it (`research/seats-manual-1208.md`, ruled in call 295). `demos/captured/` is no longer kept in the repository. |
| 4 | The documents put right | **Done.** Three lists are written by tools and checked by the commit hook (`DECISIONS-index.md`, the table in `LICENSES.md`, the manual's page); the hook also checks that the README has one row for each demonstration and none for one that is gone. `TRY-IT.md` is gone: the manual takes its place. |
| 5 | The earlier program off the branch; the commit hook BuildOS's own | **Done.** It is on `main`, whole. |
| 5b | **Design review, and the window laid out again** (calls 239, 240) | **Parts A and B1 are accepted (call 275) as the ground the window is built on; the window is not yet right.** `VISUAL.md` section G has sixteen numbered lines and `demos/quietw.md` is the check, which measures each box exactly with no allowance (call 263) and passes all 87 of its lines. **Part A** (calls 248 to 258): the house keeps most of the window at rest, the tools are 64 high and spaced, a place on screen and a turn of the view are asked of the program. **Part B1** (contract `handoff/contracts/contract-240B1.md`): the Job panel is gone; the job's menu, the price and the view each stand as a small cluster; the dock of tools is one line at every size and folds what does not fit into More tools; a thing's panel is in rows; Tab puts the glass away. A judge on another model read its pictures (`research/judgment-layout-1206.md`, ruled in call 274): quiet and roomy at rest at the default lettering, with four faults it weighs as blocking, **owed first, in order** ("What is not right"); the first, the dock at larger lettering, is mended and accepted (calls 278, 280, 282). Then part B2, the files in the window (contract 240B2), and part C, the estimate window (call 243). |
| 6 | The window takes every kind of file the command line takes | **The model's half is built and accepted (call 242, as built); the window's half is not.** What a file is, and the reading and writing of every kind, are in one crate, `crates/files`, which the command line now calls: a move proved line for line, with the whole check passing on it. `plumbline kind <file>` says what a file is (`demos/kind.sh`). Bring in as one list of the job's files and Write out as one list (`demos/filesw.md`, part B2, contract 240B2) follow the layout's part B1. |
| 7 | The eleven files over 2,000 lines cut | **Eight are cut and accepted** (call 245): the model's, the plans', the BIM file's and the command line's, as a move proved line for line, with the whole check passing on the cut tree. The window's three (`panels.rs`, `scene.rs`, `tools.rs`) are cut after the layout work, which is rewriting them. |
| 8 | The name BuildOS through the code | **Designed (call 246), not begun.** Last, alone: the folder, the crates, the two commands and the environment names change by one script; no byte of anything the program writes moves (the sample house's checksum is the proof); a gate for the name. Contract 246N is written. |
| 9 | Items 9 to 12 judged again | Not begun. |

## What was run, and on which commit

- **The command line's side, on 61b1024** (the lead's own run, 2026-12-12, `tools/check.sh` with the port map): 1,510
  tests of the eight crates pass (the model 791, the command line 133, the workbook 7, the BIM file 131, the
  roof 122, the plans 231, the files 11, the bodies 84); all 73 command-line demonstrations pass; the three
  gates, the port map and the licence check pass; the sample whole house is 880d9fd3c364b5f7, as it has been.
  **The commit's check (`tools/committed.sh`) passed on 61b1024** (139 test runs, alone, with
  `CARGO_INCREMENTAL=0`; two runs before it ended for want of disk: one build of the window is 7 GB and
  about 4.5 GB is free). **T3 with its mend and the DWG and OBJ reader with its four mends are accepted on it (call 342)**, after V4d,
  piece T and piece T2 (call 338, on 7b8b81d).
- **On 3dad164** (the lead's own runs, 2026-12-14): `tools/check.sh` with the port map passes with the same
  counts (1,510 tests; 73 command-line demonstrations; gates, licences, port map; the sample house as it
  was), and **`tools/committed.sh` passes** (139 test runs, alone). **V4f with its mend is accepted on it
  (call 347).** The commit after it (f60ab1d) and this one change records only.
- **On fda102c** (the lead's own runs, 2026-12-15): `tools/check.sh` with the port map passes with the same
  counts, and **`tools/committed.sh` passes** (139 test runs, alone). **V4e with its mends is accepted on
  it (call 352).**
- **On d015746** (the lead's own runs, 2026-12-15): `tools/check.sh` with the port map passes (1,512 tests
  of the eight crates, 75 command-line demonstrations, the three gates, licences, the window's lock, the
  port map, the sample whole house as it was), and **`tools/committed.sh` passes** (139 test runs, alone).
  **The wall finder's second pass, the Whole job mend and walls read from solid bands are accepted on it
  (call 360).**
- **On a3aed8c** (the lead's own runs, 2026-12-15): `tools/check.sh` with the port map passes (1,520 tests
  of the eight crates, 76 command-line demonstrations, the rest as above), and **`tools/committed.sh`
  passes** (141 test runs, alone). **The four small mends of the trial are accepted on it (call 364).**
- **On a973e0f** (the lead's own runs, 2026-12-15): `tools/check.sh` with the port map passes (1,528 tests
  of the eight crates, 77 command-line demonstrations, the rest as above), and **`tools/committed.sh`
  passes** (143 test runs, alone). M2 is on it, judged, and not accepted: call 367 has its mends.
- **On 40cb940** (the lead's own runs, 2026-12-15): `tools/check.sh` with the port map passes (1,539 tests
  of the eight crates, 78 command-line demonstrations, three gates, licences, the window lock, the
  sample house as it was), and **`tools/committed.sh` passes** (145 test runs, alone). **M2 with its
  mends is accepted on it (call 369).**
- **On 78340fe** (the lead's own runs, 2026-12-15): `tools/check.sh` with the port map passes (1,540 tests
  of the eight crates, 79 command-line demonstrations, the rest as above), and **`tools/committed.sh`
  passes** (146 test runs, alone). **M3a is accepted on it (call 373).** On 4f9111c, before it, the
  whole check failed in one demonstration (call 371). After it, b5c9b88 changed two demonstration
  scripts (call 372: they held the day) and was run by itself: `pricedas`, `pricedas2`, the command
  line's 143 tests.
- **On bef82ec** (the lead's own runs, 2026-12-16): `tools/check.sh` with the port map passes (1,544 tests
  of the eight crates, 79 command-line demonstrations, the rest as above), and **`tools/committed.sh`
  passes** (147 test runs, alone). All 56 window demonstrations pass on programs built from cf63cd8
  (bef82ec differs from it in the manual's page, PROPOSALS.md and QUESTIONS.md only), each alone: 54 on
  a first run, `navw` and `trimw` on a second. **M2Wa is accepted on it (call 377).**
- **On 5fbea02** (the lead's own runs, 2026-12-17): `tools/check.sh` with the port map passes (1,551 tests
  of the eight crates, 79 command-line demonstrations, the rest as above), and **`tools/committed.sh`
  passes** (148 test runs, alone). Seven window demonstrations pass on programs built from 4c24231
  (5fbea02 differs from it in a judge's notes, call 382 and fourteen command-line demonstration scripts
  only), each alone and each on a first run: `pricedcardw`, `pricedw`, `draww`, `toolsw`, `firstw`,
  `tracew`, `vocab4w`; the other 50 were last run on programs built from cf63cd8. **M2Wb is accepted
  on it (call 383).** The whole check on d779f95, before it, failed once in `draw`: the script's own
  fault (a long text piped into `head`), mended in call 382.
- **On c2612da** (the lead's own runs, 2026-12-17): `tools/check.sh` with the port map passes (1,574 tests
  of the eight crates, 80 command-line demonstrations, the rest as above), and **`tools/committed.sh`
  passes** (150 test runs, alone). Window demonstrations on programs built from it, each alone:
  `roofw`, `gablew`, `moneyw`, `d5w`, `pricew`, `pricedcardw`, `pricedw`, `trimw`, `foundw`, `gableendw`, `shinglew`, `boxesw`, `cabinetsw`, `fixes197w`, `fixes209w`, `itemlibw`, `layoutsw`, `shapebenchw` and `turnw` pass, all nineteen on a first run. The rest of the 57 were last run on
  programs built from cf63cd8 or 4c24231. **M5a is accepted on it (call 388).**
- **On b6d5b2d** (the lead's own runs, 2026-12-17): `tools/check.sh` with the port map passes (1,592 tests
  of the eight crates, 81 command-line demonstrations, the rest as above), and **`tools/committed.sh`
  passes** (152 test runs, alone). Window demonstrations on programs built from it, each alone, each on
  a first run: `bringw` and `pricew` (and `moneyw` on ccdfba4, two commits before). The others were last
  run on programs built from c2612da, cf63cd8 or 4c24231. **M5b is accepted on it (call 391).**
- **On 38c8d1a** (the lead's own runs, 2026-12-17): `tools/check.sh` with the port map passes on the tree of
  4f6e19f, one commit before, which differs by one window demonstration's last step and the record (1,614 tests
  of the eight crates, 82 command-line demonstrations, the rest as above), and **`tools/committed.sh`
  passes** on both (154 test runs, alone). Window demonstrations on programs built from 4f6e19f, each alone:
  `pricew`, `moneyw`, `shinglew`, `boxesw`, `cabinetsw`, `itemlibw`, `layoutsw`, `turnw`, `fixes197w`, `fixes209w` and `shapebenchw` pass on first runs, and `roofw` on a first run with its last step as moved. Seven more of the starter's passed on 3c7503b, four commits before (call 394). **Call 392 is
  accepted on it (call 394).**
- **The command line's side, on f0224a4** (the lead's own run, 2026-12-11, `tools/check.sh` with the port map): 1,439 tests
  of the eight crates pass (the model 773, the command line 121, the workbook 7, the BIM
  file 131, the roof 122, the plans 231, the files 10, the bodies 44); all 71 command-line
  demonstrations pass and none says FAIL; the three gates, the port map and the licence check
  pass; the sample whole house (`plumbline sixteen`) is 880d9fd3c364b5f7, as it has been, and
  prices at $393,981.66.
- **The window, on the accepted layout: the lead's own run of all 48 demonstrations** (2026-12-06, one at a
  time, nothing beside them; `tools/window-run.sh`, three names a call). On the programs of 79a3936: 46 passed
  on their first run; `roomlinew` on its second (a check at its edge, below); `benchw` failed twice, the
  program's fault (a sheet that stood open was gone after the bench), mended in 6bef074 (call 273). On the
  programs of 6bef074: `benchw fixes197w shapebenchw itemsw quietw sheetsw` all pass on their first run, and
  `quietw` passes all 84 lines. 6bef074 changed only what the bench keeps and gives back, and no other
  demonstration goes to the bench, so the other 42 stand as run on 79a3936.
- **Since the acceptance** (2026-12-07): the layout code the window no longer used is out with the tests that
  stated only it (call 276), window calls take the lock in the order they came, and the map gives the way to
  Bearing (call 277). On the programs of that tree (50ae526): `renow quietw screensw` pass on their first run.
- **The dock at larger lettering (calls 278, 280, 282), the lead's own run on the programs of e2da58d**
  (2026-12-07): the window's crate, 129 tests pass; `quietw` (all 87 lines) `waysw toolsw screensw navw sheetsw
  trimw cabinetsw fixes197w` each pass on their first run, three names a call, nothing beside them. A judge on
  another model read sixteen of that run's pictures (`research/judgment-dock-1207.md`, ruled in call 282). The
  other 39 window demonstrations stand as run on 79a3936 and 6bef074.
- **The two tags (calls 279, 284), the lead's own run on programs built from 0d05d11** (2026-12-07): the
  window's crate, 130 tests pass; the model's `call279` (2) and `call177` (6) pass; `pricew tradesw dressw
  glassw moneyw quietw` each pass on their first run. A judge on another model read that run's two pictures
  (`research/judgment-tags-1207.md`, ruled in call 284).
- **Lettering no larger than the window has room for (calls 283, 285), the lead's own run on programs built
  from 1fdd332** (2026-12-07): the window's crate, 133 tests pass; `lettersw` (all 14 lines) `waysw screensw
  quietw` each pass on their first run. A judge on another model read six of that run's pictures
  (`research/judgment-letters-1207.md`, ruled in call 285).
- **The card of the tool in hand (calls 283, 288, 289), the lead's own run on programs built from 4e59eab**
  (2026-12-07): the window's crate, 133 tests pass; `cardw` (all 61 lines) `quietw waysw toolsw screensw
  lettersw moneyw` each pass on their first run; `navw` failed its first run on one figure (a dive at bare
  ground stopped 0.729 ft off, where the line wants under 0.7) and passed its second (0.667); no tool is in
  hand on that path. A judge on another model read twelve of that run's pictures from three seats
  (`research/judgment-card-1207.md`, ruled in call 289).
- **The wording pass, piece W1 (call 294), the lead's own run on programs built from be71502** (2026-12-08):
  the window's crate, 135 tests pass; the model's `call279`, `call284`, `call290`; the three gates. Twenty-one
  window demonstrations, each alone, each on its first run: `quietw waysw navw sheetsw screensw moneyw fieldw
  itemlibw firstw cardw` (65 lines) `lettersw toolsw`, and six whose scripts read a changed word, `renow
  tradesw fixes197w d5w fixes209w twoplansw`. A judge on another model read the run's pictures from named
  seats, in two readings (`research/judgment-words-1208.md`, ruled in call 294).
- **Piece S (call 298), the lead's own run on programs built from 91728b7** (2026-12-08): the window's
  crate, 136 tests pass; the three gates. Twelve window demonstrations, each alone, each on its first run:
  `saidw` (36 lines) `quietw cardw screensw lettersw toolsw clashw tradesw moneyw scanw firstw benchw`. A
  judge on another model read the run's pictures from seven named seats (`research/judgment-said-1208.md`,
  twenty-five findings, ruled in call 298).
- **V1, the job's menu in the trade's words (call 306), the lead's own run on programs of 124c544's code**
  (2026-12-09): twenty window demonstrations, each alone: `bringw navw quietw screensw lettersw cardw waysw
  sheetsw tracew fixes197w fixes209w scanw itemneww vocab1w itemlibw turnw itemsw firstw moneyw` on a first
  run, `saidw` on its second (call 305 is why). A judge on another model read `demos/captured/vocab1/` from
  seven named seats (`research/judgment-vocab1-1211.md`, ruled in call 306).
- **Call 305, a cabinet box typed by hand, on programs of 07fc88b** (2026-12-11): the window's crate, 139
  tests pass; the three gates; `boxesw` and `cabinetsw`, each alone, each on its first run; `boxesw` six
  lines red of seven on 124c544's programs. `saidw` and `fixes197w` passed, first run, on the build before
  the view's letters were mended (the last change of the fix). A judge on another model read the change
  (`research/judgment-boxes-1211.md`).
- **V1b, Import's first three buttons (call 308), the lead's own run on programs of 87ff592's code**
  (2026-12-11): the window's crate, 139 tests pass; the three gates, the new retired line seen red; sixteen
  window demonstrations, each alone, each on its first run: `vocab1w firstw itemlibw saidw fixes197w pricew
  buildw planw benchw foundw layoutsw pagew roofw shapebenchw shinglew twoplansw`. A judge on another model
  read the pictures from seven named seats (`research/judgment-vocab1b-1211.md`, ruled in call 308).
- **The reader trial on makers' own files (call 307)** (2026-12-11): the lead's build and run in scratch,
  each reader under a limit of memory and time; `research/trial-makers-files-1211.md` has what each gave.
- **Four pieces of words, V1c, V4a, V4b and V4c, with the nine lines the seats' two readings added (calls
  311, 313, 315), the lead's own runs** (2026-12-11), each demonstration alone, each on its first run. On the
  programs of 0c6d393: `vocab1w vocab4w layoutsw pagew fixes209w scanw fixes197w quietw moneyw fieldw`. On the
  programs of 531963a (the last two lines in): `twoplansw tracew layoutsw fixes209w vocab4w`. The window's
  crate, 139 tests pass. A judge on another model read the first run's pictures from seven named seats, twice
  (`research/seats-words-1211c.md`, `seats-words-1211d.md`); the lead read the last two lines' pictures.
- **A maker's OBJ or STEP file imported as an item (calls 307 to 317), the lead's own run on 63a0dde**
  (2026-12-11): the bodies' crate 44 tests, the files' 10, the command line's 121; `demos/maker-shape.sh`
  (21 steps), `maker-model.sh`, `kind.sh`. A judge on another model read it four times and confirmed the
  last mends (`research/judgment-makershape-1211.md`, `b`, `c`, `d`).
- **Each alternate's price on Compare alternates (call 318), the lead's own runs** (2026-12-11), each
  demonstration alone, each on its first run. On the programs of f0224a4: `layoutsw` (its lines p1 to p4:
  "needs markup" in each cell with two jobs and with three, nothing cut at a cell's side, and ~$6,863.08 in
  the row after overhead and profit were typed in the window). On the programs of 0271792 (the window's code
  is the same): `layoutsw quietw moneyw`; on 6f05e3f, `pricew`. `demos/options.sh` to the figures worked by
  hand, and red on the programs of before. The world, command line and window crates, 1,033 tests pass. A
  judge on another model tried to break it at the command line and read its pictures from four named seats,
  twice (`research/judgment-compare-price-1211.md`): no price wrong; its one finding of weight mended and
  confirmed.
- **`tools/committed.sh`: passed on 61b1024 (139 test runs from a clean copy of the commit, the window's
  crate among them)** (2026-12-12; run with `COMMITTED_LEAN=1 CARGO_INCREMENTAL=0`, call 253, the disk being
  short; it wants more than 4 GB free; it is run with no window run and no other build going: it does not
  hold the window's lock between its steps). It passed again on 3dad164 (2026-12-14) on fda102c, on d015746, on a3aed8c, on a973e0f, on
  40cb940 and on 78340fe (2026-12-15), on bef82ec (2026-12-16, 147 test runs) on 5fbea02 (2026-12-17, 148 test runs) on c2612da (2026-12-17, 150 test runs) and on b6d5b2d (2026-12-17, 152 test runs) and on 38c8d1a (2026-12-17, 154 test runs). Nothing after 38c8d1a is evidence.
- After the earlier program left the branch, the roofing crate's 122 tests were run
  again and pass (three of them read two of its files, now kept byte for byte in
  `crates/roofing/tests/engine/`). The two rewritten gates were each proved red and
  green (`tools/gate-language.sh --self-test`; a socket and a network crate for
  `tools/gate-egress.sh`).

## The window

**Every window demonstration passes on the lead's own run on the accepted layout** ("What was run" above has
which programs each ran on). The run before it, of the forty-five there were then, was on the build of 20a15ea
(2026-11-28), before the layout work; the table of the thirteen below still names that build where an item has
not been judged since.

**The rule that was broken, and is now held by a tool.** No build runs on the machine
while a timed window demonstration runs. On 2026-11-26 the lead ran builds beside them
in the idle class; `navw`, `tradesw` and `twoplansw` lost clicks or time, and a day's
window evidence with them. `tools/window-run.sh` holds a lock and waits for cargo to
be gone; every other cargo command goes through `tools/quiet.sh`.

**What the window cannot do that the command line can** (step 6): bring in a CAD
drawing (DXF), a TIFF, a scanner's own files (LAS, LAZ, E57), the measured marks on a
PDF, a maker's model (IFC, OBJ or STEP), the database, the field's sheet; write out the issue list (BCF),
the house as glTF, the field's sheet, the database, the cabinet rules. It brings in
PDF, PNG, JPEG, CSV, XLSX, IFC and PLY.

**Owed to the window from work already in the tree**: a cabinet made by a rule
says so; a starter shape is still drawn through the program's list of forms and a
washer's door is square (call 235, points 4 and 5).

## The release candidate: the thirteen, as they stand

None is complete with evidence on one commit. "Judged" is by an agent that did not
build it.

| # | Item | Where it stands |
|---|---|---|
| 1 | A clean clone installs on Linux from the README in one pass | A clean copy of 1edb650 builds and passes. The README's steps were last walked on a fresh system on 2026-11-22. |
| 2 | Every import works, each file picked from a list | Every kind is read at the command line. The window takes seven kinds (step 6). |
| 3 | A real residential plan PDF opened, scaled, traced; the 3D house builds | `firstw` does it on a public-domain plan and passed on the build of 20a15ea (the lead's run). |
| 4 | Clashes show their certainty; the VIF list is sorted by dollars | So at the command line: 11 in the sample house, 5 findings and 6 to verify; 85 questions, the most dollars first. `clashw` and `tradesw` passed on the build of 20a15ea. |
| 5 | A typed or lasered measurement makes a value Known; the clash clears; the price moves in the second window | `fieldw` and `moneyw` passed on the build of 20a15ea. A sheet filled in the field comes back by file (call 234). |
| 6 | A price per SF or LF grows into line items and rolls back up | `d4` passes; `d4w` passed on the build of 20a15ea. |
| 7 | The estimate sheet: stretch-out, labor per line, overhead and profit, three suppliers | `d5` passes; `d5w` and `pricew` passed on the build of 20a15ea. |
| 8 | xlsx with live formulas, CSV, IFC4 passed by IfcOpenShell; three lenses | So at the command line (`export`; IfcOpenShell 0.9.0 passes the file). Not all of it from the window. |
| 9 | A judge lists every word on every screen; none is a software term | **Failed three times on 2026-11-16. Not judged since.** The language gate passes. |
| 10 | A veteran with no software background completes a whole-house takeoff from a PDF | Passed once, on d20ac60 (2026-11-16). The window has changed much since. To judge again. |
| 11 | The visual judge passes every screen against `VISUAL.md` | **Failed three times on 2026-11-16. Not judged since**; the glass and the new movement came after. |
| 12 | A fresh judge cannot break the money path | Failed on 2026-11-16. Window judges of 2026-11-24 and 2026-11-25 found no wrong money; the item has not been judged whole since. |
| 13 | A hand estimate in `refs/` reproduced, every difference explained | **Pending**: there is none in `refs/`. Only Patrick can place one. |

## What is not right

- **The words on the screens are part way to the vocabulary** (calls 297, 299, 306, 308, 315). Right today: the
  job's menu, its sheets' titles, Export's rows, Import's buttons, their order and the list a file is picked
  from, VIF list and cost impact, Alternates and Compare, the Takeoff tab. Not right, by the judges from the
  seats (`research/seats-words-1211c.md`, `seats-words-1211d.md`, and the two before them): what the
  eight seats found on the Estimate tab (V4f, call 332); Whole job,
  Cabinets and items, Sizes, "Import a drawing (optional: walls are drawn)" (V2); "set down" in a thing's
  panel, its messages and its source (V3, V5); the long lines (V6). No Known, Assumed or Unknown mark stands
  beside a dollar figure of the recap (call 306, point 5). What a price waits on has three wordings ("needs
  markup" on the compare, "needs overhead and profit" on the Estimate tab, "needs both" in the Recap): one,
  "needs markup", is decided and is V5's (call 318, point 10); the compare does not say where markup is
  entered, and a homeowner does not tell job cost from price on it (point 11). "No alternates here. Save as alternate first." is in no picture
  yet. Kept from the eight seats' reading and owed to later pieces (call 332): "line" for "line item"
  on the VIF list, the top bar and the Budget tab; a division said four ways in Open items; "at 40 SF/hr"
  beside "at 0.02 hr/SF"; "32 EA" beside "32.00 EA". **The manual's pictures are of 87ff592 and show the words before call 315's**; they are
  retaken once, after V4d and V4e.
- **The accepted layout has four faults its judge weighs as blocking** (`research/judgment-layout-1206.md`,
  ruled in call 274; accepted with them owed, call 275). The first, the dock losing its drawing tools at larger
  lettering, is mended (call 282), and the second, a roof plane's tag whose number ran into its area (call
  284: it reads "Plane 4", "97 SF", "8:12"). Owed:
  - **The estimate window at larger lettering cuts the recap's words, and shows red on every unpriced line**
    (16 red words in one card). Part C's, with the tabs on two lines.
  The 28 lesser findings go to the look piece and the wording pass as call 274 sorts them.
- **"Bearing" is under "Where it came from"** (call 271): Behind the wall (bearing, and what is in the wall) stands
  inside that row of a wall's panel, which opens shut. A man who wants to say a wall is bearing does not look there.
  Goes with the look piece. The map gives the way to it through that row (call 277).
- **Read from the seats of the people who will use it** (`research/seats-manual-1207.md`, 123 findings,
  ruled in call 287). Mended in the manual (call 291): each trade now has a section and a picture of its
  own work, and each picture of the sample house says which job it is of, so 85, 87 and 89 "to verify" say
  why (every figure the command line can give follows from its job). Mended in the window (call 294): a total over nothing reads
  "no lines", and the price's counts say what they count. Still so: the counts under a tab and beside a layer
  stand with no noun (part C, the look piece),
  and colours carry two meanings with no key (the look piece).
- **The tags' judge** (`research/judgment-tags-1207.md`, ruled in call 284). A cable's tag no longer gives a
  thickness: it says what it carries and that its size is not known (the model does not hold a cable's
  conductors). The service conduit's tag reads **2 in conduit, power** (call 294). Owed: each straight piece of a
  cable wears its own tag, so
  the electrical view repeats itself, some tags stand beside their runs, and power and lighting are two
  purples told apart by a dot (the look piece).
- **Found by the judge of the manual's trade pictures** (`research/judgment-manual-1208.md`, call 291): a trim
  line's size was not read and `takeoff` listed no pad footing, post or beam (mended: piece T, call 338). In the
  trade demonstration's house the post stops a foot above its pad and nothing says so. Three hot-water
  pieces of unknown size carry no tag while known ones do; the beam and its posts cannot be found in the
  frame; the panel, the meter and the devices are not on the electrical view (the look piece).
- **The screens are wordy and their words are not the trade's** (Patrick, call 297). A message is no
  longer cut (piece S: the strip takes up to four lines), but the messages are long, explain themselves,
  and one thing goes by two names in twenty-five places (`research/words-labels-1208.md`, about 700 labels;
  the messages are being counted). What other programs put on their screens is surveyed
  (`research/survey-words-estimating-1208.md`, `survey-words-trades-1208.md`): "Bring in", "Write out",
  "What was said", "Tool chest", "Set down", "Put away" and "Riding" are on none of them. Call 297's work.
  Counts with no noun ("Mechanical
  51" is drawn pieces, "Roof 4" planes): part C and the look piece (call 290).
- **The smallest windows are mended and accepted** (calls 285 and 289): the lettering shown is never larger
  than the window has room for (680 by 424 units), and the card of the tool in hand stands on a line of its
  own, whole, breaking by whole parts (`demos/cardw.md`). What its judge left, and where each goes (call
  289): Fixture's field "Size L x W x H, ft" now shows its example whole (call 294; `cardw` K8); a long message
  is shown whole (piece S, call 298). In a small window the foot of the window stands over the lower part of the plan and the house is not
  moved clear of it; the short dock does not show which tool is in hand; a key's tip is cut by the window's
  edge; where the hint is below, the card's right part is empty glass; a level name longer than
  "foundation" in the folded cluster has not been looked at: all the look piece.
- **The lettering's judge, sent on** (`research/judgment-letters-1207.md`, ruled in call 285): Larger where there is no room should read as not to be had before it is pressed, "All items" does not read
  as something to press, dimensions crowd each other on a small plan, the job's name is cut where there is
  room for it (the look piece).
- **The dock's judge, sent to the look piece** (call 282): at 1600 wide the dock's openers read by name, "More
  tools", by name, "More tools" as the lettering grows, and at 1366 at the second step the cluster folds with
  room to spare (one rule; whether the fold should ask for the whole dock); `quietw`'s pictures at the larger
  steps are taken with the job's menu open; nothing on the line says Walk is under View when folded; the
  north row's word is not in line with the rows above it; the price's card is two lines tall at the larger steps.
- **Whether the cluster folds is worked from its width as last measured in full** (call 278): after the level
  chip's words change while it is folded, that width is stale and the fold can be a step late until the
  cluster next stands in full.
- **Seen in the manual's pictures of 2026-12-06 and not mended** (the worker that retook them; each goes to the
  wording pass unless said): a value left Assumed reads "found as drawn (checked on site)" beside Measure on
  the Elevation row (`field/04`: looked at first, it may be a wrong word on a number); the estimate window's
  foot shows a bare dot where a message would stand; a Drawing's panel shows Cost lines, Where it came from and Work as empty
  rows; the bring-in message says "(IFC4)"; Write out's "Field list" is the verify-in-field list as a
  workbook, not the field's sheet of call 234 (which is still command line only).
- **Read from the seats in the manual's pictures of be71502** (`research/seats-manual-1208.md`, ruled in call
  295). Each trade reads too little of his own work: most cable runs read "power, size not known" and there
  is no receptacle, switch or panel to find; no air handler or condenser is marked; fixtures carry no name;
  studs, joists and rafters carry no size or spacing; a pad carries no thickness and a footing no depth;
  the roof's total and its eave, hip and ridge are not on the screen with the roof (piece R). "9 things not
  priced" does not say which, and after a wall moves the card does not say what the move cost (part B2).
  No key for a renovation's pale and dashed walls or for the runs on a plan in the second window; a plan
  cut at that window's right edge (the look piece). Every item reads "furnishing", cabinets among them
  (call 297's vocabulary looks first). "1 stair: nothing here to bring it in as" does not say where the
  stair was (call 297's messages).
- **Piece S's two rounds and its judge, sent on** (calls 296 and 298; `research/judgment-said-1208.md`).
  To piece S2: on the bench, and wherever a list stands open at the left, nothing shows what was just said;
  the estimate window's foot still cuts a message with dots, in red; the strip gives no way to the list of
  what was said; at the smaller windows a four-line message pushes the right panel's rows under "more
  below" (call 297's one-line messages are the cure). To the look piece: a mark with no cross in sight, two
  crosses by one mark, a cross with no mark; the clash under the pointer is to say its pair, its room and
  its level; red and orange dots with no key; five things stacked at the foot with a tool in hand; at
  x1.30 the dock's row moves one dot when a message's height changes. To piece R: "pipe" does not say
  which service.
- **The judge of W1's words, sent on** (`research/judgment-words-1208.md`, ruled in call 294). To call 297's
  work (they were W2a's): the Lettering row reads "Lettering: large" beside its button "Larger" (it is to read
  "Lettering: 2 of 4"); "Keys" is the one row of the job's menu with no words beside it; "Vanity, 36 in in
  hand" (to begin "In hand: Vanity, 36 in."); Esc on a tool's card says "Cancelled." where the framer reads his
  tool leaving his hand ("Wall put away."); "Take its lines off" and "Took ... off" beside "Remove line";
  "The sheet 1 lines"; "Ctrl+S" beside "Ctrl and Z"; under a Price that needs both, the reason names only
  overhead. No picture shows "Remove line" or New item's example "fixture or equipment": call 297's label
  pieces take one of each. A quantity to four decimals ("143.1084 SF"): call 297's work.
  To the look piece: "Kept open" does not read plainly as a switch. To part C: "cost code: unknown / not
  coded", "no quantity" beside "unknown" for one fact, and the recap's counts cut at larger lettering
  ("Material 238 li").
- `roomlinew` passes only on a second run (so again on the lead's run of 2026-12-06): its check that the room
  line lies over the pink of the wall that came down reads 20 against "more than 20". It was so before the
  layout work; the figure is at its edge and the check is not loosened. Owed: measure the pink inside the
  wall's width, where it is pink, and work the figure by hand.
- A scroll area cut to whole rows (`panels::whole_rows`, call 258) has not been judged in motion.
- The window's crate builds with five warnings of code never used (`sheet_room`, `BUILD_H`, `green`,
  `plain_button`, a field never read). Each is looked at and taken out or put to use in the look piece.
- **The estimate window cuts words at the largest lettering** and the job's name at the default (call 264;
  part C's). The scene and the glass still read flat (a piece of its own after the acceptance).
- The window is behind the command line (step 6).
- **Busy and cramped (Patrick, call 239): answered at rest at the default lettering, not everywhere.** The
  quiet check passes every line parts A and B1 owe. By the judge's eye section G still fails at lines 3 and 8
  (small sentences in a thing's panel; a message in Assumed's colour), 12, 15 and 16 (the estimate window, part
  C's), and likely 14 (the picked wall's tag over the wall). Patrick's own eyes are the test and he has not
  seen this layout: the manual is what he is shown.
- Three source files are over 2,000 lines, all the window's (step 7):
  `crates/app/src/panels.rs` 4,334; `scene.rs` 3,353; `tools.rs` 2,350 (each longer than
  when step 7 was ordered: parts A and B1 added to them). Three
  functions are over 900 lines each and were not cut inside (call 245).
- The repository's history is 1.76 GB, most of it pictures. History is not rewritten
  (call 237). Pictures are no longer kept in the repository but for the manual's
  (one fixed name each, about 3 MB together), and the README's clone line takes only
  the newest commit.
- The folder, the crates and the two commands are still named plumbline (step 8).
- **As a repository to be shown** (calls 261 and 262): history is not rewritten, so first lines of commits
  before call 261 stay long; the five other branches and `main` are left until the release candidate (then
  removed if merged, and `main` takes this work by a pull request); a check run by the host on each push is
  added once the head is accepted. No commit is tagged yet.
- Neither wall finder turns a real phone scan, or a crowded plan, into walls by
  itself: a person traces and the finder helps.
- Designed and not built: an issue list (BCF) read back; a mesh brought in; glTF with
  each thing as its own shape; the sixteen division harnesses (`PROPOSALS.md` 21).

## Where it stopped, and how it is carried on

**As it stands on 2026-12-17 (38c8d1a is the last commit checked; what is after it is not evidence). Read this block first.**

- **V4e, the Clashes tab's words, is accepted on fda102c (call 352, 2026-12-15)**: on its programs the
  four window runs (`vocab4w` 46 lines, `clashw`, `tradesw`, `saidw`) each passed on a first run, a judge
  had read the tab from nine seats (`research/judgment-clash-words-1215.md`: blocks 0; three of four
  should-fix points mended by the lead, call 350), and the whole check and the commit's check pass. Not
  seen in a picture: the tab scrolled down, and its two empty states. The manual's `clash` picture still
  says "findings": retaken with the rest, once.
- **The wall finder's second pass is accepted on d015746 (contract 346F, calls 346, 351, 353, 360)**: the finder says what it drops, and a second look at the lines the first pass left unpaired
  adds walls without taking one away. On the reference sheet, the lead's run: no wall lost and none newly
  in doubt (20 to 25 walls in the room's box, 46 to 53 on the sheet); the room's west wall is found, its
  south wall with the bay and part of its north wall are still missed. The plans' 231 tests pass with no
  expectation moved; `demos/wallruns.sh` is its demonstration (ten lines).
- **"Whole job" frames what is built where a sheet is laid: accepted on d015746 (contract 349W, calls
  354, 360)**: on a job with a sheet laid and something built on it, Whole job stands at
  what is built and not at the sheet's page; everywhere else it is as it was. The app's 141 tests pass on
  the lead's run; `demos/wholejobw.sh` is its demonstration (seven lines; it and `navw`, alone, passed
  on the lead's runs). **Not right, left**: a job begun empty with
  no sheet keeps its home on the empty plot when walls are added, so Whole job goes back to the plot.
- **The reference set was taken through the whole program, every trade (calls 355, 357; Patrick's
  question of 2026-12-15)**: two workers, one in the window and one at the command line, took the whole
  addition of the five sheets from an empty job toward the price by division, the clashes, the VIF list
  and every file out, and read it from each seat (`research/trial-whole-set-1215-cli.md`,
  `research/trial-whole-set-1215-window.md`; counts and plain words, nothing of the set). **What is so**:
  the pieces hold on a real set (scale, wall lengths within an inch, the marks of new and existing, an
  estimate that says what it leaves out, VIF by dollars, a field measurement, the workbook and the BIM
  file out and back), and **it does not yet take a builder from the set to a price**: walls stand off the
  drawn wall (Face is a scan's only), three of four rooms did not close and the floor was refused, the
  window's roof is a hip only, nothing prices until an assembly is put on each thing by hand, a
  supplier's list reaches no line, no labor line has a rate, and every division that has lines lacks
  something the job needs. **The order of mends is call 358's M0, then call 357's M1 to M8, before the remaining word
  pieces**; each fault is proven red by its mend's demonstration first. The set is walked whole again
  after M4 and before the tag.
- **Walls drawn as solid bands are read as the walls they are: accepted on d015746 (Patrick,
  2026-12-15: "wall structure looks nothing like what is drawn"; calls 358, 359, 360; contract 358M0)**: the reader keeps a filled shape with its shade, a solid band is a wall, a door's gap between
  two bands in line is an opening in one wall, and pairs of lines are looked for only where no band
  stands. `demos/bandwalls.sh` (a made-up sheet drawn that way; eight lines, red on the finder as it was):
  ten of ten walls, four of four openings, 99 % of the drawn wall covered. On the reference sheet the
  found walls now lie on the walls drawn, read by the lead as a picture (private). **Not right, left**: in
  the hatched standing house two sound walls that are not walls and a standing wall not found
  (`PROPOSALS.md` 48 is where reading hatch and dashes belongs); pairs in the title block, in doubt.
  The window does not offer found walls yet (M3).
- **The window's lock names its holder (call 356)**: a run killed with the lock in its hand (the machine
  was started again under one on 2026-12-15) no longer holds every later window run and every
  `tools/quiet.sh` command for good. `tools/window-lock-check.sh` (eight lines, in the whole check) passes;
  red on the tool as it was.
- **M1, four small faults of the trial: accepted on a3aed8c (calls 361, 362, 364; contract 357M1)**: a saved database with an item priced as an assembly comes into a new job in one
  step; the project manager's list says "Cost only: no overhead, no profit."; `find-walls` refuses a box
  off the sheet and says when one runs off it; a typed price's unit is taken whatever its letters' case.
  `demos/mends1.sh` (19 lines; ten of them red on the program as it was). The lead's runs on its tree:
  the model's 796 tests, the command line's 136, the plans' 233, files 11, workbook 7; `mends1`,
  `export`, `database`, `bandwalls`, `findwalls`, `planwalls`. How a pitch with a half is written went to the word pieces (not confirmed from a
  source).
- **M2, a thing is priced as its type or its kind is: accepted (call 369; calls 363, 365, 367, 368)**:
  a wall, floor, door or window type says what it is priced as and every one of it takes it, those
  drawn after as they are drawn; a kind with no type (rooms, roof planes, eaves) says it at the job;
  `apply` takes a kind, once. A rule prices new work only: what is marked existing to remain or to
  demolish, and the roof that holds a low-slope area, are left and named. `demos/pricedas.sh`: a
  made-up cottage of 26 things priced in nine commands, its siding 226, 180, 258 and 180 SF as worked
  by hand, its estimate the same line for line as a twin priced thing by thing. `demos/pricedas2.sh`:
  the judge's findings mended (34 lines; 27 red on the program before). A job that says no rule is the
  same file as before. Judged (`research/judgment-pricedas-1215.md`); the whole check and the commit's
  check pass on 40cb940. Owed: the window's half (M2W). **Not right, left**: a thing brought in from a
  BIM file, a copy and a wall cut in two do not take the rule; a roof with both planes and a low-slope
  area is priced whole by a rule for roofs; types and what a kind is priced as are not a tab of the
  database workbook.
- **M3a, one road for the walls found on a drawn sheet: accepted (call 373; calls 366, 370, 371)**:
  what joins the wall finder to laying its walls is in `crates/files/src/walls.rs`, where the window
  can call it; nothing a person sees changed. `demos/sheetroad.sh` holds the program to a kept record
  of the program as it was (`demos/sheetroad-was.txt`, 55 comparisons, replies, exits and job files),
  and byte for byte beside it where it is at hand. The whole check and the commit's check pass on
  78340fe. Owed to M3b: the road's laying writes the job's file as the command does; the window parts
  the two.
- **M2Wa, "Priced as" in the estimate, is accepted on bef82ec (calls 374 to 377, 2026-12-16)**: beside
  "Nothing is priced on N things" the button **Priced as** lists the groups (4 walls of one type, the
  doors, the roof planes), and one pick prices a group; a thing drawn under a rule says what it is
  priced as. The Estimate tab is offered whenever anything is unpriced. Every window demonstration (56)
  passes on programs built from cf63cd8, the whole check and the commit's check pass on bef82ec; judged
  from four seats (`research/judgment-pricedw-1216.md`), five points mended, the rest ruled in call 376.
  **Not right, owed**: a wall's list offers every wall assembly of the job, a basement wall and "Take
  down a partition" among them, because an assembly does not say what work it is for or where it stands
  (M7); the price stays Unknown after every pick, the starter's lines having no prices (M5; whether
  prices ship is Q41); a pick in the estimate window is answered on the model window's card (piece S2);
  `navw` line 1 and `trimw` line 3 passed only on a second run (`navw`'s figure is the one recorded
  on 2026-12-07; why a first run differs is not known and is owed a look before the release
  candidate's window evidence is taken).
- **Patrick's ruling of 2026-12-16 (call 379)**: the job's file is what every party works on; what
  follows the bid is in scope; business practice is searched, not asked. Not there today: who made a
  change, a copy of the job brought back in, a bid sheet for the owner, purchase orders, on hand,
  billing. Order: M5, M3b to M3e, M4, M6 to M8; before the tag, who is working, a copy
  brought back (`PROPOSALS.md` 51), the owner's bid sheet, piece R; after the tag, 50's points 2 to
  5. Two surveys are first (`research/survey-after-bid-1216.md`, `research/survey-shared-file-1216.md`).
- **M2Wb, what a tool draws is priced as its card says, is accepted on 5fbea02 (calls 378, 380 to 383,
  2026-12-17)**: the Wall, Door, Window and Floor cards have the field **Priced as**; a pick is kept
  until it is changed, as the card's sizes are, and what is drawn after it is priced so and says so; a
  type is found by its size and what it is priced as, and one made for a pick is named assembly
  first ("Exterior wall, 2x6, lap siding, 6 in"); a wall at a footing's width gets a wall's type of
  its own; in the Takeoff tab a thing in no line reads "Not priced". Judged twice from four seats
  (`research/judgment-pricedcardw-1216.md`, `-1217.md`): 17 findings ruled in call 381, five mended
  and held on the second reading. **Not right, owed**: walls of two make-ups and a wall not priced
  look alike on the plan, and "N things not priced" points at nothing (to be lit on the model, with
  piece R, before the release candidate); the sentence said of a thing drawn names its assembly
  twice, and "6 in wall, total" stands beside the new names (the word pieces, V5); the list opens
  at the card's left end, not under its field (piece S2); no picture has the longest name in the
  field; a first-time user is not told to say what his walls are priced as (the first job's steps,
  with M5); the next-step count went back from 4 of 10 to 3 of 10 when the Door tool was taken up
  (older; owed a look). Next: M5a, a line names the material it is made of, so that one price or a
  supplier's list prices every line of it (call 384).
- **M5a, a line says what it is made of, is accepted on c2612da (calls 384 to 388)**: a Material line
  of an assembly names a material of the job's price list and takes its price and its "ordered at"
  from it, so one price, typed by name or brought in on a supplier's list, prices every line made of
  it; a price typed on the line makes it the line's own, and `made_of` ties it back; the assemblies
  table has a "Made of" column; the starter's 105 Material lines name 54 materials, none priced. Its
  check is `demos/madeof.sh`. **Not right:** a price typed on a line whose material has none prices
  that one line, not the material (its own piece, after M5b); the window has no demonstration of a
  price list landing on made-of lines; four starter lines and the slab's concrete and gravel (call
  385); both judges' word lists (V5). M5b followed it (below); after it: the typed price that prices the material; M5c (last year's job
  takes the starter's materials; a Prices sheet in the estimate's workbook); M5d (a supplier's own
  code); M5e (labor rates).
- **M5b, the yard's sheet out and back, is accepted on b6d5b2d (calls 389 to 391)**: the sheet a
  supplier is sent to quote has an empty Price column and comes back by `import prices`; a row left
  empty sets nothing and is counted; our own price list brought back under a yard's name gives the
  yard only the rows it typed, as Assumed quotes; a $0 on a list is not a price; two rows of one
  list at two prices are neither taken; the recap counts lines priced at $0.00 and the estimate
  written out marks them. Its check is `demos/yard.sh`. **Not right:** the window has no
  demonstration of the sheet brought back in (its Price list reads it by the same road); our list
  with every row priced by us and every row typed over needs `--status` and `--source` (call 390,
  Y4); a yard's total that leaves lines out stands beside ours (the bid sheet, proposal 50); the
  small words listed in call 391. **Next, in order:** a price typed on a line whose material has
  none prices the material (paper first); M5c; M5d; M5e.
- **A price typed on a line prices its material: accepted on 38c8d1a (calls 392 to 394)**: a unit
  cost typed on a line made of a material with no price is the material's price, and every line
  made of it follows, the others named; where the material has a price the typed figure is the
  line's own; the material's own figure typed again changes nothing; a $0 is never the material's.
  Its check is `demos/typed.sh`. **Not right:** the starter makes some things that are not bought
  as one of one material (an entry and an interior door's hardware); the price list says nothing of
  lines with their own price; the window's reply is long. **Next, in order:** M5c (last year's job
  takes the starter's materials; a Prices sheet in the estimate's workbook; the starter's shared
  materials read through; lines with their own price said); M5d (a supplier's own code); M5e
  (labor rates).
- **M3 is cut into five pieces (call 366)**: M3a, one road for the walls found on a drawn sheet (a
  move out of the command line to where the window can call it; contract 366M3a; `demos/sheetroad.md`,
  written first), then M2W, then M3b (found walls offered in the window), M3c (Face on a drawn sheet),
  M3d (what the pointer holds), M3e (floor on a shell with a jog; a room saying where it is open).
- **The window's path was walked on the reference sheet (call 349, 2026-12-15)**: from an empty job, bring
  in, scale from one dimension, trace, door, window, floor, room, roof, save, the house in 3D: every step
  passed, with faults (`research/trial-window-reference-1215.md`, nothing of the set in it). **Not right,
  and its order**: "Whole job" in 3D frames a sheet's whole page when a house is built on it (a small
  piece of the view: mended as a checkpoint, call 354); a wall traced by its center on a drawn sheet's outside corner stands half its
  thickness out (the finder's mend of call 346 first, then the trial again on Face, reading the mark the
  pointer shows before a click). It is a private check, not the release candidate's evidence.
- **The work goes on (call 343, 2026-12-14)**, after the stop of call 342 (the whole check and the commit's
  check passed on 61b1024). Patrick gave a real plan set as a reference for testing, nothing of it public:
  it is in `plumbline/refs/plans/` (git does not take it) under a name that is not the job's, and no picture,
  figure or name of it goes in the repository, the manual or a page. The client-data gate, which had been
  passing without running its checks on this clone, now runs whole on every clone (call 343).
- **The set tried at the command line (call 344, `research/trial-plan-set-1214.md`)**: the sheet comes in,
  says what it did not read (all its lettering is drawn as outlines) and takes its scale exactly. **Not
  right: `find-walls` misses the new room's outside walls on three sides, and a wall found in one box is not
  found in another.** **The cause is known (call 346, `research/diagnosis-wall-finder-1214.md`)**: two lines
  are a wall's faces only where they share six tenths of the longer joined line, so a wall whose face lies
  end to end on one line with another wall's face, a door's leaf or a line across a bay's mouth is dropped,
  and without a word. A made-up sheet shows the same misses (`demos/wallruns.md`, `demos/wallruns.py`; its
  script comes with the mend). **Not mended.** The mend is one piece of two parts (say what is dropped;
  then find the walls), after the next trial and before the tag. Also seen and not mended: a doorway read
  short where a door's leaf is drawn on a face's line; a line a little inside a room paired with the wall's
  inside face; lines drawn over one another in a filled band counted as dimension lines; several thin
  walls reported on one stretch of a whole sheet with no box. Next trial: the window's path on the sheet
  (item 3 of the deliverable), by a worker, pictures in scratch. Not mended before the tag: a title block
  read as walls when no box is given (in doubt, not laid); standing, new and to be removed are not read
  from a sheet and no verb reads an elevation (`PROPOSALS.md` 48, 49).
- **Accepted on 61b1024 (call 342)**: T3 with its mend (the sizes a trim line names) and the DWG and OBJ
  reader with its four mends. The paragraph below that calls them checkpoints is how they stood before.

- **Accepted on 7b8b81d (call 338)**: V4d (the Estimate tab's words), piece T (the structural takeoff)
  and piece T2 (the sizes a trim line names).
- **In the tree as checkpoints, not accepted**: T3 with its mend (671a46e), judged twice and closed
  (calls 337, 339): it stands, and waits only on the whole check and the commit's check on a head that
  holds it. Kept as they are until the tag, each flagged on its line and in no quantity or price: "12 5/4 x
  6" (a count before a size written with spaces) names no size where "12 5/4x6" is read; "2 -1/4 x 6" says
  "1/4x6 is not a size this draws"; "1x6 - 1/2 round", "1x6,5 pieces" and "8 x 1 x 6" name no size; the DWG reader's
  third mend (7b8b81d), judged, with one wrong size found on the OBJ road (call 335), and its fourth mend
  (fix6, daa7e2c): by the lead's run 459 tests of four crates and the four pages pass; judged a last time
  and closed (call 340): it stands, and waits only on the whole check and the commit's check on a head that
  holds it. Kept as they are until the tag: a block at a scale near 0 but not 0 is a body and widens the
  box (the reply says the size is of the box round two bodies); a DWG whose only body is flattened is
  refused as "nothing in the file was read"; an OBJ face before its points across a `g` or `o` line is
  called damaged; lines in an OBJ are passed over without a word.
- **Accepted on 3dad164 (call 347)**: V4f, the Estimate tab's second wording piece (call 341), with the
  lead's mend after it was read from nine seats (call 345, `research/judgment-estimate-words-1214.md`):
  under the Quotes totals a line reads "Not in {supplier} total: ..." (it read "{supplier} excludes ...");
  By item says "Not priced" where no place of an item is priced. The lead's window runs of `moneyw`,
  `pricew` and `vocab4w` each passed on a first run on the mended programs (`vocab4w` after its new line f14
  was pointed at the right job: it had failed twice for the check's fault, not the program's); the same
  judge read the mend's pictures (blocks 0); the whole check and the commit's check pass on 3dad164. Not
  shown by any demonstration: a supplier who quoted and whose total cannot be worked reading "Unknown" in
  the Quotes totals row. **Not built, papers written first**: V5a (`contract-329V5a.md`, `demos/words5a.md`).
- **The order from here (call 336)**: the release candidate's path first. V4e (with the window's
  path on the reference sheet beside it, call 344), the reference set through the whole program (call 355) and its mends M1 to M8 (call 357), V5a, the manual's pictures once, V2, V3, V5, V6; piece S2; piece R; the look piece; layout parts B2
  and C; steps 7 to 9 of call 237; the tag. The DWG and OBJ mend (fix6) and T3 are closed at the round they
  are in and nothing new is opened in lane F or on trim sizes before the tag.
- **What cost this stretch its time, so it is not paid again**: two pieces went round after round
  (the DWG reader four mends, the trim sizes three) while the window's pieces waited; the disk holds one
  build of the window, so window pieces go one at a time and no second build runs beside the commit's
  check; a worker stopped at a usage limit and the session stood idle for five hours.

**The work runs without gates again (call 304, Patrick, 2026-12-11: "no gates needed run everything").**

Everything is in this branch; nothing that matters was left on the machine it was built on.

1. Read `CLAUDE.md`, then this file, then `DECISIONS.md` calls 256 to 301 (300 and 301 are Patrick's of 2026-12-08: local-only is client data on the machine and bars no tool; use what is needed, code and all, and fit what people need; 286 is Patrick's of 2026-12-07: the cloud, the record kept current, pictures read from each user's seat; 287 is what the first read from the seats found in the manual's pictures and where each group goes; 289 accepts the card of the tool in hand and says where what its judge left goes; 290 rules the survey of words: what "none", "no figure" and "not entered" mean, a message is never cut, a clash's label, and which piece takes each; 291 accepts the manual's trade sections and says what their judge found in the program; 292 and 293 rule the three places the wording pass stopped; 294 accepts its first piece, W1, lists every word that changed and says where what its judge found goes; 295 rules what each seat found in the manual's pictures; 296 and 298 are piece S, its first round and its acceptance; **297 is Patrick's of 2026-12-08: the screens were wordy and read as a machine's, and the words are to be construction's, short, confirmed against existing construction software**; 299 is the vocabulary that answers it, and its pieces).
2. Build and look: `cargo test --workspace`, then `cargo run -p plumbline -- sixteen /tmp/h.json` and
   `cargo run -p plumbline-app -- /tmp/h.json`. The window that opens is the accepted layout (call 275).
3. The faults owed, one small piece at a time, each accepted (the lead's run, a judge, the commit check)
   before the next is issued:
   **call 297's work first** (it takes the place of W2a, W2b and W3). The vocabulary is decided:
   `VOCABULARY.md`, one thing one word (call 299), and `tools/gate-language.sh` refuses a word on
   `tools/words-retired.txt`. Its pieces, each run on the window and judged before the next: V1 the job's
   menu and its sheets: **accepted (call 306)**. V1b, Import's first three buttons (Drawing, Sample assemblies, Sample
   catalog): **accepted (call 308)**. V1c, V4a, V4b and V4c (Import's order and its list; VIF and cost impact; Alternates and
   Compare; the Takeoff tab): **accepted (call 315)**. Each alternate's price on the compare: **accepted (call
   318)**. **V4d (the Estimate tab's columns and empty lines:
   `handoff/contracts/contract-299V4d.md`): accepted (call 338)** (call 321: its
   139 tests and the gates pass; one line of `vocab4w` was red, a count cut in its cell, and is ruled; the
   worker mends it, then the lead's window runs and a judge; mended at bd15e7f, and on its programs
   `vocab4w`, `moneyw`, `pricew`, `renow`, `fixes197w`, `shapebenchw` and `roofw` each pass alone on its
   first run; **a judge read their pictures from eight seats (call 332,
   `research/judgment-estimate-words-1212.md`): no retired word on any picture or map, every count
   adds; the piece stands**; the whole check and the commit's check
   passed on 61b1024); then **V4f, what the seats found: accepted (call 347, on 3dad164)**
   (`handoff/contracts/contract-299V4f.md`, `demos/vocab4w.md` piece f, with the lead's mend of call
   345); then **V4e, a clash's words: accepted (call 352, on fda102c)**; then **V5a, the model's reasons under the Recap cut to a line** (call
   329: `demos/words5a.md`, `handoff/contracts/contract-329V5a.md`; not built);
   `research/words-sheet-1211.md` is the survey V4 is written from. The manual's pictures:
   `manual/taken.tsv` says the commit each is of; all are retaken once after V4d and V4e. Then V2 the dock, the tools, the view; V3 a thing's panel, the
   items, Edit item; V4 the estimate window; V5 the model's and the command line's words; V6 on, the
   messages cut to a line, never losing a figure, a Known, Assumed or Unknown, or what a total excludes.
   Then piece S2 (calls 296 and 298: what was said, shown while a list is open at the left, as on the
   bench; the estimate window's foot never cut; a way from the strip to the list); piece T and piece T2 (**accepted, call 338**: pad footings, posts and beams in the takeoff, and the size a trim line's own words name; judged cold three times, no wrong money; T3, three writings more, is in the tree as a checkpoint and is being mended, call 337): its page is `demos/structure-takeoff.md`, its contract `handoff/contracts/contract-319T.md`; call 291: a
   trim line's size read where it is written "5/4 x 6"; pads, posts and beams in the takeoff; a pad
   footing's concrete. Not right and held: no entry says a drawn thing's size is not known (`PROPOSALS.md` 47); the takeoff's older lines say how many are missing from a total and not which; temporary work is counted as work to build and the word is lost; the softwood standard's sizes drawn are not whole (1x2, 2x2, 4x4, 6/4); "1by6" written without spaces is not read and "1x6’s" reads as feet; a plain size with a fraction after it ("1x6 1/2 in reveal") names no size and says so (call 333); a part number ("model 2x4-100") draws a 2x4; a line "Base 1 x 6" on a window is drawn as casing; at the command line `type pad --round` is offered and refused, a pad's `show` gives nine places and "above ... -2.17", and "plan area unknown" where only the thickness is); piece R (call 295: what each trade
   reads on its own work); the look piece (section G lines 3, 8 and 14; "Bearing";
   what calls 282, 284, 285, 287, 289, 291, 294, 295, 296 and 298 sent it).
   **A second lane, beside these** (call 301; the model's and the command line's side first; none of it
   is one of the thirteen): F0 a study of the files each seat is handed and a trial of `truck` reading
   STEP made by build123d (`research/study-files-and-kernels-1208.md`: **done, and read in call 302**: makers hand out Revit
   families and DWG, not STEP; `truck-stepio` fails on arcs and is not used; `monstertruck` read every
   trial part); F1 a maker's model as an item: the trial on makers' own files is **done and read (call 307;
   `research/trial-makers-files-1211.md`)**; **F1b, an OBJ or a STEP file imported as an item, is accepted (call 317;
   `demos/maker-shape.md`)**; **F1c, a DWG model imported as an item, is designed (call 320)**: its trial is
   done (`research/trial-dwg-1211.md`: `cadkit-dwg` reads a box of 3D faces right in all six years of the
   format, a mesh right from 2004 on and short and silent in a 2000 file, and no solid), its page is
   `demos/maker-dwg.md` with twenty-eight made-up files, its contract `handoff/contracts/contract-320F1c.md`;
   **it is built and mended twice, in the tree as a checkpoint, not accepted (calls 322, 323)**: what is
   not shown in the file is left out as AutoCAD shows it; the lead's run of its 201 tests, three
   demonstrations (the page's 28 steps) and the gates is green, and a maker's own file kept in scratch
   reads at its nominal 24 in. **A judge read it cold and it gives a wrong size as right three ways (call
   325, `research/judgment-dwg-1212.md`)**: a file damaged by one bit is taken as whole (a row 299 in long
   read 302 in and 340 in), a mesh's point that no face uses and a face of no size set the width (500 in,
   5000 in for a box 24 in wide); two bodies of loose faces are not said to be two; an xref is not said.
   The page has them as steps 29 to 35, red today; `handoff/contracts/contract-320F1c-fix3.md` is the
   mend of the sizes. **The words are ruled sentence by sentence (call 327)** and mended
   (`handoff/contracts/contract-320F1c-fix4.md`; the page's steps 36 to 45 with nine more made-up
   files, thirty-seven in all). **Both mends are in the tree as checkpoints, not accepted: by the lead's
   run on the main tree 1,227 tests pass in the five crates they touch, and the page's 45 steps, the
   DXF page, the OBJ and STEP page and `kind.sh` pass**. **A second judge read it cold (call 331,
   `research/judgment-dwg-1212b.md`): of 2,760 damaged files none was taken with a wrong size, and
   five points stood** (a face set at no size by its block gives a width of 5000 in; a mesh set in a
   row is not counted as bodies; a mesh face naming a point it does not hold is dropped without a
   word; `kind` and the plan's road answer some files otherwise than the import; and, on the OBJ
   road, a model at a site's coordinates is given a wrong size as right). They are a smaller third
   mend (`handoff/contracts/contract-320F1c-fix5.md`, the page's steps 46 to 50 and the OBJ page's
   step 22: **in the tree as a checkpoint, not accepted and not judged**: by the lead's run the
   1,239 tests of the model, the command line, the plans, the files and the bodies pass, none
   failed, and `maker-dwg.sh` (50 steps), `maker-shape.sh` (22), `dxf.sh` and `kind.sh` pass; a
   file named .dwg that is not one is refused on the plan's road in the words `kind` gives, call
   334); **a third judge found the DWG road's points as ruled and the OBJ road's mend wrong for a
   file that writes a face before its points (24 in given for 124 in, where the program was right
   before the mend): call 335, `research/judgment-dwg-1212c.md`; a fourth, smaller mend,
   `handoff/contracts/contract-320F1c-fix6.md`, the OBJ page's steps 23 to 27 and this page's step
   51, not built**. Files cut short, counted: no cut gave a wrong size, and a file cut by up to
   about 128 bytes off its end still reads whole and right. Not right and kept: six one-face meshes
   are six bodies; loose faces 0.00002 apart are two; three meshes apart in one block set once are one body; a PDF or a DXF named
   .dwg is read on the plan's road as what it begins as while `kind` says only that it is not a DWG; a DWG under an IFC's, a PDF's or a job's
   ending is refused in that road's words; the whole check and the commit's check are owed;
   then a Revit family answered with what to ask its maker for; F2 the harness's door; F3 a
   shape's rows that cut, drill, ease, turn and sweep; F4 the model as glTF and the clashes as BCF.
   `research/survey-cad-repos-1208.md` is the eight CAD projects Patrick sent, read at their own pages.
4. A piece that comes back a second time not accepted is made smaller before it is sent back.
5. Then, in order: part B2, part C, step 7 (the three long files), step 8 (the name), step 9 (items 9 to 12
   judged again), the tag, and the production ruling asked of Patrick.

## What only Patrick can give (nothing waits on it)

A sanitized hand estimate in `refs/` (item 13); a sanitized PDF with his own measured
marks (`QUESTIONS.md` Q36); a real LAZ and a real E57, sanitized; the production
ruling, after the tag.

## How the work is run

`CLAUDE.md` has the rules and the seats. `handoff/README.md` has how a worker and a
judge are briefed, with the contracts as patterns. Two working copies at most are
built in at once, and never while a window run holds the lock.
