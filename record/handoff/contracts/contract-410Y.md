# Contract 410Y: a price on the yard's sheet says per what, and a row's total typed for it is said (2026-12-19)

Call 410 point 4 has the finding (Y1 of
`record/research/judgment-sample-seats-1219.md`): the yard's sheet has one
column headed "Price"; a counter man typed a row's total there (389 studs at
$6.85, typed 2664.65), the program took it as $2,664.65 a stud without a word,
and the job's price went from $400 thousand to $1.6 million.

**What is built.**

1. **The sheet's column is headed "Unit price"** (`crates/world/src/export.rs`,
   the yard's sheet only: the row of headings that ends "Work", "Price"). In
   the workbook and in the CSV. Every reader of a price list takes a column
   headed "Unit price" as it takes "Price" (a list headed "Price" still reads,
   and the tests that bring one in are not changed). The Prices table of the
   database keeps its headings.
2. **A price that looks like the row's total is said.** Where the row carries
   its quantity (the yard's sheet does) and the quantity is not 1, and the
   price brought in is, to the cent, the quantity times the price it replaces
   (the yard's own earlier quote; where it has none, the estimator's price),
   the row is **taken** and a note says, in one line, the material, the price
   taken with its unit, and that it is the row's quantity times the old price:
   it reads like the row's total. Words, the lead's:
   `Stud, 2x6: $2,664.65/EA is 389 times $6.85: it reads like the row's total; a unit price was wanted`
3. **A price ten times the one it replaces, or a tenth of it, is said.** The
   row is taken; a note names the material, the old price and the new, each
   with its unit. One note a material. Words, the lead's:
   `Underlayment: $0.10/roll was $95.00/roll: ten times less; check the unit`
   (and `ten times more`). Point 2's note, where it fires, stands in place of
   this one. A price where there was none gives no note.
4. The notes are in the reply's notes at the command line and in what the
   window says when a price list is brought in (the same list of notes the
   $0.00 note is in: `crates/world/src/tables/prices.rs`). Nothing is refused
   that was taken before, and no price lands differently.
5. **Two small ones** (Y5, E5): the refusal for a price in the wrong unit gives
   its example in the row's own unit (`$4.25/gal` for a material bought by the
   gallon, not `$4.25/SF`); the count of rows above the headings is the count
   (three on the yard's sheet); the recap's printed profit row says what it is
   on, `Profit at 8.00 % on cost and overhead` (the command line's `estimate`
   and the workbook's recap; the window's words are not touched here).

**The worker may touch**: `crates/world/src/export.rs` (the heading),
`crates/world/src/tables/prices.rs` and what it calls to read a heading and to
write a note, `crates/world/src/view.rs` or `crates/cli/src/money.rs` for the
profit row's words, the tests and demonstrations below. A new public item in
`crates/world/src/building*` or `editing*` is not expected; if one is needed,
stop and say so.

**Must not change**: any quantity, any price that lands, any total, any file
format but the one heading, any refusal into a taking or a taking into a
refusal. No test is removed, renamed or made easier. An expectation moves only
where it holds the heading "Price" of the yard's sheet, the words of the
profit row, the example in the wrong-unit refusal or the count of rows above
the headings: each such move is listed, file and line, before and after.

**Order.** First `demos/unitprice.md`, figures by hand on the sample
(`buildos sixteen <file> --assembled`, then `export supplier`): the stud
row's quantity and price, the total typed, what the program must say and that
the job's material moves by exactly what it moved before (the row is taken);
a row typed at a tenth; a row typed at a true new unit price (no note); a
list headed "Price" and one headed "Unit price" land the same. Then
`demos/unitprice.sh` (points u1 to u7, the command line, the way `yard.sh` is
written) and `crates/world/tests/call410.rs`, both red on the program as it
is. Then the change. Then, through `tools/quiet.sh` only:
`cargo test -p buildos-world -p buildos`, and `demos/unitprice.sh`,
`yard.sh`, `samplejob.sh`, `pricedas.sh`, `pricedas2.sh`, `database.sh`,
`madeof.sh`, `sheetroad.sh` each run and read.

**The machine is shared.** Window demonstrations are running in other copies.
No cargo command but through `tools/quiet.sh`; no window demonstration is
run for this contract; the window lock and the files beside it are not
touched by hand; the worker's own build folder, never another copy's.

**Hand back**: the diff, the hand figures beside what the program said, each
run and its result, the list of moved expectations, what is not right. Notes
written as the work goes, in the notes folder named when the contract is
issued. No commit, no push.
