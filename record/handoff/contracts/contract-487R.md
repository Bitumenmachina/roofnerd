# Contract 487R: a roof drawn in the window has eaves (2026-12-25)

Call 487 point 2. Base: the branch's tip. Read
`record/handoff/cloud-builder.md`, call 487,
`record/research/window-read-1225b.md` (first, findings 2 and 5),
`demos/firstw.md`, `demos/roofw.md`, and how the command line's `roof`
verb takes an overhang (`crates/cli/src/main.rs`, `drawing.rs`; the
value in `crates/world/src/components.rs` and `derive.rs`).

**May touch:** `crates/app/src/tools.rs` (the Roof tool and its
fields only), `panels.rs` where the Roof tool's bar is laid out,
`scene.rs` only where a roof's planes meet the walls, the window
crate's tests, `demos/roofw.*`, `demos/firstw.*` (its roof step
only). Not the model: the overhang and how a roof bears are the
model's already.

**Checks first, red first:**
1. The Roof tool has an "Overhang" field beside its pitch, opening on
   the figure the command line's roof starts from, taking a length as
   any length field does (12, 1', 16 in, a laser's reading). The roof
   laid holds it, Assumed with its source the tool's starting figure
   unless typed, and the list to verify asks it.
2. The roof's eave line is the walls' OUTSIDE face plus the overhang;
   the squares, the eave and rake lengths the estimate prices are the
   model's for that roof and equal the command line's for the same
   house and overhang (one arithmetic: compared in the test).
3. In the 3D no wall top stands above the roofing at an eave or a
   rake (read from the scene's own figures: every wall top's height
   at the eave is under the roof plane's there), and the fascia runs
   the eave.
4. An overhang of 0 is allowed and is said ("no overhang") on the
   roof's panel.
5. `firstw`'s and `roofw`'s roof figures move by call 487: listed old
   > new, with the hand working.

**Hand back** `record/handoff/diffs/487R.diff` and `487R.md`, first
line `Hand-back, not applied: contract 487R`; ten lines to the lead.
