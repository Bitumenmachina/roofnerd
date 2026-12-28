# Contract 545C: figures the window runners caught in the model (2026-12-28)

Call 545. Rows of `record/research/window-sort-1228.md`, table
"New", seen in pictures but made by the core. **Not issued until the
mends of calls 542 to 544 are joined; built on that tip.** Each is
reproduced first from the command line on a job saved by the
demonstration named in its row (the script keeps its job when
`KEEP=1`; else draw the same). A row the join has mended is said so
and left. Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **One floor is not bought twice under a room's name** (N6). Where
   a room's finish and its floor's finish are the same material over
   the same ground, `check`, `estimate` and the by-item list say so
   in the words contract 542A gave two roofs over one ground, with
   the SF under both. Nothing is refused; nothing is taken off.
2. **A duct or pipe whose size changes says what did not follow**
   (N9). 6 in to 8 in with the cost still $420.00 and the tee still
   6 x 6 x 6: where the line is priced by the LF whatever the size,
   the reply says the price is not by size; a fitting on the run
   that still has the old size is named, and is a question for the
   field, not silently left.
3. **A move that turns Known figures Assumed says how many and why**
   (N18): "198 values known" to 75 known and 132 Assumed after a
   wall moved 4 ft. First find whether the move should have touched
   them at all (a measurement that the move did not change stays
   Known); then the reply says the count and the reason in one line.
4. **A wall's length does not change without a word** (N16, N28). A
   listed wall growing 41.50 to 41.75 LF when a later wall closes
   the loop is said in the reply of the wall that closed it. Walls
   traced from a scan that should be square and differ by 1/16 in
   are said as traced (Assumed), each with its own figure; nothing
   is rounded to agree.
5. **An area that goes says that it went** (N17). A room whose walls
   are deleted reads Unknown with its reason wherever its area was
   read.
6. **A yard that quoted part is not set beside yards that quoted
   all** (N24, N25): its total says "2 of 4 lines" in the same cell,
   it is never the low bid on a part, and a yard with no quote on a
   changed material reads "No quote".
7. **Two heights of one roof are one answer** (N19): "Roof 6 in
   above the walls' top" and "Height above plate 0 in" say which top
   each is measured from, in the trade's words (top of plate; top of
   wall sheathing), or one of them goes.

**For the lead, not the builder** (meaning of a quantity; ruled
before any of it is built): N11 and N13 (what a partition's LF and a
wall total's SF are measured to: centre line or face; the boarded
face), N12 (a wall inside the house in the siding total when picked
by hand), N7 (a BIM file's slab to wall centres: read against 542A
once joined).

**Files.** `crates/world/src/check.rs`, `building/faults.rs`,
`editing/` (the replies), `view.rs` notes, `pricelist.rs` and
`cli/src/money.rs` for point 6. No figure of a sample moves; if one
would, stop and report.

**Checks, red first.** `crates/world/tests/call545c.rs`,
`demos/caughtfigures.sh` with `demos/caughtfigures.md` worked by
hand. The samples' checksums as before.
