# Contract 278E: the folded cluster's three, pressed; a word by the north arrow

For one builder, on a model that is not the lead's. A mend on contract 278D, whose
work is in the tree as a checkpoint (not accepted). Small on purpose.

## What is decided (do not redesign it)

`DECISIONS.md` call 278, the paragraph "On the builder's first return". In short:

1. In the View list, with the cluster folded, the north arrow's row reads the disc
   and the words **North up** beside it. Its name on the map stays "North arrow".
   A click on the row's words does what a click on the disc does.
2. The folded path is pressed in the window: `demos/waysw.md` points 4 and 5, written
   already, with the figures by hand. You write them into `demos/waysw.sh` as
   sessions c and d, exactly as written there, and nothing else in that script
   changes (sessions a and b and their lines stay as they are).

## Files you may change

`crates/app/src/panels.rs` (the north row only: `north_row`, and `north_disc` if the
click must be shared), `demos/waysw.sh` (sessions c and d and their lines). A unit
test beside the code only if the row's words can be tested without a window.

Nothing else: no other script, no check, no gate, no document, `demos/waysw.md` and
`demos/quietw.sh` not at all. If the kit (`demos/window.sh`) lacks something you
need (a window opened at 1024 by 768, the view's bearing read), look at how
`demos/quietw.sh` sizes its sessions and how `turn_to` reads the bearing, and use
what is there; if it truly is not there, stop and report what is missing.

## Rules

- No existing test, check line or expectation is removed, renamed, skipped or made
  easier. If one fails because of this change, stop and report which and why.
- Every control keeps its name on the map.
- **Prove point 4 red first**: sessions c's first line on the frozen programs of
  before call 278 (`SCRATCH/bin-276`, where SCRATCH is
  `/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad`)
  must fail, 0 of 3 way rows. Keep the log (`SCRATCH/278E/red.log`).
- If a line of points 4 or 5 fails on the new program because the program is wrong
  (Walk through View does not put the view on foot, the arrow does not turn it
  north, "Whole job" says another line, Wall cannot be reached at 1024), **that is
  a finding: report it with the map's lines and the picture; mend it only if the
  mend is inside `north_row` / `north_disc`.** Do not bend the check to pass.
- What you see at 1024 by 768 that is wrong (one thing over another, a word cut) is
  written in your report; it is not yours to mend.
- Every cargo command goes through `tools/quiet.sh`, with
  `CARGO_TARGET_DIR=SCRATCH/tgt-mine --offline`. No build runs while a window
  demonstration runs. Never touch `/tmp/buildos-window.lock` or its queue by hand.
- Window runs: freeze your build (`cp` the two programs from
  `SCRATCH/tgt-mine/debug/` into `SCRATCH/278E/bin/`) and run, from `plumbline/`,
  `WINDOW_RUN_OUT=target/window-run-278E PLUMBLINE_BIN=SCRATCH/278E/bin tools/window-run.sh waysw`
  and then `... tools/window-run.sh quietw toolsw` (the dock and the cluster again,
  on the build with the word in it). Pictures are read only after a run has ended.
- Do not commit, do not push. Leave the work in the tree.
- If something you need is refused or not allowed here, stop and report it; do not
  work around it and do not ask anyone to do it for you.

## Done when

1. `cargo test -p plumbline-app` passes: the 129 there are, and any of yours.
2. `waysw` passes with sessions c and d; `quietw` and `toolsw` pass.
3. You have read, as a person, the picture of the View list open while folded and
   the picture at 1024 by 768, and copied both to `SCRATCH/278E/pics/`.

## Report (short, your final message)

- What you changed, by file, in a few lines.
- The red proof's line and the green lines of sessions c and d.
- Each window run: name, pass or fail, and for a fail the last lines of its log.
- The two pictures, a few lines each: every word in the open View list from the top;
  what the dock and the cluster show at 1024 by 768, and anything wrong there.
- Tests added (names); tests changed (there should be none).

## Second issue (2026-12-07, call 280)

The first return stopped rightly at the file list. It is widened by exactly this:

- `crates/app/src/clusters.rs`: (a) the one call of `north_row` (it is handed the
  lettering); (b) in `flyout`, the list's card is given its place in the stack so
  that, open, it stands over the job's cluster and the Next chip and takes the
  press (above every cluster, below the key's tip, which is at 60). Nothing else
  in that file.
- `crates/app/src/panels.rs`: `north_row` and `north_disc` as before (the row is
  the named thing in the list and takes the press; the disc on the cluster's line
  is unchanged).
- `demos/waysw.sh`: as you left it. `turn_to 40` is accepted (`demos/waysw.md` now
  says so); your extra evidence lines stay.

Then, on a build with both: `cargo test -p plumbline-app`; `waysw`; `quietw toolsw`;
`cabinetsw fixes197w` (each opens a list from the dock at the usual size: nothing
may change there). Pictures to `SCRATCH/278E/pics/`: the View list open while
folded (with **North up**), the Tools list open at 1024 by 768 (every tool's mark
and word in view, nothing over them), and the dock's list open at 1600 by 960
from `cabinetsw` or `fixes197w` (as it was). If the frosted card looks different once
it is raised (its blur, its shadow, its edge), say so with the picture; do not
mend that beyond the one line. Same rules, same report.
