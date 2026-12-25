# Contract 490T: trimw's fifth check sees what a person sees (2026-12-25)

Call 490 point 2; `record/research/window-read-1225c.md`, runner C, item
A. Read `record/handoff/cloud-builder.md` first.

`demos/trimw.sh`'s check "Trim off is the job with no trim line priced: 0
patches differ" passes on two pictures that differ: with Trim off the
frames are bare; the job said to have no trim line priced has wide casing
round its door and window. White casing on light siding is under the
check's measure.

1. **Make the check see it, red first.** Change how those two pictures
   are compared so that the casing counts (an edge's difference, a lower
   measure over the openings' own patches asked of the program by
   `place_box`, never a dot written by hand), and show it red on the tip.
   Nothing is made easier: every pair it failed before, it still fails.
2. **Then find which is wrong and mend it.** Either the comparison job
   still prices casing by the each (then the job is made to price no trim
   at all, and the page `demos/trimw.md` says so), or the Trim switch
   hides more than what is not priced, or the house draws casing nothing
   prices. The rule is CLAUDE.md's: the house is dressed in what the
   estimate prices. Say which in your notes, with the lines of the job.
3. Look for the same blindness in the other window scripts that compare
   two pictures by a count of patches (`grep -l "patches differ" demos/*.sh`):
   list each, its measure, and whether white on light would pass it.
   Mend none but trimw; the list is the lead's to rule.

**May touch** `demos/trimw.sh`, `demos/trimw.md`; the window crate only
where point 2 finds the program wrong (say the file and why); its tests.
**Checks** `tools/window-run.sh trimw dressw builtw`; `cargo test -p
buildos-app`; the four gates. **Hand back** `490T.diff`, `490T.md`
(`Hand-back, not applied: contract 490T`), then ten lines to the lead.
