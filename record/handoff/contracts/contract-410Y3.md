# Contract 410Y3: a price list's headings by rule, and where the money moved (2026-12-19)

Call 416, points 2, 3, 4, 6 and 7 (read the call first, then
`record/research/judgment-unitprice2-1219.md`, M1 to M6). Small on purpose.

**What is built.**

1. **Headings by rule** (`crates/world/src/tables.rs`, `PRICE_COLUMNS`, and
   where a heading is matched). A heading is compared in small letters with
   what stands in brackets, a "$" and the spaces round it dropped. The names
   that say per one ("unit price", "unit cost", "price each", "each", "net
   price", "your price", and a heading that begins "price/", "price per" or
   "$/") are looked for before "price" and "cost". Where a sheet has both
   kinds, the first is read and the other is said as not read. A sheet headed
   "Unit price ($)" or "Price/EA" alone is read, not refused. Nothing that is
   read today stops being read.
2. **A figure under the column not read** (call 416 point 3): one note, with
   the count and both headings as the sheet spells them; those rows are not
   counted in the "have no price" note.
3. **Where the money moved** (`crates/world/src/pricelist.rs`, beside
   `job_cost_said`; `crates/files/src/bring.rs`; `crates/app/src/bring.rs`):
   under the job-cost line, where the job cost moved, one line, `most of it:`
   and up to three materials with their dollars to the cent and their sign,
   the largest move first (by its size, whatever its sign), `; ` between
   them. Each move is the sum over the estimate's lines made of that material
   of the amount after less the amount before; worked in the model, from the
   estimate before and after, never in the command line or the window. A
   material that moved nothing is not named; where the job cost is as it was
   the line is not written.
4. **Prices that had none before them** (point 4's second line): one note
   with the count, only where there is at least one.
5. **The low ones** (point 6): the unit after the stroke whatever its
   capitals; "12 of them" says "12 materials". A unit written with a full
   stop ("Gal.", "pc.", "EA.") is read as the unit without it, here and
   where a price list's row names the unit a material is bought by: the
   list the program itself writes out comes back (call 419, N5).

6. **A quantity the yard changed** (calls 413 point 6 and 417): where a row
   of the sheet has a Quantity and it is not the one the yard's sheet of the
   job as it stands writes for that material and unit (the whole number to
   buy, since contract 411A), one note: `Stud, 2x6: the sheet says 400 EA;
   the job has 389 EA: the quantity is the job's; the price is taken`. The
   price lands as today. A sheet with no Quantity column gives no such note.

7. **A row made of no material** (call 419, N3): the yard's sheet quotes a
   Material line that names no material by the line's own words ("Base and
   trim" on a job priced from the starter). Where a row of a list brought
   back matches no material and matches such lines of the job, by those
   words and the unit, its price is set on each of those lines as the
   line's unit cost, with the status and the source given, and the reply
   says so: `Base and trim: no material of that name; set on its 6 lines`.
   A row that matches neither is refused as today. u19: the sheet of a job
   priced from the starter, every row filled, comes back with none refused
   and the job cost moved by the rows' own sums, worked by hand.

**The worker may touch**: `crates/world/src/tables.rs`,
`crates/world/src/tables/prices.rs`, `crates/world/src/pricelist.rs`,
`crates/files/src/bring.rs`, `crates/app/src/bring.rs` (the price list's
branch only), `demos/unitprice.md` and `.sh`, `crates/world/tests/call410.rs`,
`crates/cli/tests/call410.rs`. No new public item in
`crates/world/src/building*` or `editing*`.

**Must not change**: the words of the job-cost line and of `set ... price`;
any price that lands today, where it lands and what it becomes, but the rows
of M1 (a sheet with a per-one column beside "Price") and of point 1's last
sentence but one; any line of the estimate; the job file. No test removed,
renamed or made easier. An expectation moves only where it holds a reply to
`import prices` that now ends with the new line or note, or the words of
point 5: each listed (file, line, before, after).

**Order.** `demos/unitprice.md` first gains u13 to u18, figures by hand on
the sample (`sixteen --assembled`): u13 the judge's M1 (doors, "Unit price
($)" 312 beside "Price" 2496: the door lands at $312.00, +$16.00); u14 "Unit
price ($)" alone and "Price/EA" alone read; u15 M6's two rows and its note,
the count of rows with no price by hand; u16 a sheet that moves four
materials: the line names the three largest in order, each by hand from its
lines, and a sheet that moves nothing has no such line; u17 doors set to no
price, then priced from a sheet: the note of point 4, and the line of point
3 names the doors; u18 the studs' quantity changed to 400 on the sheet: the note
of point 6, the price taken, the job's 389 unmoved. Then the points in `demos/unitprice.sh` and tests u13 to
u18, red on the program as it is. Then the change. Then, through
`tools/quiet.sh` only: `cargo test -p buildos-world -p buildos -p
buildos-files -p buildos-app`, and `demos/unitprice.sh`, `yard.sh`,
`pricelist.sh`, `imports.sh`, `sheetroad.sh`, `database.sh`, `samplejob.sh`,
`pricedas.sh`, `pricedas2.sh`, `lists.sh`, `itemcost.sh` each run and read.

**The machine is shared.** No cargo command but through `tools/quiet.sh`; no
window demonstration is run for this contract; the window lock and the files
beside it are not touched by hand; the worker's own build folder only.

**Hand back**: the diff, the hand figures beside what the program wrote, each
run and its result, the list of moved expectations, what is not right. Notes
written as the work goes, in the notes folder named when the contract is
issued. No commit, no push.
