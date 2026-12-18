# Contract 319T: posts, beams and pad footings in the takeoff; "5/4 x 6" read

Piece T (call 291, point 1; designed in call 319). The demonstration is
written: `demos/structure-takeoff.md`, with its figures worked by hand. Read
it first, then `CLAUDE.md`, call 164 (a beam, its posts and their pad
footings), call 158 (work marked existing, to demolish, new) and call 184
(trim pieces) in `DECISIONS.md` (`DECISIONS-index.md` finds a call).

## What is built

1. **The level's sums** (`crates/world/src/building/takeoffs.rs`, beside
   `footings` and `footing_volume`): the level's pad footings (how many) and
   their concrete (CY, the sum of each pad's own `volume` figure, with its
   Known, Assumed or Unknown and what it leaves out), its posts (how many),
   its beams (how many, and their length in LF, the sum of each beam's own
   `length`). Worked the way the strip footings' two sums are, from the
   figures the model already derives: **no new arithmetic for a pad's
   volume or a beam's length**. The by-work split (call 158) covers them as
   it covers the footings.
2. **`plumbline takeoff`** (`crates/cli/src/money.rs`) prints the four
   lines of the page's point 1, in that place, only where the level has the
   thing. The lines that are there today do not move by a character.
3. **A nominal size written with spaces** (`crates/world/src/trim/lay.rs`,
   `named_size`): "5/4 x 6", "1 x 8", "2 x 6" read as "5/4x6", "1x8",
   "2x6" do. Spaces on either side of the x, or of the multiplication sign;
   nothing else is newly read (not "5 / 4 x 6"; not a size whose first part
   is not 1, 5/4 or 2).
4. **The demonstration** `demos/structure-takeoff.sh`, from an empty job
   with the command line, every point of the page, each figure as the page
   has it; named in `README.md`'s list of demonstrations. Seen red on the
   programs of before (`/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/318/bin3`)
   at points 1 and 6.
5. **Tests** in `crates/world/tests/` (a new file `call319.rs`): the sums
   of the page's job; a level with none of the three; a pad of unknown
   thickness; the by-work split; `named_size` through the trim's public
   list for each size of point 6.

## What moves, and nothing else

- A job that has a pad, a post or a beam gains lines in its `takeoff`.
- A trim piece whose line is written "5/4 x 6" is 1 in by 5 1/2 in where it
  was 3 1/2 in by 3/4 in, and says the size is the line's. **This is a size
  for drawing only: no quantity, no price, no saved job and no written file
  moves.** `crates/world/tests/call184t.rs` and `demos/trim.sh` hold
  expectations about "the line names no size": where one of them has a line
  written with spaces round the x, its words follow the decision (call 319)
  and you list it; nothing else about a test moves. If any other
  expectation, any figure of money, or the sample whole house's
  880d9fd3c364b5f7 moves, stop and say so.
- The window's crate (`crates/app`) is not yours: it must still build
  (it reads the level's sums), and you add no row to it.

## Not this piece's

The window's Takeoff tab and left panel (a later window piece). The BIM
file. `DECISIONS.md`, `STATUS.md`, the gates, `tools/`. No test is removed,
renamed, skipped or given an easier expectation. After any new public item
in `crates/world/src/building*`: `tools/portmap.sh` needs its row in
`PORTMAP.md` saying where in BIMCraft you looked
(`BIMCRAFT=/home/user/ipedrax/bimcraft`; search all of it before saying it
has nothing).

## The machine's rules

- Every cargo command through `tools/quiet.sh`, with `CARGO_INCREMENTAL=0
  CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
  CARGO_TARGET_DIR=<the scratch target the lead names>` and `--offline`.
- You run no window demonstration. Never create, remove or touch
  `/tmp/buildos-window.lock` or anything named after it.
- You do not commit or push. Every job you make is made up.

## Done when

`cargo test -p plumbline-world -p plumbline` passes (say the counts);
`cargo build -p plumbline-app` passes; `demos/structure-takeoff.sh`,
`demos/structure.sh`, `demos/found.sh`, `demos/foundation.sh`,
`demos/lists.sh`, `demos/trim.sh`, `demos/gable.sh` and
`demos/sixteen-trim.sh` pass; the three gates and `tools/portmap.sh` pass.
Report: files changed; each expectation whose words moved, old and new;
each demonstration's result; anything you saw that is not right and did
not touch.
