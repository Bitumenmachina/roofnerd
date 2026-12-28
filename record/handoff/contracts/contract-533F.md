# Contract 533F: the BIM file's quantities are its solids', and a revised file says what changed (2026-12-28)

Call 533. Found by the architect's judge on b3975d51
(`record/research/judgment-architect-1228.md` findings 2, 4, 5, 9, 11).
Reproduce each first (ifcopenshell only as an outside checker, never
linked). Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **A base quantity in the file is the standard's quantity of the
   solid beside it.** The file wrote every outside wall's
   `Qto_WallBaseQuantities.Length` and `GrossSideArea` at the
   estimate's outside face (28.5) where its own solid is 27.5 or 28
   long; footings the same. Read buildingSMART's own definition of
   each base quantity the file writes for walls, footings and slabs
   (IFC4 `Qto_WallBaseQuantities`, `Qto_FootingBaseQuantities`,
   `Qto_SlabBaseQuantities`; search their pages and quote the lines
   in your notes), and write each as defined, from the solid written.
   The estimate's own figures (outside length, outside area, as calls
   511 and 521 have them) go in the program's own quantity set beside
   it, named so a reader knows which is which. Then either the solids
   are right and the base quantities follow them, or, if the standard's
   length is the wall's axis and the solid should run to the corner,
   say so and rule nothing yourself: write both readings in your notes
   and build the first.
2. **A revised file brought into the job it came from says what
   changed.** Today nothing comes in ("two floors in one place"), and
   doing as the refusal says brings the floors alone and drops the
   revision unsaid. Ruled: `import ifc` into a job that already holds
   the model the file describes does not add a second house and does
   not ask the estimator to take things out. It reads the file against
   the job and says, thing by thing, what differs: a wall longer or
   shorter and by how much, a door or window gone or new, a slab's
   outline and area before and after, a level's height. Nothing in the
   job is changed by that reading. Taking the changes is a second,
   said step (`--take`, as a copy's changes are taken: look at
   `copyback` for the words), each change Assumed with the file as its
   source; priced lines follow the model as they do for any change.
   What it cannot match is listed, not dropped. If `--take` is more
   than fits, build the reading whole and say `--take` is left.
3. **Out and back, a slab on grade is still one**: the type's name and
   kind return (`BASESLAB` is a slab on grade), and a door's and a
   floor's type keep the name they went out with where the file has
   it. What does not survive is said.
4. **The file says what it does not write**: no type objects, no
   materials, no common property sets, room names: one line each in
   the export's reply, with the rest it already says. (Writing them is
   `record/PROPOSALS.md`'s, not this contract's.)

**Files.** `crates/ifc/src/*`, its tests; `crates/cli/src/drawing.rs`
or wherever `import ifc` replies (say which); `demos/ifc-*.sh` and
their pages. Nothing under `crates/world/src/building/` (other
builders are there): read figures through what is public.

**Checks, red first.** `crates/ifc/tests/call533f.rs`: the sample's
file read back, each wall's base length against its solid's by
ifcopenshell in a demonstration (`demos/ifcqto.md`, `.sh`, skipped
with a said line where ifcopenshell is not on the machine) and against
the written points in the test. The judge's revised file made in the
test (a wall 4 ft longer, a door gone, a slab cut back 6 ft): three
differences said, nothing changed.

**Does not move.** The job file. The solids. `tools/ifc-check.py`
passes on every file written. The BIM file's own checksums in
demonstrations move: each listed before and after.

**Hand back** as `record/handoff/diffs/533F.diff` and `.md`.
