# Contract 346F: the wall finder says what it drops, and finds a wall whose face runs on

Call 346 (`DECISIONS.md`), `research/diagnosis-wall-finder-1214.md` (the
cause, and a mend that was tried and not accepted) and `demos/wallruns.md`
(the made-up sheet and its lines w1 to w9, worked by hand). Read the three
first, then `CLAUDE.md` ("How the work is done").

The finder for drawn plans drops, without a word, a wall whose face lies
end to end with another wall's face, with a door's leaf, or with a line
across a bay's mouth: a face line is joined to what runs on from it, and
the joined piece is then too long for the line beside it to be "alongside"
(`drawn/parts.rs`, `alongside()`, the share of the longer piece). A box
changes the answer because a line that crosses the box's edge is left out
whole.

## What is built, in this order

**Part 1: nothing is dropped without a word.** Before any wall is found
differently.

1. `demos/wallruns.sh`, written first: it draws the sheet with
   `demos/wallruns.py`, makes a job, sets the scale from the north wall's
   outside line (16 ft), runs `plumbline find-walls` on the whole sheet and
   in the box of w9, and checks w1 to w9 one line each, saying PASS or FAIL
   with what it read. **Run it red on the programs of before your change
   and keep that output**: say which lines were red.
2. The finder counts, under "not taken as walls", a line that lies beside
   another within a wall's thickness for part of the other's length and is
   not taken as a wall's face, under a reason of its own, in a builder's
   words (one short line: `CLAUDE.md`, "Speak construction"). It is no
   longer counted as having no line beside it. The counts add with the
   walls' own lines to the lines of the sheet (w1, w2).
3. Part 1 changes no wall found: `plumbline find-walls` gives the same
   walls on the made-up sheet as before, and the plans crate's tests pass
   with no expectation moved other than the counts and words under "not
   taken as walls" (name each that moved and why).

**Part 2: the rule.** Yours to find, inside `crates/plans/src/drawn/parts.rs`
and `drawn/finding.rs`.

4. A wall is found where two lines run beside each other at a wall's
   thickness for a wall's length, whether or not either line runs on past
   the other as something else (w3 to w8).
5. A doorway is as wide as the gap in the wall, not as the gap less a leaf
   drawn across it (w5).
6. A box does not change a wall that lies inside it (w9). What the box
   cuts, it says.

## What is known not to do

- `.max` to `.min` in the share: too loose (walls found between lines that
  are not a wall's).
- An exception for a short closed piece (`closed_short`): finds the made-up
  walls, reads the doorway 2 ft, and puts three sound walls of the
  reference sheet in doubt. Not accepted.

## What is not this piece's

No change outside `crates/plans/src/drawn/` and its tests, `demos/wallruns.sh`,
`README.md` (the demonstration's line in the list) and, if a word under
"not taken as walls" is printed by it, `crates/cli`. Not the window, not
`crates/world`, not the saved job, not `DECISIONS.md`, `STATUS.md`, the
gates or the tools. No test is removed, renamed, skipped or given an easier
expectation; a threshold is not moved to make a line pass without saying
which walls of which test it changes.

## The machine

One build folder, the lead's: every cargo command as
`CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=<the folder you are given> tools/quiet.sh cargo <verb> --offline -p plumbline-plans` (and `-p plumbline` for the command line). `quiet.sh` waits
while a window run is going: let it wait, do not go round it. No window
run is yours. The reference sheet is not yours either: the lead runs it.

## Done when

- `demos/wallruns.sh` passes, every line, and was red before (which lines,
  kept).
- `cargo test -p plumbline-plans` passes; say the count before and after,
  and every expectation that moved, with its reason.
- `demos/findwalls.sh`, `demos/planwalls.sh`, `demos/dxf.sh` and
  `demos/scan-files.sh` pass with no expectation moved.
- `tools/gate-language.sh` passes.
- You hand back: the files changed; the rule in three lines; the red and
  the green output of `wallruns.sh`; what you tried that did not hold; what
  is not right. Nothing is committed by you.

The lead then runs the reference sheet: the three walls missed are found,
and no wall found before is lost or newly in doubt. If that fails the
piece comes back smaller, part 1 alone.

## Added by call 351 (2026-12-15)

Part 1 is taken. Part 2 as first built is not accepted: on the reference
sheet it lost walls found before and put sound ones in doubt. **Part 2 is
a second pass that only adds**: the first pass is the finder untouched; the
second looks only at the lines the first left unpaired, applies the
cut-at-stops rule among them, keeps a wall only where no first-pass wall
stands on that stretch, and never removes a first-pass wall or puts one in
doubt. A first-pass wall's end may move where a second-pass wall now
stands at it; nothing else of it does. `wallruns.sh` w10: nothing found
before is lost or newly in doubt.

`demos/scan-files.sh` is added to the files of this piece: with
`PLUMBLINE_BIN` set it takes its example from beside that program and
never builds; without it, it builds through `tools/quiet.sh`.

