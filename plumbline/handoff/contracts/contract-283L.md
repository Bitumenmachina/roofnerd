# Contract 283L: lettering no larger than the window has room for

Issued only after the two tags (call 279) are accepted. Read first:
`DECISIONS.md` call 283 ("Decided, 1"), `demos/lettersw.md` (the check, with its
figures by hand; it is the standard, not this page), `research/survey-small-1207.md`,
and in `crates/app/src/screen.rs` the sections "lettering" and `follow`,
`lettering_step`, `keep`.

## What is built

The step of lettering shown is the step chosen or the largest under it at which
the model window is at least **680 by 424 units**, whichever is smaller; the first
step is always let. Larger where the next step has no room changes nothing and
says "No room for larger lettering in a window this size. Make the window larger
first." Larger and Smaller step from the step shown. A window made smaller than
its lettering has room for shows the largest step that fits and says once
"Lettering shown smaller to fit this window."; the step chosen is kept, is what
is written to the settings, and comes back without a word when there is room.
The map's `lettering` row: the step shown, its scale, then the step chosen.

## Files you may touch

- `crates/app/src/screen.rs`: one function that gives the step shown for a step
  chosen and a window's size (the two floors as named constants beside
  `LETTERING`), its use in `follow` and `lettering_step`, its tests (the ten rows
  of the check's table, exact; "what is kept is the step chosen").
- `crates/app/src/map.rs`: the `lettering` row's third field.
- Wherever else the step or its scale is read (`fit.lettering`, `fit.scale()`):
  only so that what is drawn follows the step shown and what is kept is the step
  chosen. Say each place in your report.
- `demos/lettersw.sh` (new, on the pattern of `demos/waysw.sh`), and its row in
  `demos/README.md`.

## Rules

- No number of the estimate, no meaning, no file format changes; the settings
  file is written as it is today.
- **No expectation of an existing test or demonstration changes, none is removed,
  renamed, skipped or eased.** A test that builds a `Fit` field by field may gain
  a new field and nothing else. If an existing check goes red, stop and report.
- If a line of `lettersw` is red after the piece for a reason that is not the
  lettering (two boxes over each other at 720 by 520 at the first step, say),
  report it with its figures; do not mend it and do not ease the line.
- If the window cannot be made smaller on the virtual display with `xdotool
  windowsize`, say so; session d is then a test of `follow` in the crate, with
  the same figures.
- Every word a person reads is as written above; the language gate
  (`tools/gate-language.sh`, from the repository root) passes.
- All cargo through `tools/quiet.sh` with `CARGO_TARGET_DIR=SCRATCH/tgt-mine
  --offline`. Window runs only through `tools/window-run.sh`, three names at most
  a call, on a frozen copy of your programs in `SCRATCH/283L/bin`
  (`PLUMBLINE_BIN`), `WINDOW_RUN_OUT=target/window-run-283L`. Never touch
  `/tmp/buildos-window.lock` or its queue. No build while a window run is going.
  Pictures are read after a run has ended.
- No commit, no push. If something is refused or not allowed, stop and report;
  do not work round it and do not ask anyone to do it for you.

## Order of work

1. `demos/lettersw.sh` written from the check; run on the programs of before
   (`SCRATCH/278L/bin`): the red proof, its log kept in `SCRATCH/283L/`.
2. The function and its tests; then `follow`, `lettering_step`, the map.
3. `cargo test -p plumbline-app` (129 today, and yours).
4. Window runs on your frozen programs: `lettersw`; then `waysw screensw quietw`
   (the checks that press Larger; `quietw` is long: give it a call of its own).
5. Read your pictures as a person: a3, b2, b3 with the list open, d1, copied to
   `SCRATCH/283L/pics/`.

## Report (short)

What you changed, file by file; each place the step is read and which step it
now reads; the red proof; each run and its result; what is not right; what you
could not do. Write notes to `SCRATCH/283L/notes.md` as you go.
