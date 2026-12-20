# Contract 440S1: a bid request goes out and a bid comes back (2026-12-20)

Call 440, points 1 to 5. Read it first, whole, then
`record/research/survey-subbid-1220.md` ("what most of them do"), the yard's
sheet and its return as the pattern to follow (`crates/world/src/export.rs`
the lenses; `crates/world/src/tables/prices.rs` and `demos/yard.md`,
`demos/unitprice.md`: how a sheet this program wrote is read back, what is
refused and how it is said), and `crates/world/src/fieldsheet.rs` (a row's
reference of its own). This part moves no quantity, no price, no total and
no word of the printed estimate.

**What is built.**

1. **The sheet** (`export subcontractor <job> <out.xlsx|out.csv> [--division
   N] [--system "<name>"]`, `crates/world/src/export.rs`). Its title reads
   `<job>: bid request`; its second row `Scope and quantities. Price each
   row, or write one Total. None of our prices or hours are in this
   list.`. Columns, in this order: `Ref`, `Where`, `Scope`, `Quantity`,
   `Unit`, `How sure`, `Note`, `Unit price`, `Amount`, then `Work`,
   `Division`, `System` as today. Cut to a division or a system: every
   live line of that scope whatever its cost type. Not cut: the lines
   classed Subcontract, as today. A line of hours (Labor, Fabrication,
   Supervision) shows the quantity and unit of the work it is on (its
   quantity before the production rate), never hours; where it has none it
   reads `no quantity`. Under the rows, a blank row, then one row each,
   the word in the first cell and the second empty: `Total`, `Includes`,
   `Excludes`, `Bid by`, `Date`, `Good until`. The line counting what is
   in other divisions stays, after those. `Ref` names one line of one
   thing so that it is found again after the job has been edited
   elsewhere; say how it is formed and show it survives a line added to
   the same thing. The workbook's two cells to fill are not locked and
   carry no formula.
2. **The bid kept** (`crates/world/src/components.rs`, `building/model.rs`
   and where a new kind of thing is registered; `file.rs` `KNOWN_KEYS`;
   `check.rs`). A thing `bid-NNNN` with the component `pl::bid`:

       from        text, not empty
       scope       {"division": 15} | {"system": "<name>"} | {"class": "Subcontract"}
       status      "Submitted" | "Declined" | "Awarded"   (this part writes only Submitted)
       total       a value with its status and source, or absent
       rows        [{ "on": "<path>", "line": "<the line's words>", "quantity": n or absent,
                      "unit": "EA", "unit_price": n or absent, "amount": n or absent }]
       includes, excludes, good_until, dated     text, each absent when empty
       sheet       the file's name, without its folders

   The total and each row's figure take the status and the source a
   supplier's quote takes when `import prices` reads a yard's sheet (read
   it and say which; the source names the sub and the sheet). Rules in
   `check.rs`, each refusing the job in words: `from` empty; a row with
   neither or both of unit price and amount after reading (a row is kept
   as the one figure it comes to: keep `amount`, and `unit_price` only
   where he wrote one); a figure under zero; two bids from one name on one
   scope. A job with no bid saves byte for byte as before (show the plain
   `sixteen` house: 880d9fd3c364b5f7). A job with a bid saves, loads and
   saves again to the same bytes. The database workbook
   (`crates/world/src/database.rs`) is NOT touched in this part: say in
   the hand-back that bids are not in it yet.
3. **Reading it back** (`import bid <job> <sheet> --from "<name>" [--sheet
   "<tab>"]`, a new file `crates/world/src/bids.rs` for the reading and
   the listing; the command in `crates/cli`). The rules are call 440 point
   3, each with its words on the reply. The reply: who, the scope, the
   total and how it was reached (`his Total` or `the sum of N rows`), rows
   priced, rows Not priced (named, six at most then `and N more`), the
   Estimate for the same lines and the difference in dollars, and each
   thing said (a row whose line is gone, a quantity the job has since
   changed: `the job now has 14 EA; the request said 12`, a Total that is
   not the sum of his rows: `$250.00 of his Total is on no row`, far off
   the Estimate). Refused, job unchanged, each in words: no `--from`; no
   `Ref` column; nothing filled in (no row priced and no Total); a figure
   that is not a number or is under zero, with its row; Unit price and
   Amount on one row that differ by more than a cent, with both figures
   and the quantity. Commas, a dollar sign and spaces in a figure are read
   as the yard's sheet reads them.
