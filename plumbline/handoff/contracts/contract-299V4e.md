# Contract 299V4e: the Clashes tab in the trade's words

The fifth piece of V4 (`research/words-sheet-1211.md` part A5;
`research/survey-words-clash-1211.md` has each word at its maker's page). A
clash of two Known things is counted as **Known** and one that waits on the
field as **VIF**; two things in the same space are a **Hard** clash; an overlap
too small to count is **within tolerance**; a run through a wall or a floor is
a **Penetration**; a run inside one along its length is **Embedded**. Words
inside quotation marks in the window's crate and nothing else: no number, no
meaning, no file, no arithmetic, and no test's expectation other than the
words named here.

Read first: `CLAUDE.md` ("Speak construction"), `VOCABULARY.md`,
`demos/vocab4w.md` (piece e), the two research files above, and
`handoff/contracts/contract-299V1b.md` (its rules and its machine's rules
hold here, word for word).

## What is built

In `crates/app/src/sheet.rs` (the Clashes tab), `panels.rs` (the Clashes
switch's count) and wherever else in `crates/app/src` the same words stand
(grep each old word through the crate and say every place).

1. **Table titles.** "In the same space" → "Hard clashes". "Set against: not
   clashes" → "Within tolerance, not clashes". "Through a wall or a floor:
   holes to cut" → "Penetrations". "Laid in a floor or a wall: no hole to
   cut" → "Embedded, no hole". "Not tested" stays.
2. **Counts.** "{n} finding" and "{n} findings" → "{n} Known", in the tab and
   in the model window's Clashes switch. ("{n} VIF" is piece a's and stands.)
3. **Columns.** "What" → "Items". "Where: room; east, north, up" → "Location
   (E, N, up)". "In each other by" → "Overlap". "Set into it by" → "Overlap".
4. **Empty and not run.** The depth's "not worked out" → "Unknown". "Clashes
   could not be worked out: {why}" → "Clashes not run: {why}". "Clashes have
   not been worked out." → "Clashes not run yet." "Nothing is in the same
   space as anything else: {n} things tested." → "No hard clashes or
   penetrations: {n} things tested."
5. **The count of Not tested.** "everything with a shape was; what follows
   never is" → "all shapes tested; these never are". "{n} with no shape; and
   what follows never is" → "{n} with no shape; these never are".
6. **Names on the map follow the words on the screen** where a name is the
   words on the screen. A name a script clicks a row by stays.
7. **`VOCABULARY.md` is put right by the lead, not by you.**
8. **`tools/words-retired.txt`** gains one line: `app`, a tab, `in the same
   space|set against|set into it|in each other|holes to cut|laid in a
   floor|[0-9] findings?|worked out`. Seen red once on a temporary file
   holding an old word. (If "worked out" stands in a sentence of the window
   that is not about clashes, say where and leave the word off the line.)
9. **The demonstration**: `demos/vocab4w.sh` gains piece e's lines e1 to e7,
   each red on the programs of before your change (say which were).
10. **Everything that reads the old words follows, and is listed**: tests in
    `crates/app`, `demos/*.sh` and `demos/*.md` (`demos/clashw.sh` and
    `demos/tradesw.sh` among them: grep each old word), `manual/manual.md`
    (then `python3 tools/manual.py build`), `README.md`.

## What is not this piece's

The rows' own words ("1 hole, 6.00 in round", "a hole to cut", "through {n}
pieces of the run", "{a} and {b}" and the line of kinds under it); the four
sentences of Not tested, which the model writes (piece V5); the command
line's words for the same tables (piece V5); a table for the model's
Clearance kind. Not `crates/world`, `crates/cli`, `crates/files`; not
`DECISIONS.md`, `STATUS.md`, `VOCABULARY.md`, the gates, the tools. No test
is removed, renamed, skipped or given an easier expectation.

## Done when

As contract 299V4d's, with e1 to e7 for d1 to d9.
