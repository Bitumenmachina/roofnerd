# Contract 389M5b: the yard's sheet out and back (model, tables, command line)

Read first: `CLAUDE.md`; `DECISIONS.md` calls 386 and 389 only; `demos/yard.md`;
`research/judgment-madeof-1217.md` findings M1, M2, M8, M9, M14.

You may touch: `crates/world/src/tables/prices.rs`, `tables.rs` (only what the
reader of headings needs), `export.rs` (the supplier's sheet; the estimate's
Note), `view.rs` (a count of lines at $0.00, worked once), `pricelist.rs`,
`crates/files/src/kind.rs` and `said.rs` (what the sheet come back is said to
be), `crates/cli/src/*` for words only (the recap's one line, `usage`), new
`crates/world/tests/call389.rs`, new `crates/cli/tests/call389.rs`, new
`demos/yard.sh`, `README.md` (one row), `SPEC.md` only if a written file's
columns are listed there. Nothing of `crates/app`. No saved-job change.

The one expectation that moves, by call 386 (M2), and no other:
`crates/world/tests/tables.rs`, the assertion that the first of two rows at
two prices is taken and the second not used: neither is taken, both named.
If any other test, gate or demonstration goes red, stop, write it to your
notes with the line and what it said, and go on with the rest: do not move it.

What does not change: any quantity; any figure of a job no list is brought
into; the price list written out (`export prices`) and the database workbook,
byte for byte; the columns of the supplier's sheet that are there today, in
their places (Price is added after the last); `plumbline house` byte for byte.

The rules, in the lead's words (call 389); build exactly these:

1. The supplier's sheet ("materials to quote") gets a last column "Price",
   empty. CSV and workbook.
2. `prices_in` reads that sheet: "What to quote" is what is priced, "Unit"
   what it is bought by, "Price" the price. Its "How sure" is the quantity's
   and is never read as a price's. A row with no price is a row not quoted:
   nothing is set for it (no quote of "no price"); they are counted on one
   line. How sure and where from come from whoever brings it in, as for any
   list without those columns (the command line asks for `--status` and
   `--source` as it does today; the window gives its own as it does today).
3. A list brought in under a supplier's name, a row that names no supplier of
   its own, on a list that has the program's own columns for how sure and where
   from: where the row's price, unit, how sure and where from are the job's own
   for that material, it is our own row come back: not taken, not set as
   anything, counted on one line. Where its price differs and its how sure and
   where from are still the job's own for that material, those words are of
   our price: with `--status` and `--source` given the row is taken with those;
   without, it is not used and says why in one line.
4. A row at $0 is a price only where the row itself says how sure and where
   from and they are read (the program's own table, where somebody typed that
   zero on purpose: call 206 point 13 stands, and the database's round trip
   with it). Where whoever brings the list in speaks for it, or the row is
   rule 3's with its price changed to 0, $0 is not a price: not taken, named.
5. Two rows of one list that price one material for one party at two prices:
   neither is taken, both are named with their rows. The same price twice is
   taken once, as today.
6. `view` counts the estimate's lines priced at $0.00, once; the recap prints
   one line with the count where it is not zero ("2 lines are priced at
   $0.00"); the estimate written out (CSV and workbook) carries on each such
   line, in its Note, the words the screen has.

Order: `call389.rs` (both) and `yard.sh` first, red on the frozen program (the
folder your brief names) at y0; then rules 1 to 6 in order, each with its test
green before the next.

Every cargo command through `tools/quiet.sh` with the lean settings in your
brief. No commit, no push. Notes as you go in the notes file your brief names.
Hand back: files changed; tests added; any existing test or expectation
changed (one is expected, named above); each run's result line or "not run";
every sentence you wrote that a person reads, word for word; what is not right.
