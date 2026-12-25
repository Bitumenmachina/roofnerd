# Contract 472K: a fitting set on a run changes nothing known of its line (2026-12-25)

Call 472 point 7. Base: the branch's tip once the second nine are on
it (462K is this ground: `crates/world/src/building/clash.rs`, the
runs and fittings in `editing/`). Read `record/handoff/cloud-builder.md`.

**What is wrong** (`demos/clashw.sh` pictures 03 to 04): a duct crosses
a pipe and an air handler; all three Known; two findings. A tee is set
on the duct in the window (Assumed, "entered on screen"). Both clashes
become field questions, though nothing about either crossing changed.

**The rule.** A fitting set on a run cuts it; it does not move it. Each
piece keeps, for its line, the status and the source the run had. What
is Assumed is the fitting: its place along the run, its own size, the
branch it starts. A clash between a piece and another thing is as sure
as the run was. A clash with the fitting itself, or with a branch drawn
from it, is as sure as they are.

**Checks first, red first**, in `demos/fittingkeeps.md` and `.sh`, on
the command line from an empty job, figures by hand: a Known duct
across a Known pipe is a finding; a tee set on the duct with
`--status Assumed` leaves it a finding, and `show` on each piece gives
the run's status and source for its line; a branch from the tee across
a Known pipe is a field question; a tee on an Assumed run leaves a
question a question; taking the tee off gives the run back as it was,
byte for byte. Then the same through the window's own path
(`demos/clashw.sh`: the two clashes read as findings after the tee).

Does not move: either sample's checksum, its clashes, its verify list
(say if they do, with the lines: then it is the lead's). The saved job
keeps its form; if a piece needs to hold where its line came from and
does not, stop and say so with what `docs/SPEC.md` has.
