# Contract 283C: the card of the tool in hand on a line of its own

Issued only after piece L (contract 283L) is accepted. Read first: `DECISIONS.md`
call 283 ("Decided, 2"), `demos/cardw.md` (the check, with its figures by hand;
it is the standard), `research/survey-small-1207.md`, and in
`crates/app/src/panels.rs` the functions `bottom_stack` and `build_bar`.

## What is built

The foot of the model window becomes two lines: the messages, the pointer's
strip and the card of the tool in hand above; the dock and the view's cluster
side by side below, where they stand now. The card is as wide as its parts ask,
never wider than the window less its margins, never wider than 980 units. A part
(the tool's name, a field with its label, "Set by" with its buttons, the entry
field, a button) is never cut or squeezed and goes down a line whole. The hint
may break its words, is never narrower than 240 units, and where less is left
for it goes down a line and takes the card's width. The dock does not move when
a tool is taken in hand. Where the card stands whole today (1600 by 960, the
first step) it is as it is today.

## Files you may touch

- `crates/app/src/panels.rs`: `bottom_stack`, `build_bar`, and `form_field` only
  if a field must be told not to shrink. Every control keeps its name on the map.
- `demos/cardw.sh` (new, on the pattern of `demos/waysw.sh`), and its row in
  `demos/README.md`.

## Rules

- No number, no meaning, no file format, no word on the screen changes.
- **No expectation of an existing test or demonstration changes, none is removed,
  renamed, skipped or eased.** If an existing check goes red, stop and report
  with its figures: the lead rules.
- The lines K1 to K7 are not eased. If a card honestly needs more than 100 units
  (a tool with more parts than the three checked, say), report it with its
  figures.
- Cargo, window runs, the lock, commits, refusals: as contract 283L, with
  `SCRATCH/283C/` and `WINDOW_RUN_OUT=target/window-run-283C`.

## Order of work

1. `demos/cardw.sh` from the check; run on the programs of before (the programs
   piece L was accepted on; the lead names the folder when this is issued): the
   red proof and K7's boxes, kept in `SCRATCH/283C/`.
2. The foot's two lines and the card.
3. `cargo test -p plumbline-app`.
4. Window runs on your frozen programs: `cardw`; `quietw` alone; then
   `waysw toolsw screensw`; then `lettersw navw moneyw` (the foot is under all
   of them).
5. Read your pictures as a person, the nine and K7's three, copied to
   `SCRATCH/283C/pics/`.

## Report (short)

What you changed; the red proof; each run and its result; what is not right;
what you could not do. Notes to `SCRATCH/283C/notes.md` as you go.
