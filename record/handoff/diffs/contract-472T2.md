# Contract 472T2: receptacle, kitchen sink, condenser (hand-back)

Base 8c8fe4d; `git apply --check` passes. Over your checkpoint bafdd4e (my first hand-back, unchanged).
By file: `forms.rs` +`receptacle`, `sink`, `outdoor` in `dressed` (drawing only, inside the
sizes, no new public item); `call472t.rs` +3 tests (16); `demos/thingsw` +3 things.

Built: 6. receptacle: a porcelain plate, two outlets (slots and ground) on both faces, set
0.4% in from the box faces. 7. sink: rim, bowls (divider at 30 in wide and over), tap on the
back deck. Condenser: cabinet, louvres front and sides, fan and grille on top.

Red before: 4 of 16 failed (the three new, and the inside-its-sizes test). After: 16 pass.
`cargo test -p buildos-world`: 1117 passed, 0 failed. Four gates PASS (run before the tip merge).
Window, on the tip with these: thingsw PASS, navw PASS. On the first base with these: those
two, cabinetsw, benchw, itemlibw, itemneww, turnw PASS. navw failed once on my way: a plate
set deeper in its box let the wheel's dive drift off it; set near flush, it passes.
Expectations moved: none. No test removed or renamed.

By seat:
- Electrician: reads as a receptacle (thingsw 06, navw a/10). In the sample it is off its
  wall's face (a saved place) and the cable's end stands in front of the plate.
- Plumber: reads as a double sink with a tap (thingsw 05). The sample's "stick" is its waste
  pipe, a run, unchanged.
- HVAC: condenser reads (thingsw 05); no line set or tonnage shown.
- Homeowner: all read close up; small at first fit (thingsw 01).
- Cabinet installer: unchanged since the first hand-back.

Not done: `cargo test --workspace` and the command-line demonstrations not re-run since the
first hand-back (drawing only since). A receptacle set "Box" still draws dressed.
`portmap.sh` not run: BIMCraft's source is not here.
