# Nine window demonstrations run and read on a clean clone (cloud runner, 2026-12-26)

A cloud runner on Sonnet, on ced96376 (the program is 4c000a9d's). It
changed, committed and pushed nothing; this is its report as it sent
it, filed by the lead. What is decided about it is call 500.

**The README as written, on a clean clone.** The apt packages: fine.
rustup was already on the machine; the installer run again was clean;
toolchain 1.97.1. First `cargo build` 13 min 13 s on four cores (the
README says about 15), one future-incompatibility warning
(proc-macro-error2). `cargo run -p buildos-app` under `xvfb-run`
stayed up 75 s with no panic until the runner's timeout. `sixteen`,
`estimate`, `vif`, `clashes` ran; bare `buildos` exits 1 as said. The
"checks" apt line: fine. Not run: the clone line (the checkout was
there), `fetch-plans`, pip's IfcOpenShell, `check.sh`, `cargo test`.

**Results.** All nine passed, each on its first run: `quantityw`,
`roadw`, `jobcountsw`, `roomlinew` (no rerun needed), `pagesw`,
`doorhandw` (26 min), `thingsw` (17 min), `tradesw`, `teeoffw`.
Model pictures were read; repeated sheet pictures and some model ones
were read as reduced contact sheets, where small print could not all
be checked.

## Mounting heights (the electrician)

- `thingsw` places the panelboard with no height: it hangs 3.5 ft to
  bottom, top 6 ft. Right. On the wall, clear of the air handler.
- `thingsw`'s receptacle is typed at 1 ft up, so the table is not
  exercised for it. It stands about 1 3/16 in proud with a shadow
  that looks detached: it reads as a surface box, not a flush device
  (06-model).
- `tradesw` uses the sample, which types its own heights.
- Neither script places a switch or a thermostat. At the command
  line with the starter items and no height: receptacle center 1.50
  ft, switch top 4.00 ft, panel top 6.00 ft, thermostat center 5.00
  ft: all as the table. The window's placing of these was not run.
- Nothing floats or intersects in `thingsw`. The kitchen sink lands
  on the floor (placed with no height and no counter); the heat pump
  stands indoors against the wall (the script's placing).

## Findings by script and seat, worst first

**quantityw.** Quiet, roomy; the picked wall's open line-item panel is busy.
- Estimator: the refusal is a six-line wall of text listing 20 figure
  names, with "cost line" (the screen says "line item") and "a value
  entered on the line" (03-model). "Next: Add doors and windows" goes
  6 of 10 to 5 of 10 after a quantity is changed (01, 02-model).
  "face area x 1.10" is typed and shown back as "face area × 1.1"
  (03-model).

**roadw.** Model quiet; a wall's panel with 19 line items is dense.
- Mason, builder: wall 1's tag reads 180.00 SF while its panel says
  Outside face 184.50 SF and Length 24.50 LF, and the brick is priced
  on 184.50 (08, 10, 12-model).
- Estimator: a black "U" key badge sits over the "Labor on or off"
  button (09-model). Units are not plural: "25 sheet", "18.00 piece",
  "0.858 worked out" roll (01, 05-sheet). "it leaves out 70 lines..."
  starts in lower case (05-sheet). On the wall's "Not priced" list
  the brick is out of sight below (09-model).
- Homeowner: "1 VIF", "Layers: 1 off", "2 things not priced 74 lines
  not priced" mean nothing (01-model).

**jobcountsw.** Tool chest, bench and message together are busy and crowded.
- Homeowner, estimator: the bench's message is four lines ("set
  down", "panel") (03-model). Shape rows "1 enamel, box", "4 steel,
  box" are unreadable (03-model). "Not in the job: 191 assumed, 177
  unknown" explains nothing (02-model). Open items lists the
  refrigerator's size twice (01-sheet). The only placed item is
  hidden behind the wall on opening (01-model).

**roomlinew.** Quiet, roomy.
- Estimator, builder: "Rooms, total" with one room unknown is clipped
  to "tal, 1 of 3 missing": no figure shows at all (05-sheet). The
  step counter goes 4 of 10 to 3 of 10 after a room line is added
  (02, 03-model).
- Builder: "wall 1 is cut to wall 5, whose line or..." is not a
  builder's sentence (05-sheet). The tool bar says "Room line [Room
  line]" twice (02-model).
- Homeowner: the red dashed demolished wall and the blue room line
  have no label (03-model).

**pagesw.** Quiet.
- Estimator: the sheet prints SCALE: 1/4" = 1'-0" and the program
  only asks for two clicks on a dimension (a/02-model). The message
  says "its page is read (12 drawn lines to snap to); 1 thing not
  read from it" (a/02-model). "corner on the plan: E 0' 0", N 0' 0""
  is jargon (a/02-sheet). "Or type its name" comes filled
  "made-up-set.pdf, 1" (a/01-model).
- The card for work not saved reads well (b/01-model).

**doorhandw.** Quiet, roomy.
- Plan: each of the four doors' swing and hinge is plain (03,
  06-model). Openings are plainly not doors (dashed on plan, holes in
  3D).
