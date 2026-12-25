# Contract 484W: a tee taken off in the window (2026-12-25)

Call 484, after 472K2. Two faults its builder found in the window and
left, as the contract told it to. Base: the branch's tip once it holds
"a cut run is recorded" (472K2). Read `record/handoff/cloud-builder.md`,
call 484, `demos/fittingkeeps.md`, and how the command line does both
in `crates/cli/src/drawing.rs` (search `remove_said`).

**May touch:** `crates/app/src/tools.rs` (the delete, about lines 2230
and 2253), what only it calls in the window's crate, one new window
demonstration `demos/teeoffw.md` and `.sh` (named in
`demos/README.md`). No change to the model's crate: if the model is
wrong, stop and say so.

**Checks first, red first**, in `demos/teeoffw.sh`, through the window
with a real pointer, on a job the script makes (a priced run cut by a
tee, a branch on the tee):
1. The tee is picked and deleted. The run is one piece again, at its
   old length and price; `$T/map.txt.said` holds the model's own words
   for it and does NOT hold "cost line went with it" nor "out of the
   job cost": nothing left the job cost.
2. The tee and its kept piece are picked together and deleted. Ruled:
   what was picked goes and what was not picked stays. The piece the
   cut made stays, as a run of its own length, with its price; the
   message names what went.
3. A tee whose pieces cannot be joined (call 484 point 3: not in line,
   sizes differ) is deleted: the pieces stay two, and the message says
   why, in the model's words.
4. One undo after each puts back exactly what was there (the saved job
   compared before and after).

**Hand back** `record/handoff/diffs/484W.diff` and `484W.md`, first
line `Hand-back, not applied: contract 484W`. You cannot run a window
demonstration in a cloud session without a display: say so if so, and
say what you ran instead (the window crate's tests on the same path).
