# Walls typed by the face their dimensions are to (contract 452C3, call 460 point 6)

`demos/wallface.sh`, at the command line, from an empty job. The house, the walls and every
name are made up.

A plan is dimensioned to the outside of its walls, and a remodel is measured between their
insides. `buildos wall ... --face outside` or `--face inside` says the points typed are on that
face; the walls are laid beside them, half a wall off, by the same laying the window's Face
uses. With no `--face`, or `--face center`, the points are the walls' center lines, as before.

On a closed run the outside and the inside are the run's own. On an open run the program
cannot know them: `--side left` or `--side right` says which side of the points the walls lie,
walking the points in the order typed.

## The figures, by hand

**1. A plan 40 ft by 28 ft outside to outside, 6 in walls,** typed as it reads:
`0,0 40,0 40,28 0,28`, closed. Half a wall is 3 in, at each end.

| | `--face outside` | no `--face` (as before) |
|---|---|---|
| center lines | 39.5 by 27.5 | 40 by 28 |
| walls 1 and 3 | 40 ft outside, 39 ft 6 in on center | 40 ft on center |
| walls 2 and 4 | 28 ft outside, 27 ft 6 in on center | 28 ft on center |
| slab by its walls | 40 x 28 = 1,120.00 SF | 40.5 x 28.5 = 1,154.25 SF |
| its edge | 2 x (40 + 28) = 136 LF | 2 x (40.5 + 28.5) = 138 LF |

The same corners typed the other way round, and the same with the first corner typed again at
the end in place of `--closed`: 1,120 SF and 136 LF.

**2. The same house, its front wall 12 in thick.** Two runs, each open, walked with the house
on the left: the front `0,0 40,0` on the 12 in type, and `40,0 40,28 0,28 0,0` on the 6 in type,
both `--face outside --side left`. The outside has not moved: 1,120 SF, 136 LF. The front's
center line is 6 in back from its face, at y = 0.5. The room inside is 40 - 0.5 - 0.5 = 39 by
28 - 1 - 0.5 = 26.5: 1,033.5 SF.

**3. A remodel measured inside.** A room 14 ft by 12 ft between its walls, 6 in walls,
`--face inside`, closed: the room is 14 x 12 = 168 SF, as typed. Its walls are 14 ft on the
inside face and 14 ft 6 in on center, 12 ft and 12 ft 6 in; a slab under it is 15 x 13 = 195 SF
and 56 LF. An L, `0,0 20,0 20,10 12,10 12,16 0,16`: 20 x 10 + 12 x 6 = 272 SF.

**4. An open run,** `0,0 20,0 20,10`, 6 in walls, `--face outside`:

| | center line | wall 1 | wall 2 |
|---|---|---|---|
| `--side left` | 0,0.25 to 19.75,0.25 to 19.75,10 | 19 ft 9 in | 9 ft 9 in |
| `--side right` | 0,-0.25 to 20.25,-0.25 to 20.25,10 | 20 ft 3 in | 10 ft 3 in |

On the face they are 20 ft and 10 ft either way. With no `--side` it is refused and the job is
as it was.

**5. How sure.** A wall's center line laid from a face rests on the wall's thickness too: points
that are Known on a wall type whose thickness is Assumed give an Assumed line. The line's
source says which face the points were on.

**6. Refused, the job as it was:** `--side` on a closed run or with no face; a run that crosses
itself, which has no outside; a stretch too short for walls that thick (a bump 0.2 ft wide in 6 in
walls: 0.2 - 0.5 is less than nothing).

**7. A name already in the job.** With a floor type called "Slab on grade, 4 in", the starter
assemblies, which have one of that name, are refused: the refusal names the thing the job has
and says to rename one of them. So is a second type of one name.
