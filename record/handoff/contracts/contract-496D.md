# Contract 496D: drawn as it is priced, four things (2026-12-26)

Call 495's reading of the window, by the roofer's, the plumber's, the
finish carpenter's and the homeowner's seats
(`record/research/window-read-1226.md`; the lines are named below).
The fixed rule: "The 3D house looks like the house. What it is dressed
in is what the estimate prices."

Read `record/handoff/cloud-builder.md` first, then calls 102, 203 and
233 in `record/DECISIONS.md`, `crates/world/src/finish.rs`,
`crates/app/src/dress.rs`, and contract 485O's hand-back
(`git show eb69056:record/handoff/diffs/485O.md`) for how a door is
drawn on plan now (`scene.rs`, `PlanOpening`, `on_plan`).

1. **A roof priced in copper is drawn copper** (d5w 01, 06, 09: a
   standing seam roof whose line is "Copper, 16 oz" is drawn slate
   grey; d4w draws a copper line copper). The finish a priced line
   names is found for a roof as it is for a wall, from the line's
   item and its material, in `finish.rs`; where two lines of one
   plane name two finishes, the one that is the surface wins, and the
   rule for which that is is written in the page. A roof with no
   priced line is drawn as it is today.

2. **Shingles lie in courses along the eave, on every plane**
   (shinglew 04, 05: "a speckled mosaic; no eave-parallel courses can
   be made out; on Plane 1 the streaks run up the slope"). The
   pattern's course runs along the plane's eave edge and its exposure
   up the slope, for each plane by that plane's own eave, hip planes
   and gable planes alike; the exposure drawn is the one the line's
   item says where it says one (a starter three-tab or laminate
   shingle: its sheet's exposure, Assumed, sourced), else the
   pattern's own. At the distance a whole house is seen from, courses
   read as lines, not as speckle: say in your notes what was changed
   to get that (the pattern, its scale, how it is sampled far off).

3. **A window on plan is a window** (dressw 05, twoplansw 11 and 12,
   trimw 04: "windows are solid navy bars"). On plan a window is its
   frame at the two jambs, the two faces of the wall across the
   opening and the glass as one fine line between them, in the pens
   the plan already has, as an architect's plan draws it; a window
   whose type says how it opens shows nothing more on plan (a
   casement's swing is an elevation's mark). Both windows' plans draw
   it from one place, as 485O's door is.

4. **A water closet's tank sits on its bowl** (cabinetsw 04,
   plumber: "the tank stands apart from the bowl with a gap"). The
   form's parts meet; its sizes stay the item's. `forms.rs` is with
   another builder (contract 493F) until it hands back: do this point
   last, on the tip as it is then, and if 493F has not landed say so
   and leave the point.

Files: `crates/world/src/finish.rs`, `crates/app/src/dress.rs`,
`crates/app/src/scene.rs` (the plan's window, and where a roof's
finish is asked for), `crates/world/src/building/forms.rs` (point 4
only), tests beside each, and one new window demonstration
`demos/drawnw.md` and `.sh`, its page written first: a made-up house
with a copper roof and a shingle roof, a window, a water closet; what
each picture must show is written in the page, and the script checks
what a script can (the finish a plane is drawn in, asked of the
program as `found` asks; the colour under a point on the roof within
a stated band; the plan's lines for the window counted), and the rest
is read from the pictures from the four seats.

Rules: no quantity, price, total or file format moves; no test is
removed, renamed or eased; a control keeps its name. A picture check
that passes on the program as it is today is not a check: show each
red on the tip first.

Checks before the hand-back: the tests of the crates touched;
`tools/window-run.sh drawnw d4w d5w`, then `shinglew dressw roofw`,
then `twoplansw trimw cabinetsw`, nothing built beside them; every
picture of `drawnw` read by you from the four seats, and what each
cannot find or would not trust written under its name; the four
gates.
