# The price-list mend, judged from the yard's counter and the estimator's seat (2026-12-19)

A judge (Opus) that did not build it, on the program of commit c6fe0524 (contract 410Y2
merged), run from the command line only: the sample whole house (`sixteen --assembled`), the
yard's sheet, sheets filled in and brought back. Every price and name is made up. Its marks
are M1 to M6; call 416 rules on them. The report first, then its notes as it wrote them.

## The report

Largest money first.

- **M1 (estimator).** A sheet with "Unit price ($)", "Unit cost" or "Each" beside "Price" is
  read from "Price": the claim that "Unit price" wins holds only for those exact words (any
  capitals). Doors at 312 under "Unit price ($)" and 2496 under "Price" (8 x 312): the door
  became $2,496.00/EA, the unit column was listed as not read, the only note "twice it or
  more"; job cost +$17,488.00. The total note did not fire: it checks 8 x $310, not 8 x the
  yard's own price. "Unit price ($)" or "Price/EA" alone are refused with "this sheet to
  quote has no Unit price column", untrue to the person looking at it.
- **M2 (estimator).** A row with no earlier price takes a row's total with no note: doors
  set to no price, then 2480 typed: job cost +$19,840.00.
- **M3 (estimator).** A price just under twice the old one goes in silent whatever the
  dollars: cabinets, 1 EA, $14,800 to $29,452: job cost +$14,652.00.
- **M4 (counter).** A total typed on a row of two slips past both rules when the yard's
  price is under the old one: closet shelving, 2 EA at $620, the yard's $560, 1120 typed:
  no note, +$1,000.00. A quantity q with the yard at r times the old price escapes whenever
  q x r is under 2.
- **M5 (estimator).** The same bad sheet brought in a second time says "the same as the job
  already has: 1" with no note and no job-cost line: a price once said becomes what the
  next is compared with. $310 to $600 to $1,160 to $2,250 over three sheets is never noted
  (+$15,520), though each reply's last line showed the move.
- **M6 (counter; no money moved).** "Unit price" empty with "Price" filled on two rows: set
  0, and the reply says "51 rows have no price: nothing is set for them", untrue of the
  sheet; "not read: the column "Price"" is the fifth of six lines.
- **Low.** A formula in the Quantity column with a saved figure is said as "what it last
  worked out to was read", though that column is not read. "$46/gal x 33 = $1,518" gets a
  garbled refusal. "7.00 ea" is refused for its small letters. "12 of them have Cedar Flats
  Lumber's earlier price; it stands" does not say 12 of what.

**What held.** The total note on doors, studs, paint, windows and weather barrier, each by
hand to the cent; the $1.00 limit exact (2479.00 and 2481.00 "about 8 times"; 2478.99 and
2481.01 the twice note); twice and half exact at 2x and 0.5x; "Unit price" over "Price" in
any capitals, also when "Unit price" holds the total; a formula with no figure saved named
by its row and not used, a saved figure read; the last line equal to `estimate` in every
case; text, a negative, 0, "7,00" and a wrong unit each refused by row; an honest sheet with
every row at 0.8 to 1.3 times gives no note, with and without a supplier; two suppliers in
turn each noted against the estimator's price.

**What the estimator would still want on the last line:** the change in dollars; the price
as well as the job cost; the biggest movers; a note on a row that had no earlier price; the
flag again when a sheet is brought in again.

## The notes, as written


Baseline (j.json, sixteen --assembled): Material ~$123,336.42; Job cost ~$356,685.21; PRICE ~$423,742.03.
quote.csv: 51 rows, columns What to quote,Quantity,Unit,Lines,How sure,Note,Work,Unit price. (No "Price" column; claim 3 needs a sheet with both.)

