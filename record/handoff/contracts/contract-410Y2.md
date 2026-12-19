# Contract 410Y2: the far-price notes are widened; what a judge broke at the yard's counter (2026-12-19)

Contract 410Y was judged from the yard's seat and then the estimator's (the
judge's notes are `judgment-unitprice-1219.md` in `record/research/` once filed;
until then `/tmp/claude-0/s/966883648747/scratchpad/j410/notes.md`). What held:
the exact total and the ten-times notes, the money to the cent, every refusal.
What broke, by the money it moves:

- C1: a row's total, rounded, on a row of 2 to 9 goes in without a word (8
  doors at $310, "2500" typed: +$17,520 of material, silent): it is not the
  exact total and it is under ten times.
- C2, C3: a price 9.9 times the old one, and a tenth rounded up a cent (0.69
  against 6.85), go in silent.
- C5: a sheet with both a "Unit price" and a "Price" column reads "Price" and
  drops "Unit price".
- C6: a price cell of a workbook that holds a formula with no figure saved is
  dropped, the reply says "what it last worked out to was read", and the row
  is not named.
- The reply of `import prices` does not say what the job came to before and
  after; `set ... price` does.

**What is built** (the lead's rulings; `crates/world/src/tables/prices.rs` and
what it calls; the command line's reply in `crates/cli/src`).

1. **A row's total is told to the dollar.** The note "it reads like the row's
   total; a unit price was wanted" fires where the row's quantity is not 1
   and the price brought in is within $1.00 of the quantity times the price it
   replaces (it was: equal to the cent), and the price brought in is not
   within $1.00 of the price it replaces. The words stay.
2. **A price twice the one it replaces or more, or half of it or less, is
   said** (it was ten times and a tenth). Words:
   `Interior door, prehung: $2,500.00/EA was $310.00/EA: twice it or more; check the unit`
   `Stud, 2x6: $0.69/EA was $6.85/EA: half of it or less; check the unit`
   As before: point 1's note stands in place of this one where it fires; one
   note a material; none where there was no price or either price is $0.00;
   the price is taken.
3. **A sheet with both columns reads "Unit price".** Where a list has a
   column headed "Unit price" and one headed "Price", the first is read and
   the reply says, as it says of any column not read, that "Price" was not
   read. A list with only one of them reads it, as today.
4. **A formula with no figure saved is said for what it is.** Where a price
   cell of a workbook holds a formula and the file holds no result for it, the
   row is skipped with its material named and the reason (`its price is a
   formula with no figure saved: open the workbook, save it, and bring it in
   again`, or shorter words of the same meaning), and the reply does not say a
   result was read where none was. Where a result is saved, as today. If this
   needs a change in `crates/sheets`, it is allowed for this point only; say
   exactly what.
5. **The reply says what the job came to.** `import prices` ends its reply
   with the job cost before and after, in the words and the form `set ...
   price` already uses (find them; do not coin others), when at least one
   price was set. Nothing else of the reply moves.

**Must not change**: any quantity, any price that lands, any total, any file
format, any refusal into a taking or a taking into a refusal (point 4 names a
row that was already dropped; it sets nothing new). No test is removed,
renamed or made easier. An expectation moves only where it holds the words
"ten times it or more" or "a tenth of it or less" (now point 2's), where a
reply now ends with point 5's line, or where a price between twice and ten
times (or between a tenth and half) the one it replaces now draws a note:
each move is listed, file and line, before and after, with the point that
moves it.

**Order.** First `demos/unitprice.md` gains points u8 to u12 with figures by
hand on the sample (`buildos sixteen <file> --assembled`): the eight doors at
"2500" (the note, and Material moving by 8 x 2,190.00 = 17,520.00 as it
moves today); the 389 studs at "2664.00" (a dollar-rounded total: point 1's
note); the stud at "67.82" and at "0.69" (point 2's notes, and the money);
a price 1.9 times and one 0.55 times the old (no note); a sheet with both
columns; a workbook whose price cell is a formula with no figure saved
(written with openpyxl) and one with a figure saved; the job cost before and
after in the reply. Then the points in `demos/unitprice.sh` and tests added to
`crates/world/tests/call410.rs` (and a command-line test for point 5), red on
the program as it is. Then the change. Then, through `tools/quiet.sh` only:
`cargo test -p buildos-world -p buildos -p buildos-sheets`, and the
demonstrations `unitprice`, `yard`, `samplejob`, `starterrows`, `sheetroad`,
`pricedas`, `pricedas2`, `database`, `madeof`, `imports`, `lists`,
`itemcost`, `pricelist`, `judged-1125`, `judged-1125b`, `mends1`, `d5`,
`export`, `trim`, `structure-takeoff`, `devices`, each run and read (several
bring a price list in and will now end with point 5's line or draw point 2's
note: every such move is listed).

**The machine is shared.** No cargo command but through `tools/quiet.sh`; no
window demonstration is run; the window lock and the files beside it are not
touched by hand; the worker's own build folder only.

**Hand back**: the diff, the hand figures beside what the program said, each
run and its result, the list of moved expectations, what is not right. Notes
written as the work goes. No commit, no push.
