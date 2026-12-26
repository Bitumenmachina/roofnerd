# A new job starts with the assemblies in, and what is drawn is priced as drawn (call 400): written before it is built

Contract 400A. The first job from a plan used to end as a white box with "Estimate 0": a
new job held no assemblies and each card, left alone, read "Not priced". Now a job the
window opens with no file yet starts with the starter's assemblies in it, every room priced
as "Room, hardwood floor" and every roof as "Asphalt shingle roof, whole roof", and each
card on its first pick. One function of the model holds the start (`starter::start`);
`crates/world/tests/call400.rs` holds it in the model.

The script is `demos/startw.sh`: the real program, a real pointer and keyboard, on a
virtual display, from a job file that is not there yet. Every name and every figure is
made up.

## The session

One job, `first.json`, in a folder of its own; nothing at the command line before the
window opens. In the window: saved at once (s1); a level "Ground, 0 ft, 9 ft"; each card
read (s2); a run of four walls round 24 ft by 30 ft, the Wall card's thickness typed into
its empty field ("6 in"), its height (9 ft, the level's) and its pick accepted, the first
wall's length typed 24 ft and the second's 30 ft, the run closed on its first corner
(s3); a door and a window in the first wall (s4); the floor and a room in it (s5); the
estimate read (s6); the house in 3D (s7); a partition 12 ft long on the partition's pick
(s8); saved, shut, opened again (s9); the made-up price list brought in from the job's
own folder through Import, Price list and the file clicked in the list (s10).

## By hand

The starter is `library/sixteen-divisions.csv`: **47 assemblies, 298 rows** (45 when the
contract was written; contract 410D added "Ceiling under a roof" and "Roof edges and
flashing").

### s1: before anything is drawn

The job saved at once holds 47 assemblies and says rooms are priced as "Room, hardwood
floor" and roofs as "Asphalt shingle roof, whole roof".

### s2: the cards, without a click on "Priced as"

| Card | Reads |
|---|---|
| Wall | Exterior wall, 2x6, lap siding |
| Door | Entry door |
| Window | Window |
| Floor | Slab on grade, 4 in |

### s3: walls 1 and 2, before any opening (the job saved after the run)

A wall's figures are on its centre line: face area = length x height; no gable. The frame
(`framing::frame`, 1 1/2 in studs at 16 in): a stud at the first end, one on each centre
while centre + 3/4 in < length - 1 1/2 in, one at the last end.

Wall 1, 24 ft x 9 ft: face 216 SF, net 216 SF.
- Studs: 288 in - 1 1/2 = 286 1/2; centres 16 to 272 in (17); 1 + 17 + 1 = **19**; with 10 %
  waste 20.90, and a count is bought whole: **21.00 EA**.
- Plates: 3 x 24 = 72 LF; with 10 % 79.2 LF; by the 16 ft piece, whole: 79.2 / 16 = 4.95,
  **5 pieces**.
- Sheathing: 216 SF / 32 SF a sheet = **6.75 sheets**.
- Lap siding: **216.00 SF**.
- Weather barrier: 216 / 900 = **0.24 roll**.

Wall 2, 30 ft x 9 ft: face 270 SF.
- Studs: 360 - 1.5 = 358.5; centres 16 to 352 in (22); **24**; with 10 % 26.40, whole: **27.00 EA**.
- Plates: 90 LF; 99 LF; 99 / 16 = 6.1875, **7 pieces**.
- Sheathing: 270 / 32 = **8.4375 sheets** (8.44).
- Lap siding: **270.00 SF**.
- Weather barrier: 270 / 900 = **0.30 roll**.

Each wall is priced as "Exterior wall, 2x6, lap siding" by its type "Exterior wall, 2x6,
lap siding, 6 in", 20 lines a wall.

### s4: a door 3 ft x 6' 8" and a window 4 ft x 3 ft in wall 1

The door ("Entry door", 5 lines): Entry door, prehung 1 EA; Door hardware 1 EA; Casing and
trim at the door 1 EA; Exterior casing: width + 2 x height = 3 + 13.33 = **16.33 LF**; Hang
the door: no rate entered, no hours.

The window ("Window", 6 lines): Window unit 1 EA; Flashing and sealant 1 EA; Casing and
trim 1 EA; Exterior casing: 2 x (4 + 3) = **14.00 LF**; Window treatment 1 EA; Set the
window: no hours.

Wall 1's net area: 216 - 20 (door) - 12 (window) = **184 SF**; its lap siding 184 SF.

### s5: the floor and a room

The slab goes to the walls' outside faces (contract 452C; it was 24 x 30 = 720 SF, to their
center lines): 24.5 x 30.5 = **747.25 SF**, priced as "Slab on grade, 4 in": Excavation and
grading 747.25 SF; Gravel base 747.25 / 81 = **9.23 CY**; Vapor barrier 747.25 / 2,940 =
**0.25 roll**; Welded wire 747.25 SF; Concrete 747.25 x 1.05 / 81 = **9.69 CY**; Place and
finish 747.25 SF.

The room "Great room", priced as "Room, hardwood floor" by the rule for rooms, 13 lines.
Its floor is inside the walls' faces: 23.5 x 29.5 = **693.25 SF** (the program's figure is
read and set beside this); hardwood with 5 %: **727.91 SF**.

