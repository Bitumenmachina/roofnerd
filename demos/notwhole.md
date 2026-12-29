# A file is not opened as though it were whole (call 543, contract 543I)

A builder is sent a file that was cut on the way, or changed in a spreadsheet, or saved by a
newer program, or sets a sheet's scale from a dimension read wrong. The program reads what it
can and says what is wrong first. Everything is made up. `demos/notwhole.sh` drives the program.

## Figures, by hand

**The sample's BIM file with the south wall's line taken out.** Counted in the file itself: the
wall's number is on 3 lines that cut a door's and two windows' holes in it, 1 line that puts it
on its level, and 3 lines that hang notes and quantities on it: 3 + 1 + 3 = **7 lines**. One of
the three is the standard's quantities of a wall, so the lines say it was **a wall**. The house
has 20 walls: **19** come in.

**The front door's line taken out instead.** 1 line fills the hole with it, 1 puts it on its
level, 2 hang notes and quantities on it: **4 lines**, and they say **a door**. The house has 9
doors: **8** come in. The file whole: nothing is said, 20 walls and 9 doors.

**The job file.** This program writes version 1.0.0. The same job marked 9.0.0 is refused, and
the file is the same byte for byte. With its list of what it holds (`schemas`) gone it opens at
the same price, and that is said. With the south wall's entry gone, the refusal names the wall
and its level and says what to open instead.

**The job's workbook, Prices tab.** Gravel base, 4 in is row 2 at $38/CY. Its price emptied: 1
row not used, left as it was, $38 still. (An empty price was named already, since call 461; that
it stays was not said.) Its "How sure" emptied: named, left as it was. Its name typed
"Gravel base 4in": the same material, its name not changed. Subfloor is 4 rows: named once.

**The sheet's scale.** Two places 540 points apart are 540 / 72 = 7.5 in of paper.

| typed | paper to the foot | what it is | nearest a floor plan is drawn at | the distance for it |
|---|---|---|---|---|
| 30 ft | 7.5 / 30 = 0.25 in | 1/4" = 1'-0" | itself | not asked |
| 3 ft | 7.5 / 3 = 2.5 in | none (3 in is 20 % off, 1:5 is 4 %) | 1/2" = 1'-0" | 7.5 x 2 = 15 ft |
| 30 in | 7.5 / 2.5 = 3 in | 3" = 1'-0", a detail's | 1/2" = 1'-0" | 15 ft |
| 300 ft | 7.5 / 300 = 0.025 in | 1" = 40', a site plan's | 1/16" = 1'-0" | 7.5 x 16 = 120 ft |

A picture has no size on paper, so what it covers is asked about. A sheet is 11 in to 48 in
long, so a floor plan at 1/16 to 1/2 in to the foot covers 11 / (1/2) = 22 ft to
48 / (1/16) = 768 ft. The made-up picture is 1,584 dots across, 1,080 dots to 30 ft: 44 ft, not
asked. At 3 ft it covers 1,584 x 3 / 1,080 = 4.4 ft: asked. Each is taken all the same.
