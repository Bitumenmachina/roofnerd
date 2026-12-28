# Contract 543I: a file is not opened as though it were whole (2026-12-28)

Call 543. Found on dd061aa7 by the imports judge
(`record/research/judgment-imports-1228d.md` findings 26, 28, 29, 30
and 31). Reproduce each first. Read
`record/handoff/cloud-builder.md` first. Four small mends in four
places; none changes a file the program writes.

**Ruled.**
1. **A BIM file whose lines point at what is not there says so.**
   The sample written out, one line `#106=IFCWALL(...)` deleted: 19
   walls come in for 20, "not brought in: 3 things" names a door and
   two windows, and the wall is never said though seven lines still
   point at #106. Ruled: the reader counts the lines that point at a
   number the file does not hold, and says it first ("7 lines point
   at #106, which is not in the file: the file is cut or damaged"),
   naming what kind of thing those lines say it was where they do.
   What can be read is still read.
2. **A job from a newer program is not opened in silence.** A job
   file whose `dataVersion` is ahead of this program's, or whose
   `schemas` block is gone, opens without a word. Ruled: a newer
   version is refused in one line that says so and what to do (open
   it with that program; nothing was changed); a missing block is
   said. A refusal of a damaged job file ends with what to do next
   (the recovery copy, an earlier copy) and speaks of walls and
   levels, not of "child" and paths.
3. **An emptied cell in the job's workbook is said.** The Prices
   tab's price cell cleared, the workbook brought back: "0 set; no
   row refused", and the price stays. Ruled: it is said by tab and
   row ("blank: left as it was; for no price write Unknown"), as a
   formula with no figure already is; a material whose name was
   changed by a space or a comma is matched as today and the report
   says the name was not changed. The report prints a name once and
   leaves out tabs with nothing to say.
4. **A calibration unlike any drawing's scale is questioned.**
   `calibrate ... --distance "3 ft"` where 30 ft was meant is taken
   with only "the sheet covers 9 ft 2 in x 7 ft 1 in". Ruled: the
   reply says the scale it comes to as a drawing writes it, and
   where that is not within 2 % of a scale drawings are made at (the
   list the program already holds; say its source in the code's
   comment and in your hand-back) it says so and gives the nearest
   one and the distance that would make it. It is taken all the
   same: a sheet may be at any scale.

**Files.** `crates/ifc/src/` (the reader's entry and its notes),
`crates/world/src/job.rs` and `file.rs` for point 2 (read only what
is there: the saved job's form does not change),
`crates/world/src/database.rs` and `crates/files/src/said.rs` for
point 3, `crates/cli/src/drawing.rs` for point 4. Not `tables/`,
`bids.rs`, `editing/`.

**Checks, red first.** `crates/ifc/tests/call543i.rs`,
`crates/world/tests/call543i.rs` and `demos/notwhole.sh` with
`demos/notwhole.md`: the sample's BIM file with the wall's line cut
(said first, 19 walls read); with a door's line cut; whole (no such
line); the job file at a version ahead (refused, unchanged) and with
its `schemas` block gone (said); the emptied price cell and the
respelled material; calibration at 3 ft, 30 in and 300 ft over 540
points (each questioned, the nearest scale and distance by hand) and
at 30 ft (1/4 in = 1 ft, no question). The two samples save byte for
byte as before.
