# Judgment of M5b, the yard's sheet out and back (call 389), 2026-12-17

Judge: did not build it. Command-line program only; every job made up, in the judge's own folder.

## What HELD (so far)

- Seat 1. Two walls, starter assemblies, sheet to two yards, both back (8 and 7 prices typed). Every line figure
  worked by hand agrees to the cent: Stud 18 x 3.20 = 57.60 (North), 18 x 3.40 = 61.20 (East); Plates 5 x 6.50 = 32.50;
  Wall sheathing 6 x 19.10 = 114.60 / 6 x 18.20 = 109.20; Weather barrier 180 x 0.22 = 39.60 / x 0.20 = 36.00;
  Batt 180 x 0.88 = 158.40 / x 0.92 = 165.60; Lap siding 180 x 4.05 = 729.00 / x 4.40 = 792.00; Gypsum 7 x 13.90 = 97.30 /
  7 x 14.20 = 99.40; Paint 180 x 0.31 = 55.80 / x 0.29 = 52.20. East total 2 x 523.60 + 792.00 = 1,839.20; North 1,840.60.
  No dollar appeared under a yard's name that the yard did not type. Rows not quoted say "has not quoted it" and count.
- Seat 2. Refusals read true and name their row: "n/a", "call", "free", "TBD" (not a figure); "-3" (less than nothing);
  0 (not taken, named); 4050/MSF, 95/bundle (priced by a different unit, said, not converted); price typed in Quantity
  or Note (not read, row counted as not quoted); a Quantity changed (ignored, "not read: the column Quantity"); a row
  added for something not in the job (named); the same material twice at two prices (neither taken, both rows named);
  a moved row and a deleted row cost nothing; "$19.10", "$ 0.88", "0.31 /SF", "0.88/sf", an XLSX numeric cell, a text cell all taken.
- Seat 3. `export supplier` (csv and xlsx) after our prices and two yards' quotes were in: Price empty on all 12 rows, no
  price of ours anywhere; the subcontractor lens likewise. A price at $0.00 on purpose is marked in the estimate written out
  ("its price is $0.00 as entered: nothing is charged for it"), csv and xlsx alike; the recap said "! 2 lines are priced at $0.00" for two Paint lines.
- Same sheet brought in twice: "the same as the job already has: 8", the job byte for byte the same (cmp). Our own list
  with no --supplier: output and job byte for byte as the old program's.

## Findings

### Y1. Seat 3 (builder). A $0.00 line is marked on the screen but not in the file sent on
Commands (job e1.json = two walls, both yards in): `set z.json Paint price '$0/SF' ...`, `set z.json "Corner board" price '$0/LF' ...`,
`estimate z.json`, `export estimate z.json z.csv` (and .xlsx).
Said: screen, Corner boards line (0.00 LF at $0.00/LF): "! the line's quantity is 0, so it comes to nothing". Recap:
"! 2 lines are priced at $0.00" (Paint x2). In z.csv and z.xlsx the Corner boards row reads
`wall 1,Corner boards,Material,0,LF,0,0.00,Assumed,"made of ""Corner board"""` with nothing in Note. Paint's two rows carry the mark.
Also `set` said "the estimate marks each line made of it" of Corner board, and the sheet written out does not.
Expected: any line at $0.00 unit cost and $0.00 amount marked in the file the builder is forwarded, or the recap's 2 and the 3 zero-priced lines explained.
Job file: not changed by the export. Grade: CONFUSES (a $0.00 left unmarked in the written file; the recap counts 2 of 3 lines whose price is $0.00; the "quantity 0" mark is not carried to csv/xlsx; the old program wrote the same).

