# Contract 487R2: a roof and its walls say when they do not meet (2026-12-25)

Calls 487 and 490; `record/research/window-read-1225c.md`, moneyw 1; the
notes kept with 487R. Read `record/handoff/cloud-builder.md` first.

1. **The command line's `roof` takes an overhang** as the window's does
   (487R gave the window's roof its eaves; the verb still draws to the
   wall line). The same figures by both roads on the same walls, and a
   test says so.
2. **A roof whose eave is not at its walls' tops says so.** After the
   eave's height is measured Known on the sample, the roof stands off the
   walls with nothing said. The model works one sentence ("eave 1 ft 2 in
   above the walls' top" or "below"), Assumed or Known as its two figures
   are, shown on the roof's panel and as a row of the VIF list with the
   dollars riding on the walls and the roof between them. Nothing is
   moved to make them meet: the figures are a person's.
3. `docs/using.md` near line 84 and `docs/SPEC.md` near line 1163
   describe the roof step before 487R: bring both to what is so.

**Checks, first:** `demos/roofmeets.md` with the figures by hand (a 24 by
16 hip at 6:12, a 1 ft overhang: plan, slope and edge lengths; the eave
set 1 ft 2 in above), its script through `buildos`; tests in the model
and the command line; `demos/roof.sh`, `fieldloop.sh` and every
demonstration with a roof's figures run and each moved line given old >
new; `tools/window-run.sh roofw moneyw buildw`. The samples' checksums
must not move: say so with the figures.

**May touch** `crates/cli/src/drawing.rs` and `main.rs` (the verb's
words), `crates/world/src/building/` where a roof's figures and the VIF
rows are worked, `crates/app/src/panels.rs` for the one line on the
roof's panel, the two documents, the new demonstration.
**Hand back** `487R2.diff`, `487R2.md` (`Hand-back, not applied: contract
487R2`), then ten lines to the lead.
