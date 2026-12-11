# Contract 299V4b: Alternates and Compare, in the window

The second piece of V4 (the estimate window). A second version of part of the
job is an **alternate** and two side by side are **compared** (`VOCABULARY.md`,
the rows "A second version of part of the job", "Two versions side by side",
"Stop what is in hand", "Take a line off the estimate"). The window says
"Layouts", "another layout", "set beside", "Take it away" and "lets go" today.
They change together, in the window's crate only. The piece changes no number,
no meaning, no file that is written or read back, and no test's expectation
other than the words named here.

Read first: `CLAUDE.md` (the fixed rules; "Speak construction"),
`VOCABULARY.md` (its rules 1, 3 and 5), `demos/vocab4bw.md` (the
demonstration: every line a person is to see, written first),
`research/words-sheet-1211.md` part A7 (every place the words stand in
`sheet.rs`) and part C (who reads them), `handoff/contracts/contract-299V1.md`
(its rules and its machine's rules hold here, word for word).

## What is built

Only inside quotation marks in `crates/app/src` (`sheet.rs`, `tools.rs`; the
`Tab::Layouts` name in the code and every function's name stay).

1. **The tab and its card** (`sheet.rs`): the tab "Layouts" → "Alternates";
   the card's title the same; the explanation under the title ("Try a job two
   ways ...") comes off the screen whole; the sentence after the key ("Flags:
   ... A figure a layout has none of ...") comes off, the key itself ("~
   Assumed   ? Unknown   (no mark) Known") stays.
2. **The buttons**: "Keep this as another layout" → "Save as alternate"; "Set
   beside another layout" → "Compare"; "Open another layout" → "Open
   alternate"; "Take it away" (on this tab only) → "Remove". Each control keeps
   one name on the map: the new word.
3. **The title field**: the heading over it → "ALTERNATE TITLE"; the label
   "Layout title" → "Title"; the hint → "Enter saves. Esc cancels."
4. **The rows and lists**: "Beside this one: {title}" → "Compared: {title}";
   "PICK THE LAYOUT, FROM THIS JOB'S FOLDER" → "PICK AN ALTERNATE"; "PICK THE
   JOB TO OPEN, FROM THIS JOB'S FOLDER" → "PICK A JOB"; "This job has changes
   that are not saved: Save first ({key}), then pick." → "Unsaved changes. Save
   first ({key})."; "No other job is kept here. Keep this one as another
   layout, then pick it." → "No other job here. Save as alternate first."; the
   empty state → "No alternates compared. Save as alternate, or Compare."; the
   table's title → "Compare alternates"; "{n} layouts" → "{n} alternates"; the
   cells this file writes "none" → "None" and "no figure" → "Unknown". (The row
   labels and the cells "not worked" and "same" come from the model's crate:
   they stay, V5.)
5. **What is said** (`tools.rs`, and `sheet.rs` where it says them): exactly
   the lines of `demos/vocab4bw.md` b3, b4, b6, b7, b10, b11. The reasons given
   with a refusal follow the same words: "it needs a title: type one, then
   Enter" stays; "a job is kept here under that title already. Give this layout
   another title" → "a job here has that title already. Type another"; the
   verbs handed to `cant` ("keep this as another layout", "set it beside this
   job", "open that layout") → "save the alternate", "compare it", "open that
   alternate".
6. **The map's rows** that scripts read: "Layouts heading | ", "Layouts row |
   " and "Layout {name}" → "Alternates heading | ", "Alternates row | " and
   "Alternate {name}".
7. **Any other line** on that tab or said by its buttons that holds one of the
   old words is changed by the word and no more, and is listed in the report,
   was and is.

`tools/words-retired.txt` (at the repository's root) gains one line, tab
separated: `app	another layout|other layout|layouts beside|under layouts|layout title|this layout|that layout|set beside`.
("lets go" and "Take it away" are said by other tools too: they come off this
tab here and are retired by V2.)

## The check

`demos/layoutsw.sh` is the check and is changed in the same piece: every
`sheet "..."` click and every `says` line reads the new words exactly as
`demos/vocab4bw.md` gives them, its readers of the map's rows follow item 6,
and it gains three assertions: b1 and b2 (the tab's name on the sheet's map and
the three buttons' names), b8's key standing alone (no "Flags:" on the map),
and b12 (none of the old words on either map or in what was said). No
assertion it has is taken out or made easier; its figures are untouched.
`demos/twoplansw.sh` line 414 lists the tabs by name: "Layouts" → "Alternates"
there. `README.md` and `manual/manual.md` follow where they name the tab or
its buttons (then `python3 tools/manual.py build`). `tools/gate-language.sh`,
`tools/gate-egress.sh`, `tools/gate-clientdata.sh --all` pass;
`cargo test -p plumbline-app` passes with no test removed, renamed or eased (a
test that expects one of the old sentences is changed to the new sentence, and
is named in the report).

## The machine's rules

As contract 299V1: every cargo command through `tools/quiet.sh` with the
target folder the brief names and `--offline`; no build while a window
demonstration runs; window demonstrations only through `tools/window-run.sh`,
at most three names a call, with `WINDOW_RUN_OUT` and `PLUMBLINE_BIN` as the
brief names; the lock is never touched by hand; nothing is committed or pushed
by the worker; nothing outside `crates/app/src`, `demos/`, `README.md`,
`manual/` and `tools/words-retired.txt` is changed.

## The report

Files changed; every line, was and is; the tests named that changed sentence;
what was run and what it showed (`layoutsw` and `twoplansw` on the worker's own
frozen programs, run by `tools/window-run.sh`); what was left alone and why.
