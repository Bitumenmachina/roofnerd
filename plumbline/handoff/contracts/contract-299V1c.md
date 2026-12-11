# Contract 299V1c: the Import sheet's order and the list a file is picked from

A small piece after V1b, from its judge (`research/judgment-vocab1b-1211.md`,
B2, B5, B6, B7, B8). The window's crate only; no number, no meaning, no file
written or read back, and no test's expectation moves other than the words and
the one order named here.

Read first: `CLAUDE.md`, `VOCABULARY.md`, `demos/vocab1cw.md` (every line a
person is to see, written first), the judge's notes named above,
`handoff/contracts/contract-299V1.md` (its rules and its machine's rules hold).

## What is built

1. **The Import sheet's order** (`panels.rs` `bring_block`; `clusters.rs`
   `names_in` in the same order): Drawing, Scan, IFC model, Spec sheet, Price
   list, Estimate, Assemblies, Sample assemblies, Catalog, Sample catalog.
   Each button does what it did; only where it stands moves.
2. **The list a file is picked from** (`panels.rs`, about lines 960 to 1120):
   the kind beside a file's name "picture" → "Image", "table" → "CSV",
   "workbook" → "Excel", "BIM model" → "IFC", "scan" → "Scan"; "Enter brings it
   in. Esc cancels." → "Enter imports. Esc cancels."; "Picked {stem}. Enter
   brings it in." → "Picked {stem}. Enter imports."; "Picked {stem}: it has {n}
   pages. Pick the page to trace over from the list." → "Picked {stem}: {n}
   pages. Pick a page."; "{stem} has {n} pages. Pick the one to trace over." →
   "{stem}: {n} pages. Pick one."; "OR ANOTHER PLAN" → "OR ANOTHER DRAWING";
   "Pick the plan (a PDF or a picture of it), or drop it on this window." →
   "Pick a drawing (PDF or image), or drop it here."; the word handed to the
   list for a drawing, "plan" → "drawing" (so "No drawing here. Look in a
   folder, or go back.").
3. **The lines that name it**: said on Drawing's click → "Drawing: pick from
   the list, or drop the file here."; Getting started step 2's how-line "pick
   the plan from the list" → "pick the drawing from the list"; "No plan under
   this level. Import one (Job menu, Import)." → "No drawing under this level.
   Import one (Job menu, Import)."
4. "Plan" as the view's name, "the plan" in a tool's line, and every other
   list's own word ("No price list here") stay: other pieces.

`tools/words-retired.txt` (repository's root) gains `app	brings it in|picture of it|another plan|pick the plan|no plan here|no plan under`.

## The check

`demos/vocab1w.sh`: v4's expected order and v4c's said line become those of
`demos/vocab1cw.md`; v4d and v4e are added (the map kept with the Drawing list
open is already taken: `keep_map drawing`). Nothing it asserts is taken out or
eased. `demos/pagew.sh` line 67 reads the new "Picked ...: 4 pages. Pick a
page."; any other script that reads one of the changed lines follows and is
named in the report. `demos/vocab1w.md` line 4 gets one sentence saying
`demos/vocab1cw.md` has the order and the lines now. `README.md` and
`manual/manual.md` follow where they quote a changed line (then `python3
tools/manual.py build`). The three gates pass; `cargo test -p plumbline-app`
passes with no test removed, renamed or eased.

## The machine's rules and the report

As contract 299V4b.
