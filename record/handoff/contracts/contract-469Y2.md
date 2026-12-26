# Contract 469Y2: a yard prices each size, and the job hears it (2026-12-26)

Call 495 (ruling on 469Y's hand-back). Since contract 469Y the yard's
sheet has a row for each size of a material (studs by wall height,
plates, joists and rafters by stock length). A yard prices an 8 ft stud
and a 9 ft stud differently; that is the ordinary case. Today such a
sheet brought back says "neither was used", and a quantity the yard
changed on one of several rows of a material is not said
(`crates/world/src/tables/prices.rs` finds a row by its name). Both are
a supplier's first hour with the program.

Read `record/handoff/cloud-builder.md` first, then
`record/handoff/diffs/469Y.md` as it was handed back (in the history:
commit 8e9e8829), `crates/world/src/export/by_size.rs`,
`tables/prices.rs`, `pricelist.rs`, and `demos/yard.md`,
`demos/unitprice.md`.

**The rule, fixed by the lead.** The job keeps one price for one
material, as it does now; no table gains a column and the saved job
does not change.

1. A row of a yard's sheet is found by its name **and its size** (the
   size as the sheet wrote it, first in its note or in its own cell:
   use what 469Y writes). A row whose size the job no longer has says
   so by size ("Stud, 2x6, 9'-0\" wall: the job has none of that
   size"), as a window's does.
2. **One price on every size of a material**: taken as it is now, said
   once.
3. **Different prices by size**: the job carries their average weighted
   by the job's own quantity of each size, to the cent, so that the
   material's amount on the estimate is the sum of the yard's rows at
   the job's quantities. It arrives as the yard's other prices arrive
   (the same status), and its source names the yard and each size's
   price ("Tinners Yard: 8 ft $6.85, 9 ft $7.60; carried by quantity").
   The message says it in one line: "Stud, 2x6: 2 prices by size;
   $7.21/EA carried." A size the yard left blank while pricing another
   is said as not quoted, and the average is of the sizes quoted
   **only if** every size is quoted; otherwise the material is not
   priced from this sheet and the line says which size has no price.
   Nothing is filled in.
4. **A quantity the yard changed** is said for the row it changed, by
   name and size ("Stud, 2x6, 8'-0\" wall: the sheet says 12 EA; the
   job has 10 EA: the quantity is the job's; the price is taken").
5. `crates/world/tests/call410.rs`: the check of a changed quantity
   that 469Y moved from studs to wall sheathing (a material of one
   row) gets its twin back on the studs, on a row of one size. The
   `one_row_each` helpers 469Y added to four test files stay where the
   test is about the old sheet; where a test can read the new sheet as
   it is written, it does, and the helper goes: say which.
6. A sheet written before 469Y (one row a material, windows by the old
   size words) comes back as it did then: its rows are found by name
   where the name has no size on the sheet. Test it with a sheet made
   the old way.

Worked by hand first in `demos/yard.md` (a part y32 on: two stud sizes
at two prices, the average, the amount; one size blank; a changed
quantity on one size; the old sheet) and `demos/unitprice.md` where its
parts read these rows.

**Files:** `crates/world/src/tables/prices.rs`, `pricelist.rs`,
`export/by_size.rs` (reading a size back, if the writer's words are
there), their tests and `crates/world/tests/call410*.rs`,
`crates/cli/tests/call410.rs`, `demos/yard.*`, `demos/unitprice.*`.
Not `bids.rs`, not `page.rs`.

**Does not move:** the plain sample 4ef18e97639121c1, the printed
estimate 9cad1d90dcab7a82, any quantity. A price moves only on a job
that brings in a sheet with prices by size, and then to the figure
worked by hand.

**Checks:** tests red first for points 1 to 6; `demos/yard.sh`,
`unitprice.sh`, `bring.sh`, `linesure.sh`, `bids.sh`; call 439's list
(`grep -l "to order" demos/*.sh`); `cargo test -p buildos-world -p
buildos -p buildos-files`; the four gates.

**Hand back** `469Y2.diff`, `469Y2.md` (`Hand-back, not applied:
contract 469Y2`), then ten lines to the lead.
