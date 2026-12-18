# Contract 374M2Wa: the estimate's unpriced line prices by type and by kind

Call 374 (read it first), calls 363, 367 and 368 for the rule itself. The check is
`demos/pricedw.md`, written first: you write `demos/pricedw.sh` to it, in the manner
of `demos/fixes197w.sh` (the kit is `demos/window.sh`), and the model's test.

## What is built

1. **The model's view** (`crates/world/src/view.rs`): `not_priced_groups(job)`, each
   group its kind, its type's path and name where the kind has types, how many, the
   rule already said for it (the type's `priced_as`, or the kind's), and whether a
   rule can price it. The same things `nothing_priced_on` counts: the groups' counts
   sum to the count in `not_priced_said`, kind by kind. A test in
   `crates/world/tests/call374.rs` holds that on the cottage (26 in ten groups) and on
   the sample house.
2. **The estimate window** (`crates/app/src/sheet.rs`; what is open is kept beside
   `pricing_item` in `crates/app/src/model.rs`): points 1 to 4 and 6 of the call. The
   pattern is an item's "Priced as" (`crates/app/src/panels.rs`, search "Priced as
   row"): a button, rows, a pick that calls the model (`editing::type_priced_as`,
   `editing::kind_priced_as`), `derive`, `doc.edit`, and the model's sentences said
   (`RuleFollowed::said`). Every control has a name a script can click.
3. **Drawn under a rule** (`crates/app/src/tools.rs`): point 5, the model's
   `editing::drawn_said` added to what the tool says.

## Files you may touch

`crates/world/src/view.rs` (the one function and its struct), new
`crates/world/tests/call374.rs`; `crates/app/src/sheet.rs`, `model.rs`, `main.rs`
(only where `pricing_item` is set up), `tools.rs` (point 5 only), the snapshot the
sheet reads (where `pricing` is put in it); new `demos/pricedw.sh`; `README.md` (one
row); `tools/window-run.sh` only if it holds a list of names.

## What does not change

- No number, no saved-job format, no sentence of the model. The window says the
  model's sentences; it works out no count of its own.
- Every control keeps its name. No existing test, demonstration, gate or expectation
  is removed, renamed, skipped or made easier. If one fails, stop and write it down.
- Words: "Priced as" and the group names as `demos/pricedw.md` has them; nothing
  else new on the screen without saying so in your notes. Short, a builder's words.
- `demos/pricedw.md` is the lead's.

## How to run

Tests and builds through `tools/quiet.sh` with the lean settings, one build folder
(`$S/tgt-mine`). Window demonstrations only through `tools/window-run.sh`, on a
frozen copy, **with nothing building beside them**: `PLUMBLINE_BIN=<a folder with both
programs> WINDOW_RUN_OUT=$S/m2w/run tools/window-run.sh pricedw`. Never touch
`/tmp/buildos-window.lock`. Red first on the frozen program as it was
(`$S/m2w/old`), then green; then `pricew`, `moneyw`, `fixes197w`.

Look at every picture yourself before handing back, and say what each shows.

No commit, no push. Notes as you go in `$S/m2w/notes.md`.
