# Contract 378M2Wb: what a tool draws is priced as its card says

Call 378 (read it first), call 374 and 376 for the estimate's list, calls 363, 367 and
368 for the rule itself. The check is `demos/pricedcardw.md`, written first: you write
`demos/pricedcardw.sh` to it, in the manner of `demos/pricedw.sh` and `demos/firstw.sh`
(the kit is `demos/window.sh`), and the model's tests before the window.

## What is built, in this order

1. **The model** (`crates/world/src/editing/put.rs`, beside `wall_type_for`):
   `wall_type_priced(job, thickness, priced_as: Option<&str>, how)`, and the same for
   a door or window (`opening_type_priced`) and a floor (`floor_type_priced`): the
   first type by path of that size, with no layers, whose `priced_as` is the one
   asked; where there is none, a new one, named "<size name as today>" for none and
   "<size name as today>, <assembly>" for an assembly (through `free_type_name`), its
   rule said by `editing::type_priced_as` so that an assembly that is not the job's or
   does not go on the kind is refused in the model's words and no type is left
   behind. And what the card reads when it is left alone: the `priced_as` of the type
   `wall_type_for` (and the two others) would find, without making one. Tests in a new
   `crates/world/tests/call378.rs`, as `demos/pricedcardw.md` lists them. Each new
   public function has its row in `PORTMAP.md` (`tools/portmap.sh` must pass; say
   where in BIMCraft you looked: `/home/user/ipedrax/bimcraft`).
2. **The cards** (`crates/app/src/tools.rs`, the fields at `Tool::Wall => &[("Thickness"
   ...`; the entry state in `crates/app/src/main.rs` and `model.rs`): points 1 to 3 of
   the call for Wall, Door, Window and Floor. The field is a control named "Priced
   as" with what it reads beside it; it opens rows named "Priced as <assembly>" and
   "Priced as Not priced" is NOT a name: the row for none is named "Not priced". The
   pattern is the estimate's list (`crates/app/src/sheet.rs`, `priced_as_groups`) and
   an item's panel (`panels.rs`, "Priced as row"). What is picked is kept for the
   tool while the window is open, as a typed thickness is. Every place the four tools
   find their type (`wall_type_for`, `opening_type_for`, `floor_type_for` in
   `tools.rs`, the by-face wall too) asks the model's new function when the card was
   picked, and the old one when it was not.
3. **The count of line items** (point 4): at the right of each assembly's row, in the
   card's list and in the estimate's list (`sheet.rs`), `view::so_many(n, "line item")`
   from the snapshot's `assemblies`.

## Files you may touch

`crates/world/src/editing/put.rs` (the new functions only), `PORTMAP.md`, new
`crates/world/tests/call378.rs`; `crates/app/src/tools.rs`, `main.rs`, `model.rs`,
`panels.rs` (the card only), `sheet.rs` (point 4 only); new `demos/pricedcardw.sh`;
`README.md` (one row).

## What does not change

- No number, no saved-job format, no sentence of the model. A person who never
  touches the new field sees and gets what they did before: `wall_type_for` and its
  two fellows are not changed.
- Every control keeps its name. No existing test, demonstration, gate or expectation
  is removed, renamed, skipped or made easier. If one fails, stop and write it down
  with what you think the cause is; do not change the other check.
- The unpriced sentence of the estimate stays words with no name on the map
  (`vocab4w` f7 counts on it).
- Words new on screen: "Priced as", "Not priced", the assemblies' names, "N line
  items". Nothing else without saying so in your notes. A card is a word or two a
  field (`VISUAL.md` section G).
- `demos/pricedcardw.md` is the lead's. If a line of it cannot be met as written, say
  so in your notes; do not change the line.

## How to run

Tests and builds through `tools/quiet.sh` with the lean settings, one build folder
(`$S/tgt-mine`): `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
CARGO_TARGET_DIR=$S/tgt-mine tools/quiet.sh cargo <verb> --offline -j2 ...`. Window
demonstrations only through `tools/window-run.sh`, on a frozen copy, **with nothing
building beside them**: `PLUMBLINE_BIN=<a folder with both programs>
WINDOW_RUN_OUT=$S/m2wb/run tools/window-run.sh pricedcardw`. Never touch
`/tmp/buildos-window.lock`. Red first on the frozen program as it was
(`$S/m2w/lead`), then green; then `pricedw`, `draww`, `toolsw`, `tracew`, `firstw`,
and `vocab4w` (forty minutes; it reads the estimate's list).

Look at every picture yourself before handing back, and say what each shows. Run
`cargo test -p plumbline-world -p plumbline-app` with `--no-fail-fast` and give the
totals.

No commit, no push. Notes as you go in `$S/m2wb/notes.md` (S is the scratch folder:
`/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad`).
Nothing of any real job, plan or name goes in a file, a test or a note: the houses
are made up.

## What you hand back

For each run named above, its line from `results.txt` (PASS or FAIL, which run) or
the words "not run" with the reason: a run that was not made is never reported as
passing or as unchanged. A frozen copy of both programs as you finished, in
`$S/m2wb/new`. The tests you added, by name; any test or check you changed, removed
or renamed, with the reason (the answer wanted is "none").