### s6: what the estimate says

Quantities, and no dollars: no line has a unit cost, and no labor line has a rate, so no
line has hours either. Each line says its price is owed in the words the sheet uses today
(found in the program, not coined: they are written here when the script reads them). The
price in the window says what it leaves out: "N lines not priced".

### s1b: a new job has no open items of the starter's (call 446)

With nothing drawn, no row of the sheet names a material of the starter (the page looks for
"Gravel base", the first the judge saw of sixty-five), there is no table of open items, and
the sheet says "0 values known" where it said 8 known, 22 assumed and 65 unknown. Once a wall buys a material with no price, s6 holds that its lines are not priced.

### s7: the walls are lap siding in 3D

What the window dresses a wall in is the model's (`finish::dress`; the scene draws from it):
each of walls 1 to 4 is lap siding on its outside face (south, east, north, west), and
`buildos finishes` says so from the same function. The picture 06, the house in 3D as the
view frames it, is read as a homeowner would (call 442, point 4).

Two pictures (call 444). 06 is the house from where the drawing left the view: far and
high, where a course is about three dots tall and the siding reads as its colour only.
07 is the same house after Whole job, where a person looks at it: the courses read on
both outside faces. 07 is the picture read for this point.

### s8: the partition

The Wall card picked "Interior partition, 2x4", the thickness typed 4 in: wall 5, 12 ft x 9
ft, priced as "Interior partition, 2x4" (13 lines): studs 144 - 1.5 = 142.5, centres 16 to
128 (8), **10**, with 10 % **11.00 EA**; plates 36 LF, 39.6 LF, 2.475, **3 pieces**; gypsum
board both sides 2 x 108 x 1.10 / 32 = **7.425 sheets**. Walls 1 and 2 keep their lines,
line for line.

### s9: saved, opened again

The file holds 47 assemblies, not 94; opened again nothing is brought in. The cards are then
read as a job opened from a file reads them (call 378: what the type of the sizes offered is
priced as): Wall "Interior partition, 2x4" (the last wall drawn, 4 in), Door "Entry door",
Window "Window", Floor "Slab on grade, 4 in" (the floor drawn last offers its 4 in: call 442,
point 5).

### s10: the made-up price list

`buildos sixteen <file> --assembled` makes the made-up house priced with a made-up list;
`buildos export prices <file> prices.csv` writes that list as rows (the verb that was
already there); the file is put in the job's folder and brought in from the window's own
list. The lines made of a material then carry dollars. Three are worked here from the
list's prices (the estimator's own column of the list; the script prints the rows):

- wall 2, Plates, 2x6: 7 pieces x $13.60 = **$95.20**;
- wall 2, Lap siding: 270 SF x $4.35 = **$1,174.50**;
- floor 1, Concrete, 4 in slab: 784.6125 / 81 = 9.6866 CY x $165.00 = **$1,598.29** (the
  line holds its quantity to four places and is priced from that; $1,539.99 before 452C).

What stays owed is said, not guessed: the labor lines have no rate and no price, the two
subcontract lines no price, and a new job has no overhead or profit entered, so the PRICE
line reads "no figure" with its reason. The job cost the window gives is the material's
sum, and says the lines it leaves out.

## Contract 452B2 (call 452): what moved here (worked by hand; the window not run)

What is on the outside is measured on the outside face (call 464), 24.5 and 30.5 LF where s3's are 24 and 30: wall 1 220.50 SF, wall 2
274.50. Wall 1: sheathing 6.8906 x 1.05 = 7.2352 sheets, siding 242.55 SF, wrap 0.2695 roll (6.75, 216.00, 0.24); wall 2: 9.0070 sheets,
301.95 SF, 0.3355 roll (8.44, 270.00, 0.30). With its door and window wall 1's siding is 188.50 x 1.10 = 207.35 SF (184.00).
Wall 2's siding at $4.35: 301.95 x 4.35 = **$1,313.48** ($1,174.50). Points moved: s3b, s4, s10b.