### Y2. Seat 4/1. A yard's sheet brought in under another yard's name takes its quotes over without a word of the clash
Commands: `import prices r2.json yb.csv --supplier "North Yard" ...` where yb.csv is East Yard's filled sheet and both yards were in.
Said: seven lines "Stud, 2x6 from North Yard: $3.20/EA becomes $3.40/EA" ... and `NOTE: 5 rows North Yard did not quote`. Plate (East did not quote it)
stays at North's own $6.50, so the side by side now shows North Yard with East's seven prices and North's one: `wall 1: Plates, 2x6  ~$32.50`.
Expected: "becomes" is true and a refusal is not owed; but 7 of 7 prices changing at once, to figures that equal another supplier's sheet row for row, is the
commonest mistake of a busy estimator and nothing says "all 7 change". Job changed: yes (by design); the earlier quotes are gone from the job, kept nowhere.
Grade: LOSES OR HIDES SOMETHING (North Yard's earlier eight quotes overwritten, one left standing mixed in).

### Y3. Seat 4/1. A yard's sheet with a row blanked later leaves the old quote standing
Commands: ya.csv brought in; then a sheet of the same yard with Paint blank (yard no longer stocks it).
Said: `NOTE: 4 rows North Yard did not quote: nothing is set for them`. The old Paint quote stays in the job, still North Yard's, and the side-by-side keeps it.
Expected: by the call ("nothing is set") this is as built; the estimator is not told that those 4 rows had quotes on file from this same yard that are now stale.
Grade: CONFUSES (said true, but "did not quote" and a standing quote read as opposites).

### Y4. Seat 4. Typed over every row of our own list, brought in under a yard's name without --status/--source: the yard's price carries our words
Commands: own.json = job with our own prices on Wall sheathing, Lap siding, Gypsum board (source "made-up"); `export prices`; python types a price in
Price on all 54 rows (own_all.csv); `import prices s5.json own_all.csv --supplier "North Yard"` (no --status, no --source).
Said: `set: 3` (Wall sheathing $6.50/sheet, Lap siding $2.50/SF, Gypsum board $4.50/sheet) and `not used: 51`, each "row 2: Gravel base, 4 in: it has a price and says the price is Unknown".
`price list`: `North Yard  ~ $6.50/sheet (made-up)`  and `~ $2.50/SF (made-up)`: North Yard's price carries Assumed and "made-up", which are OUR words from our price.
Expected: a yard's typed price is never shown with the estimator's source; with --status/--source (same file) the 54 rows are all taken with the given words (checked, correct).
Because no row is "our own unchanged" the list is not taken as ours come back and the row's own words stand: the rule 3 corner (call 389's ruling) is the whole of the hole.
Job changed: yes, three wrong-worded quotes. Grade: LOSES OR HIDES SOMETHING (a quote dressed in our source; the other 51 refused with words that read as nonsense to a builder).

### Y5. Seat 2 (counter man). Words of the retaken quote: "still, now Assumed" when nothing changed in how sure
Commands: `import prices r.json ya2.csv --supplier "North Yard" --status Assumed --source "made-up quote A2"` after ya.csv at the same --status.
Said: `Stud, 2x6 from North Yard: $3.20/EA still, now Assumed (made-up quote A2)` (seven such lines; only Wall sheathing changed price).
Expected: it was Assumed before; "now Assumed" reads as a change. Only the source words changed. Job changed: yes (source words only).
Grade: words.

### Y6. Seat 2. The same quote sheet given a changed unit, or a blank unit, is refused with words that blame the job
Commands: sheet with Unit blanked on Wall sheathing (price 19.10), Unit "MSF" on Lap siding (4050), "SF" on Gypsum board (0.43).
Said: `row 9: Wall sheathing: it does not say what it is bought by`; `row 12: Lap siding: priced by the MSF; the job buys Lap siding by the SF`.
All true, nothing wrong set (8 others not quoted, 1 set). A yard that wrote "each" for EA or "pc" for piece is likewise refused ("it is bought by the EA and priced by the each").
Expected: "each"/"EA", "pc"/"piece" are one thing in a counter man's mouth; refusal is safe, not wrong. Grade: CONFUSES (a busy yard types "each" and the whole row is not used, the estimator is told to its row).

