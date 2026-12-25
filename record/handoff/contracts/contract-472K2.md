# Contract 472K2: a cut run is recorded, and comes back when its fitting goes (2026-12-25)

Call 484, whole. Base: the branch's tip (472K is on it as 6927c727).
Read `record/handoff/cloud-builder.md`, calls 472 (point 7), 479, 482
(point 1) and 484, `docs/SPEC.md` 5.9, `crates/world/src/editing/join.rs`,
`crates/world/tests/fitting_keeps.rs`, `demos/fittingkeeps.md`.

**May touch:** `crates/world/src/building/model.rs` (`Fitting`),
`editing/join.rs`, `file.rs` and what reads a fitting, the verify
list's words for a fitting, `crates/cli/src` (the replies),
`crates/ifc` only if a fitting's writing breaks, `docs/SPEC.md` 5.9
and the saved job's table, `demos/fittingkeeps.*`, tests. Not the
window's code: name the window scripts that read a fitting for the
lead to run.

**The form is fixed by call 484 point 1.** `cut` is left out when
empty (`skip_serializing_if`), so a job saved before is read and
written back byte for byte: prove it on every saved job kept under
`crates/*/tests` and `demos` that holds a fitting, and on both
samples (their checksums do not move; if one does, stop and say).

**Checks first, red first**, added to `demos/fittingkeeps.sh` with the
hand figures in its `.md`, from an empty job on the command line:
1. A Known duct of 54 LF, a branch, a tee set with its place Assumed:
   the saved job's fitting names the pair; each piece's length is
   Assumed, "cut at" the tee; the two add to 54 LF; the list to verify
   has one question under the tee that says so; clashes are as 472K
   left them (findings stay findings).
2. The tee's place marked Known: both pieces Known again.
3. The tee taken off: one duct of 54 LF, Known, its source the run's
   own, its lines and dollars what they were before the tee; the job
   differs from the job before the tee only by what the reply says it
   does (say what: a counter of paths may have moved).
4. One piece given a line of its own, then the tee off: not joined,
   the reply says the pieces carry different lines; nothing lost.
5. One piece moved off the line, then the tee off: not joined, said.
6. A cross on two runs: two pairs, both joined when it goes.
7. A job with a tee saved by the program before this change: opens,
   prices the same, tee off leaves the pieces and says why.
8. An older program refuses a job with `cut`, by name (build the
   commit before yours for this, as `demos/carry.sh` does for `carry`).

Then the tests of world, cli, files and ifc; `demos/fittingkeeps.sh`,
`connections.sh`, `loose-ends.sh`, `ifc-runs.sh`, every demonstration
that holds a checksum; the four gates.

**Expectations that move:** in `fitting_keeps.rs` and `fittingkeeps`,
a piece's length where the tee's place is Assumed (Known to Assumed,
call 484 point 2); list each old and new. Nothing else.

Hand back as `cloud-builder.md` says: `record/handoff/diffs/472K2.diff`
and `472K2.md`, first line `Hand-back, not applied: contract 472K2`,
then ten lines to the lead. Say plainly what is not done.