4. **Beside the estimate** (`buildos bids <job> [--division N]`). For each
   scope that has a bid: one row for the Estimate (the job's own figure
   for the lines of that scope as the estimate works them, its flag, its
   count of lines; the same function the estimate uses: no second
   arithmetic), then each bid: who, total, difference from the Estimate
   with its sign, rows Not priced, `excludes: ...` when he wrote any, its
   status. With no bid on the job: `no bids on this job`. `show <job>
   bid-0001` prints the bid whole, rows and all.
5. **Nothing else moves.** `estimate`, `export estimate`, the recap, the
   yard's sheet, the PM's list, `vif`, `check` and every total read as
   they did, with a bid on the job and without. The job cost of the
   assembled sample is $358,552.98 before and after, to the cent (or what
   it is on the commit you are given: say it).

**The check, written first** (`demos/bids.md` with the figures by hand,
`demos/bids.sh`, `crates/world/tests/call440.rs`, a cli test
`crates/cli/tests/call440.rs`). On the assembled sample (`sixteen
--assembled`) and on a small job made by hand in the script:
- b1 the request for one division: its rows counted by hand from `export
  estimate`'s lines of that division, a labor line showing SF and no
  hours, no price of ours anywhere on it (search the sheet for every unit
  cost of that division's lines), the six rows under it, CSV and XLSX the
  same cells;
- b2 a bid priced on every row comes back: total by hand, the Estimate and
  the difference by hand;
- b3 a bid of one Total only; b4 rows on some and none on others: Not
  priced named and counted; b5 a Total and rows that fall $250.00 short
  of it;
- b6 each refusal, the job's bytes unchanged after each;
- b7 the job edited between the request and the bid: a line removed, a
  quantity changed: each said, nothing dropped in silence;
- b8 the same name again on the same scope: replaced, the old total said;
  another name: both stand under the Estimate;
- b9 `bids` with two scopes; `show` of a bid;
- b10 nothing else moved: `estimate`, `export estimate` (CSV), `export
  supplier`, `vif` byte for byte with the bid on the job and without; the
  job with no bid saves as before; save, load, save;
- b11 the not-cut sheet is today's rows (the lines classed Subcontract)
  with the new columns.

**The worker may touch**: `crates/world/src/export.rs` (the subcontractor's
lens only), `components.rs`, `building/model.rs` and the files a new kind
is registered in (name each), `file.rs` (`KNOWN_KEYS` and its count),
`check.rs`, a new `crates/world/src/bids.rs`, `lib.rs`, `crates/cli/src/
main.rs` and one of its command files, `docs/SPEC.md` (the new component,
in the form the others have), `docs/PORTMAP.md` (each new public item of
`building*`: ours, and say where in BIMCraft you looked or that its
source is not on this copy), `docs/using.md`, `demos/README.md`, the new
demonstration and tests, and the tests and demonstrations whose
expectations move ONLY because the subcontractor's sheet gained columns,
rows under it and a title (list each: file, line, before, after). Nothing
of `crates/app`, `lines.rs`, `view.rs`, `derive.rs`, `tables*`,
`database.rs`.

**Must not change**: any quantity, price, total or printed word of the
estimate; the three checksums (880d9fd3c364b5f7, 142cf01e4b86939d,
6b0eb1955d4381e6); any gate; any existing key of the job's file. No test
is removed, renamed, skipped or made easier.

**Order.** The page by hand, the script and the tests red, then the
component and its rules, then the sheet, then the reading, then `bids`.
Through `tools/quiet.sh` only: `cargo test -p buildos-world -p buildos
--no-fail-fast`; every demonstration that reads the subcontractor's sheet
(`grep -l "export subcontractor\|export sub" demos/*.sh`), every one that
holds a checksum (`grep -l sha256 demos/*.sh`), and `demos/bids.sh`; the
four gates. No window demonstration is run by the worker: list each one
that reads the subcontractor's sheet and what it must move to.

**Hand back**: the diff, the saved form of one bid as it is in the file,
the hand figures beside what the program said, each run and its result,
the moved expectations, what is not right. Notes as you go in the folder
the lead names. Nothing is committed or pushed. Every name and price is
made up.
