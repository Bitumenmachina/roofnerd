# Contract 533B: a wall is as long as it is, and a room that loses its size says so (2026-12-28)

Call 533. Found by the architect's and the builder's judges on b3975d51
(`record/research/judgment-architect-1228.md` finding 1;
`judgment-builder-1228.md` findings 4 and 6). Reproduce each first. Read
`record/handoff/cloud-builder.md` first. The model and the command line;
no window file.

**Ruled.**
1. **A wall that runs past its corner is not made longer by it** (wrong
   quantity, read as Known, on the tip). Walls drawn "0,0 44,0", "40,0
   40,28", "40,28 0,28", "0,28 0,0" with 6 in walls: the south wall
   reads "outside length 48 LF" and "outside area 432 SF"; at 60 ft it
   reads 80. The rule of calls 511 and 521 stands and is this: an
   outside wall's outside length is its own line's length, plus, **at
   an end of it that makes a corner with another outside wall's end**,
   half that wall's thickness. A wall that meets it along its length (a
   T, a crossing, a wing wall or a porch return running on) adds
   nothing and takes nothing. So 44 ft with one corner at its west end
   is 44 ft 3 in, 398.25 SF at 9 ft; at 60 ft, 60 ft 3 in. The wall
   that ends on it at 40 ft ("40,0 40,28") has a corner at neither end
   that the long wall makes at its own end: say in your notes, with the
   working, what each of the four reads and why, and hold all four in
   the test. The walls' total is the sum of its rows as written. Find
   the fault in `building/one_wall.rs` (`outside_lengths`) and
   `wall_faces.rs`; mend it there, one arithmetic.
2. **A second room in a space that has one is refused**, naming the
   room already there ("Bed 1 is already in this space").
3. **A wall taken out that closed a room says what the rooms lose.**
   `remove` of a partition says, with the walls, doors and lines that
   went, each room that now has no size, and the dollars of the lines
   that left the price with it; the room's own reason is then true
   ("its walls no longer close round it since wall N was removed", or
   shorter), never "no walls close round it" where they do. `vif` says
   of such a room that its quantity is gone, not that lines have no
   price.
4. **A door's or a window's offset says what it is measured from.** The
   usage line and the reply say: to its center, along the wall's line,
   from the wall's first point; and on a wall laid by its outside face
   the reply also gives the distance from the outside corner
   ("5 ft along the wall; 5 ft 3 in from the outside corner"). No
   figure moves.

**Files.** `crates/world/src/building/one_wall.rs`, `wall_faces.rs`,
`rooms.rs`, `room_figures.rs`, `takeoffs.rs` (walls' total only),
`editing/changes.rs` (`remove`'s reply), `editing/put.rs` (room), the
door and window verbs' reply in `crates/cli/src/drawing.rs`, `usage.rs`.
Not `vif.rs` beyond the one sentence of point 3 (say the line you
touched: another builder is there), not `lines.rs`, `pricelist.rs`,
`page*`, `crates/ifc`.

**Checks, red first.** `crates/world/tests/call533b.rs`: the four walls
above at 44, 41 and 60 ft, each wall's outside length and area by hand;
an L and a T; a closed rectangle still reads as call 511 has it. A
second room refused. A partition removed: the reply names the rooms and
the dollars. A demonstration `demos/pastcorner.md` and `.sh`.

**Does not move.** The samples (no wall of theirs runs past a corner:
if a checksum moves, stop and say which wall). Every closed-ring figure
of calls 511, 521 and 531. Call 495's list for every message changed.
New public items named for the port map.

**Hand back** as `record/handoff/diffs/533B.diff` and `.md`.
