# Contract 538C: a yard's prices are taken as the yard gave them (2026-12-28)

Call 538. Found by the supplier's judge on a0682a87
(`record/research/judgment-supplier-1228b.md` F1, F2, F3, F5, F6, F8
and the words of F10). Reproduce each first on the judge's shed. Read
`record/handoff/cloud-builder.md` first. Contract 533D's rulings stand
(call 536).

**Ruled.**
1. **A held price is in no total.** In the side by side, in the
   workbook's Suppliers tab and in every sum of what a yard has
   quoted, a held quote's lines count as not quoted; the cell says
   "held" and the SUM leaves it out. The judge's: Oak's column read
   $5,916.05 with $1,260.00 of held paint in it; by hand 4,656.05.
2. **A row that states another size is not used.** Where the job
   buys a thing by the sheet, the roll, the pail, the bag or the box
   and knows its size (a 4x8 sheet, a 250 ft roll, a 900 SF roll), a
   row whose size is another (4x12; 500 ft; 9x150) is not taken, and
   the reply says both sizes. The column "Size" (and "Length") is read
   for a size as "Note" is.
3. **Where the job asks a thing by size, a row with no size is not
   used**, one row or several, and the reply says the sizes the job
   asks. The judge's: one stud row at $6.00 priced the 9 ft and the 12
   ft studs alike.
4. **One size written several ways is one size**: `9'`, `9 ft`,
   `9'-0"`, `108 in` and the sheet's own `9'-0" wall`. "The job has
   none of that size" is said only when it has none.
5. **A yard's total is what the yard would bill**: its prices on the
   whole quantities its sheet asked (87 sheets at $20.00 is
   $1,740.00), and the column says so. The job's own price is not
   moved by this ruling: it stands on the quantities the estimate
   carries, with "Bought whole" beside it as now.
6. "not read: the column Note" is not said of a column that was read.
   One import does not say "15 set" and then "set: 7". "generic" is
   "ours" in the side by side and is not shown where no yard has
   quoted.

**Files.** `crates/world/src/tables/prices.rs`, `pricelist.rs`,
`export.rs` and `export/by_size.rs` (the Suppliers tab), the side by
side in `view.rs`, `crates/files/src/said.rs`. Not `lines.rs`,
`derive.rs` beyond what 533D put there, `components.rs`.

**Checks, red first.** `crates/world/tests/call538c.rs` and
`demos/yardtrue.sh` with its `.md` by hand, on a shed of the judge's
shape with made-up prices: Oak's total without its held lines, in the
text and in the workbook's cell and SUM (read with openpyxl); the
three rows of another size not taken, each said; the one stud row not
taken; the five spellings of 9 ft landing on one size; 87 x $20.00 in
the yard's column and the job's price unmoved; the counts of 533D
still add to the rows sent.
