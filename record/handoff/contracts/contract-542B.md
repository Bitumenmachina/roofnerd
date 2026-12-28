# Contract 542B: a moved wall takes the walls that end on it (2026-12-28)

Call 542. Found on dd061aa7 by the builder's judge
(`record/research/judgment-builder-1228c.md` finding 2). Reproduce it
first, by its commands. Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **A wall that ends on the side of a moved wall follows it.** `move
   <wall> --by` slides the walls joined at its corners today ("wall 1
   followed"). A partition, or any wall, whose end stands on the moved
   wall's side (a tee) is left where it was: the east wall goes 4 ft
   east, the partition that ended on it stops 3 ft 6 in short, Kitchen
   takes Bed 1's floor (485.11 SF of hardwood where it had 269.95),
   every Bed 1 line goes Unknown and out of the cost, and neither
   `move` nor `check` says a word. Ruled: the teed wall's end stays on
   the wall's side: it grows or shortens along its own line, its other
   end and everything on it (doors, windows, by their distance from
   the end that did not move) stay, and the reply says it in the words
   the corner walls get, with the length it has now and had ("wall 7
   followed: 24 ft, was 20 ft"). The rooms keep their names, their
   lines and their certainty; the reply gives the price before and
   after as it does today.
2. **Where a teed wall cannot follow, the move says so and what it
   costs.** A wall that would shorten to nothing or past an opening on
   it, or one that meets the moved wall at a slant so that its end
   would leave its own line: the move is refused in one line that
   names that wall and what to do first. Nothing is half moved.
3. **The same for every verb that moves a wall's line**: `move`,
   `measure <wall> "wall line"` where it moves a neighbour (call
   538A), a wall's thickness changed where the face moves, a field's
   sheet, and a copy taken (`take`). Find them from where the corner
   walls are made to follow; one arithmetic, not a second copy of it.
4. **`check` says a wall that stops short of the wall it pointed at.**
   A wall whose free end stands within 4 ft of another wall's side,
   on its own line produced, in a house whose other walls close, is
   named by `check` and `takeoff` with the gap ("wall 7 stops 3 ft
   6 in short of wall 2"), so a job that already holds one (drawn so,
   or saved by an older program) is not said to check out. It is a
   note; a wall that ends free in the middle of a room on purpose (a
   wing wall farther than 4 ft from any side) gets none.

**Files.** `crates/world/src/editing/changes.rs`, `stretch.rs`,
`taped.rs` and `measure.rs` only where a neighbour is made to follow,
`crates/world/src/copyback.rs` only if `take` moves walls by its own
code, `crates/world/src/check.rs` for point 4 (not
`building/faults.rs`: two other contracts are in it). Not `trim.rs`,
`solve.rs`, `bids.rs`, `tables/`.

**Checks, red first.** `crates/world/tests/call542b.rs` and
`demos/teefollows.sh` with `demos/teefollows.md` worked by hand: the
builder's L house and prices (base commands in the judgment; invent
the prices and write them in the script): the east wall 4 ft east
(the partition is 24 ft, Kitchen and Bed 1 each a rectangle with the
SF worked by hand, no line Unknown, the price worked by hand from the
SF that changed), then 4 ft west again (every figure and the price to
the cent as at the start, and the job file equal but for what a move
records); a partition with a door 3 ft from its teed end (the door
stays where it is from the far end); a move that would shorten a
teed wall past its door (refused, job unchanged byte for byte); a
slanted tee (refused); the same through a field's sheet; a house
drawn with the gap already in it (`check` names it and the gap).
The two samples save byte for byte as before.
