# Contract 533D: a yard's prices land as the yard gave them (2026-12-28)

Call 533. Found by the supplier's judge on b3975d51
(`record/research/judgment-supplier-1228.md` findings 1, 2, 3, 6, 7, 8,
9 and 11). Reproduce each first, from its commands. Read
`record/handoff/cloud-builder.md` first.

**Ruled.**
1. **A price by size is kept by size; an average is never stored.** A
   yard asked for 60 studs at 9'-0" and 35 at 12'-0" and answering
   $6.00 and $11.00 has quoted 60 x 6.00 + 35 x 11.00 = $745.00. The
   material's line on each wall takes its own pieces by their own
   size's price: the 9 ft wall's studs are $360.00 and the 12 ft wall's
   $385.00. The unit cost a line shows where it holds more than one
   size is its amount over its quantity, said as "the average of N
   sizes", worked each time from what the job has now: take the 12 ft
   wall out and the 9 ft studs are $6.00. The amount is the sum over
   sizes to the cent (the judge's 10, 195 and 184 at $11.00, $11.25 and
   $11.50 are $4,419.75, not $4,419.74). A size the job has with no
   price of the yard's is said and is not priced by another size's.
   This is one arithmetic: the estimate, the workbook, the price list
   printed, the side by side and the yard's sheet out again read it.
2. **A "Per" column is read.** M (per thousand), C (per hundred), MSF,
   MBF, CWT and the like, as yards print a quote: the price is divided
   to the row's unit and the reply says so ("$6,900.00 per M is
   $6.90/EA"). A Per the program does not know refuses the row by its
   number and says why. It is never passed over as "not read: the
   column Per" with the price set as written. Search how yards print
   it (lumber and sheet-goods quotes) and write what you found in your
   notes with where.
3. **A held price is still that yard's quote.** A price held as far
   from the job's is kept under the yard's name, shown in the price
   list and the side by side as its quote and marked held with the
   reason; it is never "has not quoted it". The job's own price does
   not move until the estimator takes it.
4. **A sheet that comes back short says what is missing**: each row
   sent and not back is named (or counted, past ten, with the first
   ten), apart from rows back with no price.
5. **One word for one unit.** What the sheet calls "piece" is taken
   back as EA, PC, PCS, piece or pieces; "14.00 ea" in a price cell,
   "/EA" as a unit and "yard" for CY on concrete are read, each said.
   The sheet itself says one word for a counted thing.
6. **The reply's counts add**: rows read = set + held + the same +
   with no price + not used, in rows, and each part names its rows (or
   the first ten). A quantity the yard changed is said as changed
   ("asked 222, quoted on 300"), not as a column not read.

**Files.** `crates/world/src/pricelist.rs`, `tables/prices.rs`,
`export/by_size.rs`, `lines.rs` only where a line's amount is worked
from sizes (say the function; builder 533A is in that file: keep to
it), `view.rs` for the average's words; `crates/cli/src/tables_cmd.rs`.
Not `owner.rs`, `page*`, `copyback*`, `vif.rs`.

**Checks, red first.** `crates/world/tests/call533d.rs`, a test a
point, figures by hand as above. Demonstration `demos/yardsizes.md`
and `.sh`: two walls, two stud lengths, the yard's sheet out, filled,
back; the amounts to the cent; one wall removed; a Per row.

**Does not move.** A job priced with one price a material keeps every
figure. The samples' job files. `demos/yard.sh` and `yardunits.sh` hold
averages by this call's old rule: each expectation that moves is listed
before and after with its hand figure. A saved job that holds an
average carried before this call opens as it was and says so once.
Call 495's list for every message changed.

**Hand back** as `record/handoff/diffs/533D.diff` and `.md`.
