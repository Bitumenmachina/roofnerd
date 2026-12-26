# pricedas2: the mends of the pricing rule's judgment (call 367)

Written before they are built. The made-up cottage of `demos/pricedas.md`, everything
Assumed, "made-up", the starter's assemblies and no prices, and one more wall: "Wing",
of "Outside, 6 in", from 30,0 to 40,0, 9 ft high (it bounds no room).

    demos/pricedas2.sh

By hand (call 464, on the outside faces): with the wing drawn, the south face ends where
the wing carries on (30.25 ft x 9 - 44 = 228.25 SF), the north is 30.5 x 9 - 12 = 262.5, the
west 20.5 x 9 = 184.5; the wing's outside face (its north side) runs 9.75 ft: 87.75 SF.

## The lines

- **m0, red on the program as it was** (a973e0f): m1 to m7 each fail on it, and the
  script says which.
- **m1, a rule prices new work.** The east wall is marked existing to remain and the
  wing to demolish. The estimate counts 26 things unpriced (5 walls: what is existing
  to remain is not bought and not counted). `set "Outside, 6 in" priced_as "Exterior
  wall, 2x6, lap siding"`: 3 walls take it; the east wall is named as left, existing
  to remain; the wing is named as left, to demolish. Lap siding in the job: 228.25 + 262.5
  + 184.5 = 675.25 SF on three lines; the east wall and the wing carry no line. The
  estimate counts 23 things unpriced (2 walls, 2 doors, 3 windows, 1 floor, 2 rooms, 4
  roof planes, 4 eaves, 4 hips, 1 ridge). A twin where those three walls took the
  assembly by hand estimates the same, line for line.
- **m2, and leaves marked work as it is.** The west wall, now carrying the rule's
  lines, is marked existing to remain with `--keep`. `set "Outside, 6 in" priced_as
  "Exterior wall, 2x6, stucco"`: 2 walls follow; the west wall is named as left and
  keeps its lap siding, 184.5 SF. `priced_as unknown`: what the rule brought comes off 2
  walls; the west wall keeps its lines still.
- **m3, said again, it takes up what missed it.** On the job of m1 the wing's mark is
  set back to new. `set "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding"`
  again: 1 wall takes it (the wing, 87.75 SF; 763 SF in the job), and the east wall is
  named as left. Said a third time: already priced as it, nothing changes, the east
  wall named as left; the job is the same bytes.
- **m4, an assembly a rule names is not taken from under it.** A wall type "Garage, 6
  in" with nothing drawn of it is priced as "Exterior wall, 2x6, brick veneer".
  `remove` of that assembly is refused and names the type, in the words an item's
  refusal has ("... is what "Garage, 6 in" is priced as: price it as something else
  first"). `set rooms priced_as "Room, hardwood floor"`, both rooms then given another
  assembly by hand with `--change`: `remove` of "Room, hardwood floor" is refused and
  says rooms are priced as it. Each refusal leaves the job byte for byte. With the rule
  said `unknown`, the removal goes through.
- **m5, the rule can be read back.** `show <job> "Outside, 6 in"` says what it is
  priced as, by name. `show <job>` says, with the job, what rooms are priced as. On a
  job that says no rule, `show` prints what the program of a973e0f prints, byte for
  byte: the plain cottage and the sample house, whole and type by type.
- **m6, one thing is said to be priced one way.** With `roofs` priced as an assembly
  of the starter that goes on a roof and `low-slope areas` as "Low-slope roof", a
  low-slope area drawn over 40,0 60,0 60,10 40,10 is said to be priced once, as every
  low-slope area is; nothing says it is priced as a roof is; `show` of it agrees.
  The roof that holds the area takes nothing from the rule for roofs (call 368): no
  shingle line is in the estimate, and the rule said again names that roof as left,
  a low-slope roof, priced on its area.
- **m7, four answers in plain words.**
  `set <job> planes priced_as "Gutter"`, and the same of a wall's path, `runs` and
  `pads`: the answer says the word is no type of the job and no kind priced by kind,
  and names those kinds; nothing about a status.
  `set <job> "Outside, 6 in" priced_as` with nothing after: one line asking for the
  assembly's name or `unknown`; no usage list.
  `set <job> footings priced_as "Gutter"` on a job with no footing type: "footings are
  priced by their type, and this job has no footing type yet".
  `apply <job> eaves "Gutter"` with no `--source`: each eave's assembly is sourced
  "applied to every eave: Gutter".
  Each refusal leaves the job byte for byte.
- **m8, the count reads as the list.** After m2's change to stucco, the lines named
  one by one and the lines counted in the closing sentence come to every line that
  came off, and the closing sentence says "more" where lines are named above it and
  says they had nothing entered and no cost.
- **m9, nothing else moved.** `demos/pricedas.sh` passes as it stands; the sample
  house and the cottage with no rule save to the same bytes from the program of
  a973e0f and this one.

## Contract 452B2 (call 452): what moved here

Siding on the outside faces with its 10 % waste, Assumed: 228.25, 262.50, 184.50 SF are 251.07, 288.75, 202.95, 742.77 SF in all
(675.25 before); the wing 87.75 is 96.53, 839.30 in the job (763). Points moved: m1c, m2b, m2c, m3a; m5c and m9b, the cottage's
marks: its `show` differs in the starter's rows and in one figure of the tables, the shingles' order, Known by the square and
Assumed by the bundle (12 Known and 234 Assumed are 11 and 235).
