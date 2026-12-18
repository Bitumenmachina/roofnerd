# Contract 349W: "Whole job" frames what is built

Call 349 (`DECISIONS.md`), `research/trial-window-reference-1215.md` (what
the trial met) and `demos/wholejobw.md` (the lines j1 to j7, with the
figures by hand). Read the three first, then `CLAUDE.md` ("How the work is
done", and "For whoever builds next": the kit `demos/window.sh`).

Today the view's home is worked out once, when a sheet is brought in, as the
sheet (`crates/app/src/scene.rs`, where `doc.frame_on` is taken), and "Whole
job" (`scene.rs`, `frame()`, nothing selected) flies to that home whatever
has been built since. On a large sheet a traced room is then a small thing
on the page.

## What is built

1. `demos/wholejobw.sh`, written first, from `demos/wholejobw.md`: it drives
   the real window from an empty job with the kit, brings the made-up sheet
   in as `demos/planw.sh` does, and checks j1 to j7, one line each, PASS or
   FAIL with what it read. The view's figures are read from the last line of
   `$PLUMBLINE_MAP.view` after `view_rest` (column 5 is how far back it
   stands; `scene.rs` line ~1952 writes it). **Run it red on the programs
   of before your change** (`PLUMBLINE_BIN` names them; the lead gives the
   folder) and keep that output: j3 is to be red, and say what else was.
2. The model's picture for the window (`crates/app/src/model.rs`,
   `Snapshot`) keeps, beside `extent`, the reach of what is built: the same
   reach before a drawing's corners are added to it. `None` while nothing is
   built.
3. `frame()` with nothing selected: where a drawing is laid in the job and
   something is built, the view flies to the built reach, worked out by the
   same arithmetic as the home is (the size times 1.6, the middle on plan,
   0.42 of the height up, shifted into the free part of the window as the
   home is). In every other case it flies home, as today. The words said
   stay "The whole job, in view."
4. One test in the app's crate for the arithmetic of 3, if it can be had
   without a window (a function of the built reach that gives the pose).
5. `README.md`'s list of demonstrations: one line for `wholejobw`.

## What does not change

- `orbit.home`, what the wheel can back out to, the first framing of a job
  or of a sheet just brought in, the framing of a selected thing, the plan
  view's framing, and "Whole job" in a job with no drawing: each as today.
  j5 and j6 hold them.
- No number, no meaning, no file format, no word on a screen. No test or
  demonstration is removed, renamed, skipped or made easier. If something
  existing has to move for this to work, stop and say so in your notes
  instead of moving it.
- No control's name on the map.

## Files you may touch

`crates/app/src/scene.rs`, `crates/app/src/model.rs`, `demos/wholejobw.sh`
(new), `README.md` (one line). `demos/wholejobw.md` is the lead's: if a
figure in it is wrong, say so in your notes and do not change it.

## How it is run

From `plumbline/`, with the lean settings the lead gives you. Every cargo
command goes through `tools/quiet.sh`. A window demonstration is run only
through `tools/window-run.sh`, on a frozen copy of the two programs, **and no
build runs while one is running**. The window's lock files are never made,
removed or touched by hand. Stop only what you started. Do not commit, do
not push, do not touch git's settings.

Run, and report each with its result:

- `cargo test -p plumbline-app` (140 passed before you; say the new count);
- `wholejobw` red on the programs of before, then green on yours;
- `navw`, `planw` and `cabinetsw` on yours (they move the view or press
  "Whole job"): each PASS on a first run, or say which line failed and what
  it read;
- the three gates from the repository's root.

Look at j7's picture yourself and say what is on it.

## What comes back

A notes file in the scratch folder the lead names, written as you go: what
you changed and where, each run with its result, anything you found that is
not right and left alone (for one: whether "Whole job" in a job with no
sheet, begun empty and grown past the first framing, still shows the whole
house; do not mend it, say what you saw in the code). The diff. The folder
of the frozen programs you ran. The picture of j7.
