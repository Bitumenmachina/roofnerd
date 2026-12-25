# Contract 452C3: typed points on a wall's outside face (2026-12-25)

Call 460 point 6; `record/research/judgment-452c-slab-1225.md` findings
7 and 14.

1. **`wall ... --face outside|inside|center`**: which line the typed
   points are on. `center` is as today and stays what is assumed when
   nothing is said. With `outside` or `inside` and a closed run, the
   walls are laid with that face on the points (the side is the outside
   or the inside of the run); with an open run the side must be said
   (`--side left|right` of the direction drawn) or the verb refuses in
   one line. It is the same laying the window's Face does: one function
   in the model, not a second arithmetic.
2. **The wall verb prints what it laid**: each wall's name, its length
   on its center line and, where a face was given, on that face ("wall
   1: 40 ft on its outside face, 39 ft 6 in on its center line").
3. **The verb list** says on the wall's line that points are on the
   center line unless `--face` is given.
4. **A name already in the job**: where `import assemblies` or `type`
   refuses because something is already called that, the refusal names
   it and says to rename one of them.

Checks first, by hand, red first: `demos/wallface.md` and `.sh`: a plan
40 ft by 28 ft outside to outside with 6 in walls typed as it reads with
`--face outside`: the slab laid by its walls is 1,120.00 SF and 136 LF;
the same with 12 in walls on one side; an inside-face run (a remodel
measured inside: rooms come to the typed figures); an open run with and
without `--side`. Tests beside the nearest.

Does not move: any wall typed without `--face`; any sample; any
checksum. No test removed, renamed or switched off.

May touch: `crates/cli/src/drawing.rs`, `main.rs` (the verb's words),
`crates/world/src/editing/` where walls are put (to call the one
laying), `tables/` or `editing/` for the refusal's words; the checks
named; `docs/using.md`, `docs/SPEC.md`.
