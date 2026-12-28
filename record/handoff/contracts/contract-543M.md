# Contract 543M: a reading stands, and stands for what was read (2026-12-28)

Call 543. Found on dd061aa7 by the superintendent's judge
(`record/research/judgment-field-1228d.md` findings 1, 6, 7, 9 and
13). Reproduce each first. Read `record/handoff/cloud-builder.md`
first.

**Ruled.**
1. **A reading is never changed by another reading.** A roof's eave
   height read 8 ft 2 in and its overhang read 16 in, on one sheet or
   by two `measure` commands: the second moves the eave line and the
   eave height goes back to 8 ft and reads Assumed, after the man was
   told it was taken. Ruled: both are what he read and both stand,
   Known; what is worked from them (the height at the wall, the
   slope's length) follows. Wherever one entered value is worked
   again from another, a measured one is not: find every such pair
   (a roof's eave height, overhang and pitch; a wall's ends; an
   opening's place and size) from where "moved with" is said, and
   where two readings cannot both be true the second is refused in
   one line that names the first.
2. **A reading makes Known the thing it was read on.** A duct's width
   read 14 in changes its type, and "3 ducts are of this type and
   changed with it": three read measured where one was taped. Ruled:
   the thing read takes the size as its own (a type of that size,
   named as the program names a drawn type, never "assumed 2"); the
   others of the old type stay as they were, Assumed, each still a
   question. A row of the field's sheet that says "It stands for 13
   ducts" and is answered is the man's word for all 13, and is taken
   for all 13 with him as the source; the row names them (their
   places), so he knows what he is answering for.
3. **A reading that cannot be read is not taken, and is said as not
   taken.** "16 lb" on a width, "36 x 36 x 36" with no unit on a
   size: "noted ...; it stays Assumed", counted "0 not taken, 1 kept
   as a note". Ruled: where the cell reads as an attempt at a figure
   (digits in it) and cannot be read as the row's measure, the row is
   "not taken" with why and what to write, as "16" alone already is;
   only words with no figure are a note.
4. **A row with no name is not taken.** "As found" filled, "Measured
   by" blank: taken as measured, "(the row names no one)". `measure`
   refuses without `--source`. The sheet's row is refused the same
   way, by row, the rest of the sheet taken (call 538A point 4).
5. **A clash that still stands after a reading is said.** A duct
   read at 7 ft 6 in still overlaps the soil stack 3 1/2 in; the
   reply names only what it "no longer meets". It also says what it
   still clashes with ("still in soil stack, 3 1/2 in"), in the
   words `clashes` uses.

**Files.** `crates/world/src/editing/measure.rs`, `taped.rs`,
`measured.rs`, `fieldsheet.rs` (contract 542E is in the same files
where a thing is found to be another thing: "what it is", "found on
site"; keep to sizes, places and heights), `crates/world/src/solve.rs`
only where a roof is worked again from a reading (contract 542A is in
this file where a second roof is refused). Not `vif.rs` (another
contract), `bids.rs`, `tables/`.

**Checks, red first.** `crates/world/tests/call543m.rs` and
`demos/readingstands.sh` with `demos/readingstands.md` worked by
hand: the judge's shed (its commands are in the judgment): the eave
height and the overhang in both orders, by the sheet and by
`measure` (both Known after, both at what was read; the height at
the wall worked by hand from 6:12); the duct of the sample read at
14 in (one duct measured, two still Assumed and still on `vif`); the
"stands for 13" row answered (13, named); "16 lb" and "36 x 36 x 36"
(not taken, counted so); the row with no name; the duct at 7 ft 6 in
("still in"). The two samples save byte for byte as before.
