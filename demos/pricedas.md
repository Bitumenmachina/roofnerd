# pricedas: a thing is priced as its type or its kind is (call 357 M2, call 363)

Written before it is built. A made-up cottage. The whole-set trial found that nothing
is priced until an assembly is put on each thing by hand: twenty-six commands for this
cottage. Here it is nine, and what is drawn afterwards arrives priced.

    demos/pricedas.sh

## The cottage

`new`, `import assemblies <job> starter` (the starter's assemblies; no prices), a level
"Main" 9 ft high, and, everything Assumed, "made-up":

- wall types "Outside, 6 in" and "Partition, 4 in"; four outside walls round
  0,0 30,0 30,20 0,20, 9 ft high; one partition 18,0 to 18,20;
- a door type "Door, 3 ft" (3 ft by 6 ft 8 in): one in the south wall at 5 ft, one in
  the partition at 8 ft;
- a window type "Window, 3 ft" (3 ft by 4 ft, sill 3 ft): two in the south wall at 12
  and 20 ft, one in the north wall at 10 ft;
- a floor type "Floor, 12 in", a floor by the walls; rooms "Living" at 8,10 and "Bath"
  at 24,10; a hip roof "Main roof" over the footprint, 6:12, eave at 9 ft.

By hand (call 464: siding on the outside face, to the outside corners): the walls' lines
are 30, 20, 30 and 20 ft, their outside faces 30.5, 20.5, 30.5 and 20.5 ft, by 9 ft:
274.5, 184.5, 274.5, 184.5 SF. The south wall loses a door (3 x 6.667 = 20 SF) and two
windows (2 x 12 = 24 SF): 230.5 SF. The north wall loses one window: 262.5 SF. Siding in
all: 230.5 + 184.5 + 262.5 + 184.5 = 862 SF.

## The lines

- **p0, red on the program as it was.** `set <job> "Outside, 6 in" priced_as "Exterior
  wall, 2x6, lap siding"` is refused (it is not an item) and `apply <job> eaves
  "Gutter"` is refused (no such thing). The estimate of the cottage says: "nothing is
  priced on 26 things that could be (5 walls, 2 doors, 3 windows, 2 rooms, 4 roof
  planes, 4 eaves, 4 hips, 1 ridge, 1 floor)".
- **p1, by type.** Five commands:
  `set "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding"` says 4 walls take it;
  `set "Partition, 4 in" priced_as "Interior partition, 2x4"`, 1 wall;
  `set "Door, 3 ft" priced_as "Interior door"`, 2 doors;
  `set "Window, 3 ft" priced_as "Window"`, 3 windows;
  `set "Floor, 12 in" priced_as "Framed floor"`, 1 floor.
  The four walls' "Lap siding" lines read 230.5, 184.5, 262.5 and 184.5 SF. `show` of the south
  wall says its assembly and that it has it from its type, by name.
- **p2, by kind, held** (a room has no type). `set <job> rooms priced_as "Room,
  hardwood floor"`: 2 rooms take it.
- **p3, by kind, once.** `apply <job> "roof planes" "Asphalt shingle roof"`: 4 took it.
  `apply eaves "Gutter"`: 4. `apply hips "Hip cap"`: 4. `apply ridges "Ridge, steel beam
  and cap"`: 1. Nine commands in all, and the estimate no longer says anything is
  unpriced.
- **p4, one arithmetic.** A twin of the drawn cottage priced the old way, `apply` on
  each of the 26 things with the same assemblies: the two estimates are the same line
  for line, every quantity and every figure, once each line's "where from" is set
  aside. So are `vif` and the estimate's CSV.
- **p5, drawn after.** A wall of "Outside, 6 in" from 30,0 to 40,0, 9 ft high, arrives
  with its lap siding, 87.75 SF (its outside face is its north side, the left of the way it
  was drawn, and runs from the east wall's face: 9.75 ft by 9), and the command says what it is priced as and that it is
  by its type. A window of "Window, 3 ft" put in the east wall at 8 ft arrives priced,
  and the east wall's siding reads 168 SF (its face now runs from the new wall's face, 20 ft:
  180 - 12). A second hip roof "Porch" over
  40,0 60,0 60,10 40,10: its planes, eaves, hips and ridge arrive unpriced (`apply` to a
  kind was once, and is not held) and the estimate says so: 13 things (4 roof planes, 4
  eaves, 4 hips, 1 ridge).
- **p6, a thing given its own.** `apply <job> <the Bath> "Bath, tile floor" --change`.
  Then `set <job> rooms priced_as "Kitchen"`: Living follows to "Kitchen"; the Bath is
  left and named, with the reason, as an item's set-down thing is (call 196). `set
  <job> rooms priced_as "Room, hardwood floor"` puts Living back.
- **p7, once is once.** `apply <job> eaves "Gutter"` again: the porch's four take it,
  the house's four are said to have it already. `apply <job> walls "Take down a
  partition"`: none takes it; the six walls are said to have an assembly, and none is
  changed.
- **p8, refusals, in a builder's words.** `set <job> walls priced_as "..."`: walls are
  priced by their type, and the wall types are named. `set "Outside, 6 in" priced_as
  "Window"`: that assembly goes on a window, not a wall. `set "Outside, 6 in" priced_as
  "No such"`: no such assembly in the job. After each, the job file is byte for byte
  what it was.
- **p9, said as nothing.** `set "Window, 3 ft" priced_as unknown`: the four windows
  are unpriced again (nothing had been entered on their lines), the estimate counts 4
  windows unpriced, and the walls' siding is as it was.
- **p10, the saved job.** A job where nothing is priced by type or kind is written
  byte for byte as before: the sample whole house is `3c22b2aa849db36e (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before call 505, 945f47204b9a39b0 before call 464)`, and the drawn
  cottage before p1 is the same file from the old program and the new. The cottage
  after p9, read and written again, is the same file.

## Contract 452B2 (call 452): what moved here

The starter's siding is bought with 10 % waste, Assumed. The four walls on their outside faces (call 464): 230.50, 184.50, 262.50,
184.50 SF x 1.10 = 253.55, 202.95, 288.75, 202.95 SF; the new wall 87.75 x 1.10 = 96.525, 96.53; p9b 228.25, 168.00, 262.50, 184.50,
87.75 x 1.10 = 251.075 (the program holds 251.07), 184.80, 288.75, 202.95, 96.53. Points moved: p1f, p5a, p5b, p9b; p10b, the drawn
cottage's mark, c1b27f844ffcc2a0 > 69b4c6135a71cc16 (7a2916c7cfd5581a since call 558 named the board Drywall, 79c250736903b6f9 since contract 488F2: the starter's sizes, and the floor to the outside faces): the two files were read side by side and differ in the starter's wastes, the
shingles' bundle and the partitions' two names, and in nothing drawn.
