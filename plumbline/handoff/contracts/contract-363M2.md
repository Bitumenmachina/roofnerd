# Contract 363M2: a thing is priced as its type or its kind is (the model and the command line)

Call 363 (read it first: it is the design and is not changed without asking the
lead), then `demos/pricedas.md`, which is the check and is not changed without
asking either. Then how an item does the same today: `crates/world/src/editing/items.rs`
(`item_priced_as`, `price_as_its_item`, `ItemFollowed`), calls 107, 196 and 199 in
`DECISIONS.md` (find them with `DECISIONS-index.md`; never read the file whole).
One worker. The lead accepts on the diff and the demonstration's lines.

## What is built, in this order

1. **The script and the red run, before any change to the program.**
   `demos/pricedas.sh` builds the cottage of `demos/pricedas.md` from an empty job
   at the command line and checks p0 to p10. Run it on the program as it is
   (`PLUMBLINE_BIN=<the frozen program>`), keep what it said as
   `demos/pricedas-before.txt`: p0 passes there (it says what is refused today) and
   p1 onward are red. Stop and tell the lead if a hand figure of the paper is not
   what the program gives when the cottage is priced the old way.
2. **What is held** (call 363, points 1 to 3, to the letter): `priced_as` on
   `WallType`, `FloorType` and `OpeningType` in
   `crates/world/src/building/model.rs`, with `serde(default)` and left out when
   `None`; a component on the job for the kinds with no type, written under
   `pl::priced_as` by `crates/world/src/file.rs`, left out when empty. Checked as
   an item's is (not blank, no stray spaces). `SPEC.md` gains the three fields and
   the key, in the form its neighbours have.
3. **The rule** (points 4 to 7), in a new file `crates/world/src/editing/priced.rs`
   taken in by `mod` and `pub use` as its neighbours are: saying a type's or a
   kind's "priced as" with what followed (the shape of `ItemFollowed`); putting it
   on a thing as it is drawn, called from each place a wall, a strip footing, a
   door, a window, a floor, a room, a roof and its planes and edges, and a
   low-slope area are made; `apply` to every one of a kind. The lines go onto a
   thing by the same function `apply` on one thing uses (`Job::apply_as`,
   `change_assembly_in`): no second road for a cost line. All or nothing, as the
   item's is.
4. **The command line** (points 8 to 10): `crates/cli/src/main.rs` (`run`, `usage`)
   and the file its `set` and `apply` live in. Words short and a builder's.
5. Tests added: `crates/world/tests/` (the rule, the saved job read and written,
   an old job read) and `crates/cli/tests/`.
6. `README.md`: one line for the demonstration.

## What does not change

- No test or assertion is removed, renamed or eased, and no expectation moves. If
  one has to, stop and ask.
- A job that says no "priced as" for a type or a kind: every figure, every
  sentence and every byte written, as before. The sample whole house is
  `880d9fd3c364b5f7`. `demos/` other than the new one pass unchanged.
- The model's sentence "nothing is priced on N things ..." (`crates/world/src/view.rs`).
- The window (`crates/app`), beyond naming a new field where a type is built in
  code. The database workbook. The BIM file.

## Files

`crates/world/src/building/model.rs`, `crates/world/src/components.rs`,
`crates/world/src/file.rs`, `crates/world/src/editing/priced.rs` (new),
`crates/world/src/editing.rs` and the `editing/` files that make the things named
above (the call added, nothing else), `crates/world/src/job.rs` only if a helper
has to be shared, `crates/cli/src/main.rs` and the cli file `set`/`apply` live in,
tests added, `demos/pricedas.sh`, `demos/pricedas-before.txt`, `SPEC.md`,
`README.md`; any other file only where a type is built in code and must name the
new field, each listed in the notes.

## Runs owed at hand-back

`cargo test --workspace` (through `tools/quiet.sh`, one crate at a time if the
disk is short: `-p plumbline-world`, `-p plumbline`, `-p plumbline-files`,
`-p plumbline-sheets`, `-p plumbline-ifc`, `-p plumbline-plans`,
`-p plumbline-roofing`, `-p plumbline-bodies`; `cargo check -p plumbline-app`);
`demos/pricedas.sh` red then green as said above; every command-line
demonstration that prices or applies (find them: `grep -l "apply\|priced_as"
demos/*.sh`, leaving out the ones whose names end in `w.sh`); the sample house's
file compared with the old program's; the three gates from the repository root;
`tools/portmap.sh` (new public items under `editing*`: say where in BIMCraft you
looked before calling them ours).

## Rules of the house

Made-up names and numbers only. Nothing is committed or pushed by the worker: hand
back the diff, the notes (written as you go), and the red and green runs.
