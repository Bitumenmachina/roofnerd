# Contract 452C: a slab to the walls' outside face; Face over a drawn plan (2026-12-24)

Calls 452 and 455 (Patrick: a slab is always to the outside of the wall),
findings W2, W3 and B2 of
`record/research/review-378cd42e-1224.md` (each names its file and line).

## The two

1. **A slab laid out from walls follows their outside face (W2).** A
   floor on grade whose outline is taken from the walls around it is
   measured to the outside face of those walls (the wall as drawn, its
   whole thickness), not to their centerlines; its line says so in a few words
   ("to the outside face of the walls"). Where its outline was drawn by
   hand it is as drawn. Rooms and inside finishes stay face to face, as
   they are. Everything bought by the slab's area or its edge follows
   (excavation, gravel, vapor barrier, mesh, concrete, finishing, edge
   forms), from the one figure. The BIM file's slab is the same outline.
   A floor that is framed (joists over walls) is not changed by this
   contract: say what it is measured to today and leave it.
2. **Face means the face over a drawn plan too (W3, B2).** With Face
   chosen on the Wall tool over a drawn (vector) plan, a click on a
   found wall's line lays the wall with that face on the line, as over a
   scan; a partition traced to the inside line of the wall it meets ends
   on that wall's face and closes the room. Where neither a scan's wall
   nor a found wall lies under the point, Face is not offered: the
   choice reads off and says why in one short line, and no wall is laid
   on a centerline under a choice that says Face.

## Checks, written first, figures by hand, each shown red first

- `demos/slabedge.md` then `demos/slabedge.sh`, at the command line from
  an empty job: a rectangle of 6 in walls drawn on centerlines 32 ft by
  24 ft; the slab's area by hand to the outside faces (32.5 by 24.5 =
  796.25 SF, not 768); its edge by hand; concrete at 4 in by hand; the
  rooms' area unchanged; an L-shaped house by hand; a slab outlined by
  hand unchanged; the BIM file's slab the same area.
- `demos/facew.md` then `demos/facew.sh`, in the window (the lead runs
  it): a made-up drawn plan 40 ft by 26 ft outside with 6 in walls and
  one partition; Face chosen; the outside corners clicked; the house
  comes out 40 ft by 26 ft outside, its rooms to the plan's inside
  faces by hand; the partition closes two rooms; with no wall under the
  point Face reads off and says why. Places are asked of the program
  (`place_xy`, `at_model`), never written as dots of the window.
- Tests beside the nearest existing ones, as new functions.

## Does not move

A job with no slab laid out from walls, and every wall traced with
Centerline chosen. The samples have slabs: their figures move by point 1
and by nothing else; work the plain sample's slab by hand before and
after, list every checksum that moves with the one line of the estimate
that moved it, and stop if a line that is not the slab's moves. No test
is removed, renamed or switched off.

## May touch

`crates/world/src/building/wall_faces.rs`, `figures.rs`, the floor's own
files under `building/` and `editing/`; `crates/ifc/src/write.rs` for
the slab's outline only; `crates/app/src/tools.rs`, `plans.rs` and the
wall-finder's read-only results for Face; `docs/SPEC.md` where it says
what a slab is measured to; the checks named and the scripts of a moved
figure (each listed); `demos/README.md`. Keep every control's name.

## Runs, and the hand-back

Through `tools/quiet.sh`: the tests of the model, the BIM crate, the
command line and the window's crate; `slabedge`; every command-line
demonstration holding a checksum; the four gates. Window demonstrations
are the lead's: name `facew` and each one whose figure moved. Under 40
lines, as the other contracts ask; the diff against the commit named in
the brief, new files included.
