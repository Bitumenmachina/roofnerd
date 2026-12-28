# Contract 542A: one roof over a house, and a slab's reach from the outside face (2026-12-28)

Call 542. Found on dd061aa7 by the builder's judge
(`record/research/judgment-builder-1228c.md` finding 1) and the
architect's (`judgment-architect-1228c.md` findings 1 and 4).
Reproduce each first, by its commands. Read
`record/handoff/cloud-builder.md` first.

**Ruled.**
1. **A roof drawn over a roof is refused, as a wall over a wall and a
   floor over a floor are.** Today only the very same outline at the
   very same eave height is refused; the same corners with the overhang
   left off, or the eave 1 in higher, are taken and priced a second
   time (+$4,614.29 on $45,650.00 in the builder's job; +$1,808.30 on
   the assembled sample) and `check` says the job checks out. The test
   is the plan: the two roofs' outlines at their walls (each outline
   less its own overhang) share more ground than a sliver (more than
   1 SF, so two roofs that meet along a line or lap by their overhangs
   are not caught). `roof` refuses it in one line that names the roof
   already there and the ground under both, and says what to do
   instead: change that roof (`set <roof> overhang ...` and the like),
   remove it, or give `--over` to draw a roof above or below another
   on purpose (a dormer, a lower roof under a higher). With `--over`
   it is taken and the reply says the ground is roofed twice.
2. **`check` names it.** A job that holds two roofs over the same
   ground (drawn with `--over`, brought in from a file, or saved by an
   older program) does not "check out" in silence: `check` and
   `takeoff` say which two roofs, the SF under both, and that both are
   priced. It is a note, not a refusal to open the job.
3. **A slab's reach past its walls is measured from the outside face
   of the outside wall** (call 455), in `check`, `takeoff` and where a
   floor read from a BIM file is compared: a slab whose edge is 6 ft
   past the face of a 6 in wall drawn on its center reads "6 ft", not
   "6 ft 3 in". The area and the edge are right today and do not move.

**Files.** `crates/world/src/solve.rs` (where a roof is taken and the
second one refused), `crates/world/src/building/faults.rs` (the roofs'
and the floors' faults only; another contract mends a message about
systems in this file: keep your edits to the roof and floor
functions), `crates/world/src/building/eaves.rs`,
`crates/world/src/components.rs` only where "past its walls" is
worked, `crates/cli/src/drawing.rs` for the `--over` word and
`crates/cli/src/usage.rs` for its line. Not `trim.rs`, `bids.rs`,
`tables/`, `editing/changes.rs`.

**Checks, red first.** `crates/world/tests/call542a.rs` and
`demos/roofonce.sh` with `demos/roofonce.md` worked by hand: the
builder's L house (its commands are in the judgment) with the second
roof at no overhang (refused; the price stays), at the eave 1 in
higher (refused), with `--over` (taken, said, and `check` names the
SF under both, worked by hand); a second roof over other ground (a
wing beside the first: taken with no word); two roofs that share an
edge (taken); the assembled sample with the architect's second roof
(refused, $355,347.19 job cost stays); the architect's slab with the
6 ft bump reads 6 ft. The two samples save byte for byte as before.
