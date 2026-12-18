# A real plan set, tried at the command line (2026-12-14)

The lead's own trial, on the programs of 61b1024, of the plan set Patrick
gave as a reference for testing (call 343). The set is not in the
repository and nothing of it is written here: no name, no dimension, no
picture. What follows is what the program did, in counts.

## The set

Five sheets, 36 by 24 in: one floor plan at a quarter inch to the foot and
four sheets of elevations. An addition and a renovation: the standing
house is hatched, the new walls are drawn as filled bands, and a legend
tells three walls apart (standing, new, to be removed). **All its
lettering is drawn as outlines**: a sheet holds two words of text.

## What the program did

1. `kind` said "a plan, or a maker's sheet". Right: nothing in the file
   tells which.
2. `page` read a sheet in a third of a second: 16,899 straight lines.
3. `drawing` brought the floor plan into an empty job and said what it
   had not read, each in a line: curved pieces known by their ends, the
   words ("drawn and not read: a dimension is typed by whoever reads
   it"), lines under a point long, lines in white. Nothing was dropped
   without a word.
4. `calibrate`, given two places and the distance between them, worked
   out the sheet's own stated scale exactly.
5. `find-walls` on the whole sheet found 46 walls, 34 of them in doubt.
   The first of them are the title block's boxes. It laid none without
   being asked, and said the sheet had not been lined up with the job.
6. `find-walls --within` the plan found 20 walls, 8 in doubt, and 6
   openings. **The partitions of the new rooms are found. The outside
   walls of the new room, on three sides, are not.**

## What is wrong

- **A wall is found in one box and not in another.** Of the three
  outside walls missed: one is found when the box is drawn round that
  room alone, and is then in doubt because the two it meets are not
  found; a piece of another is found in a box that leaves the first
  wall out, and not in a box that holds both. What the finder makes of
  a wall depends on what else is inside the box. The cause is not
  known.
- It is not the filled bands themselves. Two made-up rooms drawn the
  same way (each wall a filled band with mitred ends, cut into two
  triangles; one with a doorway that cuts a wall into two bands) are
  found whole, four walls and the doorway, by the same programs. The
  missed walls of the real sheet are in pieces 5 to 6 ft long between a
  doorway and a bay, some with a third line in the band.
- **Without a box, a title block reads as walls.** They are in doubt
  and not laid, but a person's first run on a real sheet lists them
  first. The finder already tells "2 drawings on this sheet" in some
  boxes; it did not tell the plan from the title block here.
- **Nothing of standing, new and to be removed is read.** The legend is
  lettering and fills. What a wall is, in a renovation, is typed by
  hand.
- **No verb reads an elevation.** Heights, a roof's pitch and what the
  house is clad in are on four of the five sheets, and a person reads
  them and types them.
- Small, at the command line: `drawing` wants a level's path
  ("level-0002") where its usage says `<level>` and a person types the
  level's name; a drawing far from its job is said by a long run of
  `../`.

## What it says about the release candidate

Item 3 of the deliverable is the window's path: open the sheet, set its
scale from one dimension, trace the walls by hand with the pointer
taking to the sheet's lines, and see the house stand up. That path has
not been walked on this sheet. It is the next trial, by a worker, its
pictures kept out of the repository (call 343). The finder is a help
beside that path and not the path.
