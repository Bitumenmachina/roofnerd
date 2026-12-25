# Contract 461A2: an opening with no leaf (2026-12-25)

Call 463 (461A's ruling): the model is to hold an opening with no leaf.
Every house has them: a cased opening, a pass-through, an archway.

Read `record/handoff/cloud-builder.md` first. Checks first, red first, in
`demos/casedopening.md` and `demos/casedopening.sh`, figures by hand.

- **The thing.** An opening in a wall with no door or window in it is a
  thing of its own kind, held as a door is held in its wall (the wall,
  where along it, width, height, sill), each value Known, Assumed or
  Unknown with its source. It is never counted as a door or a window:
  not in a door schedule, not in a count of doors, not priced as one.
  It is cut from its wall's face (net area, sheathing, board) and framed
  as an opening is (header, trimmers) wherever a door's opening is.
  Verb: `buildos opening <job> <wall> …` in the form `door` has. The
  word on every screen and sheet is "Cased opening" where it is trimmed
  and "Opening" where it is not; confirm the trade's words in
  `record/research/survey-words-*.md` and say what you found.
- **The saved job.** The new kind is written to `docs/SPEC.md`. A job
  without one reads and saves back as today, byte for byte.
- **The BIM file.** In: an opening element with nothing filling it comes
  in as this thing, Assumed and sourced to the file (461A's judge file,
  two cased openings 1.0 x 2.1 m in one wall: the wall's net face comes
  down by 45.21 SF, by hand and by the program). Out: written as an
  opening with no filling; IfcOpenShell finds no fault
  (`tools/ifc-check.py`).
- **What 461A left** (its notes, "Not right, not mended"): `takeoff` and
  `show` say, on the wall, where its net face is over because a hole was
  not cut; a window left out for want of a size is said as a door is; a
  wall whose axis is an indexed polycurve comes in.
- Does not move: either sample's checksum (neither has such an opening);
  any count of doors or windows anywhere.
- Not yours: the window (`crates/app`): the tool for it there is a later
  piece; say in your notes what the window shows for one today.
