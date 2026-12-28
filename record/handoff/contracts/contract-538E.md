# Contract 538E: corners, rooms and floors say what is so (2026-12-28)

Call 538. Found by the architect's and the builder's judges on
a0682a87 (`record/research/judgment-architect-1228b.md` findings 3
and 9; `judgment-builder-1228b.md` findings 6, 7 and 12). Reproduce
each first. Read `record/handoff/cloud-builder.md` first. Contract
533B's rulings stand (call 536).

**Ruled.**
1. **A corner that did not change keeps its corner boards.** A 6 ft
   wall added past one corner of the sample took the corner boards of
   all four first-floor walls to Unknown ($530.37 out of the job
   cost). Each wall's outside corners are worked from the walls that
   meet at its own two ends; a corner the new wall does not touch is
   as it was. Where a corner cannot be worked the line says which
   figure is not known ("outside corners") and how to give it, and it
   is a row of the list to verify.
2. **No part of a closed house is in no room without a word.** A room
   line drawn through a room's own point left half the space in no
   room, `takeoff` 40 SF short and `check` content. Either both halves
   are rooms (the room keeps the side its point is on and the other is
   asked for) or the line is refused; and `check` says any closed
   space on a level that has rooms and is in none, with its area.
3. **"A wall is missing there" is said only where one is.** A
   partition that ends at the outside face of an outside wall does not
   run past the floor. The note under it ("the line of the walls is
   taken from what it is called or its level") is written so a builder
   can act on it, or left out.
4. **A partition is never listed as outside face.** With an outside
   wall removed, the takeoff's "outside face" figures are the outside
   walls' alone, and the removal says the house is open there.
5. **A thing with nothing priced on it is named** ("nothing is priced
   on 1 thing that could be: wall 12"), and a row of the list to
   verify can be opened: `vif <file> --row <n>` (or the verb's own
   word for it) lists the lines its dollars are.

**Files.** `crates/world/src/trim.rs`, `crates/world/src/editing/
floors.rs`, the rooms' finder under `crates/world/src/building/`
(rooms and room lines), `crates/world/src/building/check.rs`, the
takeoff's wall rows where they are printed, `crates/cli/src/look.rs`
for the list's row. Not `lines.rs`, `one_wall.rs`, `building/
faces.rs`, `vif.rs` beyond the row's lines.

**Checks, red first.** `crates/world/tests/call538e.rs` and
`demos/cornersstand.sh` with its `.md` by hand: the sample with the
6 ft stub, the north and west corners' boards as they were (14 LF a
corner, by hand from the wall's height) and the job cost moved only
by what the stub's own corner changes; the 20 by 12 house of the
architect's finding 9, rooms adding to the clear area or the line
refused, and `check` naming a space in no room; the builder's m4
house with no false note; the six-wall house with an east wall
removed, outside face 903.50 SF and the partitions' 419.31 SF apart.
