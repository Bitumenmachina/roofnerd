# Contract 452C2: a floor by its walls stays by its walls (2026-12-25)

Call 460 points 1 to 5; `record/research/judgment-452c-slab-1225.md`
findings 1 to 6, 8 to 10, 12, 17 (each has the commands that show it).

## The work

1. **Follows its walls.** A floor laid by its walls is worked again when
   a wall of its level is moved, added, removed or replaced, and when a
   wall type's thickness is changed or measured. The reply of that
   change says the floor, its area before and after, and its edge. Its
   status is the worst of its walls'. Where the walls no longer enclose
   it: it keeps its last outline, reads Assumed, its source says "its
   walls no longer enclose it", and `check` names the floor. A floor
   whose boundary is measured or given by corners is by its corners from
   then on; the reply says "no longer follows its walls". The verify
   list does not ask for the boundary of a floor that follows its walls:
   it asks for the walls.
2. **The line is a value.** A floor has "edge": `outside face` or
   `center lines`, with a status and a source like every value. Decided
   by the program, Assumed, from the words of the type's name and its
   pricing only: slab, on grade, concrete, mat, garage floor give
   outside face; anything else center lines. `floor ... --edge outside`
   or `--edge center` sets it Known when laying; it can be set after,
   and the floor is worked again. When the type is priced or renamed and
   an Assumed edge would now be decided the other way, it is, and the
   reply says so with both areas. An old job's floor with no such value
   reads as it was laid (by the words of its boundary's source); the job
   file gains this one optional value and no other key; `docs/SPEC.md`
   says it.
3. **Said.** What `floor` prints (the area, the edge's length, the
   line: "796.25 SF, 114 LF, to the outside face of the walls"); `show`;
   `takeoff`; and wherever a line's quantity says where it came from, a
   line bought by a floor's area or edge says the line it is measured
   to. The window's panel already says it; it reads the same value.
4. **A closed space with no room in it**, inside the floor's outline, is
   said when the floor is laid, with its area ("90.25 SF inside walls
   ... has no room: it is in the floor"), and `--open "x,y"` leaves the
   space round that point out: its area comes off and its edge is added.
5. **`--at "x,y"`** lays the outline that point is in. Two floors on one
   level are refused only where they cover the same ground. The note for
   another outline on the level says to lay it with `--walls --at`.
6. **Three messages.** Walls that run on past the floor by more than
   their thickness are named with how far. "No walls enclose an area"
   names the two wall ends nearest to closing and the gap between them.
   `check`'s "reaches past" says where the floor reaches past its walls,
   and names no wall that is not at fault.
7. **The BIM file** writes a slab on grade as a BASESLAB.

## Checks, written first, by hand, red first

`demos/slabfollows.md` then `.sh`, from an empty job, each figure by hand
(the judge's own are a start: 815.3611 SF after 10 in is measured;
802.375 after a 12 in wall; 1,550.00 SF and 200 LF with the courtyard
open; the seven concrete names at 796.25; the four wood names at 768;
1,090.25 with the addition laid `--at`; 848.84 after the slanted move).
Tests beside `tests/build.rs`. `demos/slabedge.sh` must still pass.

## Does not move

Any figure of a floor given by corners; the sample houses and every
checksum (their slabs are by corners; that is another piece); a framed
floor's outline; rooms. No test removed, renamed or switched off; an
existing expectation moves only where it held one of the findings, each
listed before and after.

## May touch

`crates/world/src/editing/floors.rs`, `building/wall_faces.rs`,
`building/figures.rs`, `building/components.rs` and `file.rs` for the
one value, `building/check.rs`, `building/faults.rs`, `vif.rs` for the
boundary's question, the places a wall is changed in `editing/` (to work
the floor again, through one function), `crates/ifc/src/write.rs`,
`crates/cli/src/drawing.rs`, `show.rs`, `main.rs` (the verb's words),
`crates/app/src/model.rs` and `panels.rs` only to read the new value;
the checks named; `docs/SPEC.md`, `docs/PORTMAP.md` for new public
items (BIMCraft's source is not there: say so in the row).
