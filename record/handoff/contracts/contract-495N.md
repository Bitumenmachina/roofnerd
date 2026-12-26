# Contract 495N: one count of what the price leaves out (2026-12-26)

Call 495; `record/research/window-read-1226.md` (pricedcardw,
allowancew2, quietw, moneyw, movew, d2, dressw, foundw). **Issue after
490E and 473M are on the branch.** Read
`record/handoff/cloud-builder.md` first, then calls 281 and 472 (472S)
in `record/DECISIONS.md`.

What was seen. On one job the model window's price says "51 lines not
priced" and the estimate window's Open items says "35 lines not
priced" and "5 more unknown". The first is the model's
(`crates/app/src/clusters.rs`, the price's cluster); the second is
counted in the window from the notes' words
(`crates/app/src/sheet.rs`, `folds`: a note that contains "has no
price"). One number has two arithmetics. And the price itself: a
whole house at $468,084.30 wears one amber half mark while the heading
says 264 unknown and 11 clashes; an allowance counted twice shows
nothing on the price; a whole house with nothing priced shows no price
box at all while the next step says "Price it"; "Cost: Unknown" stands
on a wall of which $432.00 is priced.

1. **One count, the model's.** How many lines the price leaves out
   for want of a figure is one function of the model
   (`crates/world/src/view.rs`: find what the price's cluster calls;
   if the Open items' fold needs a count the model does not give, add
   it there with a test and a row in `docs/PORTMAP.md`). Both windows,
   the printed estimate and `buildos estimate` say the same number in
   the same words. Where the two differed, say in your notes which
   lines made the difference, by kind.
2. **The price says what it leaves out, beside it**: lines not priced,
   things built and in no line, and a line counted twice (an allowance
   and its lines both in: allowancew2 10), each a count and a word, the
   list one press away. The model already says each (the estimate's
   notes under the price): the window shows the model's.
3. **A job with nothing priced shows its price box**, reading "Not
   priced", so that "Price it" has something to point at (dressw
   bare/01).
4. **A thing's cost is what of it is priced**: "$432.00, 3 lines not
   priced", never "Unknown" beside priced lines (moneyw 04). The
   figure is the model's partial sum, marked as leaving out.
5. **By division**: "0 of 16 with work; 9 line items in no division"
   (movew 01, d2 07) reads "9 line items have no division", and the
   count of divisions with work is not shown as 0 of 16 while lines
   exist.
6. A heading's total is not "Unknown" over lines that each show a
   figure "in no total" (allowancew2 09): it says the sum it has and
   what it leaves out, as point 4.

7. **What lines carry, in all** (contract 464M2, on the branch): the
   estimate window lists the things carried by their lines from
   `carried_by_lines` (`crates/app/src/sheet.rs`, the empty estimate)
   without the one line that ends the list at the command line and in
   the workbook ("carried by lines, in all: ..."). It shows the
   model's `Estimate::carried_rows`, the line with them. And where
   three places count what is not priced three ways (shinglew 04: the
   message "14 not priced", the price "12 lines not priced", the recap
   10 material and 2 labor), point 1's one count is the one in the
   message too.

**Files:** `crates/world/src/view.rs` (one function, if needed),
`crates/app/src/clusters.rs` (the price's cluster), `sheet.rs` (Open
items, the recap's headings), `panels.rs` (a thing's Cost row), tests,
`demos/pricedcardw.*`, `demos/moneyw.*`. No figure of the estimate
moves; where a shown figure changes from "Unknown" to a partial sum,
the sum is the model's and is worked by hand in the demonstration's
page first.

**Checks:** tests red first for each point (the two windows' counts
equal on the sample, the assembled sample, a first job of four walls
and a job with an allowance carried twice); `tools/check.sh` for the
printed estimate (call 426's list if its words move);
`tools/window-run.sh pricedcardw moneyw allowancew2`, `dressw movew
quietw`. The four gates.

**Hand back** `495N.diff`, `495N.md` (`Hand-back, not applied: contract
495N`), then ten lines to the lead.
