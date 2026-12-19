# Contract 411A: the yard's sheet buys whole, once, and carries a yard's columns (2026-12-19)

Call 411 points 2 to 4 (read the call first; findings Y2 and Y4 of
`record/research/judgment-sample-seats-1219.md`). The yard's sheet of the
sample house says "Weather barrier, 2.5039, roll" and "Paint, 22.4683, gal": a
counter cannot pull that. It also carries two columns that are ours, not a
yard's.

**What is built** (`crates/world/src/export.rs`, the yard's sheet only).

1. **A row whose unit is sold whole shows the whole number to buy**: the
   job's total for that material and unit, rounded up once. Sold whole: EA,
   piece, sheet, roll, gal, qt, box, bag, bundle, pail, tube, case, their
   plurals, whatever the capitals; one list, in one place, with call 411
   named beside it. Any other unit is left as it is today. A total that is
   whole already (389 studs) is not touched and gets no note. A total within
   a ten-thousandth of a whole number is that number (the sheet's quantities
   are held to four places; 3.00004 is 3, not 4).
2. **The Note of a rounded row begins with what it was rounded from**, in the
   row's unit, to the four places the sheet has: `2.5039 roll worked out`.
   What the Note held follows after `; `.
3. **A row with no quantity** is as today ("no quantity", its note).
4. **The columns** are "What to quote", "Quantity", "Unit", "How sure",
   "Note", "Unit price" (410Y's heading). "Lines" is gone. "Work" is gone as a
   column: where a row's work is not `new work`, its Note begins with the
   words the column had (before the rounded-from words). The second row of the
   sheet reads: `Quantities only, by what is bought and the unit it is bought
   by. Quote every row. A quantity marked Assumed can change before the order.
   None of our prices are in this list.`
5. **The sheet filled in still comes back**: `import prices` reads it by its
   headings, as today; the note of contract 410Y for a price that reads like
   the row's total works from the quantity on the sheet, which is now the
   whole number (389 studs is unchanged; for a roll row the row's total is
   the whole rolls times the price). Say in the hand-back what the reader
   needed, if anything.

**The worker may touch**: `crates/world/src/export.rs` (the yard's sheet's
branch and what only it calls), the reader in
`crates/world/src/tables/prices.rs` only if point 5 needs it, the tests and
demonstrations below, `docs/using.md` where it lists the sheet's columns. No
new public item in `crates/world/src/building*` or `editing*`.

**Must not change**: any line of the estimate, any quantity or price the
estimate carries, the recap, any total, the subcontractor's and the PM's
sheets, the job file, the checksums of the sample houses. No test is removed,
renamed or made easier. An expectation moves only where it holds the yard's
sheet's headings, its second row, the place of a column, or the Quantity or
Note of a row sold whole whose total was not whole: each move is listed, file
and line, before and after.

**Order.** First `demos/yard.md` gains a part, figures by hand on the sample
(`buildos sixteen <file> --assembled`, `export supplier`): the four rows that
are fractions today (weather barrier, underlayment, vapor barrier, paint),
each total as worked out and the whole number above it; one row in LF and one
in CY left as they are; a row already whole with no note; the headings; a
sheet filled in and brought back landing the same prices as before. Then the
points in `demos/yard.sh` and a test `crates/world/tests/call411.rs`, both red
on the program as it is. Then the change. Then, through `tools/quiet.sh`
only: `cargo test -p buildos-world -p buildos`, and `demos/yard.sh`,
`unitprice.sh`, `samplejob.sh`, `starterrows.sh`, `sheetroad.sh`, `export.sh`,
`pricedas.sh`, `pricedas2.sh`, `database.sh` each run and read.

**The machine is shared.** No cargo command but through `tools/quiet.sh`; no
window demonstration is run for this contract; the window lock and the files
beside it are not touched by hand; the worker's own build folder only.

**Hand back**: the diff, the hand figures beside what the program wrote, each
run and its result, the list of moved expectations, what is not right. Notes
written as the work goes, in the notes folder named when the contract is
issued. No commit, no push.
