# Contract 410Y4: a price that lands far off is held, not taken (2026-12-20)

Call 425 (findings P1 and P2 of `record/research/judgment-unitprice3-1219.md`).
Read those, calls 413 and 416, and `demos/unitprice.md` first. This is the
fourth piece on a price list coming back; it is kept to the money: what is
read wrong is no longer taken. Units, separators and the words of refusals
are another contract (410Y5) and are not touched here.

**The rule.** Today a price that lands at twice the one it replaces or more,
or at half or less, is taken and a note says so. A yard's row totals, or
prices by the hundred or the thousand, land that way, are marked Known, and
the job cost goes to millions on a note. From here such a price is **held**:
not set, said, and counted.

**What is built** (`crates/world/src/tables/prices.rs`, `tables.rs`,
`pricelist.rs`; the reply in `crates/files/src/bring.rs` and
`crates/app/src/bring.rs`; the command line's words in `crates/cli`).

1. **Held.** A row whose price is far (the test the note uses today,
   unchanged) from what it is compared with is not set. The reply says, per
   row, `held: Stud, 2x6: $6,500.00/EA is 949 times the job's $6.85/EA` (or
   `a 12th of`; the ratio to the nearest whole number, or to one place under
   10), and counts them beside `set:` as `held: N`. Under the held rows,
   once: `a held price is not taken: if it is right, set it, or bring the
   list again with --take-far`. With `--take-far` they are taken with
   today's note. Where the held price over the row's quantity (the job's,
   from its yard's sheet) is within a tenth of the price it is compared
   with, the row adds `; it reads like the row's total (389 x $7.54)`.
2. **Compared with what.** The job's own price for the material; brought in
   as one yard's, that yard's earlier quote, else the job's own. Where
   neither is there, the middle (median) of the other yards' quotes the job
   holds for it, and the row says `the yards' $7.05/EA` in place of `the
   job's`. Where nothing is there, it is taken with the note call 416 gave
   (`N prices had none before them: nothing to check them against`), which
   now counts only those.
3. **Rows priced on their lines** (call 419's N3, the path of 410Y3's point
   7) are compared the same way, with the price the lines hold. Where the
   row's lines hold more than one price, the row is not set: `Paint: its 8
   lines hold 2 prices ($1.10/SF, $2.75/SF): not set; price each line`.
4. **A heading that prices by more than one** ("Price/M", "Price per M",
   "Price/C", "Price per 100", "Price per thousand", "per 1000", "$/MBF",
   "Unit price (per M)") is not a price for one. Such a column is named
   `not read: the column "Price/M": priced by more than one`; where it is
   the only price column the sheet is refused in those words and `a price
   for one is wanted`. A heading that names a unit ("Price/LF", "$/EA") is
   read; a row whose own unit is not that unit is refused as a row whose
   unit column differs is refused today, naming both.
5. **Two columns that could each be the price.** Where a sheet has no
   heading that says per one by a price word ("Unit price", "Price each",
   "Each", "Net price", "Your price", "Price/EA", "$/unit") and has both a
   cost word ("Unit cost", "Cost") and "Price", it is refused: `two columns
   could be the price: "Unit cost" and "Price": keep one`. "Unit cost" or
   "Cost" alone is read, as now.
6. **The line under the job cost** reads `moved most:` in place of `most of
   it:` (three of ten equal moves are not most of it), and is written also
   where the job cost is as it was and materials moved against each other.

**The demonstration first** (`demos/unitprice.md`, a new section, figures by
hand; `demos/unitprice.sh` points u21 to u28), each sheet into a fresh copy
of the sample: u21 the sheet whose only "Price" column holds row totals
(every row with a quantity over 2 held, those of 1 taken: count them by
hand; the job cost by hand); u22 "Price/M" alone refused, and beside "Unit
price" not read; u23 `--take-far` takes them with the note; u24 a material
with no price of the job's own and three yards' quotes, a row total held
against the yards' middle, a fair price taken; u25 on the plain sample
(`sixteen` without `--assembled`) a row priced on its lines: its total
held, a fair price set, lines of two prices not set; u26 "Unit cost" beside
"Price" refused, each alone read; u27 `moved most:` on u16's sheet and on
+$16.00 against -$16.00; u28 the same sheet twice: the second changes
nothing and holds what the first held. Red on the program as it stands.

**Tests:** `crates/world/tests/call410y4.rs` v1 to v8, one for each point
above, and the command line's reply in `crates/cli/tests/call410.rs`.

**Expectations that may move, and only these, each listed with its line:**
a point or a test in which a far price is taken with a note today (it is
now held, and its job cost is the one before); the words `most of it:`;
the count in `N prices had none before them` where a yard's quote is there
to compare. Nothing of the sample's own figures moves.

**Must not change:** the far test's two bounds; the yard's sheet; the saved
job; a price set by `set`; any reading of a table that is not a price list;
no test removed, renamed or eased.

**Stop and report if** holding breaks a test outside the list, or a row of
quantity 1 cannot be told from a total (it is taken: say how many).

**Hand back:** the diff, the hand figures beside what the program wrote,
red then green, every moved expectation, the runs through `tools/quiet.sh`,
what is not right.
