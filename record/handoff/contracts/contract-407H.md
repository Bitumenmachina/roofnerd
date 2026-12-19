# Contract 407H: a heating and cooling layout an HVAC contractor would sign (the sample house) (2026-12-19)

Call 407 point 1 and `record/research/survey-trades-mep-1219.md` part E (E4 is
the layout; E2 the minimums it is held to; E3 what the model can hold). Behind
`buildos sixteen <file> --assembled` only. Issued after 407P is accepted, and
after 407A (it stands on 407A's rooms: the bedrooms and the second-floor hall).

## What the house gets

The layout of E4, whole, within what the model holds today:

1. **The equipment schedule of E4**, each where E4 puts it and tagged: the heat
   pump on its pad (HP-1), the air handler with its strip heat and filter
   (AH-1), the thermostat (T-1), two bath exhaust fans (EF-1, EF-2; the second
   named as the whole-house ventilation fan, 60 cfm continuous), the range
   hood (RH-1), the dryer vent (DV-1). What a thing is rated at is in its
   name, Assumed, until the model holds it as a figure.
2. **Supply to every room of E4's table**: its registers, each on a branch of
   the size the table gives, off a trunk of the size the duct table gives
   (16 x 8 and 14 x 8 stepping to 10 x 8 on the first floor; 14 x 8 riser and
   attic trunk). Twelve supply registers, each with its boot.
3. **Return**: the first-floor filter grille at the air handler's room, named
   so; **the second-floor grille is moved out of the hall closet to the
   hall** (a return is not taken from a closet; E4 says where the rule is);
   a jump duct with its pair of grilles from each of the four bedrooms.
4. **Exhaust**: each bath fan's 4 in duct to its cap, the hood's 6 in duct to
   the north wall, the dryer's 4 in rigid vent with its cap.
5. **The line set** (3/8 in liquid, 3/4 in suction, on the path it has today)
   and **the condensate drain** (3/4 in PVC to the washer's standpipe; it has
   no system in the model and is drawn with none, said in the notes).
6. **Duct by system, size and material**: a type for each row of E4's duct
   table, each made of a material of that name (galvanized trunk by size,
   flex by size and wrap, rigid aluminum, ACR copper) with its own made-up
   price a foot. Lengths are the model's; none is typed. A tee where a branch
   leaves a trunk; a plenum on each side of the air handler; the secondary
   pan under it.
7. **Priced as an HVAC contractor bids it** (survey E1; E4's last paragraph
   has believable figures): equipment set (heat pump set and charged, air
   handler set), duct by the foot by size, a boot with its register by the
   each, grilles, fans installed, the hood's duct and cap, the line set by
   the foot. The starter's "Duct run" and "Mechanical equipment" assemblies
   are used where they fit; a row the library lacks is a row of the sample's
   own table and is listed in the hand-back (no library row is changed here).
8. **Items**: `library/items.csv` gets a row for each thing the layout uses
   and the list lacks (thermostat, supply register by size, return filter
   grille, jump duct grille, roof cap, wall cap, range hood, secondary drain
   pan): sizes Assumed, sourced "starter item, typical size".

Every size, load, airflow and price is made up and Assumed ("made-up price
book"; "sized by rule of thumb; no load calculation has been done"). The old
sample's ducts, grilles and equipment are taken out of the assembled house and
this layout stands in their place. The layout is rows of a table in one new
file, `crates/world/src/sample/hvac.rs`, read top to bottom as an equipment
schedule, a register schedule by room and a duct list; `house_assembled()`
calls it.

What the model cannot hold stays out and is said in the notes, not worked
around: a room's load and a register's airflow as figures, an equipment's
rating as a figure, friction and velocity, the return-air check, condensate
and outside air as systems (survey E5). No rule of the model changes.

## Order

`demos/samplehvac.md` first, by hand: the equipment schedule; the register
schedule by room with the airflow summed as a hand check only (975 of 1,000
cfm; the program does not hold it); the whole-house ventilation worked as E4
has it (60 cfm); duct by system and size with two runs' lengths worked from
their points to the hundredth of a foot (the west trunk and one branch); the
dollars of the equipment, of the registers and of two duct sizes; the change
to the recap. Then `demos/samplehvac.sh` (drives `buildos sixteen
--assembled`, then `estimate`, the takeoff by system, `vif`, `clashes`, the
yard's sheet and the subcontractor's sheet for Division 15) and
`crates/world/tests/call407h.rs`, red. Then the house.

## The worker may touch

`crates/world/src/sample/hvac.rs` (new), `crates/world/src/sample.rs` (the
`mod` line only), `crates/world/src/sample/assembled.rs`, `library/items.csv`,
the new test and demonstration, `demos/README.md` (one row),
`demos/samplejob.md` and `.sh`, and each test or demonstration held to the
assembled sample's figures or the item list's rows, only in the figure this
moves; each listed (file, line, before, after, why). Nothing of `crates/app`.

## Must not change

`buildos sixteen` without the flag, `house`, `sample`. No test deleted, skipped
or renamed; no gate or check made easier.

## Runs, and the hand-back

As 407A. Besides: the clash list before and after, by kind: a trunk in a
soffit against a joist, a beam or a pipe is the finding this program exists
for, and each one the new layout makes is listed with where it is and whether
it is one the layout means to show or one to draw out. Hand back the list of
what moved, the Division 15 heating and cooling part of the estimate, the
takeoff by system, the rows wanted in the library, what an HVAC contractor
would still not find. Not committed.
