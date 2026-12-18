# Contract 281W: the wording pass, piece W1 (words only)

For one builder, on a model that is not the lead's. Issued only after the two
tags (call 279) and the smallest windows (call 282, point 1) are accepted. The lead accepts by reading the diff, the report
and the pictures, then by its own window run and a judge.

## What is decided (do not redesign it)

`DECISIONS.md` call 281, whole: the table of words, the expectations that move,
what is looked at first, what is sent elsewhere.

One word more, from call 282 (point 5): in the message a person is given when the
view goes on foot, "look round" becomes **look around** (`crates/app/src/main.rs`,
search "On foot. W A S D"), and any script line that reads those words follows.

## Files you may change

- `crates/app/src/` : only the strings in call 281's table, where each stands
  (`panels.rs`, `clusters.rs`, `theme.rs`, `screen.rs` for the lettering step's
  word, `main.rs` for "look around"), and the one test the call names. A unit test for a word that can be
  tested without a window (the Next chip's words, the price cluster's two
  counts at 1 and at 2, the lettering step's word at each of the four steps).
- `demos/*.sh`, `demos/*.md`: only the words of call 281's table where a script
  or its text names one. Nothing else in any script.

- **One change outside the window's crate (call 284, point 2):** a conduit's
  tag says it is one, **2 in conduit, power** (its size, the word "conduit",
  a comma, what it carries; with no system, "2 in conduit"; its size not
  known, "conduit, power, size not known"). `crates/world/src/building/to_draw.rs`,
  only where a run's tag is made; a test beside `crates/world/tests/call279.rs`
  written first and proved red; one wanted tag added in `demos/tradesw.sh`
  where the cable's stands. A pipe's, a duct's and a cable's tags do not move.

- **One sentence more (call 285, point 4):** in `crates/app/src/screen.rs` the
  message "Lettering shown smaller to fit this window." becomes "Lettering
  shown smaller to fit this window. It comes back when the window is larger."
  `demos/lettersw.sh` and `demos/lettersw.md` name the message: where they
  count it, they count the whole of the new one.

Nothing else: no other crate, no gate, no check, no other document. The command
line's words do not change (`crates/world`, `crates/cli`, `crates/files`).

## Rules

- **First, before any change:** (1) look at the Elevation row as call 281 says
  (the code that writes the row, and what the value is in `demos/fieldw.sh` when
  the row reads so); report which of the two cases it is; change nothing there.
  (2) List, changing nothing, every place the window writes a length or a
  quantity for a person and the function that writes it (file, line, one
  example of what it prints): this is piece W2's survey. Write both to
  `SCRATCH/281W/first.md` before you build.
- No test, check line or expectation is removed, renamed, skipped or made
  easier, but for the words call 281 names. A script that reads an old word
  takes the new word and nothing more. If something else fails, stop and report.
- A control's name on the map follows its new word (so `on "Remove line"`), and
  every other control keeps its name. Say in your report every name that changed.
- If a new word does not fit its place (it is cut, or pushes a thing out of its
  line, or a line of `quietw` fails), **stop and report the measured widths**; do
  not shorten the word, shrink the type or put it on two lines.
- Every word must pass `tools/gate-language.sh` (run it from the repository root).
- Every cargo command goes through `tools/quiet.sh`, with
  `CARGO_TARGET_DIR=SCRATCH/tgt-mine --offline` (SCRATCH is
  `/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad`).
  No build runs while a window demonstration runs. Never touch
  `/tmp/buildos-window.lock` or its queue by hand.
- Window runs: freeze your build into `SCRATCH/281W/bin/` and run, from
  `plumbline/`, `WINDOW_RUN_OUT=target/window-run-281W PLUMBLINE_BIN=SCRATCH/281W/bin
  tools/window-run.sh <up to three names>`. Pictures are read after a run ends.
- Do not commit, do not push. If something you need is refused or not allowed
  here, stop and report it; do not work around it and do not ask anyone to do it
  for you.

## Done when

1. `cargo test -p plumbline-app` passes (what there is, and yours).
2. `quietw waysw navw` pass; then `sheetsw screensw moneyw`; then `fieldw
   itemlibw firstw` (the first job's list is in `firstw`; the tool chest in
   `itemlibw`).
3. You have read, as a person, one picture of each changed word and copied them
   to `SCRATCH/281W/pics/`.

## Report (short, your final message)

`first.md`'s two findings in a few lines; what changed by file; every map name
that changed; every script and test line that took a new word, word for word;
each window run, pass or fail (a fail with the last lines of its log); the
pictures, a line each; anything that reads wrong to a first-time user.

## Added by call 287 (the seats read of the manual's pictures)

The survey is made from the builder's seat first, then the trade's whose work a
screen shows. Beside what is above it lists, changing nothing:
- every count on the two windows that has no noun ("3,575 known / 140 assumed / 255
  unknown", a tab's "Roof 4", "Layers: 1 off"), with what it counts;
- every place "none" or "no figure" shows, with what is so in the job when it does
  ("Labor none", "Fabrication none" in the recap; "Price no figure" beside a thing's
  own cost);
- the words the seats read named: "blocks", "Drawn as", "snap", "On an end", "Tool
  put down.", "Opened.", and where each is made;
- a clash's label on the house: its words today for three clashes, and where it is
  made (the words are decided here; the change to the label is a piece of its own).
The lead decides the words from the list before any is changed.
`research/seats-manual-1207.md` has the findings (S1 to S123).

## Added by call 289 (the judge of the card of the tool in hand)

- **A field is as wide as its example.** Fixture's field "Size L x W x H, ft" shows
  "2 × 1.5 × 3" in a field of 96 units and cuts it, at every size of window
  (`crates/app/src/panels.rs`, where a field's width is chosen by its label). The
  field is made as wide as its example asks. The card grows by what the field
  does, so the line K7 of `demos/cardw.md` for Fixture (its box at 1600 by 960) is
  written again by the lead, in a call, before the change is run; no other line of
  that check moves.
- **A message two lines do not hold.** A message is said in two lines of 78 letters
  broken between words (call 264, point 9). "On plan: First floor, north is up. A
  plan is of one level: Page Up and Page Down go to the others, and All levels
  shows the roof from above. T again for 3D." loses its last word at every size.
  The survey lists every message the window gives that two such lines do not hold,
  with where it is made; the lead says each shorter.

## Added by call 290 (the survey, ruled). This section governs where it and an older one differ

Read `DECISIONS.md` call 290, points 1 to 4 and 9, whole: they are decided.
`research/survey-words-1207.md` says where each word is made (tables 2, 3 and 6;
its line numbers are of `4e59eab`). W1 is these and what stands above; it is
**not** the messages too long for the strip, the clash's label, the tabs' and
layers' counts, "snap" or "blocks" (call 290, points 5 to 8: other pieces).

- **Before any change, added to `first.md`:** (3) what the recap's Overhead and
  Profit rows, the price over the model and the price on the sheet each read
  today in three jobs: no percentages entered; overhead entered and profit not;
  no job cost. (4) "Pitch none" (`crates/app/src/panels.rs`, where a plane's
  pitch row is written): is the row missing, or Known to be none? Change nothing
  there; report.
- **Point 1.** The words by the survey's rows: 2.1, 2.5 and 2.10 "none" becomes
  "no lines" (a supplier's column: "no quote"); 2.3 ends "no figure"; 2.15 "N
  lines, none" becomes "N lines, no figure"; 2.7 as the call says. For 2.7 one
  public function is added in `crates/world/src/view.rs`, beside where the price
  is worked, that says which of the two percentages has never been entered; its
  test is written first; it changes no number and nothing the command line
  prints. 2.11, 2.12, 2.13, 2.17, 2.18 and 2.19 do not move.
- **Points 2, 3 and 9** are strings (`main.rs`, `panels.rs`, `clusters.rs`,
  `second.rs`). If the job's name is not at hand where "Opened." is said, leave it
  and say so.
- **Point 4.** The widths are chosen where a field's width is (`panels.rs`,
  search `170.0`): 120 for a label beginning "Size", 180 for "System". In
  `demos/cardw.sh` Fixture's box in `BEFORE` becomes 862 wide and K8 is added as
  `demos/cardw.md` now words it; K8 is run red on `SCRATCH/283CL/bin` before the
  change and its red lines are in the report. If Fixture's card is not within 2
  dots of 862, stop and report what it measures.
- **Done when** gains: `cardw lettersw toolsw` pass; `demos/quietw` passes with
  the three chips' new words (if a chip no longer fits its place, stop and report
  the measured widths, as the rule above says).
- `demos/cardw.md`'s table "By hand" takes Fixture's new figures and nothing else:
  its parts 495 units; left for the hint 143.7 at 1024 by 696 at the fourth step
  (on a line of its own), 248.4 at the third (beside), 181 at 720 by 520 (on a
  line of its own); the card 862 wide at 1600 by 960.

## Added by call 292 (two stops ruled). This section governs where it and an older one differ

Read `DECISIONS.md` call 292, whole. In short: "Opened." goes back to what it was
(and `demos/twoplansw.sh` to the word it read); the recap's Price cell reads
"needs both" / "needs overhead" / "needs profit" while the price over the model
and on the price's card keep the full words; in the Overhead and Profit rows the
box reads "not entered" and the row's dollars read "no figure" (your own new tests
follow; say which lines); a roof plane's "Pitch none" reads "Pitch not entered" in
the ink of Unknown, and nothing else that reads "none" moves; "to put it down"
after "Tool put away." becomes "to put it away". A script or test that reads one
of these words takes the new word and nothing more. Then freeze again and run the
whole "Done when" list from its first call.

## Accepted

Call 294 (2026-12-08), on programs built from `be71502`. What its judge found goes to W2a, the look piece and part C as that call says.
