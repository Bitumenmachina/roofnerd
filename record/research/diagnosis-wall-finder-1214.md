# Why the wall finder misses a room's outside walls (diagnosis, 2026-12-14)

A worker (Opus, not the builder of the finder) was given the fault of call
344: on a reference sheet, `find-walls` found a room's partitions and
missed three of its outside walls, and what it found changed with the box
it was asked to look in. It was to find the cause and hand back a made-up
sheet that shows it. It changed nothing in the repository. Nothing of the
reference sheet is here: no size, no place, no name. Counts only.

## The cause: one rule

`crates/plans/src/drawn/parts.rs`, `alongside()`: two lines are a wall's
two faces only over a stretch that is at least `OVERLAP_SHARE` (0.6,
`drawn.rs`, "so a window's glass is not a wall") of **the longer of the
two pieces that hold it**.

A face's piece is everything drawn on its one straight line, joined
across gaps of up to `JOINT_MOST` (`faces_of`). So where a wall's face
lies on one line, end to end, with something else, the piece is the wall
and the other thing together, and the wall's own stretch falls under six
tenths of it. The other thing was, on the reference sheet, each of:

- another wall's face on the same line (the room's outside line running
  on as the next wall's);
- a door's leaf drawn on the face's line;
- the room's inside line drawn on across a bay's mouth.

The pair is then never listed (`neighbours()`), and nothing later brings
the wall back. **It is dropped without a word**: not in doubt, not
counted under "not taken as walls".

Why the answer moved with the box: a line that crosses the box's edge is
left out whole (`finding.rs`, `find_in`), so a tighter box cuts the
run-on line off, the piece gets shorter, and the share passes.

Not the cause: the filled bands (their diagonals are faces of their own
and do no harm); the third line drawn inside a band (it is classed a
dimension line before faces are formed).

## The made-up sheet that shows it

`demos/wallruns.py` writes it (every size invented): one room 16 ft by
12 ft outside, walls 6 in thick, at 1/8" = 1'-0", plain stroked lines.

- West: the outside line goes on north, end to end, as the west line of a
  4 in wall 20 ft long.
- South: a bay 6 ft wide and 2 ft deep, 5 ft from the west corner; the
  inside line runs on across the bay's mouth.
- East: a doorway 4 ft wide, 4 ft from the south corner, a sliding door's
  leaf drawn on the outside line across 2 ft of it.
- North: plain.

On the program of 61b1024, whole sheet: 4 walls, 1 in doubt. The west
wall is not found; the south wall is not found (only the bay's front, in
doubt); the east wall is found north of the doorway only; the north wall
and the 4 in wall are found. In a box round the room: 3 walls, and the
west wall is among them. The same fault, and the same change with the
box, as on the reference sheet.

What is there, by hand (centre lines, from the room's outside south-west
corner):

| Wall | Length | Thick | Opening |
|---|---|---|---|
| West | 11' 6" | 6" | none |
| North | 15' 6" | 6" | none |
| East | 11' 6" | 6" | 4' 0" wide, 3' 9" to 7' 9" from its south end |
| South | 15' 6" | 6" | open to the bay, 4' 9" to 10' 9" from the west (or two walls of 4' 9") |
| The 4 in wall | 20' 0" | 4" | none |

The bay's sides (2 ft long) are under the least length of a face.

## What the worker tried, and why it is not taken as it stands

- **The share worked on the shorter piece** (`max` to `min`): too loose.
  On the reference sheet more walls came out and nearly all in doubt, and
  one of the three was still missed.
- **One exception** (`closed_short`, about 35 lines in `parts.rs`): a
  stretch under the share is still a pair where it covers nine tenths of
  the shorter piece and each end of that piece is met by a line across (a
  corner, a cap, a jamb). The plans' 231 tests pass with it. On the
  made-up sheet: 7 walls, 1 in doubt; the west, north, east and 4 in
  walls whole, the south wall as its two pieces; the doorway found 2 ft
  wide, not 4. On the reference sheet two of the three walls are found
  (one in doubt), part of the third; **and three walls that were sound
  before fall into doubt**, because a line now a face to a wall on each
  side of it is settled against them by the rule for walls that lie on
  one another. Not acceptable as it stands; the worker says so.

Two directions it names: work the share on a face's piece cut where
another wall's face meets it; and have the rule for stacked walls prefer,
for a line that is a face to both sides, the pair whose other line ends
where this wall ends.

## Other faults seen on the way

1. A pair under the share is dropped without a count or a word (above).
2. A doorway is read short where a door's leaf is drawn on a face's line:
   it is found only where both lines stop (4 ft drawn, 2 ft found on the
   made-up sheet).
3. A solid line a little inside a room, beside a wall's inside face, is
   paired with that face and a wall is laid inside the room.
4. Lines drawn several times over inside a filled band are counted as
   dimension lines.
5. On a whole sheet with no box, several thin walls are reported on one
   stretch, on top of one another, where one wall or one doubt is owed.
