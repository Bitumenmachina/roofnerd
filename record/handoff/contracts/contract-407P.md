# Contract 407P: a plumbing layout a plumber would sign (the sample house) (2026-12-19)

Call 407 point 1 and `record/research/survey-trades-mep-1219.md` part D (D4 is
the layout; D2 the minimums it is held to; D3 what the model can hold). Behind
`buildos sixteen <file> --assembled` only. Issued after 407E is accepted.

## What the house gets

The layout of D4, whole, within what the model holds today:

1. **The fixture schedule of D4**, each a fixture where D4 puts it, named for
   what it is and tagged (P-1 to P-8, WH-1): two water closets, two lavatories,
   two bathtubs with their valves, the kitchen sink with its disposer, the
   dishwasher, the ice maker box, the washer box with its standpipe, two
   frost-free hose bibbs, the water heater with its relief valve, pan and
   expansion tank. Every fixture that drains is on Sanitary (the system its
   drainage is counted on); its cold and hot connections stay.
2. **Pipe by system, size and material**: a type for each row of D4's pipe
   table (1 in PE service; 3/4 and 1/2 in PEX-A cold and hot, 1/4 in to the
   ice maker; PVC Schedule 40 DWV at 4, 3, 2 and 1 1/2 in; the stack vent at
   3 in and the individual vents at 1 1/2 in; 3/4 in CPVC for the relief and
   pan drains), each made of a material of that name with its own made-up
   price a foot (D4's last paragraph has believable ones). Lengths are the
   model's; none is typed. A drain is drawn falling 1/4 in a foot.
3. **The hot run to the kitchen sink keeps its Unknown size**: it is a field
   question on purpose and stays on the verify-in-field list.
4. **The kitchen sink gets its vent** (1 1/2 in, tied in above the flood rim);
   D4 says why. Until the model can check a trap's distance to its vent,
   nothing in the program says the old layout was wrong, and the notes say so.
5. **Fittings and valves of D4's table**, each of the kind the model has, named
   for what it is (closet bend and flange, sanitary tee, combination wye, long
   sweep, P-trap, cleanout with plug, vent flashing, PEX tee, ball valve,
   fixture stop): a tee where a branch leaves a main. The pressure-reducing
   valve is placed with its price Unknown and a note that it is wanted only
   over 80 psi at the street: a field question.
6. **Each fixture priced as two lines, rough-in and trim** (a plumber bids them
   so; survey D1), and the water heater as the tank (material) and set and
   connected (labor or subcontract, as the rows beside it are). The starter's
   "Plumbing fixture" and "Pipe run" assemblies are used where they fit; where
   a row is wanted that the library lacks, it is a row of the sample's own
   table and is listed in the hand-back for the lead to place in the library
   (no library row is changed by this contract).
7. **Items**: `library/items.csv` gets a row for each fixture the layout uses
   and the list lacks (washer box, ice maker box, frost-free hose bibb,
   expansion tank, water heater pan): sizes Assumed, sourced "starter item,
   typical size", as the rows beside them are.

Every size and price is made up and Assumed ("made-up price book"; sizes
"sized by rule of thumb; no fixture-unit count has been made by the program").
The old sample's pipes and plumbing fixtures are taken out of the assembled
house and this layout stands in their place. The layout is rows of a table in
one new file, `crates/world/src/sample/plumbing.rs`, read top to bottom as a
fixture schedule and a pipe list; `house_assembled()` calls it.

What the model cannot hold stays out and is said in the notes, not worked
around: drainage and supply fixture units as figures, a slope as a figure, the
trap-to-vent check, gas, a fixture counted under each system it connects to
(survey D5). No rule of the model changes.

## Order

`demos/sampleplumb.md` first, by hand: the fixture schedule; the fixture units
of D4 worked beside it as a hand check only (12 drainage, 16.4 supply; the
program does not hold them); pipe by system and size with two runs' lengths
worked from their points to the hundredth of a foot (the soil stack and one
cold branch); the fall of the building drain over its length; the dollars of
the fixtures (rough-in and trim) and of two pipe sizes; the change to the
recap. Then `demos/sampleplumb.sh` (drives `buildos sixteen --assembled`, then
`estimate`, the takeoff by system, `vif`, `clashes`, the yard's sheet and the
subcontractor's sheet for Division 15) and `crates/world/tests/call407p.rs`,
red. Then the house.

## The worker may touch

`crates/world/src/sample/plumbing.rs` (new), `crates/world/src/sample.rs`
(the `mod` line only), `crates/world/src/sample/assembled.rs`,
`library/items.csv`, the new test and demonstration, `demos/README.md` (one
row), `demos/samplejob.md` and `.sh`, and each test or demonstration held to
the assembled sample's figures or the item list's rows, only in the figure
this moves; each listed (file, line, before, after, why). Nothing of
`crates/app`.

## Must not change

`buildos sixteen` without the flag, `house`, `sample`. No test deleted, skipped
or renamed; no gate or check made easier.

## Runs, and the hand-back

As 407A. Besides: the clash list and the holes to cut, before and after, by
kind (a pipe through a stud wall or a joist is a hole, not a clash: if the
list fills with them, say how many and stop there; the lead decides). Hand
back the list of what moved, the Division 15 plumbing part of the estimate,
the takeoff by system, the rows wanted in the library, what a plumber would
still not find. Not committed.
