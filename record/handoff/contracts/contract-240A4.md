# Contract 240A4: part A's last mends (call 257)

You are a worker. The lead accepts or refuses your work by reading a diff, your
pictures and your results. Read first: `CLAUDE.md` at the repository root ("Running
plumbline", "For whoever builds next": the window kit, `PLUMBLINE_MAP`, the machine
rule); `plumbline/DECISIONS.md` call 257 (what you build) and calls 248, 252, 254,
255 (what must keep holding); `handoff/contracts/contract-240B1.md`, section "What
part A paid for"; `research/judgment-240A-pictures.md` findings 3, 4, 5, 7, 9, 10,
13, 14, 15, 19, 21 with their pixel boxes.

## What is built: call 257, points 1 to 9, and nothing else

Each point names its finding. For each: find the cause in the source before changing
anything and write it in your report ("cause not found" is not a hand-back).
Where to look: `crates/app/src/panels.rs` (top bar near "Whether the job is saved";
`more_below`; the heading "WORK"; cost lines; `glass_edges`), `crates/app/src/scene.rs`
(`free_offset`, `shift_pose`, the plan's fit in `main.rs` `set_view`),
`crates/app/src/theme.rs` (`ink_disabled`, the dock's sizes), `crates/app/src/tools.rs`
(`open_layout`).

## Files you may touch

`plumbline/crates/app/src/*.rs`; `plumbline/demos/*.sh`, `demos/*.py`, `demos/*.md`
only where point 6 changes a word a script reads ("Not saved" becomes "Save"; the
refusal's sentence) and say each such line in your report. Nothing else. Every
control keeps its name on the map.

## What must not change

No number, no meaning, no saved-job or written-file format. No threshold, count,
colour test or tolerance of any demonstration or test (if one fails, the program is
wrong or the cause is reported to the lead; it is not moved). Nothing of part B1 is
started (the Job panel, the compass, the foot's switches stay where they are).
The tools do not move for a selection, a message or typing. What goes by itself
changes only itself. No commit, no push.

## How it is run

- Every cargo command through `tools/quiet.sh`, with
  `CARGO_TARGET_DIR=/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/tgt-mine`
  (an incremental build is there; disk is short: make no second target folder).
- Window demonstrations only by `tools/window-run.sh` (at most three names a call),
  with `PLUMBLINE_BIN=<that folder>/debug` after your last build. Never run one
  outside it; never `pkill` by a pattern that could match another run. The lead's
  own runs share the lock: after each of your calls leave the machine ten minutes.
- Write your notes as you go to
  `/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/review/W-240A4-report.md`.

## Done when

`cargo test -p plumbline-app` passes (say the count); the three gates pass from the
repository root; on your last build these pass by `tools/window-run.sh`: `quietw`,
`layoutsw`, `screensw`, `moneyw`, `movew`, `scanw`, `twoplansw`; and these pictures,
taken from the program as built (say how each was taken), each LOOKED AT by you and
described in a sentence, are in
`/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/review/240A/accept2/`:
rest and work at 1600 by 960; rest and work at 1366 by 768 exactly (work: on the
plan, a wall selected with its panel open, the Wall tool then taken in hand if a
selection is kept; if it is not kept, one picture of each); a new job; a panel for
a thing with more below, at its foot; the east wall on the plan with its panel; a
message that refuses (the layout one); the top bar with changes not saved and with
none, and on a new job (Undo, Redo fainter); rest at 1920 by 1080 and 2560 by 1440.
Your hand-back lists: each point's cause and mend, every word on screen that
changed, results, and what is not right.
