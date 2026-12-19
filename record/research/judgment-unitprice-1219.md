# The unit price on the yard's sheet, from the counter and from the estimator's desk (2026-12-19)

A judge that did not build it (Opus), on the program of 3c71ca8c (contract 410Y as
merged), the sample house of `sixteen --assembled`. Ruled in call 413. Its notes are
below as it wrote them; every name and price in them is made up.

# Judge 410 notes (counter / estimator)

## Baseline (buildos sixteen j.json --assembled)
- estimate: Material ~$127,243.50 (344 lines); Job cost ~$337,007.53; OH 10% ~$33,700.75; Profit 8% ~$29,656.66 "on cost and overhead"; PRICE ~$400,364.94
- Note: `estimate` last 15 lines are NOT the recap: the tail is "? North Fork Millwork leaves out ..." rows (supplier side-by-side gaps). Recap is mid-file ("THE RECAP", line ~1244 of 2334). Brief said last 15 lines; not so.
- Profit by hand: (337,007.53 + 33,700.75) x 0.08 = 370,708.28 x 0.08 = 29,656.66. Right. PRICE sum 400,364.94 right. Says "on cost and overhead": clear.

## Step 2: the yard's sheet (quote.csv / quote.xlsx), new things only
- Headings: What to quote, Quantity, Unit, Lines, How sure, Note, Work, Unit price. "Unit price" sits after "Unit" 6 columns away (Lines/How sure/Note/Work between). Per what: readable only by looking back at Unit column; heading does not say "per Unit" or "$/unit". Moderately clear.
- Fractional order units still on the sheet: Vapor barrier 0.381 roll, Weather barrier 2.5039 roll, Underlayment 1.4088 roll, Paint 22.4683 gal, Bar #4 510.352 lb, Header 198.36 LF. A yard sells whole rolls/gallons; counter cannot quote 0.381 roll as an order.
- Can't quote: Cabinets / Kitchen appliances / Countertops / Laundry appliances / Toilet and bath accessories / Closet shelving at "1 EA" or "2 EA" with no spec; "Header" in LF with no size; "Plate, 2x6" by the "piece" with no length; "Window unit 17 EA" no sizes; "Door hardware 9 EA" no type.

## Step 3: honest fill (f1.csv, 7 rows priced, made up)
- `import prices a1.json f1.csv --supplier "Counter Yard (made up)"` WITHOUT --status/--source: REFUSED: "say how sure these prices are and where they came from (--status, --source): the list has no columns for it". The program's own sheet cannot come back without two flags the counter person would not know. (estimator seat; low money, friction)
- with `--status Known --source quote-made-up`: set 7, each "... which Counter Yard (made up) had not quoted"; Material unchanged (supplier column only, as it should); side-by-side gains Counter Yard column: 84 of 344 lines. Import does NOT say the job cost before/after (the `set ... price` verb does).
- without --supplier: 7 lines "X: $old becomes $new"; Material 127,243.50 -> 126,348.51 (-894.99). By hand: 0.381x20 + 389x0.35 + 198.36x0.15 + 84x1.40 + 163x0.30 + 22.4683x2 + 17x30 = 7.62+136.15+29.75+117.60+48.90+44.94+510.00 = 894.96; 3c difference is per-line rounding. Held.
- the estimator's price that was "Cedar Flats Lumber's price list" gets silently replaced by the sheet without a supplier name: the overwritten prices' source is said only as old/new values, not that it was another yard's price.

