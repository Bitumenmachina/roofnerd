# Contract 461D: the database workbook comes back changed (2026-12-25)

Call 461 point 3; `record/research/judgment-files-1225.md` B1, B2, B5,
B6. "They own their database": every table written out, changed in a
spreadsheet and brought back whole.

1. **A price typed in the workbook** is the estimator's own: its source
   says the database workbook (and the day, if the reader has it), never
   a supplier's list that says another figure. Its status is the row's
   own "how sure" if the row gives one, otherwise Assumed. A supplier's
   own row keeps its supplier.
2. **An assembly changed in the workbook comes back changed**, under its
   own name: the reply says, for each changed assembly, the rows changed
   with before and after (a waste, a quantity, a row added, a row taken
   out), and the things already priced with it follow as they do when an
   assembly is changed in the program. Rows with nothing wrong are not
   listed one by one: only their count.
3. **A row taken out or renamed is said**: "Paint is in the job and not
   in the tab: left as it is"; a renamed material is said as a new one
   beside the old, with how many lines stay on the old.
4. **An empty price** refuses that row only, and says to write Unknown.

Checks first, by hand, red first: `demos/owndb.md` and `.sh` on a small
made-up job: write the workbook out, change it with the repository's own
workbook writer or by editing the saved file in the script, bring it
back; each figure by hand (a price of $4.35 to $5.00 on a made-up 200 SF
is +$130.00 on the job cost; a waste 10 to 20 on that line). The
unchanged round trip stays byte for byte (the existing check holds).

Does not move: the unchanged round trip; any sample; what a supplier's
price list does. No test removed, renamed or switched off.

May touch: `crates/world/src/database.rs`, `tables/` (prices,
assemblies), `pricelist.rs` only for the source's words, the command
line's reply for `import database`; the checks named; `docs/SPEC.md`.
