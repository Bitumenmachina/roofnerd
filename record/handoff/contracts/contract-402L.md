# Contract 402L: the starter's rows a yard can quote, and a floor framed once (2026-12-19)

Calls 400 and 402. The starter library (`library/sixteen-divisions.csv`) is put in
front of every new job by call 400 and prices the sample house (call 399). A judge
at a yard's counter and a builder found three faults in its rows; a survey of how
yards sell (`record/research/survey-yard-1219.md`) says what the rows should be.

## What changes (the lead's decisions; nothing else in the library moves)

1. **"Framed floor" loses its "Floor framing" line**: with the joists, the rim
   and the subfloor beside it the floor is framed twice.
2. **"Interior partition, 2x6" is added**: the rows of "Interior partition, 2x4"
   with 2x6 studs, plates and sills, placed after it. For a wet wall.
3. **Rolls and gallons.** Each of these lines is ordered by the unit it is sold
   in, whole ones only, at a coverage read on a maker's own page (opened, not a
   search extract), the coverage Assumed and sourced to that page by its
   maker's name and document:
   - "Paint, two coats", "Paint, both sides": by the gallon; the coverage is
     the maker's per coat, halved for two coats.
   - "Weather barrier": by the roll.
   - "Underlayment" on a roof plane (asphalt and standing seam): by the roll.
   - "Vapor barrier under the slab": by the roll.
   Where no maker's page could be opened, the line is left as it is and said.

Not in this contract: studs by length, windows by size, rebar, concrete, a line
that comes to nothing, allowances on the yard's sheet. They are the model's or
the sheet's, and are other pieces.

## The sample house follows (behind `sixteen --assembled` only)

The wet walls are priced as "Interior partition, 2x6". The sample no longer takes
"Floor framing" off (it is not there). Its made-up prices for the lines of point
3 are per gallon and per roll (made up, Assumed, "made-up price book"; a figure a
person would believe). `demos/samplejob.md` works each change to the recap by
hand first; `samplejob.sh` and `call399.rs` move to those figures.

## The worker may touch

`library/sixteen-divisions.csv`; `crates/world/src/sample/assembled.rs`;
`crates/world/tests/call399.rs`; `demos/samplejob.md`, `demos/samplejob.sh`; a
new `crates/world/tests/call402.rs` and `demos/starterrows.md` (written first)
with `demos/starterrows.sh` and its row in `demos/README.md`; and each test or
demonstration that is held to the rows that change, **only in the figure or
word that the change moves**, each listed in the notes with its file, line,
before and after and which of the three points moved it. Nothing of
`crates/app`. No rule of the model, no saved form, no other row.

## Must not change

`buildos sixteen` without the flag (880d9fd3c364b5f7), `house`, `sample`. Any
expectation that no point above moves. No test deleted, skipped or renamed; no
gate or check made easier. If a test fails for a reason that is not one of the
three points, it is reported, not changed.

## Order

`demos/starterrows.md` first, with figures by hand: a 12 ft by 9 ft partition
of 2x6; a framed floor 20 ft by 16 ft before and after; a wall's paint in
gallons and its weather barrier in rolls; a plane's underlayment in rolls. Then
the script and `call402.rs`, red. Then the library. Then the sample. Then every
test of the two packages and every command-line demonstration that names the
starter, and the list of what moved.

## Hand back

The list of every expectation moved (file, line, before, after, point); the
coverages with their pages; the sample's recap before and after with the hand
deltas; what was run and what it showed; what is not right. No commit, no push.