## Step 4a: total typed as unit price (each on a fresh copy; `cp j.json t.json; buildos import prices t.json t.csv --status Known --source made-up`)
Baseline Material 127,243.50 / PRICE 400,364.94.
- Stud 2x6 (389 EA, $6.85) "2664.65": NOTE "is 389 times $6.85: it reads like the row's total; a unit price was wanted". Taken. Material 1,161,127.70 (+1,033,884.20). Hand: (2664.65-6.85) x 389 = 2657.80 x 389 = 1,033,884.20. Exact. Said once. HELD.
- "2,664.65" same note, same. HELD.
- "2664.66" (a cent off) and "2665" (rounded): NOTE "ten times it or more; check the unit". Said, taken. HELD (other note catches it).
- Paint (22.4683 gal, $46) "1033.54": total note; Material 149,431.83 (+22,188.33). Hand: 987.54 x 22.4683 = 22,188.34 (1c line rounding). HELD. "1034": ten-times note. HELD.
- Vapor barrier (0.381 roll, $340) "129.54": total note; Material -80.19. Hand: -210.46 x 0.381 = -80.19. HELD. "130": NO WORD, $340 -> $130 (-62%), -$80.01. Small money.
- Weather barrier (2.5039 roll) "438.18": total note, HELD. "438": NO WORD, $175 -> $438, +$658.52 Material.
- Underlayment "134" (1.4088 x 95 = 133.84 rounded): NO WORD, +$54.94.
- Cabinets (1 EA) "14800": "still, now Known (made-up)". Nothing moves. HELD (a total on a qty-1 row is the unit price).

