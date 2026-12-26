# Contract 495L: a wall's size on the drawing is the size a builder reads (2026-12-26)

Call 495; `record/research/window-read-1226.md` (firstw, facew, planw,
buildw, pricedcardw, startw, twoplansw, lettersw, lightw, cardw).
**Issue after 472F is on the branch** (its points 5 and 8 keep a label
off what it names and keep plan labels from lying on each other; this
is what the label says and where a wall's dimension stands). Read
`record/handoff/cloud-builder.md` first, then calls 455, 464 and 487
in `record/DECISIONS.md`.

What was seen. An estimator traces a house over a plan whose
dimension string says 41'-3" by 23'-11", types 41' 3" and 23' 11" by
the outside face as the plan gives them, and the walls then wear 40'
9" and 23' 5" (their center lines), with nothing saying so; the
Takeoff's LENGTH column gives 40.75 and 23.42 LF the same way. A house
traced 40 by 26 by its face is dimensioned 39' 6" by 25' 6". On every
plan the sizes sit on the wall's own line, which runs through the
figures; on the sample they stand inside the Utility and the Bath
among the ducts, so the bath reads as 40 ft.

The model has both figures (call 464: `outside_length`,
`plan_length`); nothing here is worked in the window.

1. **An outside wall wears its outside length**, the figure a plan's
   dimension string gives and a framer lays out to: on the plan, on the
   model, and on the tag of a picked wall. A wall inside the house
   wears its length between the faces it runs to (the model's
   `inside_length` where it has one; else its plan length, and say in
   your notes which walls have none). Where the model has no outside
   length for a wall (it is not on the outline) the plan length stands,
   as now.
2. **The Takeoff says which length a column is.** Its LENGTH column is
   the outside length for an outside wall and says so in its heading
   or beside the figure in a word ("outside"); nothing is shown under a
   heading that is not its own (a floor's SF and a footing's CY stand
   under "NET, ONE SIDE" today: foundw, itemsw, startw). A column a row
   has no figure for is blank on that row.
3. **A dimension stands off the wall**, outside the house for an
   outside wall and on the room's side for one inside, with the gap a
   drawing gives it (a dimension line's offset; the survey of plan
   conventions in `record/research/` has it, search before choosing),
   never on the wall's line and never inside a room among its tags.
4. **A room's size is its own**: clear width by clear depth beside its
   name and area, as 472F point 6 has it; no wall's length is drawn
   where it reads as a room's.
5. A typed length while drawing is shown as typed, by the face typed
   to, in the readout and in the message that the wall was drawn
   ("Wall 1: 41' 3\" outside").

**Files:** `crates/app/src/panels.rs` (the overlay of sizes and a
picked thing's tag: find `fn overlay` and what the Sizes layer draws),
`second.rs` (a plan's labels), `sheet.rs` (the Takeoff's columns
only), their tests; `demos/firstw.*`, `facew.*`, a new part in
`demos/planw.md`. Not the model.

**Does not move:** any quantity, price or saved job. The figures shown
are the model's own; a demonstration that reads a wall's label gets
its expectation old > new in your notes, each worked by hand from the
wall's thickness.

**Checks:** tests red first for points 1 to 5 (what each label says
and where its box stands against the wall's line and the rooms'
boxes, from the map); `tools/window-run.sh firstw facew planw`, then
`buildw startw twoplansw`; pictures read from the framer's, the
estimator's and the homeowner's seats. The four gates.

**Hand back** `495L.diff`, `495L.md` (`Hand-back, not applied: contract
495L`), then ten lines to the lead.