## Claim 1 (row total typed as unit price), CSV, no --supplier, --status Known --source "counter quote (made up)"
Note: `import prices` with no --status/--source on a quote sheet is REFUSED with "say how sure these prices are..." (rc 1). Fine.
- c1a doors 2480 (8 x 310): NOTE "Interior door, prehung: $2,480.00/EA is 8 times $310.00: it reads like the row's total; a unit price was wanted". Taken. Job cost 356,685.21 -> 374,045.21. Hand: 8 x (2480-310) = 17,360.00; 356,685.21+17,360 = 374,045.21 OK. PRICE 423,742.03 -> 444,365.71.
- c1b studs 2x6 2665 (389 x 6.85 = 2664.65): "is about 389 times $6.85" Taken. Hand: 389 x 2658.15 = 1,034,020.35; +356,685.21 = 1,390,705.56 OK (matches estimate). PRICE -> 1,652,158.21.
- c1c paint 1520 (33.0479 x 46 = 1520.20): "about 33.0479 times $46.00". Job cost -> 405,397.76. Hand 33.0479 x 1474 = 48,712.60 -> 405,397.81; program 0.05 lower (line quantities summed at more places than the sheet shows; not material).
- c1d windows 18360 (17x1080): "is 17 times". Hand 17 x 17,280 = 293,760 -> 650,445.21 OK.
- c1e weather barrier 438.18 (2.5039 x 175 = 438.1825): "is 2.5039 times" (no "about"; to the cent). Hand 2.5039 x 263.18 = 658.97 -> 357,344.18 OK.
All said once, all taken, last line equals estimate.
## Edges claim 1/2 (doors 8 EA @310; total 2480)
- 2500 -> "twice it or more" (not total note) - fair. 2480.99/2481.00/2479.00 -> "about 8 times"; 2481.01 and 2478.99 -> twice note. $1.00 inclusive. "$2,480.00" and "2,480" read as 2480 and noted. HELD.
- qty 1 (Cabinets 14800.50): no note, +$0.50. qty 2 (toilet acc. 840 = 2x420): total note "is 2 times" (true; one note). qty<1 vapor barrier 129.54 (0.381 roll): total note, one note (not also "half"). HELD.
- Double/half: studs 13.70 (=2x) noted, 13.69 silent; 3.425 (=half) noted, 3.43 silent, 3.42 noted. Cabinets 29600/7400 noted; HELD as stated.
- h8 Cabinets 29452 (1.99x): SILENT, job cost +14,652.00 (356,685.21 -> 371,337.21), PRICE 423,742.03 -> 441,148.60 (+17,406.57). By the rule, but a ratio-only rule lets a big-ticket row move $17k without a word. (M-candidate: design gap, not a broken claim.)
- h9 Cabinets 7548 (0.51x): silent, job cost -7,252.
## Supplier (--supplier)
- s1 Cedar Flats studs 2665: total note said (compared to $6.85, which is ALSO Cedar Flats' old price), taken into Cedar Flats' column; job cost "as it was" (true: estimator price stands). Extra line "NOTE: 12 of them have Cedar Flats Lumber (made up)'s earlier price; it stands" - "12 of them" unclear to a counter person/estimator (12 what? the estimator prices taken from Cedar Flats' list?). Wording, no money.
- s2/s4 new supplier Counter Yard: total note compares to the estimator's price (310, 6.85). True. Job cost as it was. HELD.
## Claim 3 (Price and Unit price both)
- b1 Unit price 312, Price 2496 on doors: Unit price read (+$16 = 8x2), "not read: the column "Price"". HELD.
- b3 Unit price 2480 (total), Price 312: Unit read, total note said. HELD.
- b2 Unit price EMPTY, Price filled on 2 rows (doors 2496, studs 7.00): set 0, "NOTE: 51 rows have no price: nothing is set for them", "not read: the column "Price"" buried 5th of 6 "not read" lines; rc 0; no job-cost line. "51 rows have no price" is untrue of the sheet (2 rows have a figure, in the column it chose not to read). No money moves wrongly (old prices stand) but the yard's quote is dropped and the reply does not say the Price column had figures. (counter/estimator, sure)
## Header spellings
- "unit price", "Unit Price", "UNIT PRICE", "Price", "Unit cost", "Each" alone: read as the unit price. HELD.
- "Unit price ($)" alone, "Price/EA" alone: REFUSED, rc 1, "this sheet to quote has no Unit price column: write the sheet again (export supplier) and send that one" - safe, but "has no Unit price column" is untrue to the counter person who sees "Unit price ($)".
- M? x1: "Unit price ($)"=312 AND "Price"=2496 (row total, 8 x 312) on doors: PRICE column read, unit column "not read". Door becomes $2,496.00/EA; only note "was $310.00/EA: twice it or more; check the unit". Job cost +17,488.00 (8 x 2186), PRICE 423,742.03 -> 444,517.77 (+20,775.74). Same with "Each"+"Price" (x2) and "Unit cost"+"Price" (x4). Claim 3 holds only for the exact words "Unit price". Not silent here, but the note does not say a total was likely read (8 x 312 = 2496 exactly).
## M1 candidate: totals on 2-count rows slip silently
- z1 Closet shelving (2 EA, est $620): yard's honest price $560 (made up), row total 1120 typed as unit price: NO note. "Closet shelving: $620.00/EA becomes $1,120.00/EA". Job cost 356,685.21 -> 357,685.21; hand 2 x (1120-620) = 1,000.00 OK; PRICE -> 424,930.03 (+1,188.00).
- z2 Toilet and bath acc. (2 EA, $420): yard $380, total 760 typed: NO note; hand 2 x 340 = 680 -> 357,365.21 OK; PRICE +807.84.
- Why: total test is quantity x OLD price (+-$1); ratio test is 2x. Any row of quantity q where the yard's real price r x old has q x r < 2 and r != 1 escapes both. Bigger: any 2-count big-ticket row.
## Claim 4 (xlsx formulas)
- f1 Stud 2x6 "=3.5*2", doors "=B27*312" no saved figure: "not used: 2 / row 9: Stud, 2x6: its price is a formula with no figure saved: open the workbook, save it, and bring it in again" (row 30 doors likewise; these are the workbook's own row numbers). set 0, job cost unchanged, no job-cost line. HELD.
- f2 same with saved figures 7 and 312: read; "2 cells hold a formula: what it last worked out to was read". +58.35+16 = 74.35 -> 356,759.56 OK. HELD.
- f3 doors =qty*310 saved 2480: read, total note said. HELD.
- f4 paint/cabinets formulas no figure: both named by row (19, 34), not used; studs set; last line right. HELD (3 rows total under claim 4: studs, doors, paint, cabinets).
- f7 cached "#DIV/0!": "its price, "#DIV/0!", is not a figure" not used. f8 cached 0: "$0.00 is not taken from a list as a price" not used. HELD.
- f5/f6 formula without figure in Quantity/Note cells: "1 cell holds a formula with no figure saved and was read as empty" (no row named; harmless: those columns are not read anyway).
- f9 Quantity cell "=B9*2" saved 99: reply says "1 cell holds a formula: what it last worked out to was read, not the formula" though the Quantity column is "not read". Slightly untrue; no money. (low)
## Text and odd figures (studs row, CSV)
- "7 dollars", "seven", "7e1", "7.00 ea", "6.5 (made up)": not used, named by row ("is not a figure; write a price as dollars, like $4.25/EA"). "7,00": comma-as-decimal named. "-7": "less than nothing". "0": "$0.00 is not taken from a list as a price". "7.00/LF": "bought by the EA and priced by the LF" not used. "$7.00/EA", "$ 7": read. "1,234": $1,234 with twice note. 0.01: half note. Same price 6.85: "still, where from now ...", "job cost is as it was". HELD.
- "7.00 ea" refused for lower-case unit: counter people write "ea" (low; safe).
- t14 "$46/gal x 33 = $1,518": "it is bought by the gal and priced by the gal x 33 = $1,518" - garbled message (low).
## Honest sheet
- hon: all 51 rows at 0.8x-1.3x (seed 7, made up): set 51, ZERO notes; job cost 356,685.21 -> 354,248.97 = estimate. With --supplier Counter Yard: zero notes, "job cost is as it was". HELD.
- A real 2.1x price reads "was $X/EA: twice it or more; check the unit": neutral, fair.
## Repeat / ratchet / suppliers
- Same bad sheet (doors 2480) brought in a second time: "set: 0 / the same as the job already has: 1", NO note, NO job-cost line. The bad price is now the baseline and nothing re-flags it. (estimator, sure)
- Ratchet: doors 310 -> 600 -> 1160 -> 2250 in three sheets, each under 2x: no note any time; job cost 356,685.21 -> 372,205.21 (+15,520). Each step's last line shows the move. (low: contrived)
- Counter Yard then Harlow, both doors 2480: each noted against the estimator's $310; job cost as it was; both columns carry $2,480 ($19,840 riding each). HELD.
## M2 candidate: no price before
- np: doors set to "price unknown" first (job cost 354,205.21, "8 lines left out of it"); sheet with doors 2480 (the row's total): "Interior door, prehung: $2,480.00/EA" - NO note; job cost -> 374,045.21 (+19,840 = 8 x 2480); PRICE 420,795.79 -> 444,365.71 (+23,569.92). Nothing to compare against, so no rule fires; a row the estimator left unpriced is exactly where the yard's figure is the only figure. (estimator, sure)
## Reading the reply as the estimator
- The last line (job cost before/after) is right in every case tried and equals `estimate`; it catches a $1M jump at a glance, but not a $1,000 one. It sits under 5-7 "not read" lines. Would want: the change in dollars and as a %, PRICE not only job cost, and the few materials that moved the most (doors +$17,360) beside it; a note on a row with no earlier price; the second bring-in of a flagged sheet to flag again.
- Exit code is 0 with notes; a script cannot tell a noted import from a clean one.
