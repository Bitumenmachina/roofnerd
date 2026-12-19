# Contract 411C: the yard's sheet says what is on work not new, quotes what it can, reads a counter's units (2026-12-19)

Call 418 points 3 to 6 (read the call first, then W2, W3, W4 and W8 of
`record/research/judgment-yardwhole-1219.md`). The yard's sheet only
(`crates/world/src/export.rs`, `Lens::Supplier`, and what only it calls).

**What is built.**

1. **Work not new, said with its quantity** (point 3). The quantity of a row
   is as today: every material line the estimate prices. Where some of a
   row's lines are on work existing to remain, to demolish or temporary, the
   Note begins `includes 3 EA on work existing to remain, 2 EA on work to
   demolish` (each kind's own sum, in the row's unit, to the four places the
   sheet holds, in the order the program lists kinds of work; new work is
   not named). Where every line of the row is on one such kind: `all of it
   on work existing to remain`. A row all of new work says nothing of work.
   This takes the place of the words 411A put there ("new work and existing
   to remain").
2. **A row quotes what it can** (point 4). Where some of a row's lines have
   no quantity, the Quantity is the sum of the lines that have one (bought
   whole as any row), How sure is as today for the lines counted, and the
   Note begins `2 of its lines have no quantity and are not in this:` and
   their names, `; ` between them, with no empty brackets. Where none has a
   quantity the row reads "no quantity" as today. Order of a Note's parts:
   what is not in it, then work not new, then what it was rounded from,
   then what the Note held; `; ` between parts.
3. **A counter's units** (point 5): `sold_whole` reads a unit through the
   words `crates/world/src/tables/prices.rs` already takes for a counter's
   unit (call 390: each, ea, pc, pcs, piece are EA), and `SOLD_WHOLE` gains
   gallon, bx, ctn, carton, bdl, rl, sht, with their plurals. One list, in
   one place. SQ is not on it.
4. **The count in the reply and the workbook's cell** (point 6): `export
   supplier` says how many rows are to quote (not the rows of "Not in this
   list"); a Quantity that is a whole number is written to the workbook so
   that it shows whole (34, not 34.00), a fraction as today.

**The worker may touch**: `crates/world/src/export.rs` (the yard's sheet's
branch and what only it calls), `crates/world/src/tables/prices.rs` only to
make the counter's-unit words callable from `export.rs` (no change to what
it reads), `crates/cli/src/*.rs` only for the count of point 4,
`crates/world/tests/call411.rs`, `demos/yard.md` and `.sh`, and an
expectation that holds the Note's work words, the "no quantity" row of a
material some of whose lines have a quantity, or the reply's count.

**Must not change**: any line of the estimate, any total, the recap, the
other sheets, the job file, the checksums of the sample houses, any price
the sheet brings back. No test removed, renamed or made easier; each moved
expectation listed (file, line, before, after).

**Order.** `demos/yard.md` first gains y17 to y20, by hand: y17 the two
walls of y0 with one marked existing to remain, lines kept (the Note of each
row both walls make, with its sum; a row all on the existing wall); a third
kind added on a second mark; y18 a job where two of a material's lines have
no quantity (the judge's way: a room that lost its area): the sum of the
rest by hand, the Note; and a material none of whose lines has one; y19 the
units of W4, each on a small job of one material, the total worked out and
the whole number; SQ left as worked out; y20 the reply's count on the sample
(51) and on a job with rows only under "Not in this list" (0); the
workbook's cell for paint read back with openpyxl and its number format.
Then the points in `demos/yard.sh` and tests in
`crates/world/tests/call411.rs`, red on the program as it is. Then the
change. Then, through `tools/quiet.sh` only: `cargo test -p buildos-world -p
buildos`, and `demos/yard.sh`, `unitprice.sh`, `samplejob.sh`, `export.sh`,
`lists.sh`, `cabinets.sh`, `sheetroad.sh`, `reno.sh`, `database.sh` each run
and read.

**The machine is shared.** No cargo command but through `tools/quiet.sh`; no
window demonstration is run for this contract; the window lock and the files
beside it are not touched by hand; the worker's own build folder only.

**Hand back**: the diff, the hand figures beside what the program wrote, each
run and its result, the list of moved expectations, what is not right. Notes
written as the work goes, in the notes folder named when the contract is
issued. No commit, no push.
