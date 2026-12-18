# Contract 367M2m: the mends of the pricing rule's judgment

Call 367 (read it first), `research/judgment-pricedas-1215.md`, call 363 and call 365
in `DECISIONS.md`. The check is `demos/pricedas2.md`, written first: you write
`demos/pricedas2.sh` to it, in the manner of `demos/pricedas.sh`, and tests.

## What is built

The seven points of call 367, as `demos/pricedas2.md` lines m1 to m9 hold them.

- Points 1 and 2 are in `crates/world/src/editing/priced.rs` (`priced_as`,
  `price_as_drawn`, `drawn_said`, `apply_to_kind`, `RuleFollowed::said`). A thing's
  mark is `Work` (`WorkStatus::Existing`, `WorkStatus::Demolish`). A marked thing is
  never given lines, never changed and never has lines taken off by a rule; it is in
  `left` with its mark as the reason, each time.
- Point 3 is beside the item's refusal in `crates/world/src/editing/changes.rs`
  (search "is what"): a type's `priced_as` and the job's `PricedAs`.
- Point 4 is where `show` is printed (`crates/cli/src/show.rs`). A job that says no
  rule prints the same bytes as before.
- Points 5 and 6 are in `priced.rs` and `crates/cli/src/main.rs`.
- Point 7 changes nothing; write one test in the model that holds it as decided (a
  wall given the rule's assembly by hand follows a change of rule, and what was
  entered on a line that comes off is named).

## Files you may touch

`crates/world/src/editing/priced.rs`, `crates/world/src/editing/changes.rs` (the
removal's refusal only), `crates/cli/src/main.rs`, `crates/cli/src/show.rs`,
`crates/cli/src/money.rs` and `drawing.rs` only where a sentence of these points is
printed; new `crates/world/tests/call367.rs` and `crates/cli/tests/call367.rs`; new
`demos/pricedas2.sh` and `demos/pricedas2-before.txt` (the red run on the program
as it was); `README.md` (the demonstrations' list, one row); `PORTMAP.md` (a row for
each new public item, saying where in BIMCraft you looked: `/home/user/ipedrax/bimcraft`).

## What does not change

- No saved-job format, no key, no field. No number except the lines J5 put on marked
  things.
- No existing test or demonstration is removed, renamed, skipped or made easier. If
  an existing expectation holds one of the three sentences point 6 changes (the stray
  colon; "said once"; the closing count), it moves to the new sentence and you name
  each one, file and line, in your notes. Nothing else moves. If anything else
  fails, stop and write it in your notes; do not change the expectation.
- The window's crate is not touched (it must still build: `cargo check -p
  plumbline-app`).
- `demos/pricedas2.md` is the lead's. If a figure in it is not what the program
  comes to once built, say so in your notes with the output; do not change the paper.

## How to run

From `plumbline/`, one build folder, nothing else building:

    S=/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad
    CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=$S/tgt-mine tools/quiet.sh cargo test --offline -j2 -p plumbline-world
    ... -p plumbline          (the command line)
    PLUMBLINE_BIN=$S/tgt-mine/debug demos/pricedas2.sh

The program as it was is frozen at `$S/m2/new/plumbline`: run `pricedas2.sh` on it
first (`PLUMBLINE_BIN=$S/m2/new`), keep its output as `demos/pricedas2-before.txt`,
and see m1 to m7 red. Then green on the new build. Then `demos/pricedas.sh`,
`demos/trim.sh`, `demos/mends1.sh`, `demos/export.sh`, `demos/database.sh`, the three
gates from the repository root, and `BIMCRAFT=/home/user/ipedrax/bimcraft
tools/portmap.sh`.

No window demonstration is run. The lock `/tmp/buildos-window.lock` is never
touched. No commit and no push: the lead reads the diff and commits. Everything
made up; nothing from `plumbline/refs/`.

## Hand back

Notes as you go in `$S/m2m/notes.md`: what was changed, file by file; each
expectation moved, with file and line; the red run and the green run, counted; what
was run and what it showed; anything not right.
