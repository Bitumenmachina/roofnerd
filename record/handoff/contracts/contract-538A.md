# Contract 538A: a tape reads the face the wall is listed by (2026-12-28)

Call 538. Found by the builder's judge on a0682a87
(`record/research/judgment-builder-1228b.md` findings 1, 4 and 5).
Reproduce each first, by its commands. Read
`record/handoff/cloud-builder.md` first.

**Ruled.**
1. **A wall is taped on the face it is listed by.** An outside wall is
   read at its outside face on every list (call 511), so `measure
   <wall> "wall line"` and the field's sheet compare a reading with
   its outside length, say which face it was taken as ("36 ft on its
   outside face"), and the sheet's "The job has" shows that figure. A
   reading equal to the drawn outside length moves nothing and changes
   no price. The judge's two: an open run of 36 ft and 28 ft, taped at
   36 ft, grew 3 in and went from $3,240.00 to $3,262.50; a closed 36
   by 28 box, taped at 36 ft, was refused with "Move wall 4, 6 in
   west". Both are wrong. A partition is taped as its list reads it.
2. **An opening's place is asked from somewhere.** The field's sheet
   and `measure <door> "center, along the wall"` ask and take the
   distance from the outside corner at the wall's first end where the
   wall is an outside wall, and say so in the row and in the reply
   ("center, from the outside corner at its west end"). The figure the
   program printed when the door was drawn ("20 ft 3 in from the
   outside corner"), read back, moves nothing.
3. **A door or a window stops at the face of the wall its wall
   meets.** One whose jamb would stand inside the cross wall is
   refused with the offset it can go to; the limit is that wall's
   near face, not its center line.
4. One refused row of a field's sheet does not throw the sheet out:
   the rows that can be taken are, and the refused one is named.

**Files.** `crates/world/src/editing/taped.rs`, `fieldsheet.rs`,
`measured.rs`, the openings' limit where `door` and `window` check it
(`editing/put.rs` or beside it). Not `lines.rs`, `one_wall.rs`,
`building/faces.rs`, `pricelist.rs`, `tables/`.

**Checks, red first.** `crates/world/tests/call538a.rs` and
`demos/tapeface.sh` with `demos/tapeface.md` worked by hand: the open
run and the closed box above, each taped at its drawn outside lengths
(nothing moves; $3,240.00 stays, 36 x 9 x $10.00); the same through a
field's sheet written out and brought back; a reading 6 in longer (the
house grows 6 in on that face and the price moves by 0.5 x 9 x
$10.00 = $45.00); the door at 20 ft 3 in from the corner (nothing
moves) and at 21 ft 3 in (it moves 1 ft); a door at 34 ft on the 36 ft
wall of 6 in walls is refused, and the greatest offset that is taken
is worked by hand.
