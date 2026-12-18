# Contract 299V1, the mend: five things the first round left open

The first round is commit `e0b6103` ("Checkpoint, not accepted"). Read
`handoff/contracts/contract-299V1.md` (its rules and its machine's rules hold
here, word for word), `demos/vocab1w.md` as corrected on 2026-12-09 (lines 5
and 6), and `VOCABULARY.md`. Nothing here changes a number, a meaning or a file
that is read back.

## What is mended

1. **Two rows named Catalog.** Import's row stays "Catalog". Export's row says
   the kind of file it writes, as Export's estimate rows do: "Catalog (CSV)" if
   the window's row writes a CSV, "Catalog (Excel)" if a workbook. Find which
   in the code; do not change what is written. Its words inside a sentence
   stay "catalog". `demos/itemlibw.sh` and `demos/turnw.sh` (and any other
   script that means Export's row) click it by its new name; `vocab1w.sh`'s
   list follows; README and manual.md where they name the row.
2. **saidw, S5.** With "spec sheet" the message for a name of 70 letters is 307
   letters and no longer runs past four lines (312). The typed name becomes 80
   letters (the message 317), so that the fourth line is again "More in
   Activity log." Rework by hand, in `demos/saidw.md`, every figure that
   "spec sheet" moved: B's letters (it was 252 with "maker's sheet"), each
   line's count, the line the words fall on, and S5's. Show the working. The
   script's expectations follow the reworked figures and nothing else in it
   moves. If a reworked figure shows the message B itself no longer stands as
   the md says (four lines, the last "click where one stands."), stop and
   report; do not bend the text to fit.
3. **vocab1w, line 6.** `v6b` checks that a job just opened holds the one line
   said at opening, by the words on the screen. "No activity." is held by a
   test of the window's crate: name the test that holds it, or add one (a log
   with nothing in it reads "Activity log" and "No activity.").
4. **Old words in the demonstrations' own pages.** `demos/*.md` that quote a
   word this piece retired (`lettersw.md`, `sheetsw.md`, `waysw.md`, and any
   other `grep` finds): the quoted words follow the table. Words only; no
   figure, no line of what must be seen is added or taken away. Comments and
   `echo` lines in the scripts this piece changed, the same.
5. **Runs, on programs you freeze after the mends** (three names a call, one
   call per background command): `vocab1w saidw itemlibw`, then `turnw itemsw`.
   Run nothing else: the lead runs every demonstration itself after you.

## Files

`crates/app/src/*.rs`, `demos/*.sh` and `demos/*.md` named above or found by
item 4's grep, `README.md`, `manual/manual.md` (then `python3 tools/manual.py
build`). Nothing in another crate. No test removed, renamed or eased; a test
added for item 3 is welcome.

## Done when

The window crate's tests pass; the three gates pass; the five demonstrations of
item 5 pass on your frozen programs (a second run that passes is said as a
second run). Your last message is the report: each word and figure changed
(was, is, file, line); the working for item 2; what the Export row writes and
how you know; each window call and its results; what you did not do.

## Accepted (call 306, 2026-12-11)

With contract 299V1, on the same runs.
