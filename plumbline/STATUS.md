# Status

What is so now. This file is short and is rewritten in place (DECISIONS.md call 238):
nothing is added below, and what is no longer so is taken out. How it came to be so
is the calls in `DECISIONS.md` (`DECISIONS-index.md` finds one). Everything this file
held before 2026-11-26 is `STATUS-history.md`.

**As of 2026-12-04, the lead. It is not a release candidate and it is not tagged.**
The work stopped here at Patrick's word, to be carried on from a fresh copy of this branch (call 260); "Where it stopped" below is the first read.

## Where the work is

Patrick's ruling of 2026-11-26 (call 237): the repository was not acceptable as it
stood. It is cleaned, in the nine steps below, before any new function is built; then
the build goes on without asking him, and what he is sent is the manual, changed.

| Step | What | Where it stands |
|---|---|---|
| 1 | The lead's checks in the repository | **Done.** `tools/check.sh`, `tools/window-run.sh`, `tools/quiet.sh`, `tools/index.sh`. |
| 2 | Window demonstrations made sure; all forty-five run with nothing beside them | **Done.** The kit is in (20a15ea): a press waits until the window has drawn. The lead's own run of all forty-five, one at a time with nothing beside it, has ended: all forty-five pass ("The window" below). Two had failed on their own stale expectations, were put right (call 241) and pass. |
| 3 | The manual; `demos/captured/` let go | **Done, and it goes on**: `manual/index.html` (written by `tools/manual.py` from `manual/manual.md`, this file and `manual/pictures/`) is published to Patrick as one artifact, `https://claude.ai/artifact/DTAkAoTGMcTYEkVAXdHLYt` (to change it: `tools/manual.py take` the new pictures, `tools/manual.py build`, `tools/manual.py page <file>`, and publish that file with the pictures to the same address). Seventeen pictures, each stamped with the commit it is of: all seventeen are of the build of 20a15ea, from the lead's run. `demos/captured/` is no longer kept in the repository. |
| 4 | The documents put right | **Done.** Three lists are written by tools and checked by the commit hook (`DECISIONS-index.md`, the table in `LICENSES.md`, the manual's page); the hook also checks that the README has one row for each demonstration and none for one that is gone. `TRY-IT.md` is gone: the manual takes its place. |
| 5 | The earlier program off the branch; the commit hook BuildOS's own | **Done.** It is on `main`, whole. |
| 5b | **Design review, and the window laid out again** (calls 239, 240) | **Parts A and B1 are built, are being mended in small pieces, and are not accepted; they are accepted together on the head (call 262).** A design judge measured the screens (`research/judgment-design-1126.md`); `VISUAL.md` section G has sixteen numbered lines and `demos/quietw.md` is the check, which now measures each box exactly with no allowance (call 263). **Part A** (calls 248 to 258): the house keeps most of the window at rest, the tools are 64 high and spaced, a place on screen and a turn of the view are asked of the program. **Part B1** (contract `handoff/contracts/contract-240B1.md`, notes in `handoff/240B1/report.md`): the Job panel is gone; the job's menu, the price and the view each stand as a small cluster; the dock of tools is one line at every size and folds what does not fit into More tools; a thing's panel is in rows; Tab puts the glass away. The two faults of part A's run have their causes and are mended (call 263). The look was judged twice by a judge on another model (`research/judgment-look-1205.md`, 55 points, call 264; `research/judgment-look-1205b.md`, 104 points, call 267). Call 264's mends are built but one: a thing no longer drawn is not yet let go (it was built wrong and is switched off, 2294d50). Call 267's first piece is written and its tests pass (checkpoint cb2e43b and the one after): no two floating things overlap (`quietw` line N7), the Layers list whole at 1600 by 960, small things. Its second piece is with the builder: the let-go for a door or window, the bench's Items list (call 268), "Where it came from", the tool chest's way to put it away. The 33 older window demonstrations are being run on this layout by a worker (`handoff/240B1/runs-1205.md`; call 268 rules what they met). **Owed before acceptance:** that piece; every window demonstration passing on the lead's own run; `tools/committed.sh`; the manual's pictures retaken (they are of the layout before this work). Then part B2, the files in the window (contract 240B2), and part C, the estimate window (call 243). |
| 6 | The window takes every kind of file the command line takes | **The model's half is built and accepted (call 242, as built); the window's half is not.** What a file is, and the reading and writing of every kind, are in one crate, `crates/files`, which the command line now calls: a move proved line for line, with the whole check passing on it. `plumbline kind <file>` says what a file is (`demos/kind.sh`). Bring in as one list of the job's files and Write out as one list (`demos/filesw.md`, part B2, contract 240B2) follow the layout's part B1. |
| 7 | The eleven files over 2,000 lines cut | **Eight are cut and accepted** (call 245): the model's, the plans', the BIM file's and the command line's, as a move proved line for line, with the whole check passing on the cut tree. The window's three (`panels.rs`, `scene.rs`, `tools.rs`) are cut after the layout work, which is rewriting them. |
| 8 | The name BuildOS through the code | **Designed (call 246), not begun.** Last, alone: the folder, the crates, the two commands and the environment names change by one script; no byte of anything the program writes moves (the sample house's checksum is the proof); a gate for the name. Contract 246N is written. |
| 9 | Items 9 to 12 judged again | Not begun. |

## What was run, and on which commit

- **The command line's side, on the tree with the files crate** (the lead's own run, 2026-11-28, `tools/check.sh` with the port map): 1,350 tests
  of the seven crates pass (the model 759, the command line 94, the workbook 7, the BIM
  file 131, the roof 122, the plans 231, the files 6); all 70 command-line demonstrations
  pass and none says FAIL; the three gates, the port map and the licence check pass; the
  sample whole house (`plumbline sixteen`) is 880d9fd3c364b5f7, as it has been, and
  prices at $393,981.66.
- **The window demonstrations on part A, the build of 23cd6c7** (the lead's own run, 2026-11-29 and 30): 25 of
  the 27 run passed; `cabinetsw` and `draww` failed twice, and their causes are found and mended (call 263). That
  run was of the layout before B1 and is not evidence for the head.
- **On the head's layout, workers' runs, not the lead's** (2026-12-05 and 06, one at a time, nothing beside them).
  The builder's, on the tree of 1c09e2d with piece 4b (calls 267, 268, 270): pass `sheetsw fixes197w moneyw movew
  waysw`, and on builds before piece 4b's last edit `toolsw draww cabinetsw pricew firstw bringw fieldw`;
  `quietw` passes every line but N1 (the first step of lettering only: the dock's box 74.00 high against a tool's
  73.60; mended since, call 272, not yet run). The window's crate: 128 tests pass.
  A runner's, on the build of 292812b, of the 33 never run on this layout (the table is
  `handoff/240B1/runs-1205.md`): 19 pass as they were (`carryw clashw d4w d5w dressw foundw gablew itemlibw itemneww
  itemsw pagew planw quantityw roofw shapebenchw shinglew tracew tradesw turnw`); 6 pass after their reach was
  mended (`lightw gableendw glassw layoutsw fixes209w roomlinew`, calls 266 and 268; `roomlinew` on its second run);
  `fixes197w` was the program's (the bench lost its Items list) and passes on the builder's run since; `benchw`
  got past that and then asked for Duct on screen, where it is now in the Systems list (call 270, mended in the
  script, not rerun); `navw screensw twoplansw scanw` were ruled in call 269, mended in their reach and pass; `trimw` and `renow`
  failed twice on the runner's own mends and are mended again in the scripts (call 271), not rerun.
  **The lead has run nothing on this layout yet. `tools/committed.sh` has not been run on any commit after 56da8e1.**
- **`tools/committed.sh` passed on 56da8e1**, the commit that holds the files crate (123
  test runs from a clean copy of the commit, the window's crate among them; run with
  `COMMITTED_LEAN=1`, call 253, the disk being short). The commit after it changes a
  tool and records only.
- After the earlier program left the branch, the roofing crate's 122 tests were run
  again and pass (three of them read two of its files, now kept byte for byte in
  `crates/roofing/tests/engine/`). The two rewritten gates were each proved red and
  green (`tools/gate-language.sh --self-test`; a socket and a network crate for
  `tools/gate-egress.sh`).

## The window

**The lead's run of all forty-five, each alone, on the build of 20a15ea** (scripts of
9b656b1, with the two put right under call 241; `tools/window-run.sh`, nothing beside
it; ended 2026-11-28). **All forty-five pass.** Forty-three passed on their first
run. **Two failed twice, on expectations that had gone stale, not on the program**
(call 241): `quantityw` expected a wall's list of figures as it was before calls 185
and 192; `scanw`'s search for file words did not leave out a row call 191 added. Both
were put right and each then passed on its first run. (`firstw` was once started
with its plan not yet in place and stopped within the minute, twice; with the plan
there it passed on its first run.) The window's 110 tests pass. The layout work of
step 5b changes the window: its builder's runs, and then the lead's, are owed on the
new layout.

**The rule that was broken, and is now held by a tool.** No build runs on the machine
while a timed window demonstration runs. On 2026-11-26 the lead ran builds beside them
in the idle class; `navw`, `tradesw` and `twoplansw` lost clicks or time, and a day's
window evidence with them. `tools/window-run.sh` holds a lock and waits for cargo to
be gone; every other cargo command goes through `tools/quiet.sh`.

**What the window cannot do that the command line can** (step 6): bring in a CAD
drawing (DXF), a TIFF, a scanner's own files (LAS, LAZ, E57), the measured marks on a
PDF, a maker's model, the database, the field's sheet; write out the issue list (BCF),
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

- **The layout was judged on 2026-12-06** (`research/judgment-layout-1206.md`, ruled in call 274): quiet and roomy
  at rest at the default lettering; four faults the judge weighs as blocking, owed in this order after acceptance:
  - **The dock loses its drawing tools at larger lettering**: at 1366 wide, down to "More tools, Move, Delete",
    while the view's cluster keeps eight things on the line. The first piece after acceptance.
  - **A roof plane's tag reads "4 97 SF 8:12"**: the plane's number runs into its area. Mended next, with the
    cable's label.
  - **The estimate window at larger lettering cuts the recap's words, and shows red on every unpriced line**
    (16 red words in one card). Part C's, with the tabs on two lines.
  The 28 lesser findings go to the look piece and the wording pass as call 274 sorts them.
- **"Bearing" is under "Where it came from"** (call 271): Behind the wall (bearing, and what is in the wall) stands
  inside that row of a wall's panel, which opens shut. A man who wants to say a wall is bearing does not look there.
  Goes with the look piece after acceptance; the map is to write a way to a control inside a shut row.
- **An empty tool chest says nothing** (call 270): the sample house brings no items, so the tool chest opens
  blank. It is to say how it is filled (Bring in, Starter tool chest; New item). Goes with the wording pass.
- **A cable's label reads as a pipe's** (the lead, reading `tradesw`'s pictures of 2026-12-06): with Sizes on,
  the electrical runs say "0.4 in power" and "0.4 in lighting". An electrician writes the cable (14/2 NM), not
  its thickness. Goes with the wording pass (call 267's list); what the estimate prices is not touched.
- **Part A's two failures have their causes** (call 263). `draww`: the script named the pointer as a fixed
  dot of the window, so its move was not due east and a foot came up 0.002 ft short; the script now asks the
  program for the place. `cabinetsw`: the comparison window 6 ft west of the run stands on the K of the
  Kitchen's own name; the window is being moved clear of it, and "none" stays. Neither was the program's.
- `roomlinew` passes only on a second run: one check reads 20 against "more than 20". It was so before this
  work; it is at its edge and is not loosened.
- **The tree holds part B1 half done** (the window a person opens today is B1's layout, not judged, with one
  known fault at larger lettering). The last commit that holds a window run by the lead is 23cd6c7.
- A scroll area cut to whole rows (`panels::whole_rows`, call 258) has not been judged in motion.
- `handoff/240B1/` holds part B1's hand-over while it is unfinished (its builder's notes and two working
  scripts, which prove nothing); the folder goes when B1 is accepted.
- **The look judge on B1's layout** (`research/judgment-look-1205.md`, call 264): quiet at the default
  lettering. Built since and not yet judged again: the dock on one line, the dollars riding kept, one wording in
  the view cluster. Owed: a thing not on show still selected; an empty strip over the dock; a message cut with
  dots; the job's menu scrolling at the smallest screen at the largest lettering; the small things. The sheets
  and the Layers list were not judged (no pictures yet).
- **The quiet check's line N1 failed at the first step of lettering** by four tenths of a dot (the dock laid 74
  dots high against 73.60). The dock's box is now given a whole dot under the figure (call 272, Q38 settled);
  the unit test passes, and it is **not yet shown in the window**: the lead's run of `quietw` is next.
- **Layout code the window no longer uses**, kept alive by four tests that state docks it no longer has (call
  264, "Open after piece 3a"). It comes out in a commit of its own after B1 is accepted.
- **The estimate window cuts words at the largest lettering** and the job's name at the default (call 264;
  part C's). The scene and the glass still read flat (a piece of its own after the acceptance).
- The manual's pictures and its published page are of the layout before part A.
- The window is behind the command line (step 6).
- **The window is busy and its tools are cramped** (Patrick, call 239). At 1600 by 960
  the panels and bars cover a little over half the window; about ninety controls are
  in view at once; eighteen tools sit in one row with labels near 10 px; Show is said
  twice; the Details panel repeats the estimate window. `VISUAL.md` now has the numbers (section G); the
  window does not yet meet them. Step 5b.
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

Everything is in this branch; nothing that matters was left on the machine it was built on.

1. Read `CLAUDE.md`, then this file, then `DECISIONS.md` calls 256 to 274.
2. Build and look: `cargo test --workspace`, then `cargo run -p plumbline -- sixteen /tmp/h.json` and
   `cargo run -p plumbline-app -- /tmp/h.json`. The window that opens is part B1's layout as its builder left it.
3. Parts A and B1 are accepted together, on the head (call 262): `quietw` on every line B1 owes, with no
   allowance (call 263: the map gives each box exactly); every window demonstration on the lead's own run,
   three names a call; a judge on another model on its pictures; `tools/committed.sh`; the manual's pictures
   retaken. The builder works in small pieces (`handoff/contracts/contract-240B1.md`, `handoff/240B1/report.md`).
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
