# Contract 278D: the dock at larger lettering

For one builder, on a model that is not the lead's. The lead accepts by reading the
diff, the report and the pictures, then by its own window run and a judge.

## What is wrong

At 1366 wide the dock of tools loses its drawing tools as the lettering grows (four
of six at the first step, Wall and Door at the second, none at the largest), while
the view's cluster at the right foot keeps eight things on the same line
(`research/judgment-layout-1206.md`, findings 1 and 25). The cluster is about 550
units wide; the six building tools together are 366.

## What is decided (do not redesign it)

`DECISIONS.md` call 278, whole. In short:

1. **The view's cluster folds first.** When the dock cannot stand all six building
   tools by name beside the cluster *as it is in full*, the cluster folds: **Walk,
   Whole job and the north arrow** leave its line and stand as rows of the **View**
   list, under the same names on the map (`way<TAB>Walk<TAB>View`, and so on), doing
   exactly what they do now. The level, Layers, 3D, Plan and View stay on the line.
2. **Whether it folds is worked from the cluster's full width only** (measured when
   it last stood in full; estimated by `panels::view_width` before it has been
   measured), so it cannot flicker. The dock's plan (`panels::dock_plan`) is then
   worked against the cluster as it stands (its measured width, `view_real`).
3. **The opener's word.** Where the dock holds no building tool by name, the opener
   reads "Tools" on screen. Its name on the map stays "More tools".
4. At the first step of lettering at 1600 by 960 nothing changes on screen.

## The check, already written

`demos/quietw.md`, "What call 278 added": line **N8**, parts (a), (b), (c), with the
arithmetic by hand. You write N8 into `demos/quietw.sh` as it is written there, no
allowance, and nothing else in that script changes.

**Prove N8 red first.** Before changing the program, run `quietw` with your N8 on the
frozen programs of the present head (`SCRATCH/bin-276`, where SCRATCH is
`/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad`):
N8 (a) must fail at 1366 at the two larger steps (0 of 3 and 2 of 3) and every other
line must pass as it does today. Keep that log (`SCRATCH/278D/red.log`).

## Files you may change

`crates/app/src/clusters.rs`, `crates/app/src/panels.rs`, `crates/app/src/model.rs`
(state the fold needs), `crates/app/src/map.rs` (only if a row is needed for N8),
`demos/quietw.sh` (N8 only). Unit tests for the fold's rule beside the code, with the
figures by hand in the test's comment (when it folds, that it does not flicker, the
opener's word).

Nothing else. In particular: no other demonstration script, no other check, no gate,
no document, `demos/quietw.md` not at all.

## Rules

- No existing test, check line or expectation is removed, renamed, skipped or made
  easier. If one fails because of this change, stop and report which and why.
- Every control keeps its name on the map. A control that moves into the View list
  gets its `way` row through `clusters::ways`.
- Nothing is shrunk, cut with dots or put on a second line to make room. If one
  fold is not enough for N8 (the folded cluster measures more than 372.67 units at
  1366 at the largest lettering), **stop and report the measured widths**; do not
  invent a second fold.
- No number, meaning or file format of the job changes. What is kept between runs
  (the settings file) does not change.
- Words on screen are a builder's. The only new word is "Tools".
- Every cargo command goes through `tools/quiet.sh` (it waits for window runs), with
  `CARGO_TARGET_DIR=SCRATCH/tgt-mine --offline`. No build runs while a window
  demonstration runs. Never touch `/tmp/buildos-window.lock` or its queue by hand.
- Window runs: freeze your build (`cp` the two programs from
  `SCRATCH/tgt-mine/debug/` into `SCRATCH/278D/bin/`) and run
  `WINDOW_RUN_OUT=target/window-run-278D PLUMBLINE_BIN=SCRATCH/278D/bin tools/window-run.sh <up to three names>`
  from `plumbline/`. A demonstration's pictures are read only after its run has ended.
- Do not commit, do not push. Leave the work in the tree.
- If something you need is refused or not allowed here, stop and report it; do not
  work around it and do not ask anyone to do it for you.

## Done when

1. `cargo test -p plumbline-app` passes: the 125 there are, and yours.
2. `quietw` passes every line, N8 among them, on your frozen build.
3. `waysw toolsw screensw` pass (the ways, the dock's tools, lettering and sizes),
   then `navw sheetsw trimw` (the view's cluster is used by each).
4. You have looked at `demos/captured/quiet/` pictures of 1366 at each step of
   lettering and of 1600 at each step, as a person, and say what the dock and the
   cluster show in each (one line a picture).

## Report (short, your final message)

- What you changed, by file, in a few lines; the rule as built; anything that differs
  from call 278 and why.
- The measured widths of the cluster, full and folded, at each step of lettering.
- The red proof (N8's lines from `red.log`) and the green (N8's lines after).
- Each window run: name, pass or fail, and for a fail the last lines of its log.
- Tests added (names), tests changed (there should be none).
- The eight pictures, one line each. Anything that looks wrong to a first-time user.
