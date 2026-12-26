# Contract 499R: a roof and its walls, what the checks get wrong (2026-12-26)

Read `record/handoff/cloud-builder.md` first, then
`record/research/judgment-four-1226.md` Piece 2 whole (its jobs are
your cases), calls 487, 496 and 499 in `record/DECISIONS.md`,
`demos/roofmeets.md`, and `crates/world/src/building/eaves.rs` and
`faults.rs` as they stand. Your files: `eaves.rs`, the roof's rules in
`faults.rs` (search "more than 4 ft, the most" and "no longer
reach"), the roof's part of `crates/world/src/trim.rs` where it looks
for a wall under an eave, the `roof` verb's words in
`crates/cli/src/drawing.rs` (the `roof` arm only: another builder has
`remove`), tests in files of their own (`call499r.rs` in world and
cli), `demos/roofmeets.sh` and `.md`.

Each point is a test first, red on the tip. **No figure of the sample
house moves** (`sixteen`, plain and `--assembled`: job file, estimate,
clash list, verify list); if a rule you mend would move one, stop on
that point and say so in your notes.

1. **One reach, in one place.** `roof --overhang` takes an overhang
   that `eaves_off`, `trim` and `check` cannot find a wall under: at
   3 ft 10 in and over, the verify list says nothing is to verify while
   the eave is 3 ft off the walls' top, and trim says "no wall is
   found under this edge" seconds after the program set that eave out
   from those walls. The distance within which a wall goes with an
   eave is worked in one function that every reader calls, measured
   from the wall's outside face, and it is never less than the
   overhang the roof itself holds or was drawn with. The 4 ft rule
   stays for a roof that holds no overhang. One overhang is said as one
   figure by `roof`, `trim` and `check` (today 5 ft and 5 ft 3 in).

2. **An L-shaped roof is not called wrong.** `check` measures an
   eave's reach past a wall to the far wing's edge. A wall is measured
   to the eave edge nearest it that runs along it; an L laid as the
   judge laid it, 18 in of overhang everywhere, passes `check` with no
   word.

3. **A wall goes with the roof it is under.** A house and a garage,
   a roof each: `check` gives six "no longer reaches" for walls that
   never went with the other roof. A wall is held to a roof only where
   it lies under that roof's plan or along its eave within the reach
   of point 1.

4. **No wall under any side is said.** With every side of the line
   given off the walls, or no walls at all, `roof --overhang` says so
   as it does for one side, and names the sides (by the walls' names
   or by compass where it has them) wherever it says "no wall under".

5. **Smaller.** An eave within 1/4 in of the walls' top is not a
   question (a tape reads no closer; `record/research/` has the field
   surveys: use the figure they give if they give one, and say where
   it came from). A lower roof against a taller wall is not asked as
   an eave off its walls: that wall does not carry that eave. The
   field sheet's row for the eave is a row a man can write on ("Eave
   height, Main roof: ____") and its count reads as English. A roof
   and a level may share a name.

**Not yours, ruled in call 499 and built with the sample's one move:**
where the roof's height is taken against the walls' top (the plane at
the walls' outside face, plus the height above plate). Do not change
what "meets" means in this contract; point 5's quarter inch is about
the comparison as it stands.

New public items are named for the port map with where in BIMCraft you
looked (`roof_footprint` at `crates/core/src/commands.rs:9621` and
`attach_top` at `commands.rs:236` are the nearest; say what a grep for
each of your words found).

Hand back by `record/handoff/cloud-builder.md`.
