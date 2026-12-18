# Contract 299V1b: the Import sheet's three buttons take the vocabulary's words

V1 and its mend are commits `e0b6103` and `124c544`. The judge from the seats
(`research/judgment-vocab1-1211.md`, J2, J18, J34, J43) found that the Import
sheet, which V1 reworded, still holds three buttons in words `VOCABULARY.md`
retires, one of them beside its own replacement. The first demonstration left
them out; `demos/vocab1w.md` lines 4 and 8 now name them (2026-12-11). This
piece is those words and nothing else. It changes no number, no meaning, no
file that is written or read back, and no test's expectation other than the
words named here.

Read first: `CLAUDE.md` (the fixed rules; "Speak construction"),
`VOCABULARY.md`, `handoff/contracts/contract-299V1.md` (its rules and its
machine's rules hold here, word for word), `demos/vocab1w.md`.

## What is built

1. **The three buttons** (`crates/app/src/panels.rs`, `bring_block`; the names
   on the map in `crates/app/src/clusters.rs`, `names_in`): "Add drawing" →
   "Drawing"; "Starter assemblies" → "Sample assemblies"; "Starter tool chest"
   → "Sample catalog". A control's name on the map is its new word.
2. **The sentences that name them or answer them, changed by that word and no
   more** (their shortening is a later piece):
   - the pick list's heading "Add drawing" → "Import: Drawing";
   - "Add drawing: pick the plan from the list, or drop the file on this
     window." → "Drawing: pick the plan ..." (the rest as it is);
   - Getting started: "Add a drawing and set its scale" → "Import a drawing and
     set its scale"; "Add a drawing (optional: walls are drawn)" → "Import a
     drawing (optional: walls are drawn)"; in its how-line "then Add drawing" →
     "then Drawing";
   - "No plan under this level. Bring one in from the job's menu." → "No plan
     under this level. Import one (Job menu, Import).";
   - `CHEST_EMPTY`, and the line at `panels.rs` that begins "This job has no
     cabinet boxes to set": "Starter tool chest" / "the starter tool chest" →
     "Sample catalog" / "the sample catalog" ("Bring the ... in first" →
     "Import the sample catalog first (Job menu, Import, Sample catalog)");
   - the two lines "... under Import, Starter assemblies brings in a set ..."
     (`main.rs`, `panels.rs`): "Starter assemblies" → "Sample assemblies",
     "brings in" → "imports";
   - `crates/app/src/bring.rs`, `starter` and `starter_items`: "starter
     assemblies" → "sample assemblies"; "the starter tool chest" → "the sample
     catalog"; "starter items" → "sample items". The words "tool chest" where
     they mean the list of items on screen (not the button) stay: they are
     piece V3's. "starter shape" stays: it is V3's and V5's.
3. **`tools/words-retired.txt`** (at the repository's root) gains one line, a
   tab between its two parts, and `tools/gate-language.sh` passes with it:

       app	add drawing|add a drawing|starter assemblies|starter tool chest|bring one in

   If the gate fires on a line that is not a word a person sees, say which and
   why; do not widen or narrow the pattern to get green without saying so.
4. **Every demonstration that clicks or reads one of these words follows**, by
   that word and no more: `demos/*.sh` and `demos/*.md` (sixteen scripts click
   "Add drawing" or a Starter button: `grep -ln "Add drawing\|Add a
   drawing\|Starter assemblies\|Starter tool chest" demos/*.sh`), `README.md`,
   `manual/manual.md`. `demos/vocab1w.sh` checks lines 4 and 8 of
   `demos/vocab1w.md` as now written: the three first rows by name, the three
   old names absent from the map, the heading and the line said after Drawing
   is clicked, the second step's words.

## What is not touched

No file outside `crates/app/src`, `demos/`, `README.md`, `manual/manual.md` and
`tools/words-retired.txt`. Not `crates/world`, `crates/cli`, `crates/files`
(their "starter" is piece V5's). Not `DECISIONS.md`, `STATUS.md`,
`VOCABULARY.md`, the gates, `tools/window-run.sh`, `tools/quiet.sh`. No test is
removed, renamed, skipped or given an easier expectation; an expectation moves
only where it holds one of the words above, and each such move is listed in
the report (file, test, was, is).

## The machine's rules

- Every cargo command through `tools/quiet.sh`, with
  `CARGO_TARGET_DIR=<the scratch target the lead names>` and `--offline`.
- No build while a window demonstration runs. Window demonstrations only
  through `tools/window-run.sh`, at most three names a call, with
  `PLUMBLINE_BIN` naming a frozen copy of the two programs and
  `WINDOW_RUN_OUT` naming your own results folder. One call per background
  command; a call's pictures are read only after it has ended.
- `/tmp/buildos-window.lock`, its `.waiting` file and `.queue` folder are never
  created, removed or touched by hand.
- No commit, no push, no git command that changes anything. No web.

## Done when

`cargo test -p plumbline-app` passes (say the count); the three gates pass
from the repository's root; `vocab1w` passes with every line green; each of
the other scripts that was changed passes on your frozen programs (a script
that fails twice is reported with its red lines, not mended by loosening).
Report: the files changed, every word was → is with its file and line, every
test or expectation moved, each demonstration's result and run number, and
anything you saw that is not right and did not touch.

## Accepted (call 308, 2026-12-11)

Checkpoint 87ff592. The lead's run of its sixteen window demonstrations, each alone, each on a first run;
139 tests of the window's crate; the three gates; `tools/committed.sh` on 835da7a; judged from seven seats
(`research/judgment-vocab1b-1211.md`). What the judge found is ruled in call 308.
