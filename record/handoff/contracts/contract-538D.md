# Contract 538D: the BIM file, in and out (2026-12-28)

Call 538. Found by the architect's judge on a0682a87
(`record/research/judgment-architect-1228b.md` findings 1, 2, 4 and
5). Reproduce each first with ifcopenshell as an outside editor (it is
never linked). Read `record/handoff/cloud-builder.md` first. Contract
533F's rulings stand (call 534).

**Ruled.**
1. **A door or a window read from a model is where its body is.** The
   reader takes the placement and the profile's own position together
   (and the opening's body where the door has none). A door written
   with its origin at its center and a centered profile arrives at
   its center; a body moved 3 ft by its profile alone is seen as moved
   3 ft; one whose placement moved while its profile moved back is not
   said to have moved. The judge's: the same solid read 1 ft 4 in off,
   and a door moved 3 ft read as unchanged.
2. **Nothing written out names a folder of the machine.** A traced
   value's source says the drawing's file name and its page, never the
   path to it: in the BIM file, every page, the workbook, CSV, the
   field's sheet, and what `show` prints. A copy made for a party
   holds the drawing's file name only. A job saved before this opens
   as it was and is written out by these rules. (Fixed rule: a
   client's data stays on the machine; a home path is that.)
3. **A room in the BIM file is one a design program shows**: `Name`
   is its number where it has one and else its name, `LongName` its
   name; its body stops at its ceiling, the height the takeoff reads;
   a door's and a window's mark (D1, W3) is its `Tag`.
4. **The file says which quantities are which.** The description of
   the program's own set says in one line that the base quantities are
   the bodies' and these are the estimate's, read at the outside face
   round the corner; the export's notes say it once.

**Files.** `crates/ifc/src/` (the reader: `bringing.rs`, `entry.rs`
and what they call; the writer in `lib.rs`), `crates/world/src/
plans.rs` (the source's words), `crates/world/src/copyback/sent.rs`
only for the copy's drawing name. Not `lines.rs`, `one_wall.rs`,
`building/faces.rs`.

**Checks, red first.** `crates/ifc/tests/call538d.rs` and
`demos/ifcplace.sh` with its `.md` by hand, the sample's west door
edited three ways by a short python script kept beside the
demonstration: (a) placement to the center and the profile centered,
"nothing moved" and center 9.3333 ft; (b) the profile 3 ft east,
"moved 3 ft east" and center 12.3333 ft; (c) the profile widened about
its own center to 3 ft, width changed and no move. A traced job
written out as a BIM file, a page, a workbook and a field's sheet:
none holds "/home" or the folder's name (grep), each holds the
drawing's file name. Ten rooms with `Name` filled; the living room's
body 614.7 x 9 = 5,532 CF.
