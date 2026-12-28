# A door read from a BIM file is where its body is, and what goes out names no folder (call 538, contract 538D)

A design program may place a door by its corner or by its center, and may draw its shape from the
corner or about the middle. What the file gives is the two together. buildingSMART's IFC4 pages:
`IfcRectangleProfileDef` is drawn "in the 2D position coordinate system", "the location of the
position coordinate system in the center of the bounding box"; `IfcExtrudedAreaSolid` pushes that
profile from its own `Position`; `IfcLocalPlacement` puts the whole where it stands, inside every
placement it is placed in. So a door's center is its placement, then its solid's position, then its
profile's: never its placement and half its width.

## 1. The door, by hand

The made-up whole house (`buildos sixteen`), the first floor's **west door**, in the hall
partition: 2 ft 8 in wide, its corner placed 8 ft along, its profile's middle 1 ft 4 in from that.
Its body runs from 8.0000 to 10.6667 ft; its center is 8 + 1.3333 = **9.3333 ft**.
`demos/ifcplace.py` changes the door and its hole as a design program would leave them:

| | placement | profile's middle | profile wide | body | center | said |
|---|---|---|---|---|---|---|
| as it went out | 8.0000 | 1.3333 | 2.6667 | 8.0000 to 10.6667 | 9.3333 | |
| (a) placed by its center | 9.3333 | 0 | 2.6667 | 8.0000 to 10.6667 | **9.3333** | nothing moved |
| (b) the profile 3 ft east | 8.0000 | 4.3333 | 2.6667 | 11.0000 to 13.6667 | **12.3333** | moved 3 ft east |
| (c) the profile 3 ft wide | 8.0000 | 1.3333 | 3.0000 | 7.8333 to 10.8333 | **9.3333** | 3 ft wide where the job has 2 ft 8 in; no move |

Before: (a) read 10.6667 and "moved 1 ft 4 in east"; (b) read 9.3333 and "already in the job";
(c) read 2 ft 8 in and "already in the job".

A width comes from the body where the body and its hole agree and the width said of it does not
(two against one). Where the body alone differs, the two are said and nothing is offered to be
taken: the designer says which is meant.

## 2. A traced job

A plan kept in `srv/client/Maple Lane` and a job kept somewhere else: a wall is traced over the plan.
Its source is the drawing's name, its file's name and its page: `traced from A-1
(made-up-plan.pdf, page 1)`. Neither `srv/client` nor `Maple Lane` is in the BIM file, any page, the
workbook, the CSV, the field's sheet, the list to verify, what `show` prints or a party's copy. A
job saved before this has the folder in each source: it opens as it was, byte for byte, and goes
out the same as one traced now. The job itself keeps where its drawing lies, or it could not be
opened again.

The BIM file, `show` and the copy give a value's source, so they hold the drawing's file name. The
pages, the workbook and the field's sheet print no source of a wall's line, so they hold neither.

## 3. Rooms and marks

* Ten rooms, each with a `Name` (its number, 101 and on) and a `LongName` (its name).
* The first floor is 10 ft to the next, the floor over it 12 in and the partitions 9 ft: the
  ceiling is at 9 ft. The living room is 39.5 x 15.5625 = 614.71875 SF, and its body
  614.71875 x 9 = **5,532.47 CF** (it was 6,147.19, through the floor over it). The second floor's
  partitions, and so its ceilings, are 8 ft.
* D1 to D9 and W1 to W17 are the doors' and the windows' `Tag`, as the architect's page marks them.

## 4. Which quantities are which

The program's own set says: the base quantities are the body's, and these are the estimate's, an
outside wall's read at its outside face round the corner. The east wall's body is 28 ft long
between the two it butts, and its outside face 28 ft 6 in. The export says it once.
