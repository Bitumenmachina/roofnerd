# Contract 452C5: an outside wall is drawn by its outside face, in the window (2026-12-25)

Call 487 point 1; what 452C4b left ("a face from the window's wall
tool", "the edge in the window and on the field's sheet"). Base: the
branch's tip once it holds "a floor by its walls, to the tip
(452C4b)". Read `record/handoff/cloud-builder.md`, calls 190, 460,
466, 470, 476 and 487, `record/research/survey-wall-line-1225.md`,
`record/research/window-read-1225b.md` (first, finding 1),
`demos/firstw.md`, `demos/facew.md`, `demos/slabholds.md`.

**May touch:** `crates/app/src/tools.rs` (the Wall tool: `face_choice`,
`wall_by_face`, `set_by`, the run laid by face), `panels.rs` only where
the Wall tool's bar is laid out, `plans.rs` (`by_face`), the window
crate's tests, `demos/firstw.*`, `demos/facew.*`, `demos/buildw.*`,
`demos/tracew.*`, and `crates/world/src/fieldsheet.rs` for point 5
only. The model's rules of a floor and a wall (452C4b) are not
changed: if one is wrong, stop and say so.

**Checks first, red first** (tests of the window's crate on the path
the tool takes, and the window demonstrations' own checks):
1. **The Wall tool opens on Face**, on an empty job, over a drawn plan
   and over a scan. Four outside corners clicked and the plan's
   figures typed (41' 3" and 23' 11", `firstw`'s own) make walls whose
   OUTSIDE faces are 41' 3" by 23' 11"; the floor laid by its walls,
   to the outside face, is 986.56 SF (41.25 x 23.9167 = 986.5625).
   Today: 1,019.40 SF.
2. **The face is the outside of the outline being drawn.** A closed
   run: the side away from the area it encloses, whichever way round
   it was clicked. An open run: the side "Other side" last left it on,
   and the bar says which ("Face: left of the line" is not a builder's
   word: say the compass side or "this side", and draw it).
3. **A wall drawn inside a closed outline opens on Centerline**, and
   the bar shows it change; a person's own choice of Face or
   Centerline is kept for the job and is not overridden by either
   rule.
4. **What is drawn says which line.** With Face, the line the pointer
   draws lies on the wall's face and the wall's thickness is drawn to
   the inside of it; with Centerline it straddles. The length shown
   while drawing is the length of the line the person is on. Each wall
   so laid holds the face it was typed by in the saved job (call 466
   point 2), read back from the saved file in the check.
5. **A floor's edge is in the window and on the field's sheet** (call
   476; 473M point 7 is the message, this is the value): a floor
   picked shows "Edge: outside face" or "Edge: centerline" with its
   mark, and the field's sheet has the edge as a row to verify where
   it is Assumed.
6. `firstw`, `facew`, `buildw` and `tracew` move by call 487: every
   figure that moves is listed old > new with the hand working, and no
   figure moves that the wall's line does not explain.

**Rules.** Centerline is one word (call 465). A control keeps its
name: "Centerline", "Face", "Other side". One arithmetic: the window
asks the model where a wall by its face stands (`by_face`); it does
not offset a line itself in a second place.

**Hand back** `record/handoff/diffs/452C5.diff` and `452C5.md`, first
line `Hand-back, not applied: contract 452C5`; say which window
demonstrations you ran and which you could not; ten lines to the lead.
