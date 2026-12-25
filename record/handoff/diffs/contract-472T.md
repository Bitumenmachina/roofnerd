# Contract 472T: a placed thing looks like the thing (hand-back)

Base 0a2daee. The difference applies cleanly to f5b9345 (`git apply --check`); not built there.
By file: `forms.rs` `dressed`, `countertop`, `sink_opening`, `opening_in`, `is_countertop`
(drawing only; inside the thing's sizes; `blocks` and `shapes.csv` untouched); `scene.rs` draws
them and paints them; `call472t.rs` 13 tests; `demos/thingsw`; 8 `PORTMAP.md` rows.

Built: 1. cabinets have drawer and door fronts, gaps, pulls, toe kick; DB three drawers; SB a
bowl and tap; dishwasher door, controls, handle; grey-stone countertop cut over sink bases.
2. vanity: two doors, bowl, tap, splash (counter 3 1/2 to 4 in under the box top, so the tap
stays inside the sizes). T tall boxes: two door tiers. 3. wall oven by name: door, window,
handle, controls. 4. water heater two connections and relief line, no flue (fuel not said);
air handler supply collar and return opening; panel door, gap, latch. 5. else as before.

Red on the base: `call472t` does not compile (no such items); `thingsw` FAIL, "the countertop is
the colour of the boxes" (188 153 117). After: PASS (171 170 168).
Window (final code): cabinetsw, benchw, itemlibw, itemneww, turnw, thingsw all PASS.
cabinetsw failed twice on my first countertop (pale stone read as the dimension's label over
the run); the colour was made grey, the check is unchanged.
`cargo test --workspace`: 1987 passed, 1 failed:
`walls_traced_by_their_faces_over_a_drawn_plan_are_the_size_it_draws_them` (tools.rs:2687,
"Added floor-0125, the floor inside this level's walls."). It fails the same on the base.
(The 13th `call472t` test was added after that run and passes.)
Command line, all exit 0: every `sha256` demonstration not ending in w, shapes, kind, database,
cabinets. Four gates PASS. Checksums 880d9fd3c364b5f7 and f4e624b8646cd803 hold.
Expectations moved: none. No test removed or renamed.

By seat, still not told at a glance:
- Cabinet installer: wall boxes (W) and fillers are plain boxes: the chest says "box".
  Through see-through walls at room distance (cabinetsw 09) doors are faint.
- Plumber: vanity and heater read; heater fuel and pipe sizes are not shown.
- Electrician: panel door reads close up (thingsw 04); turnw shows plan only, a thin bar; no amps.
- HVAC: collar and return read; their sizes are drawn, not from a sheet. clashw not run.
- Homeowner: all read close up; at first fit a single vanity or oven is tiny (itemlibw, itemneww).

Not done / for the lead: W boxes' doors (needs `items.csv` or a ruling); a wall oven set "Box"
still draws as an oven; the bench's Shape list and `buildos items` list the rows only, so say "1
block" for a heater drawn with more; a job's own shape draws its rows only. `portmap.sh` not run:
BIMCraft's source is not in this session, and the rows say so.
