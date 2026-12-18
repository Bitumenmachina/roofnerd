# Contract 299V4c: the Takeoff tab, in the window

The third piece of V4. The estimate window's tab "Building" is **Takeoff** and
what is "set down" on a level is **placed** (`VOCABULARY.md`). The window's
crate only; no number, no meaning, no file written or read back, and no test's
expectation moves other than the words named here.

Read first: `CLAUDE.md`, `VOCABULARY.md`, `demos/vocab4cw.md` (every line a
person is to see), `research/words-sheet-1211.md` part A4,
`handoff/contracts/contract-299V1.md` (its rules and its machine's rules hold).

## What is built

Only inside quotation marks in `crates/app/src/sheet.rs` (the function
`building`, `set_down`, and the tab's name where the tabs are listed):

1. The tab "Building" → "Takeoff". `Tab::Building` and the functions keep
   their names. The dock's group "Building" in `panels.rs` is not the tab and
   stays.
2. "Set down on this level" → "Placed on this level"; the map's row "Set down
   on {level}: {said}" → "Placed on {level}: {said}".
3. "This job has no levels: no walls or floors are entered." → "No levels.";
   "No walls, floors or rooms are drawn on this level." → "Nothing drawn on
   this level."; the column "Wall or floor, and its type" → "Wall or floor";
   "height unknown" → "height Unknown"; "Footings, {n}: their length, and
   their concrete" → "Footings, {n}"; "{type}, all of that type" → "{type},
   total".
4. The lines that come from the model's crate (what a kind of placed thing is
   called and counted as) stay: V5.

`tools/words-retired.txt` (repository's root) gains `app	set down on|all of that type|and its type`.

## The check

`demos/fixes209w.sh` and `demos/fixes197w.sh` read "Placed on Ground: 2
furnishings" and "Placed on this level" where they read the old words, and
click `sheet "Takeoff"`; `demos/house.sh` clicks it; `demos/twoplansw.sh`'s
list of tabs says "Takeoff". `demos/fixes209w.sh` gains one assertion: c1 and
c6 on the estimate window's map. Nothing a script asserts is taken out or
eased. `demos/lists.sh` and `demos/maker-model.sh` read the command line and
stay. `README.md` and `manual/manual.md` follow where they name the tab (then
`python3 tools/manual.py build`). The three gates pass; `cargo test -p
plumbline-app` passes with no test removed, renamed or eased.

## The machine's rules and the report

As contract 299V4b.
