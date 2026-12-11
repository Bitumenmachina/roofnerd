# Contract 299V1: the job's menu in the trade's words

Piece V1 of call 299 (Patrick's ruling of 2026-12-08, call 297). One worker, the
window's crate. Read first: `VOCABULARY.md` (the standard), `DECISIONS.md` call
299 (what a piece may not change), `demos/vocab1w.md` (the demonstration; its
words are the lead's and are not changed without asking).

## What is built

1. **The job's menu and its sheets take the words of `demos/vocab1w.md`**
   (`crates/app/src/clusters.rs`; the two lists of `crates/app/src/model.rs`;
   `screen.rs` for the size of the text; `panels.rs` for `SAID_REST` and the
   heading "Bring in: {x}", which becomes "Import: {x}"). A control's name on the
   map is its new word (Import, Export, Save, Save as, Activity log, Shortcuts,
   Getting started, Smaller text, Larger text; the lists' rows as the
   demonstration names them). The line written under a row goes, but Save's key.
2. **Everywhere else in `crates/app/src`, inside quotation marks, the same
   words**: "Bring in" → "Import", "Brought in" stays (it is the model's word
   and piece V5's) unless the window's crate itself writes it; "Write out" →
   "Export"; "What was said" → "Activity log"; "Keep open"/"Kept open" →
   "Pin"/"Pinned"; "Next steps", "The first job" → "Getting started";
   "Lettering" → "Text size" (or "text"). A sentence that names one of them is
   changed by that word and no more: its shortening is a later piece. Where a
   sentence says "(the job's menu, Bring in)" it says "(Job menu, Import)".
3. **`tools/words-retired.txt` gains these lines** (a tab between the two
   parts), and `tools/gate-language.sh` passes with them:

       app	bring in
       app	write out
       app	what was said
       app	keep open|kept open
       app	next steps|the first job
       app	lettering[: ]+(regular|large|set|shown|is as)|(smaller|larger) lettering
       app	save a copy|save job
       app	maker's sheet|designer's model|for the pm|for suppliers|for subcontractors
       app	estimate workbook|estimate list|tool chest file|tool chest, to keep|scan file|prior estimate

   The key `lettering` of the file the window keeps between runs
   (`screen.rs`) and the map's row `lettering` are not words on a screen: they
   stay as they are. If the gate fires on a line that is not a word a person
   reads, stop and report the line: the pattern is the lead's to narrow.
4. **`demos/vocab1w.sh`** is written to `demos/vocab1w.md` with the kit
   (`demos/window.sh`), and shown red on the programs of before
   (`/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/290SL/bin`,
   by `PLUMBLINE_BIN`). If the map has no row for a sheet's title or a line of
   text the demonstration reads, `map.rs` may give it one; nothing a person sees
   changes for that.
5. **Every script and test that names a changed word follows the table, word for
   word**: a script that clicks `on "Bring in"` clicks `on "Import"`; a test or
   a script that expects "Lettering: large" expects "Text size: 2 of 4"; the
   tests of `screen.rs` take the messages of the demonstration's table;
   `demos/saidw.sh` and `saidw.md` take "More in Activity log." Nothing else in
   a script or a test moves: no line is dropped, no figure, no wait, no place.
   A word that comes from the model or the command line (`crates/world`,
   `crates/files`, `crates/cli`) has not changed and its scripts do not.
6. `README.md`: one line for `demos/vocab1w.sh` where the window demonstrations
   are listed; and where the README or `manual/manual.md` tells a person to
   click one of the changed words, the new word.

## Files you may touch

`crates/app/src/*.rs`; `tools/words-retired.txt` (the lines above, no others);
`demos/vocab1w.sh` (new); any `demos/*.sh` and `demos/*.md` only for item 5;
`README.md` and `manual/manual.md` only for item 6. Nothing in `crates/world`,
`crates/files`, `crates/cli`, `crates/plans`, `crates/sheets`, `crates/ifc`; no
saved job, no file written out, no number; not `tools/gate-language.sh`; not
`VOCABULARY.md`, `DECISIONS.md`, `STATUS.md`.

## What does not change

No test removed, renamed or eased; a test's name may change only where the name
itself holds a retired word, and each such is listed in the report. No
demonstration's line dropped. No behaviour: every control does what it did.

## The machine's rules

Every cargo command goes through `tools/quiet.sh` with
`CARGO_TARGET_DIR=/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/tgt-mine`
and `--offline`. Window demonstrations only by `tools/window-run.sh`, at most
three names a call, one call per background command, never two at once, with
`PLUMBLINE_BIN` naming a folder holding a frozen copy of the two programs you
built and `WINDOW_RUN_OUT` a folder of your own under the scratch folder. The
lock `/tmp/buildos-window.lock` and what stands beside it are never made,
removed or touched by hand. No build while a window call runs. No git command
that writes (no add, commit, stash, checkout, reset): the lead commits. No
network. If a tool refuses something, report it; do not go round it.

## Done when

- `tools/quiet.sh cargo test -p plumbline-app --offline` passes; the three gates
  pass with the lines of item 3 on the list.
- `vocab1w` passes on your frozen programs, and so does each window
  demonstration whose script you changed (name them; three a call).
- Your report, as your last message (and as
  `research/worker-report-call299V1.md` if your tools let you write it): each
  word changed and where (was, is, file); each test whose expectation or name
  changed; each script changed and the line; what the gate fired on; each window
  call, its names and results; anything you could not do. Say plainly what you
  did not run.

## Accepted (call 306, 2026-12-11)

For what it changed: the menu's rows, its sheets' titles, Export's rows, Import's seven rows below the buttons. The Import sheet's three buttons were not in the demonstration and are contract 299V1b. The lead's run: twenty window demonstrations on 124c544's programs; judged from seven seats (`research/judgment-vocab1-1211.md`); `tools/committed.sh` passed on 07fc88b.
