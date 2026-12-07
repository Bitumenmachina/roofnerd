# Contract 279T: two tags

For one builder, on a model that is not the lead's. Issued only after the dock piece
(call 278) is accepted. The lead accepts by reading the diff, the report and the
pictures, then by its own window run and a judge.

## What is decided (do not redesign it)

`DECISIONS.md` call 279, whole. The checks, written first: `demos/tagsw.md`, whole.

## Files you may change

- `crates/app/src/panels.rs`: the roof plane's pill only (search "Each facet: its
  number, its area, its pitch"): the plane's word, the room between its parts, its
  name on the map (`Named { name: format!("Tag ..."), scrolls: false }`, as the size
  tags have).
- `crates/app/src/model.rs`: `PlaneInfo` (a function beside `short` for what the
  plane is called on its tag), with a unit test.
- `crates/world/src/building/to_draw.rs`: the one place `run_tag` is called
  (a cable is given no size and the type name "cable"). `run_tag` itself, its
  signature and its words do not change.
- `crates/world/tests/call279.rs` (new): the model's test in `demos/tagsw.md`.
- `demos/pricew.sh`: the check of `demos/tagsw.md` added at its first picture;
  nothing else in it changes.
- `demos/tradesw.sh`: the words of the one wanted tag ("0.4 in power" becomes
  "power, size not known"); nothing else.

Nothing else: no other script, check, gate or document.

## Rules

- No existing test, check line or expectation is removed, renamed, skipped or made
  easier, but for the one in `demos/tradesw.sh` that call 279 names. If another
  fails because of this change (a test or a demonstration that reads a cable's tag
  or a plane's tag), stop and report which and why; do not change it.
- No number, meaning or file format of the job changes: the cable's jacket still
  draws, clashes and prices as it did; the saved job is byte for byte what it was.
- **Prove each check red first** on the frozen programs of before
  (`SCRATCH/bin-276`; SCRATCH is
  `/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad`):
  the two plane rows 0 of 2 in `pricew`; the cable's line "none" in `tradesw`.
  Keep the logs in `SCRATCH/279T/`.
- Every cargo command goes through `tools/quiet.sh`, with
  `CARGO_TARGET_DIR=SCRATCH/tgt-mine --offline`. No build runs while a window
  demonstration runs. Never touch `/tmp/buildos-window.lock` or its queue by hand.
- Window runs: freeze your build into `SCRATCH/279T/bin/` and run, from
  `plumbline/`, `WINDOW_RUN_OUT=target/window-run-279T PLUMBLINE_BIN=SCRATCH/279T/bin
  tools/window-run.sh <up to three names>`. Pictures are read after a run has ended.
- Do not commit, do not push. If something you need is refused or not allowed
  here, stop and report it; do not work around it and do not ask anyone to do it
  for you.

## Done when

1. `cargo test -p plumbline-world --test call279 --test call177` and
   `cargo test -p plumbline-app` pass (the 129 or more there are, and yours).
2. `pricew tradesw` pass, then `dressw glassw moneyw` (each shows a roof's tags),
   then `quietw`.
3. You have read, as a person, a picture with the roof planes' tags and one with
   the cables' tags, and copied both to `SCRATCH/279T/pics/`.

## Report (short, your final message)

What changed by file; the red lines and the green; each window run, pass or fail
(a fail with the last lines of its log); tests added, tests changed (one line of
`tradesw.sh`, nothing more); the two pictures, a few lines each; anything that
reads wrong to a first-time user.
