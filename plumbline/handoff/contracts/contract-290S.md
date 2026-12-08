# Contract 290S: what was said is never cut; a clash says what meets what

Piece S of the order of work (calls 290 points 5 and 6, 293, 294). One worker, the
window's crate. The demonstration is written: `demos/saidw.md`. Read it first; its
figures are the lead's and are not changed without asking.

## What is built

1. `said_in_lines` (`crates/app/src/panels.rs`) takes the most lines it may give
   (four on the strip). A message that needs more gives its first three and, as
   the fourth, "The rest is under What was said." Never dots.
2. The strip ("Last message", `toast` in `panels.rs`) shows those lines; `pretty`
   (the capital first letter) is put on the first line only.
3. The strip grows upward and covers nothing: what stands over it (the dock, a
   tool's card, the panels' feet) keeps clear of it at each of the four windows of
   `demos/cardw.md`. If it cannot be made to at some window, stop and report the
   measured figures: do not make the type smaller, shorten a message or lower the
   number of lines.
4. A clash's mark on the house (`panels.rs`, "Each clash's mark says the room it
   is in") reads "{one} and {the other}, in {room}"; two of a kind "two {kinds},
   in {room}"; where the model gives "outside any room", the pair alone. The kinds
   are `theme::kind_name` in lower case, as the Clashes tab writes them
   (`sheet.rs`, the row's second line); the plural of each kind is one function
   beside `kind_name` with a row for every kind (no `_ =>` arm; "two pieces of
   equipment"). One function makes the mark's words and the tab's second line
   reads from the same one where it says the pair. The mark's map name stays
   "Tag clash {words}".

## First, before any of it

- The test `a_message_is_broken_between_words_in_two_lines_and_never_cut_with_dots`
  is written again to the rule (call 290 point 5 is its decision): its name says
  four lines; at 20 letters a line the 69-letter first words of a new job give
  four lines ("A new job, not yet", "saved. Next, at the", "top left, says where",
  "to start."); 80 times "word " at 78 gives three lines of fifteen and "The rest
  is under What was said."; never dots stands; the empty message stands. Show it
  red on the code as it is.
- `demos/saidw.sh` is written to `demos/saidw.md` with the kit (`demos/window.sh`)
  and shown red on the programs of before
  (`/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/281WL/bin`)
  as the demonstration's last paragraph says.

## Files you may touch

`crates/app/src/panels.rs`, `theme.rs`, `sheet.rs` (only the one line that says the
pair), `map.rs` if the strip's lines need a row on the map; `demos/saidw.sh` (new),
`demos/saidw.md` only to record measured heights under "The strip's height";
`README.md` (one line for the new demonstration, where the window demonstrations are listed, after `demos/cardw.sh`). Nothing in `crates/world`,
`crates/cli`, `crates/files`, no saved-job or file format, no number.

## What does not change

No message's words (the long sentences are read whole by the judge of words
first). No test removed, renamed (but the one above) or eased; no line of an
existing demonstration changed: if `quietw`, `cardw`, `screensw`, `lettersw` or any
other goes red because the strip is taller, stop and report which line and the
figures. Controls keep their names on the map.

## Done when

- `cargo test -p plumbline-app` passes (all through `tools/quiet.sh`, with
  `CARGO_TARGET_DIR=/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/tgt-mine --offline`).
- From the repository root, `tools/gate-language.sh` passes.
- On programs frozen from your tree into
  `/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/290S/bin`,
  through `tools/window-run.sh` (three names a call at most, in the background, one
  call at a time, `WINDOW_RUN_OUT` your own folder under `290S/`; never a build
  beside a run; the lock file is never touched by hand): `saidw quietw cardw`,
  `screensw lettersw toolsw`, `clashw tradesw moneyw` (use the clash
  demonstration's real name if it differs: `ls demos/*clash*`).
- Pictures, looked at by you, copied to `290S/pics/` with what each shows: the
  strip at three and four lines in the smallest and the largest window; the
  fourth line "The rest is under What was said."; the house with its clash marks
  near and far (do the marks, now longer, stand on one another? say so with the
  picture; do not thin or shorten them: report).
- A report at `290S/report.md`: what changed by file; every expectation that took a
  new value and why; red proofs; runs with pass or fail on first and second run;
  what reads wrong to a first-time user; what you refused.

No commit, no push. Change nothing else you find: report it.

## Second round (call 296)

The first round was not accepted. Call 296 rules its stops; `demos/saidw.md` and
`demos/tradesw.sh` line 16 are restated by the lead and are not the worker's to
change. What is built now, and nothing else:

1. A clash's mark on the house is the pair alone (`theme::clash_pair`): no comma,
   no room. `theme::clash_mark` and its room go; its test takes the pair's words.
2. `demos/saidw.sh` is brought to the restated lines S3, S4 and S7 of
   `demos/saidw.md`.
3. One window call, `saidw tradesw clashw`, on programs frozen from the change;
   each passes on its first or second run. `cargo test -p plumbline-app` and
   `tools/gate-language.sh` pass.

The files allowed and the stop rules are the first round's.

## Accepted (call 298, 2026-12-08)

Run by the lead on programs built from 91728b7: 136 tests of the window's crate,
the three gates, twelve window demonstrations each on its first run; judged from
seven seats (`research/judgment-said-1208.md`); `tools/committed.sh` passed on
28a04c8. What the judge found and where each goes is call 298.
