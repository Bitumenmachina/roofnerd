# Contract 487N: a dive never ends in an empty window (2026-12-25)

Call 487 point 3. Base: the branch's tip. Read
`record/handoff/cloud-builder.md`, calls 218 and 487,
`record/research/window-read-1225b.md` (navw, findings 1 and 5),
`demos/navw.md` (session h), `crates/app/src/nav.rs`.

**May touch:** `crates/app/src/nav.rs`, its tests, `demos/navw.md` and
`demos/navw.sh` (session h's checks added to; none taken away or
eased), the one place a message that names the view is cleared.

**Checks first, red first** (nav.rs's own tests on the view's path,
then session h):
1. The wheel turned in at bare ground beside the house, to the end:
   at every step some part of the job is inside the window (the
   nearest corner of the job's box is in the view's frame), and the
   dive stops there; the eye is still over the ground and no view
   jumps (the path's steps ease as call 218 measures them).
2. The wheel turned in at a wall's face, to the end: the view stops
   with the wall's edges or an opening still in the window, never a
   window filled by one flat face.
3. The wheel turned in at a small thing (a receptacle) stops with the
   thing no more than half the window's height and the wall it is on
   in view.
4. A message that names the view ("The whole job, in view.") is gone
   after the first step of any move of the view.
5. Every figure of `navw` that held before holds: its other sessions'
   checks are not touched.

**Hand back** `record/handoff/diffs/487N.diff` and `487N.md`, first
line `Hand-back, not applied: contract 487N`; say whether `navw` ran
(it takes 47 minutes on a slow renderer) or only nav.rs's tests; ten
lines to the lead.
