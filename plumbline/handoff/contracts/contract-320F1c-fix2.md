# Contract 320F1c-fix2: a block on a layer that is off; a body none of which is shown

The second mend of piece F1c (call 323). Smaller than the first. Read call
323 in `DECISIONS.md` and the page `demos/maker-dwg.md` (the paragraph
"What is not shown is not the thing", the three new rows of its table, and
steps 26 to 28). The three files are in `demos/maker-dwg/`; how they were
made is in `demos/maker-dwg/how/` (`gen5.py`).

## What is built

1. **A block is shown as AutoCAD shows it** (`crates/bodies/src/dwg.rs`).
   - Set on a **frozen** layer, or made not to show: left out whole and
     counted as a block (as now).
   - Set on a layer that is only **switched off** (not frozen, and the
     block itself not made not to show): the block is walked. Its parts on
     layer 0 take the block's layer, are not shown, and are left out and
     counted as what they are (faces, meshes). Its parts on layers of
     their own are shown or not by their own layers. A block inside it is
     ruled the same way by its own layer (layer 0 taking the outer
     block's).
   - A block walked this way counts among the blocks only if something of
     it was taken into the sizes.
2. **A file with a body and none of it shown**, and nothing drawn: refused
   with "nothing in the file is shown (left out, on layers not shown: 6
   faces)". Where there are lines too, the drawing's refusal stands as you
   wrote it.
3. **Steps 26, 27 and 28** in `demos/maker-dwg.sh`, each figure and each
   sentence as the page has it.
4. **Tests**: `block-on-off-layer.dwg` (24 x 18 x 34.5; hidden "6 faces"),
   `block-on-frozen-layer.dwg` (24 x 18 x 34.5; hidden "1 block"),
   `all-hidden.dwg` (refused, the sentence whole) in
   `crates/bodies/tests/dwg.rs`; one through the command line in
   `crates/cli/tests/makerdwg.rs`.
5. The doc comment of `Body.unread_first` says DWG's use as well as OBJ's.

## What moves, and nothing else

Only what a DWG file with something not shown reads as. No other
expectation, no saved job, no other format. No test is removed, renamed,
skipped or given an easier expectation. Not this round: thickness.

## The machine's rules

As in your brief. `git status` in your copy lists both rounds' work and the
lead's copied files: that is as it should be (your copy is not committed
to); say only which files you changed this round.

## Done when

`cargo test -p plumbline-bodies -p plumbline-files -p plumbline` passes
(say the counts); `cargo build -p plumbline-app` passes;
`demos/maker-dwg.sh` passes through step 28; `demos/maker-shape.sh` and
`demos/kind.sh` pass; the three gates, `tools/licenses.sh` and
`tools/portmap.sh` pass. Report: files changed this round; each sentence
that changed, word for word; anything not right that you did not touch.
