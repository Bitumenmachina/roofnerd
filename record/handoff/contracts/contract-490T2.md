# Contract 490T2: the other checks that cannot see white on light (2026-12-26)

Call 490, point 2, and what 490T's builder listed
(`demos/trimw.md`; the notes kept with 490T). Read
`record/handoff/cloud-builder.md` first.

490T gave `trimw` a second reading at the casing's own places and found
the same blindness in five other checks. Each is mended the way trimw
was: a second reading at the places the program gives for the thing the
check is about (`place_box`), a mean difference with a stated limit,
shown red first on the tip, and the old check left as it was. Where the
reading then shows the program or the comparison wrong, say which, with
the lines of the job, and mend the comparison; a fault of the program
is written up and left for the lead unless it is point 6.

1. `benchw` and `shapebenchw`: the picture of an item on the bench
   against the bench empty, at the item's own box.
2. `pricew`, picture 01 against 04.
3. `dressw`, "one-each: the east wall".
4. `trimw`'s corner boards in houses 1 and 2.
5. `gableendw`: casing at two openings, where one small piece could
   pass, and the comparison that runs only with `GABLE_BEFORE_BIN` set:
   make it read every opening, and say what the script proves with the
   variable unset.
6. **A house cased only by the each shows casing and gets no Trim
   switch** (`crates/app/src/panels.rs` near lines 1398 and 1495). The
   rule: whatever trim the house is drawn with has its switch under
   Show. A test first, red; the smallest change that makes it green;
   `tradesw` and `trimw` after. Other builders are in `panels.rs`: touch
   only those lines.

**Checks:** each script run with `tools/window-run.sh`, three names a
call; the window crate's tests; the four gates. No measure loosened, no
check removed: every pair a check failed before, it still fails.

**Hand back** `490T2.diff`, `490T2.md` (`Hand-back, not applied:
contract 490T2`): for each check, the red figures and the green ones;
then ten lines to the lead.
