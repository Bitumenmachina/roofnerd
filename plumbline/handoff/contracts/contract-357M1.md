# Contract 357M1: four small faults the whole-set trial found

Call 357 (M1) and call 361 (the decisions for these four: read both first), then
`demos/mends1.md`, which is the check and is not changed without asking the lead.
One worker. The lead accepts on the diff and the demonstration's lines.

## What is built, in this order

1. **The script and the red run, before any change to the program.**
   `demos/mends1.sh` checks lines n1 to n4 of `demos/mends1.md` from empty jobs,
   through the command line a person uses (n4's first three points are tests in the
   model, added). Run it on the programs as they are
   (`PLUMBLINE_BIN=<the frozen programs>`) and keep what each line said as
   `demos/mends1-before.txt`: every point marked "today" must be red there, every
   point marked "holds today and is kept" green. Stop and tell the lead if a
   "today" point is not red: the demonstration is then wrong, not the program.
2. **n1, the database's tabs in the order they need one another.**
   `crates/world/src/database.rs`: `TABS` says an order and its comment says it is
   the order of need, and it is not (an item may name an assembly). The order tabs
   are *taken* in is the order of need; the order they are *written* in a workbook
   and listed to a person does not change (a workbook written today and one written
   after are the same file). Whole or not at all, as now.
3. **n2, the project manager's list** (`crates/world/src/export.rs`,
   `crates/files/src/write.rs`, `crates/app/src/bring.rs`): the words of call 361.
   No row and no figure moves.
4. **n3, a box off the sheet** (`crates/cli/src/found.rs`, and the finder only if
   the sheet's size in plan feet has to be asked of it): refused when the box lies
   wholly off the sheet, said in one line when it runs off it.
5. **n4, a unit whatever its letters' case** (`crates/world/src/units.rs`
   `parse_price`, and wherever else the search finds two units compared letter for
   letter on a path a person types into: list each place in the notes, mended or
   left and why). Two units that differ are still refused in the same words.
6. `README.md`: one line for the demonstration.

## What does not change

- No test or assertion is removed, renamed or eased. The expectations that move are
  the ones call 361 names, and only those: the project manager's list's two
  sentences (`demos/export.sh` and any test that quotes them). List every
  expectation changed, with its file and line, old text and new, in the notes. If
  anything else has to move, stop and ask.
- The saved job and every file written out, but for the two sentences of n2.
- The sample whole house's file (`880d9fd3c364b5f7`) and its job cost.
- The window, beyond the sentence in `crates/app/src/bring.rs`.

## Files

`crates/world/src/database.rs`, `crates/world/src/export.rs`,
`crates/world/src/units.rs`, `crates/files/src/write.rs`, `crates/app/src/bring.rs`
(the sentence only), `crates/cli/src/found.rs`, tests added in
`crates/world/tests/` and `crates/cli/tests/`, `demos/mends1.sh`,
`demos/mends1-before.txt`, `demos/export.sh` (the two sentences only), `README.md`;
any other file only where a quoted sentence lives, each listed in
the notes.

## Runs owed at hand-back

`cargo test -p plumbline-world`, `-p plumbline`, `-p plumbline-plans`,
`-p plumbline-files`, `-p plumbline-sheets`; `cargo check --workspace`;
`demos/mends1.sh` red on the old programs as said above and green on the new;
`demos/export.sh`, `demos/database.sh` (or the demonstration that brings a database
in and out: find it in README.md), `demos/bandwalls.sh`, `demos/findwalls.sh`,
`demos/planwalls.sh`;
the three gates from the repository root; `tools/portmap.sh` if a public item is
added under `crates/world/src/building*` or `editing*`. Every cargo command through
`tools/quiet.sh`, with the lead's build folder and settings as given in the brief.

## Rules of the house

Made-up names and numbers only. Words on screen are a builder's, short (CLAUDE.md,
"Speak construction"). Nothing is committed or pushed by the worker: hand back the
diff, the notes (written as you go), and the red and green runs.
