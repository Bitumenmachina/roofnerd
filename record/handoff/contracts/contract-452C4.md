# Contract 452C4: the floor by its walls holds what it rests on (2026-12-25)

Call 466, points 1 to 11, in that order of weight;
`record/research/judgment-452c2-slab-1225.md` (its "new findings", each
with its commands from an empty job and its hand figure).

Read `record/handoff/cloud-builder.md` first. **Your base is not the
branch's tip alone**: in your checkout apply
`record/handoff/diffs/452C2.diff` and then `452C3.diff` with `git apply
--3way` (they meet in `crates/world/src/vif.rs`, where 452C2's block goes
above the comment that is there, and in rows added side by side in the
usage text of `crates/cli/src/main.rs` and in `demos/README.md`: keep
both), run `demos/slabfollows.sh`, `slabedge.sh` and `wallface.sh` to see
them pass, and commit that locally as your base (never pushed). Your
hand-back is the difference from that base, and your notes say so in
their first line.

- Each point: the judge's recipe as a check that fails on your base, in
  `demos/slabholds.md` and `demos/slabholds.sh` with the figures worked
  by hand, then the mend. Points 1 to 4 first; hand back what is done
  and proven rather than all eleven half done, and say which are not.
- Two new values in the saved job (the face a wall was typed by; that a
  floor follows its walls and to which line, with its point and its
  openings' points): written to `docs/SPEC.md`; a job without them reads
  as it does today and saves back the same.
- Point 4 moves expectations in `slabfollows` and `slabedge` where an
  area by a guessed line was Known: call 466 point 4 is the decision;
  name each line moved.
- Neither sample moves (their floors are by corners): both checksums
  stay.
- Not yours: the samples' own slabs, brick as its own wall, rooms, the
  window (`crates/app`), the verify list's dollars (contract 462V is in
  `vif.rs`: add only the question of point 4, beside what is there).

- Point 12 (call 470, added after issue): a floor that says neither slab nor frame is taken as a slab
  to the outside face on the job's lowest level and as framed to the center lines above it, its line
  Assumed either way. `cargo test -p buildos-app w452c` must pass (it fails on your base); the three
  expectations 452C2 moved for "floor 4 in" go back where that floor is on the lowest level: name each.
