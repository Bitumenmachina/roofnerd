# Contract 299V4a: VIF and cost impact, in the window

The first piece of V4 (the estimate window), moved ahead of V2 by call 306. A
question for the field is a **VIF**, the list of them the **VIF list**, and the
dollars that turn on one its **cost impact** (`VOCABULARY.md`, the rows "A
question for the field" and "Dollars that turn on a VIF"). The window says
"Verify in field", "to verify" and "riding" today, on the estimate window's
tab and table and on the model window's price caption, next step and Clashes
switch. They change together, in the window's crate only. The piece changes no
number, no meaning, no file that is written or read back, and no test's
expectation other than the words named here.

Read first: `CLAUDE.md` (the fixed rules; "Speak construction"),
`VOCABULARY.md`, `demos/vocab4w.md` (the demonstration: piece a),
`research/words-sheet-1211.md` parts A6, B, C and D (every place the words
stand and who reads them), `handoff/contracts/contract-299V1.md` (its rules
and its machine's rules hold here, word for word).

## What is built

Only inside quotation marks in `crates/app/src`. Each sentence is changed by
the word and no more; its shortening is a later piece.

1. **The tab and its table** (`sheet.rs`): the tab "Verify in field" → "VIF
   list"; the table's title the same; the column "Riding on it" → "Cost
   impact"; "{$} riding  ·  ..." → "{$} cost impact  ·  ..."; "nothing priced
   rides on these yet" → "no cost impact yet: nothing here is priced";
   "Nothing to verify: every value ..." → "No VIF: every value ..."; "{n} to
   verify in the field" (the Clashes tab's counts, two places) → "{n} VIF".
2. **The price's caption** (`clusters.rs`): "{n} to verify, ${x} riding" → "{n}
   VIF, ${x} cost impact"; "{n} to verify" → "{n} VIF".
3. **Getting started** (`panels.rs`): the step "Verify in field" → "Clear the
   VIF list"; in its how-line "{n} to verify." → "{n} VIF." and "The sheet's
   Verify in field tab lists them by the dollars riding on each." → "The
   sheet's VIF list tab lists them by cost impact."
4. **The Clashes switch's second count** (`panels.rs`): "to verify in the
   field" → "VIF". ("finding" beside it is the clashes' piece: leave it.)
5. **The lines said after Export** (`bring.rs`): "nothing is to verify in the
   field" → "the VIF list is empty"; "{n} to verify in the field" → "{n}
   VIF"; "what is to verify" → "the VIF list".
6. **Names on the map follow the words on the screen** (the tab; the table's
   heading and count rows). The names a script clicks a row by, "Verify
   {name}", stay as they are: they are not words on a screen.
7. **`tools/words-retired.txt`** (repository root) gains one line, a tab
   between its two parts, and `tools/gate-language.sh` passes with it:

       app	verify in field|to verify|riding

   If it fires on a line that is not a word a person sees, or on a sentence
   this contract did not name, report the line and stop on that one: do not
   widen, narrow or reword to get green without saying so.
8. **`demos/vocab4w.sh`**, new, checks every line of `demos/vocab4w.md` piece
   a (a1 to a7), printing each as `LINE a1 PASS|FAIL: ...` and failing at its
   end if any is red, in the form of `demos/vocab1w.sh` (same kit, same job as
   its session `h`). It is listed in `README.md` beside `vocab1w.sh`. Before
   you trust it, run it on programs frozen from before your change
   (`$SCRATCH/299V1b/bin` if the lead says it stands, else build them from a
   clean copy of the commit the lead names): a1 to a6 must be red there.
9. **Every demonstration and test that reads these words in the window
   follows**, by the word and no more: `demos/fieldw.sh`, `demos/moneyw.sh`,
   `demos/twoplansw.sh`, `demos/quietw.sh` and `quietw.md`, `demos/clashw.sh`,
   `demos/estimatew.md`, `demos/filesw.md`, `README.md`, `manual/manual.md`,
   and the test in `panels.rs` that expects "Next: Verify in field · 9 of 10"
   (it expects "Next: Clear the VIF list · 9 of 10"). Use part C of the survey
   and your own grep; a script that reads the model's or the command line's
   words (`plumbline vif`, `plumbline estimate`, a file written out) keeps
   its expectation.

## What is not touched

No file outside `crates/app/src`, `demos/`, `README.md`, `manual/manual.md`,
`manual/index.html` (rebuilt by `python3 tools/manual.py build`) and
`tools/words-retired.txt`. Not `crates/world`, `crates/cli`, `crates/files`,
`crates/sheets`: the same words there are piece V5's, and a workbook's sheet
names and the field sheet's headings are files that are read back. Not the
columns "What" and "Where", not "finding", not "line" or "lines": other
pieces. Not `DECISIONS.md`, `STATUS.md`, `VOCABULARY.md`, the gates, the
tools. No test is removed, renamed, skipped or given an easier expectation.

## The machine's rules

As contract 299V1b's, word for word, with your own scratch folder and frozen
programs as the lead names them.

## Done when

`cargo test -p plumbline-app` passes (say the count); the three gates pass;
`vocab4w` is red before and green after; the window demonstrations the lead
names for your smoke run pass. Report: files changed; every word was → is with
file and line; every test or expectation moved; each demonstration's result
and run number; the list of every `demos/*.sh` changed; anything you saw that
is not right and did not touch.
