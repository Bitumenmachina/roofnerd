# Contract 407E: an electrical layout an electrician would sign (the sample house) (2026-12-19)

Call 407 point 1 and `record/research/survey-trades-mep-1219.md` part C (C4 is
the layout; C2 the minimums it is held to; C3 what the model can hold). Behind
`buildos sixteen <file> --assembled` only. Issued after 407A is accepted.

## What the house gets

The layout of C4, whole, within what the model holds today:

1. **Service**: meter, service conduit with its elbows, service conductors as a
   cable type named for them, panelboard 200 A 40 spaces, two ground rods and
   their conductor, the heat pump's disconnect.
2. **Twenty-two circuits, each a system** (Power or Lighting as C4 says), named
   with its number, what it feeds, breaker and wire, and its protection where it
   has one, in the form `10: Kitchen counter 1, 20 A 1P, 12/2, AFCI/GFCI`. The
   panel carries one named connection a circuit.
3. **Every device of C4's table by room**, each a fixture on its circuit, named
   for what it is (a GFCI receptacle is not a duplex receptacle). The totals are
   C4's: 50 receptacle outlets, 23 switches, 30 light outlets, 6 smoke alarms,
   1 panel, 1 meter, 1 disconnect. A room's Assumed `receptacles` figure is
   compared with what is placed in it, room by room, in the demonstration.
4. **Cable**: a type for each wire of the schedule (14/2, 14/3, 12/2, 10/2,
   10/3, 6/2, 6/3 NM-B), each made of a material of that name with its own
   made-up price a foot. One home run a circuit from the panel, then device to
   device. Lengths are the model's; none is typed.
5. **Items**: the starter's item list (`library/items.csv`) gets a row for each
   device the layout uses and the list lacks (GFCI receptacle, 20 A receptacle,
   weather-resistant receptacle, range and dryer receptacles, three-way switch,
   bath fan with light, pendant, under-cabinet light, wall lantern, closet
   light, 60 A disconnect, ground rod): sizes Assumed, sourced "starter item,
   typical size", as the rows beside them are.
6. **The service conduit's elbow is filed under Division 16**: a fitting's
   division is its system's (the fault at `sample.rs:773`, mended in the
   assembled house only; `sixteen` without the flag keeps its line until the
   switch).

Every size and price is made up and Assumed ("made-up price book"; sizes
"sized by rule of thumb; no load calculation has been done"). The old sample's
receptacles, lights and cables are taken out of the assembled house and this
layout stands in their place. The layout is rows of a table in one new file,
`crates/world/src/sample/electrical.rs`, read top to bottom as a panel schedule
and a device list; `house_assembled()` calls it.

What the model cannot hold stays out and is said in the notes, not worked
around: breaker amps and poles as figures, load, voltage drop, the code's
checks. No rule of the model changes.

## Order

`demos/sampleelec.md` first, by hand: the panel schedule; devices by room and
by circuit with the totals above; each room's `receptacles` figure beside its
count; the dollars of the devices (count by made-up price); two circuits' cable
lengths worked from their points (a 20 A kitchen circuit and a bedroom
circuit), to the hundredth of a foot; the change to the recap. Then
`demos/sampleelec.sh` (drives `buildos sixteen --assembled`, then `estimate`,
the takeoff by system, `vif`, `clashes`, the yard's sheet and the
subcontractor's sheet for Division 16) and `crates/world/tests/call407e.rs`,
red. Then the house.

## The worker may touch

`crates/world/src/sample/electrical.rs` (new), `crates/world/src/sample.rs`
(the `mod` line only), `crates/world/src/sample/assembled.rs`,
`library/items.csv`, the new test and demonstration, `demos/README.md` (one
row), `demos/samplejob.md` and `.sh`, `call399.rs`, `call402.rs`, `call407a.rs`
and `samplerooms.sh` in the figures this moves, and each test or demonstration
held to the item list's rows, only in the figure the new rows move; each listed
(file, line, before, after, why). Nothing of `crates/app`.

## Must not change

`buildos sixteen` without the flag, `house`, `sample`. No test deleted, skipped
or renamed; no gate or check made easier.

## Runs, and the hand-back

As 407A. Besides: the clash list and the holes to cut, before and after, by
kind (a cable through a stud wall is a hole, not a clash: if the list fills
with them, say how many and stop there; the lead decides). Hand back the list
of what moved, the Division 16 part of the estimate, the takeoff by system for
two circuits, what an electrician would still not find. Not committed.
