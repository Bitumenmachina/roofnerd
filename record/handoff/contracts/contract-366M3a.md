# Contract 366M3a: one road for the walls found on a drawn sheet (a move; nothing a person sees changes)

Call 366 (read it first), then `demos/sheetroad.md`, which is the check and is not
changed without asking the lead. One worker. The lead accepts on the diff and the
demonstration's lines.

## What is wrong

`crates/cli/src/found.rs` `sheet_run` (about lines 796 to 1102) reads a job's drawing,
finds its walls (`plumbline_plans::drawn`), turns the ones to lay into
`plumbline_world::plans::FoundWall` and lays them (`lay_found_as`). The reading, the
choosing and the turning are in the command line, so the window cannot offer found
walls without writing them a second time.

## What is built, in this order

1. **The script first**: `demos/sheetroad.sh`, lines s1 to s7, run with
   `PLUMBLINE_OLD` and `PLUMBLINE_BIN` both the frozen program: every line passes (it
   compares a program with itself). Keep it; it is the check for every step after.
2. **The road** in a new file `crates/files/src/walls.rs`, taken into `lib.rs` as its
   neighbours are: (a) the walls a job's drawing shows: the drawing by its name or
   path, with what the person may say (which drawing of the sheet, a box, by which
   dimension the sheet is scaled), giving back what the finder found and everything
   the reply needs that is not words; (b) laying a pick of them on the drawing's
   level: which walls in doubt are taken, a door's head, a window's sill and head,
   giving back what `lay_found_as` gives and what was left and why. No words for a
   person are made in the road beyond the refusals that are there today, moved as
   they are.
3. **The command line calls the road**: `sheet_run` keeps reading its flags and
   writing its reply, and does nothing else. The words of the reply stay where they
   are (`sheet_said` and the rest of `found.rs`).
4. `crates/app/Cargo.toml` takes `plumbline-files` (the window is to call the road
   in the next piece); nothing in `crates/app/src` changes.
5. Line s8: a test in `crates/files/tests/`.
6. `README.md`: one line for the demonstration. `PORTMAP.md` only if
   `tools/portmap.sh` asks for rows (it reads `crates/world`).

## What does not change

- Every reply and every file the command line writes, to the letter. No test or
  assertion is removed, renamed or eased, and no expectation moves. `demos/planwalls.sh`,
  `bandwalls.sh`, `wallruns.sh`, `findwalls.sh`, `planset.sh`, `plan.sh`, `mends1.sh`,
  `dxf.sh` and `scan-files.sh` pass unchanged.
- The scan's half of `find-walls` (`run`, lines ~239 to 470) is not moved here.
- The finder (`crates/plans`) and the model (`crates/world`).

## Files

`crates/files/src/walls.rs` (new), `crates/files/src/lib.rs`, `crates/files/tests/`
(a test added), `crates/cli/src/found.rs`, `crates/app/Cargo.toml`, `Cargo.lock` if it
moves, `demos/sheetroad.sh`, `README.md`.

## Runs owed at hand-back

`cargo test -p plumbline-files`, `-p plumbline`, `-p plumbline-plans`,
`-p plumbline-world`; `cargo check --workspace`; `demos/sheetroad.sh` with
`PLUMBLINE_OLD` the frozen program and `PLUMBLINE_BIN` the new: every line; the nine
demonstrations named above; the three gates from the repository root;
`tools/licenses.sh`.