- Framer, finish carpenter: no door's or opening's panel shows width,
  height or rough opening; a door shows only "Opening 21.00 SF", an
  opening nothing (again/11, again/12-model). Cased and uncased
  openings differ on plan only by tiny ticks (again/10-model).
- Architect: no door mark, size or schedule on plan or takeoff (the
  takeoff counts "4 doors" only). The zoomed plan has no dimensions,
  though the smaller one does (again/10, 06-model). The door with no
  hand said is a red "?" covering the opening (again/10-model).
- Finish carpenter, builder: one door reads "RHR (hardware), left
  hand (yard)", two opposite words for one door, an ordering risk
  (04-model). "the wall's second end", "right of the wall's line",
  "offered: the jamb nearer the wall's end" are geometry words
  (04-model). A Known swing carries no Known mark; only its "checked
  on site" line, next to "not yet checked against a drawing"
  (05-model). "A frame and a plain leaf" runs past the panel's edge
  (04, 05, again/11-model). The message on adding nests quotes: by
  its type "Entry door, 3 ft by 6' 8"" (02-model).
- Homeowner, in 3D: from outside the knob shows the hinge side, and
  which way it opens cannot be told; hinges show only on the doors
  that swing out, tiny (again/02, 03-model).

**thingsw.** Row views quiet; the bench's view busy.
- Electrician: the receptacle reads as a surface box (06-model).
- Plumber: the sink is on the floor (05-model).
- Roofer: a plain light-blue block lies on the north roof beside the
  vent and the exhaust, unnamed and unexplained (roof/02, 03,
  04-model).

**tradesw** (pictures in `demos/captured/layers`). House views quiet;
the Layers panel (about 25 switches) is long and busy.
- Electrician: in the Electrical view the panelboard is a faint ghost
  with no tag, and no receptacle or switch can be found; only runs
  and one light (09-model). Seven tags say "size not known" and
  nothing else (09-model).
- Plumber: tags pile over the fixtures they name (07-model).
- Builder: a "11 clashes" bubble sits beside a list reading "Clashes
  12" (the twelfth is its own tag) (16-model).

**teeoffw.** Model quiet; the VIF sheet busy.
- HVAC: the tee on a 6 in run with an 8 in branch is named "8 in
  round x 6 in round tee", which reads as an 8 in main (01-model).
  Ducts on plan carry no sizes (all). VIF rows are a long program
  sentence: "its connection 1 (duct), its connection 2 (duct)... and
  its system. the pieces add to..." (01-sheet).
- Estimator: "Duct 1, cost code: unknown / not coded" heads Open
  items (01-sheet).

**Software words seen:** "a value entered on the line", "figure of
this thing", "connection 1 (duct)", "drawn lines to snap to", "page
is read", "cut to", "offered:", "box / blocks / shape / starter
shape", "bench", "set down".
