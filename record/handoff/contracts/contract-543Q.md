# Contract 543Q: a prior estimate as an estimator keeps it (2026-12-28)

Call 543. Found on dd061aa7 by the imports judge
(`record/research/judgment-imports-1228d.md` findings 1 to 7 and 9;
it gives the sheet). Reproduce each first. Read
`record/handoff/cloud-builder.md` first. A prior estimate stays what
it is: set against the job, no part of its price.

**Ruled.**
1. **A quantity with its unit in the cell is read.** "12 CY", "1,450
   SF", "320 LF", "28 SQ", "1 LS", "1 EA" in the quantity column:
   each row is refused ("is not a figure") and eight of nine lines,
   $32,742.50 of $33,192.50, are left out. Ruled: the cell is read as
   a quantity and its unit, by the reader that reads a measure typed
   on a line; a unit column that disagrees is said.
2. **Markups are not lines.** Rows "Overhead 10%", "Profit 8%" come
   in as cost lines, and where the sheet's grand total then agrees no
   note is printed. Ruled: a row whose words are overhead, profit,
   markup, fee, margin, contingency, tax, bond or insurance on the
   job (search the estimating programs' own pages on file in
   `record/research/` for the words they print for these, and add
   what they use) is kept apart as the sheet's markups, said by name
   with its amount, and is in no sum of lines. `compare` does not
   list it as a cost line missing from the job.
3. **A total is told by its sum, not by its first word.** "Total
   demolition, 5000" and "Total station rental, 300" are thrown away
   as totals; "Concrete Total" is kept as a line and counted twice.
   Ruled: a row is a total where its amount is the sum of the rows
   above it back to the last total or heading (to the dollar); a row
   worded like a total whose amount is no such sum is kept as a line
   and said ("named like a total, kept as a line"); a row worded
   like a line whose amount is such a sum of two or more rows is
   said, and not counted twice.
4. **A credit is read.** "($500.00)" and "-$500", as a spreadsheet's
   accounting and currency formats write them, are -500.00.
5. **A sheet with no row read says why.** "No row of the estimate
   could be read as a line" gives the reason for the first three rows
   it tried.
6. **A refusal quotes what was typed.** "has a comma that does not
   part thousands; ... write a point (9.05)" is printed for "1,450
   SF" and "3,20" alike. It quotes the cell and says what is wrong
   with that cell. (The same sentence is said of a comma on the
   command line: mend it where it is written, once.)
7. **A division heading gives its lines their division.** "DIVISION
   03 - CONCRETE" above a block: the lines under it take division 3,
   said; a Division column is read by number or by name against the
   sixteen (`docs/divisions/README.md`), and one that cannot be read
   is said by row; `compare` shows the division.
8. **A workbook with a cover is read**, as contract 542S point 4
   rules for a price list: the one sheet that reads as an estimate
   is read and named; where none or several do, the refusal names
   the sheets and `--sheet`. `kind` answers the same way. If 542S's
   code for this is in when you join, use it.

**Files.** `crates/world/src/tables/prior.rs`,
`crates/files/src/kind.rs` and `bring.rs` only for point 8,
`crates/world/src/units.rs` read only (the measure's reader). Not
`tables/prices.rs`, `tables/assemblies.rs`, `lines.rs`.

**Checks, red first.** `crates/world/tests/call543q.rs` and
`demos/priorkept.sh` with `demos/priorkept.md` worked by hand: the
judge's sheet as CSV and as a workbook (nine lines in, $33,192.50
less the one "TBD", each by hand; overhead and profit said apart;
the grand total set against lines plus markups); the five-row sheet
of finding 2; "Total demolition" and "Total station rental" kept,
"Concrete Total" not counted twice; "($500.00)" and "-$500"; the
sheet where nothing reads; the division headings and a Division
column in five spellings; the workbook behind a cover. The
demonstrations and tests of `import prior` pass unchanged, or each
moved expectation is listed with the old words and the new. The two
samples save byte for byte as before.