### C1 (estimator; HIGH money; sure) rounded row total on a row of fewer than 10 is taken WITHOUT A WORD
- Interior door, prehung, 8 EA, $310: typed "2500" (8 x 310 = 2480, rounded to the counter's habit): program says only "Interior door, prehung: $310.00/EA becomes $2,500.00/EA". No note. Material 127,243.50 -> 144,763.50 (+17,520.00 = 8 x 2,190); PRICE 400,364.94 -> 421,178.70 (+20,813.76).
- "2480.50" (total off by 50c): also silent, +17,396.
- Door hardware 9 EA $145, "1300" (total 1305 rounded): silent, Material +10,395.00, PRICE +12,349.26.
- Casing and trim at the door 9 EA $88, "790": silent, +6,318. Closet shelving 2 EA "1250": silent +1,260. Downspout 4 EA "256.50": silent +770. Toilet/bath acc 2 EA "850": silent +860.
- Why: the "row's total" check matches only the exact total; the "ten times" check needs >=10x; a row with qty 2-9 whose total is typed rounded falls between both (ratio 2x-9.9x). A 2,500 door each is not unbelievable so the program cannot know, but it knew the old price was $310 and the new is 8x it and ~= qty x old.

## Step 4b: magnitudes and odd text (Stud 2x6, 389 EA, $6.85 unless said)
- "68.50": ten-times NOTE, taken, Material 151,225.35 (+23,981.85 = 61.65 x 389). HELD.
- "0.685": tenth NOTE, taken, -2,398.17. HELD. "685": ten-times NOTE, Material 391,043.85 (+263,800.35 = 678.15 x 389 exact). HELD.
### C2 (estimator; MID money; sure) 9.9x goes in silent: "67.82" -> "$6.85/EA becomes $67.82/EA", no note; Material 150,960.83 (+23,717.33; hand 60.97 x 389 = 23,717.33); PRICE +28,176.20. The brief's 9.9x case: silent by design of the 10x line, but a 9.9x jump on a stud is never a real quote.
### C3 (estimator; LOW-MID; sure) a decimal slip rounded to the cent dodges the tenth check: true tenth of 6.85 is 0.685; a counter writes cents, "0.69" -> silent, Material -2,396.24 (hand (0.69-6.85) x 389 = -2,396.24). "0.70" silent too. Any price whose last cent is odd, slipped and rounded up, escapes (e.g. $4.15 -> 0.42).
- "0": not used, "$0.00 is not taken from a list as a price; a price of nothing is set by its name, on purpose". HELD.
- "-6.85": not used, "less than nothing". HELD. "call": not used, "not a figure; write a price as dollars, like $4.25/EA". HELD.
- "$4.25 SF" (Lap siding): not used, "not a figure ... like $4.25/SF". HELD (refused, said). "6.50 EA": same refusal; a counter writes this often; it is refused not misread. HELD.
- "4.25/SF" on Vapor barrier (roll): not used, "it is bought by the roll and priced by the SF". HELD. "6.85/LF" on stud: same. HELD.
- "4,25": not used, "has a comma that does not part thousands; if it is the decimal mark, write a point (9.05)". HELD (odd example "9.05" not 4.25).
- "1,204.50" Window unit: taken as 1,204.50; +2,116.50 = 124.50 x 17. HELD. "$6.50": taken. HELD.
- Refused rows do not stop the rest; each refusal named by row. HELD.

## Step 4c (fresh copies; base fill Stud 6.50, Paint 44.00 unless said)
- Same sheet twice: 2nd time "set: 0 / the same as the job already has: 2". Money same. HELD.
- Yard A then Yard B (--supplier): both kept as own columns in price list, estimator price untouched, Material unchanged. HELD.
- Supplier import of a row total (Stud 2664.65 for Yard A): NOTE said (against estimator's $6.85), taken into Yard A's column. Job money unmoved. HELD.
- Quantity column deleted / renamed "Qty": prices read, "not read: the column Qty". HELD.
### C4 (counter/estimator; LOW money; sure) the yard changes a quantity (Stud 389 -> 400) and nothing is said: only the standing line `not read: the column "Quantity"`. The yard's quote is now for a different count than the job holds and the program does not say the two differ. Price taken per EA, so job money right; the yard's total and the job's will not agree.
- Heading "Price" (older sheet): read as the price column, same result. HELD.
### C5 (estimator; can be HIGH; sure) both "Unit price" and "Price" columns: the program reads "Price" and drops "Unit price", saying only `not read: the column "Unit price"` among 4 other "not read" lines. In my test, Unit price held Stud 6.50 and Paint 44.00; Price held a stud total 2664.65. Result: Paint's 44.00 lost (no per-row word), stud set to 2,664.65 (total note did fire). A sheet where the yard added its own "Price" column (e.g. extended price/total) next to "Unit price" would have every unit price dropped in favour of its totals; the totals-note fires only on exact totals (see C1).
- Rows reversed: same prices set. HELD.
- One row twice with 6.50 and 7.40: neither used, both rows named. HELD.
- A row for a material the job has not: "the job has no material called ..." not used. HELD.

## Step 4d xlsx (openpyxl)
- Numbers filled: set, same as CSV. HELD. Number typed as text "6.50": taken as 6.50. HELD. Total 2664.65 in xlsx: total note. HELD.
### C6 (estimator; LOW-MID; fairly sure) a formula in the price cell with no saved result (as openpyxl writes it; also a sheet saved by a program that does not recalc): "set: 0", the row is folded into "NOTE: 52 rows have no price" and the line says "1 cell holds a formula: what it last worked out to was read, not the formula" - untrue here, nothing was read, and the row is not named. The yard's quote for that row is dropped and the job keeps the old price. (With Excel-saved cached values it would read the value; not tested, no Excel.)
- Yard adds its own column "Amount"/"Total"/"Ext. price"/"Extended price"/"Price each"/"Unit cost"/"Cost": each "not read", Unit price used. HELD. Only "Price" competes (C5).

## Step 5: hand checks of notes (all said once, price taken)
1. Stud 2664.65: (2664.65-6.85) x 389 = 1,033,884.20 = Material delta. exact.
2. Paint 1033.54: (1033.54-46) x 22.4683 = 22,188.34; delta 22,188.33 (line rounding).
3. Vapor barrier 129.54: (129.54-340) x 0.381 = -80.19; delta -80.19.
4. Door hardware 1305 + Interior door 2480 (both total notes): 9 x 1160 + 8 x 2170 = 10,440 + 17,360 = 27,800; delta 155,043.50-127,243.50 = 27,800.00. exact.
5. Stud 685 (ten-times note): 678.15 x 389 = 263,800.35; delta exact.
- Notes are true; each said once; price taken not refused. In supplier mode notes compare against the estimator's price ("was $46.00/gal") - fine.

## Step 7: profit row: "Profit at 8.00 % ~$29,656.66 on cost and overhead"; (337,007.53+33,700.75) x 8% = 29,656.66. Right and says its base. HELD.
