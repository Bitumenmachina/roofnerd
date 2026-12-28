# Contract 542S: the yard's own sheet, filled in, prices every row (2026-12-28)

Call 542. Found on dd061aa7 by the supplier's judge
(`record/research/judgment-supplier-1228c.md` findings C1, C2, C2a,
C3, C6 and C9). Reproduce each first, by its commands. Read
`record/handoff/cloud-builder.md` first. Contract 538Y (how a yard
fills quantities: sticks by length, MBF, the low price marked) stays
held; this contract is only what loses or misprices a quote.

**Ruled.**
1. **A row the program wrote on a yard's sheet is taken when it
   comes back with a price.** `sixteen`, `export supplier` (42 rows),
   10 in every "Unit price", `import prices ... --supplier "Y"`:
   "42 rows read, 0 set: 42 not used", each "the job has no material
   called ..." by the row's own name. On a job from the starter
   library, the two "Window unit" rows at one price are refused the
   same way, and at two different prices both are taken ("set on its
   2 lines"). Ruled: a row of a sheet the program wrote is known by
   the row it wrote (its name and size as written, and whatever the
   sheet already carries to say which lines it stands for), and a
   price on it is that yard's quote for those lines: taken, said
   ("set on its 2 lines"), whether or not the job has a material of
   that name and whether or not two sizes were quoted alike. `--add`
   stays what makes a material new to the job from a list of the
   yard's own; it is never needed for a row the program asked. A row
   the yard renamed is refused as today, and the refusal for a name
   the job does not have says what to do (`--add`, or the name the
   job uses).
2. **A size is read under the heads a yard gives it.** "Gypsum
   board, 4x12, sheet, 19.50" under `Size` is refused where the job
   asks 4x8 (call 538C); under `Dimensions`, `Dimension`, `Dim`,
   `Spec` or `Pack size` the column is "not read" and the 4x12 price
   stands as the 4x8 price. Ruled: those heads are read as `Size` is
   (search the yards' own price sheets and the survey in
   `record/research/` for others in common use and add them; say
   which and from where). And a column that is not read, on a row
   for a material the job asks by size, whose cell reads as a size
   (`4x12`, `9x100`, `12 ft`, `4.5 gal`) is not passed over: the row
   is not used, and is named with the head to use.
3. **The sheet says the size of what it asks by the roll, pail, bag
   and piece.** "Vapor barrier, 1, roll", "Joint compound, 14,
   pail", "Thinset mortar, 2, bag", "Drip edge, 9, EA": the job
   holds each one's size (2,940 SF a roll, a 4.5 gal pail, a 50 lb
   bag, a 10 ft piece) and the row does not say it, so a price comes
   back for whatever roll the yard stocks. Ruled: where the job
   holds the size of the unit it buys by, the row says it in the
   cell where a stud's wall height is said today, on the CSV, the
   workbook and the supplier's page; no column is added. A price
   that comes back on the row is for that size.
4. **A workbook with a cover is read.** `import prices` on a
   workbook whose first sheet has no headings and whose second is
   the list: "this is not a price list this program can read".
   Ruled: where exactly one sheet of the workbook reads as a price
   list it is read and the reply says which ("read from the sheet
   Pricing"); where none or several do, the refusal names the sheets
   and `--sheet`.
5. **Prices with nothing to check them against are named.** "14
   prices had none before them: nothing to check them against" names
   the first few and the count, as other lists of the program do.

**Files.** `crates/world/src/tables/prices.rs`,
`crates/world/src/pricelist.rs`, the yard's sheet where it is
written (`crates/world/src/export.rs` and `export/` for the
supplier's rows only; another contract adds one row to the foot of
the BID request in `export.rs`: not yours), `crates/sheets/` only to
list a workbook's sheets, `crates/world/src/job.rs` only where "no
material called" is said. Not `bids.rs`, `lines.rs`, `view.rs`,
`library/`.

**Checks, red first.** `crates/world/tests/call542s.rs` and
`demos/sheetback.sh` with `demos/sheetback.md` worked by hand: the
plain sample's 42 rows at $10 (42 set; that yard's total is the sum
of 42 whole quantities times $10, worked by hand; our price and job
cost do not move with `--supplier`); the same as a workbook; the
starter job's two window sizes at one price and at two (taken both
ways, and the six rows the judge names); a renamed row (refused,
with what to do); the 4x12 row under each of the five heads (not
used, named) and a 4x8 row under them (taken); a row with a size in
an unread "Remarks" column (not used); the assembled sample's sheet
(each roll, pail, bag and piece says its size, compared with `export
prices`); the workbook behind a cover (read, the sheet named) and
one with two lists (refused, both named). The tests and
demonstrations of calls 533D and 538C pass unchanged, or each moved
expectation is listed with the old words and the new. The two
samples' job files save byte for byte as before; the yard's sheet of
the assembled sample moves by the sizes of point 3: say which rows.
