# pricedw: the unpriced line of the estimate prices by type and by kind (call 374, M2Wa)

Written before it is built. A window demonstration: the real program, a real pointer
and keyboard, pictures read by a person.

    tools/window-run.sh pricedw

## The job

The made-up cottage of `demos/pricedas.md` (26 things, the starter's assemblies, no
prices), drawn by the script at the command line and opened in the window. Its siding
by hand: 226, 180, 258 and 180 SF.

## The lines

- **w0, red on the program as it was**: the estimate window has no control named
  "Priced as" beside its unpriced sentence.
- **w1, the sentence and its control.** The Estimate tab says "Nothing is priced on 26
  things that could be (5 walls, 2 doors, 3 windows, 1 floor, 2 rooms, 4 roof planes, 4
  eaves, 4 hips, 1 ridge): they are in no line and no total above." and beside it
  "Priced as". Picture 1.
- **w2, the groups.** Clicked, it lists ten groups: "4 walls, Outside, 6 in", "1 wall,
  Partition, 4 in", "2 doors, Door, 3 ft", "3 windows, Window, 3 ft", "1 floor, Floor,
  12 in", "2 rooms", "4 roof planes", "4 eaves", "4 hips", "1 ridge". 4 + 1 + 2 + 3 +
  1 + 2 + 4 + 4 + 4 + 1 = 26. Picture 2.
- **w3, a type.** "4 walls, Outside, 6 in" clicked lists the assemblies that go on a
  wall: "Exterior wall, 2x6, lap siding" is among them and "Gutter" is not. Picture 3.
  "Exterior wall, 2x6, lap siding" clicked: the window says ""Outside, 6 in" is now
  priced as "Exterior wall, 2x6, lap siding"; 4 walls take it"; the sentence now counts
  22 things and 1 wall; the group is gone from the list. Saved (F2), the job's
  `lines` read lap siding 226, 180, 258 and 180 SF, and its estimate is the same,
  line for line, as the cottage's after `set <job> "Outside, 6 in" priced_as
  "Exterior wall, 2x6, lap siding"` at the command line. Picture 4.
- **w4, undo.** Undo: the sentence counts 26 things again and the saved job is the
  cottage's as it was drawn, byte for byte. Redo (or the pick made again): 22.
- **w5, the rest.** In turn: the partition as "Interior partition, 2x4", the doors as
  "Interior door", the windows as "Window", the floor as "Framed floor", rooms as
  "Room, hardwood floor", roof planes as "Asphalt shingle roof", eaves as "Gutter",
  hips as "Hip cap", the ridge as "Ridge, steel beam and cap". After the last the
  sentence and its control are gone. Saved, the estimate is the same, line for line
  (each line's "where from" set aside), as the cottage priced by `demos/pricedas.sh`
  lines p1 to p3. Picture 5.
- **w6, drawn after, in the window.** With the Wall tool a wall is drawn at 6 in
  (the tool finds "Outside, 6 in"): what the window says of it includes "priced as
  "Exterior wall, 2x6, lap siding", by its type "Outside, 6 in""; the estimate still
  has no unpriced sentence. Picture 6.
- **w7, a rule that some missed.** On a second job: the cottage with the type
  "Outside, 6 in" priced at the command line, then a wall of it marked to demolish
  set back to new (so it has no assembly: `demos/pricedas2.md` m3). The list has
  "1 wall, Outside, 6 in" and, opened, offers "Priced as Exterior wall, 2x6, lap
  siding" alone. Clicked: "... is already priced as ...; 1 wall takes it"; 90 SF.
- **w8, nothing else moved.** The window demonstrations `pricew`, `moneyw` and
  `fixes197w` pass as they stand.

## The pictures, and who reads them

Six pictures. The estimator: can he price the whole cottage from this list without
opening a thing, and does he know what each pick did? The builder: does the list read
as his building (walls by their make-up, the roof by its parts)? The framer: are his
walls told apart (outside from partition)? The homeowner: is anything here a word he
would not know? Quiet, with room (`VISUAL.md` section G): the list is one step away
and put away again when nothing is unpriced.

## After the judge (call 376)

Written before the mends were built. No line above moves.

- **What a pick says is pictured.** A picture is taken after the first pick and after
  the taking up of w7, before anything else is said: the sentence w3 and w7 check in
  what the window wrote is read on the screen, in both windows.
- **A group stands with its kind.** In w7's job the wall that missed its rule was drawn
  last; "1 wall, Outside, 6 in" is listed with the walls, above the doors, and not
  after the ridge. The model's test: `a_wall_drawn_last_is_listed_with_the_walls`.
- **A rule is written once.** A group with a rule has it at its right while it is
  shut; opened, the one row under it says it.
- **Assemblies by name.** Under a group the rows read the assembly's name alone
  ("Exterior wall, 2x6, lap siding"), as an item's panel lists them; each control is
  still named "Priced as <assembly>".
- **Last under the price.** The sentence, its control and its list stand after what
  the job cost leaves out ("Not in job cost: ...", "and N more, each marked below"),
  so the list opens at the foot of the Recap and not inside it.

## Contract 452B2 (call 452): what moved here (worked by hand; the window not run)

Siding on the walls' outside faces (call 464: 230.50, 184.50, 262.50 and 184.50 SF where the center lines gave 226, 180, 258 and 180; the
wing 87.75) with its 10 % waste: 253.55, 202.95, 288.75 and 202.95 SF, the wing 96.53. Points moved: w3e, w7b.