### Y7. Seat 3 (builder). SUPPLIERS, SIDE BY SIDE: a yard's total is lower than ours while it leaves out a line
Commands: `estimate e1.json`. Said: `total  ~$1,840.60 (generic)  ~$1,839.20 (East Yard)  ~$1,840.60 (North Yard)` and `lines in the total 15 of 20 / 13 of 20 / 15 of 20`.
East's total is $1.40 under the generic with Plates (North's $65.00 of it) not quoted by East. The line count is said, but the bottom line sits under the other two as if comparable; a person who reads totals reads East as cheapest.
Hand: East 13 lines = 2 x 523.60 + 792.00 = 1,839.20 (agrees); generic is North's prices (the estimator had none until North's sheet came: call 108). Not new in this piece but now met by every first quote sheet. Grade: CONFUSES.

### Y8. Seat 4 (last month's job). A quote sheet the old program wrote has no place for a price and is refused, in words that do not say so
Commands: `export supplier old.json oq.csv` with the OLD program; `kind oq.csv`; `import prices q1.json oq.csv --supplier "North Yard" --status Assumed --source x` with the NEW.
Said (new, and the old the same): `oq.csv: a prior estimate` (kind), then `oq.csv: this is not a price list this program can read: within its first rows it has no row of headings with a column for what is priced (Material, Item or Description) and one for the price (Price, Unit price or Cost)`. A new sheet with the Price column is said to be "a price list". Job unchanged (cmp). Same for the .xlsx and for a yard that renamed the column "Quote".
Expected: the program wrote that sheet itself last month; "this is not a price list" about its own sheet alarms; "a sheet without a Price column; send the new one (export supplier)" would not. Grade: words.

### Y9. Seat 4/2. Edge words and the job after a refusal
- Supplier name matches without regard to case and spaces ("north yard " takes North Yard's rows: "the same as the job already has: 8") but the line prints the name as typed: `4 rows north yard  did not quote` (two spaces). Grade: words.
- A formula cell in a yard's workbook with no stored result (as openpyxl writes) is counted among rows "did not quote", with no word that a formula could not be read; Excel's own files carry results, so I could not show a real loss. Grade: words (not proven).
- A price typed as "1,200" for a stud is taken ($1,200.00/EA): thousands separator accepted, no plausibility word. Grade: CONFUSES (a typo of 3,20 is refused with a word, 1,200 is taken).

## Also held (checked, no finding)
- Seat 4: `export prices`, `export assemblies`, `export database` (xlsx and a folder) of a job the old program wrote (a supplier row, a $0 on purpose): byte for byte the old program's; `price list` identical; `estimate` differs only by the new line "! 2 lines are priced at $0.00"; `export estimate` only by the new mark on the $0.00 lines. Our own list from the old program, brought in with and without --supplier: same output as the old with no --supplier; with --supplier "54 rows ... unchanged" and its one yard row taken.
- Database workbook with a $0 on purpose (Paint, "owner furnishes") and two yards' quotes, out, into an empty job, out again: the two workbooks are byte for byte (cmp), "in all: 57 set; no row refused"; Paint $0.00 Assumed "owner furnishes" and the yards' quotes come back.
- A list with its own Supplier column: each row to its own yard, rows with a blank supplier to the --supplier given; with no --supplier the blank-supplier row is the estimator's. A $0 with its own how sure and where from is a price with no flags (marked, "! $0.00 entered"), not a price with --status/--source (named). Empty how-sure row refused by name.
- Refusals checked for the job file byte for byte (cmp): no Price column; `--supplier ""`; `--status` without `--source`: unchanged. A sheet with some rows refused and others taken takes the good rows (said "set: 5 ... not used: 7"): by design, not all-or-none.
- Counts always add up (set + same + not used + not quoted = rows on the sheet) in every sheet tried.

## Count
9 findings (Y1 to Y9). No WRONG MONEY found; every line figure agreed to the cent.
