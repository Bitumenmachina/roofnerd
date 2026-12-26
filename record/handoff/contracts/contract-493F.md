# Contract 493F: seven forms compared with BIMCraft's, and ported where its are the better (2026-12-26)

Call 494. Contract 493P found that BIMCraft's library is more than
`crates/core/src/family.rs`: `library` (`family.rs:1975`) also takes in
`crates/core/src/fixtures.rs` (`family.rs:2191`), which has a Kitchen
Sink (a bowl and a tap), a Shower, a Distribution Board, an Outlet, a
Switch, and a ceiling and a recessed luminaire. Call 233 searched
`family.rs` alone, said BIMCraft had none, and wrote ours. CLAUDE.md:
"Port from source that is open in front of you."

Read `record/handoff/cloud-builder.md` first, then `docs/PORTMAP.md`'s
head and its correction of 2026-12-26, then the header of
`crates/world/src/building/forms.rs` and call 233, call 490 (points 3
and 4) and contract 490D in `record/DECISIONS.md` (how a thing reads as
what it is today: its name, its form, where it hangs).

The source: `git clone https://github.com/IPedrax/bimcraft` beside the
repository, at the commit `tools/portmap.py` names as `PIN`, `BIMCRAFT`
set to it. Public, read only, MIT (NOTICE names it already).

1. **Compare, form by form, and write the comparison down** in your
   notes as a table: our sink, panelboard, receptacle, switch, ceiling
   light, recessed light and shower base, each against BIMCraft's
   family: its blocks (count, what each is, its formulas), ours, and
   which a plumber or an electrician would know the thing by at a
   glance. Build both where you can and look: `tools/window-run.sh
   benchw` and `thingsw` take pictures of things; read them.
2. **Port where BIMCraft's is the better or the same**, block for
   block and in its order, as the ten ported forms are (rows of
   `library/shapes.csv` where the thirteen are; code where the
   fourteen are), scaled to the thing's own width, depth and height so
   the form fills the thing's box and never leaves it. The row in
   `docs/PORTMAP.md` then says `ported`, from where, and what was not
   taken (parameters, connectors, symbols).
3. **Keep ours where ours is the better**, and say why in the row and
   in the notes, in a sentence a builder would accept (for one: ours
   has the faceplate a receptacle is known by and BIMCraft's is a
   box).
4. **What does not move:** a thing's sizes, its box, what clashes,
   where it hangs (490D1b), any quantity, price or saved job; the
   plain sample 4ef18e97639121c1 and every checksum. A form is what is
   drawn and nothing else.
5. The header of `forms.rs` says what is ported and what is ours as it
   then is.

**Files:** `crates/world/src/building/forms.rs`, `library/shapes.csv`,
`crates/world/src/solids.rs` and `shape.rs` only if a ported form needs
a block they cannot say (say which); `docs/PORTMAP.md`; tests beside
the ones that hold the ten ported forms block for block (find them:
`grep -rn "block for block" crates/world`); `demos/thingsw.*` and
`demos/benchw.*` only where a check names a block that moved.

**Checks:** a test for each ported form that holds it to BIMCraft's
figures at three sizes, red first; `cargo test -p buildos-world -p
buildos-app`; `tools/portmap.sh` with `BIMCRAFT` set; `tools/check.sh`;
`tools/window-run.sh thingsw benchw shapebenchw`, their pictures read
from the plumber's and the electrician's seats, before and after.

**Hand back** `493F.diff`, `493F.md` (`Hand-back, not applied: contract
493F`): the table of point 1; which were ported and which kept, each
with its reason; what you ran; then ten lines to the lead.
