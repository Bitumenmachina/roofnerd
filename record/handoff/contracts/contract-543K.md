# Contract 543K: `check` says what stands wrong (2026-12-28)

Call 543. Found on dd061aa7 by the framer's judge
(`record/research/judgment-framer-1228d.md` findings 4, 5, 6, 8, 10
and 11) and twice by the builder's (`judgment-builder-1228c.md`
finding 4; 533Z point 33). Reproduce each first. Read
`record/handoff/cloud-builder.md` first.

**Ruled.**
1. **"Job checks out" is said only when nothing is listed.** Today
   it is the first line above the faults that follow it. Where
   `check` lists anything, its first line says how many things it
   found.
2. **`check` names a house that does not stand.** Each as a line of
   `check` and `takeoff`, naming the things, their level and the
   figure, and none of them stopping the job from opening or
   pricing: a roof whose eave is more than 2 ft clear of the top of
   the walls under it ("Main roof stands 12 ft 6 in above its
   walls"); an outside wall with no footing or slab under it where
   the level's other outside walls have one; a level that has walls
   and rooms and no floor; a house with walls and no roof; a wall
   whose top stands above the underside of the floor over it
   ("wall 1, First floor, stands 1 ft into the floor above"); an
   open corner left by `move --alone` (said at the move today,
   forgotten the next day). A job with nothing but walls, as a first
   takeoff is, gets no line for what has not been drawn yet: say a
   missing floor, footing or roof only where the level or the house
   already has one of that kind elsewhere, or had one that was
   removed.
3. **A door or a window does not go across the end of a wall that
   meets its wall.** A partition ends on the side of an outside
   wall; a window is moved, or a door put, across that end, and it
   is taken. Ruled, as contract 538A did for the wall at a corner:
   the opening is refused with the nearest offsets it can go to on
   either side of the partition, and a job that already holds one is
   named by `check`.
4. **A level's height measured says what follows it.** `measure
   <level> "level height" "10 ft"`: "is 10 ft, measured", and no
   wall, quantity or dollar moves, because the walls carry their own
   height. The reply says how many walls of the level stand at
   another height and that they were not changed. "The price has no
   figure yet" is not said of a job whose estimate has a price.
5. **Two things of one name are told apart.** `estimate` and `check`
   on a two-storey job print two "wall 1" and two "floor 1". Where a
   name is shared, the level is said with it, on `estimate`, `check`,
   `takeoff`, `vif` and the replies. (Contract 542H does this for
   the owner's page and `compare` with its own code; if it is in
   when you join, use it.)
6. **A joist longer than lumber comes is said on its line.** "Joist,
   2x10, 32 EA" with the longest at 36 ft is priced at one price
   each; only the yard's sheet says "over 20 ft: ask the yard". The
   estimate's line and `check` say it too, in those words, with the
   longest length.

**Files.** `crates/world/src/check.rs` and `building/faults.rs` (two
contracts of call 542 are in `faults.rs` at the roofs, the floors
and the systems, and one adds "a wall that stops short" to
`check.rs`: add functions, do not rework theirs), the openings'
limit in `crates/world/src/editing/put.rs` or beside it,
`editing/measure.rs` for point 4's reply only,
`crates/cli/src/main.rs` only where `check` prints its first line.
Not `editing/floors.rs`, `solve.rs`, `trim.rs`, `vif.rs`.

**Checks, red first.** `crates/world/tests/call543k.rs` and
`demos/checksays.sh` with `demos/checksays.md`: the judge's house
(draw it with its script, prices made up): each of point 2's six,
one at a time, named by `check`; a job of four walls only (checks
out, nothing said); the window moved across the partition's end and
the two doors (refused, with the offsets worked by hand); the level
height; the two "wall 1"; the 36 ft joists. `check` on both samples
reads as it does today or each new line is listed in your hand-back
with why it is true of the sample. The two samples save byte for
byte as before.
