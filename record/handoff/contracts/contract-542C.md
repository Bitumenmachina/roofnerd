# Contract 542C: corners where a wall runs on past one (2026-12-28)

Call 542. Found on dd061aa7 by the architect's judge
(`record/research/judgment-architect-1228c.md` finding 2, and the
last sentence of its earlier finding 3). Contract 538E mended the
separate stub; this is the wall itself made longer. Reproduce it
first, by its commands. Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **A corner is counted where two walls meet, whatever else the
   ring does.** Four outside walls where one runs 4 ft past its
   corner (`"0,0 44,0"`, `"40,0 40,28"`, `"40,28 0,28"`, `"0,28
   0,0"`): today all four read `corner boards ... unknown (its ring
   of walls is not closed: wall-0004 ends free)` and their corner
   boards leave the price. Ruled: each wall's outside corners
   are counted from the walls that meet it, and the answer is the one
   contract 538E gives when the 4 ft is a separate stub wall: the two
   walls away from it keep both their corners and their boards, the
   two walls at it keep the one corner each still has, and nothing is
   Unknown that the faces can settle. The long wall's free end is an
   end, not a corner of the house.
2. **"Ends free" is said only of a wall that does.** A wall whose end
   stands on another wall's side is told it ends on that wall, by
   name ("east wall ends on south wall's side, 4 ft from its east
   end"); only the wall with an end on nothing is told it ends free.
3. **What is still not known is said for that wall alone**, with
   what to type (as today), and the walls that are sure stay sure.
   The same when the wall is lengthened in a BIM file and taken
   (`import ifc ... --take`): the reply names only the corners that
   changed.

**Files.** `crates/world/src/trim.rs` and `crates/world/src/trim/`
(corners), `crates/world/src/building/faces.rs` only to read a face.
Not `editing/changes.rs`, `building/faults.rs`, `solve.rs`,
`lines.rs`.

**Checks, red first.** `crates/world/tests/call542c.rs` and
`demos/cornerpast.sh` with `demos/cornerpast.md` worked by hand: the
four walls above with a `corner_board_length` line on each at a
made-up price (which walls have how many corners, the LF of board at
the wall's height, the dollars, each worked by hand; none Unknown but
what is truly not known); the same house closed plain (four corners,
as today); the sample with its south wall made 44 ft in the BIM file
and taken (the north and west walls' corner boards stay; what is said
of the east wall names the south wall); a wall that truly ends free
in the open (said so). `demos/` and tests that 538E added pass
unchanged. The two samples save byte for byte as before.
