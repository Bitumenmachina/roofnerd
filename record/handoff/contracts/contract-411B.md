# Contract 411B: the estimate says what buying whole adds (2026-12-19)

Calls 411 point 5 and 418 points 2 and 7 (W1 and W5 of
`record/research/judgment-yardwhole-1219.md`). Issued after 411C is merged.

**What is built.**

1. **One figure, in the model** (`crates/world/src/view.rs` or beside
   `export::bought_whole`; the lead is told where in the hand-back): for
   each material and unit the yard's sheet makes a row of, where the row is
   bought whole above what was worked out, the dollars the estimate's lines
   of that material come to, times (the whole number over the figure worked
   out, less one), to the cent a material; their sum; how many materials;
   and how many such rows could not be worked (a line with no price) so
   that the figure says what it leaves out. The yard's sheet and this
   figure use one rule (`bought_whole`): a test holds them together.
2. **The printed estimate** (`buildos estimate`): under the Material row of
   the recap, where the figure is not zero, one line in the recap's
   columns: `  Bought whole           +$397.24   4 materials sold whole;
   not in the price`. Where nothing is bought above what was worked out,
   the recap is as it is today to the byte (the plain `sixteen` house's
   printed estimate keeps its fingerprint; show it).
3. **The workbook and the CSV of the estimate**: the same line in the
   recap, as a figure and its words, outside every total and every formula
   that adds.
4. **Nothing is added to the price.** The estimate stays exact (call 411).
5. **Report, do not change** (call 418 point 7): what `set ... order` makes
   of "whole ones only" by default, where that default is decided, and what
   it does to a material by the gallon on five lines (each line rounded,
   and the sum, beside the exact sum rounded once).

**The worker may touch**: `crates/world/src/view.rs`, `export.rs`,
`crates/cli/src/money.rs`, a new test `crates/world/tests/call411b.rs`,
`demos/yard.md` and `.sh` (a part y21) and `demos/samplejob.md` and `.sh` in
the recap they print. Nothing of `crates/app` (the window's price panel is
a later piece and is named in the hand-back).

**Must not change**: any line, quantity, price or total of the estimate; the
job file; the plain sample's checksums and its printed estimate. No test
removed, renamed or made easier; each moved expectation listed.

**Order.** `demos/yard.md` y21 first, by hand on the sample: the four
materials, each one's lines' dollars, the whole number over the worked
figure, the dollars added to the cent, the sum beside the judge's $397.24
(say why if a cent differs); a job where a line of such a material has no
price. Then the points and the test, red. Then the change. Then, through
`tools/quiet.sh` only: `cargo test -p buildos-world -p buildos`, and
`demos/yard.sh`, `samplejob.sh`, `unitprice.sh`, `export.sh`, `d5.sh`,
`div.sh`, `sixteen-trim.sh`, `structure-takeoff.sh`, `devices.sh` each run
and read.

**The machine is shared**, as in 411C. **Hand back** as in 411C, with the
report of point 5.
