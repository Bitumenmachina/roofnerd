# Contract 496T: a run's fitting and its size, the rest of it (2026-12-26)

Contract 484W took a tee off in the window and its builder found four
things that were not its to change (`git show
a3edf079:record/handoff/diffs/484W.md`, "Found, not mine to change").
They are this contract. Read `record/handoff/cloud-builder.md` first,
then call 484 in `record/DECISIONS.md`, `demos/teeoffw.md`, and
`crates/app/src/tools.rs` `take_out` and `delete` as 484W left them.

1. **The command line says money went that did not.** A 54 LF run
   priced by an allowance at $10.00/LF, cut by a tee, the tee removed:
   `remove` says "its allowance went with it: $420.00 is out of the job
   cost" and then "was $540.00 and is $540.00". In
   `crates/cli/src/drawing.rs`, `("remove", [element])` leaves a piece
   joined back into its run out of `before.lines` and not out of
   `before.allowance_on`; the window's `take_out` leaves it out of
   both. The two say the same thing after this, from one place if one
   place serves both (the model's `editing`, not a copy in each).
   Test first, red on the tip: the figures of `demos/teeoffw.md` at the
   command line, by lines and by an allowance.

2. **A tee as wide as its run cannot be picked.** Its ball is inside
   the ducts, so a click on it picks the run. A fitting is picked
   before the run it is on where the click is on both: the pick, not
   the drawing, changes (`crates/app/src/scene.rs`, where a click on
   the model finds its thing). A click on the run clear of a fitting
   still picks the run. `demos/teeoffw.sh` step 2 may then use a tee
   of its run's size and click it; if it does, its page says so and
   its figures are worked again by hand.

3. **No verb gives a drawn duct or pipe another size.** `set <duct>
   type` answers "is not a number". A run's size is set at the command
   line and on its panel in the window, with a status and a source as
   any entered value has; the run's lines follow, and a fitting on it
   that no longer fits says so as the model already says it (do not
   coin a second sentence). The words are the trade's: a duct's size is
   said as its makers say it (round: a diameter; rectangular: width by
   height), a pipe's by its nominal size. `record/research/` has the
   word surveys; search them before choosing a word.

4. **Several picked, and one refused after others went.** The delete
   stops there and does not say what was left. It says what went, what
   was refused and why, and what was not tried, one short line each;
   the undo takes back exactly what went.

Not this contract: the card's last sentence in step 2 of `teeoffw`
("not joined: duct 1 is no longer in the job"), which is the model's
and true.

Files: `crates/cli/src/drawing.rs`, `crates/cli/src/main.rs` (the
verb's line in `usage`), `crates/world/src/editing/` (the one place for
point 1, and the size's change), `crates/app/src/tools.rs` (`take_out`,
`delete`, the size on the panel's entry), `crates/app/src/scene.rs`
(the pick only), `demos/teeoffw.*`, a new command-line demonstration
`demos/teeoff.md` and `.sh` written first with its figures by hand,
new tests. `crates/app/src/panels.rs` only for the one row of the
run's panel that shows and takes its size; other builders are in that
file, so keep to that row and say in your notes exactly which lines.

Rules: no quantity, price or total moves but those a changed size
moves, each worked by hand in the page; no test is removed, renamed or
eased; no file format moves (a size is already a value of the run; if
it is not, stop and say so in the hand-back). Port map: a new public
item under `crates/world/src/editing*` needs its row; BIMCraft's
source is not on a cloud builder's machine, so name the items in your
notes and the lead writes the rows.

Checks before the hand-back: the tests of the crates touched; the new
demonstration and `teeoffw`, `renow`, `moneyw`, `tradesw`, `movew` in
the window (`tools/window-run.sh`, nothing built beside them); the
four gates.
