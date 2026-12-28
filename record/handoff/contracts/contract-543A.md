# Contract 543A: a floor laid by its walls, in every plain house (2026-12-28)

Call 543. Found on dd061aa7 by the framer's judge
(`record/research/judgment-framer-1228d.md` findings 1, 2 and 7; its
drawing script is at the end of that file). Reproduce each first.
Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **`floor --walls` lays a floor wherever the outside walls close.**
   A 38 x 24 ft house of 6 in walls with one partition from "12,0.25"
   to "12,23.75": "the new floor, its floor boundary: points 2 and 3
   are the same point". The same at a partition at 20 ft, and for L
   houses 38 and 39 ft wide; at 8, 10, 14, 16, 19 ft it is laid.
   Nothing is wrong with the drawing. Find the cause (where a
   partition's end meets the ring, two points of the outline fall
   together or nearly so) and mend it there, not by a tolerance that
   hides it: say in your hand-back what the cause was. The floor is
   912 SF and 124 LF, to the outside face of the outside walls (call
   455), with a partition anywhere along the wall.
2. **A wall moved exactly onto such a place is the same fault.** The
   east wall of the judge's L house moved in 2 ft: "its walls no
   longer enclose it; it keeps its last outline, 1,248 SF". They do
   enclose it: 1,200 SF and 148 LF, on both floors, and every floor
   line follows (subfloor, rim, joists, labor).
3. **A floor on its last outline says so wherever it is priced.**
   Where the walls truly no longer close, the floor keeps its last
   outline, as today, and: the estimate's floor lines stop saying "to
   the outside face of the walls" and say "on its last outline: its
   walls do not close"; `price`, `export pm`, the workbook and the
   yard's sheet carry the same note on those lines; `check` names the
   floor with its level, once for each floor.
4. **A wall taken out does not shrink the floor.** `remove` of an
   outside wall, or `move --alone` that opens a corner, today works
   the floor again on whatever shape the walls left (1,248 SF to
   726.75 SF, $12,763.39 out of the job cost) and `check` says the job
   checks out. Ruled: the floor keeps its last outline (point 3) until
   its walls close again, then follows them; the reply says so in
   place of "follows its walls: ... 726.75 SF now".

**Files.** `crates/world/src/editing/floors.rs`,
`crates/world/src/geom.rs` and the outline's solve where the cause
is, `crates/world/src/view.rs` and the written files only for the
note of point 3 on a floor's lines. Not `check.rs` beyond the floor's
own line (another contract makes `check` say more), `solve.rs`
(roofs), `trim.rs`, `editing/changes.rs` (a third contract makes a
teed wall follow a moved wall).

**Checks, red first.** `crates/world/tests/call543a.rs` and
`demos/floorlaid.sh` with `demos/floorlaid.md` worked by hand: the
38 x 24 house with the partition at every whole foot from 2 to 36
(laid each time, 912 SF, 124 LF); the L houses 37 to 40 ft wide; a
3 1/2 in and a 6 in partition; the judge's two-storey house with the
east wall moved in by 1.9, 2 and 2.1 ft (1,202.4, 1,200 and 1,197.6
SF) and back (to the cent); an outside wall removed (the floor keeps
1,248 SF and says so on the estimate, in `price` and in `check`;
drawn back, it follows again). The two samples save byte for byte as
before.
