# Contract 461A: the architect's walls come in (2026-12-25)

Call 461 point 1; `record/research/judgment-files-1225.md` A1 and A2.

1. A wall (and any other thing read the same way) whose body is one
   solid pushed straight up from a profile given as an
   IfcArbitraryClosedProfileDef whose outer curve is an IfcPolyline or
   an IfcIndexedPolyCurve of straight segments that make a rectangle
   (four square corners, in either direction, closed with or without the
   first point repeated, on any placement the reader already takes) is
   read as the rectangle it is, exactly as an IfcRectangleProfileDef of
   that size is. A profile that is not a rectangle is refused as today
   with a reason that is true of it ("its profile has 6 corners").
2. Every refusal of a body says what was found, not a list of what it
   might be.
3. An opening with nothing in it (a cased opening) on a wall that came
   in: its area comes off the wall's net area as a door's does, Assumed,
   sourced to the model; if that cannot be done within these files, the
   reply says the wall's net area is over by that opening's area.

Checks first, red first: test files written by the test itself (text of
a small IFC4 file with eight walls, a door and two windows, once with
each kind of profile; lengths by hand: 8 walls of 10 m; net areas by
hand), beside the crate's nearest tests; `demos/ifc*.sh` that exist
still pass. If IfcOpenShell is on the machine as an outside checker, the
judge's own recipe (its wall tool) is run once more and said.

Does not move: anything read today; the BIM file written out; any
sample. No test removed, renamed or switched off.

May touch: `crates/ifc/src/` (reading), `crates/world/src/` only where a
brought-in opening meets a wall's net area; the checks named.
