# A bid comes back, judged the fifth time (cloud judge, 2026-12-25)

Built from the tip 5865870 (`tools/quiet.sh cargo build -p buildos`), command line only, invented job and names.

## Worst first

1. **Another tab is cut to its first row; the rest of his words are in no place at all** (silent loss; 4th judgment B4 / call 468 point 6 still open for tabs).
2. **Short scope words beside Bid by still pass** ("no paint", "w/o paint", "less tile"): the low bid reads as a plain like-for-like (B1 still open).
3. **A unit changed to SY prints a bid figure he never wrote** ($3,405.90, "$2,171.44 over").
4. **A second filled tab ("Revised") is not the one read**, its prices are gone, and nothing says which tab was read or how to read the other.
5. **Refusals that say the wrong thing** ("w/ above"; "Total,1100,plus tax").
6. **A deduct row among his rows stops the whole sheet.**
7. Ordinary price words refused with no word on what to write ("1.20 SF", "$33 each", "by GC").
8. A lump under "Total Price" or "Grand Total" is refused as "no Total".
9. to 11. Macintosh CSV; a "Qty" heading; no way to record the decision.

## Setup used (every command below runs on this)

    P=target/debug/buildos; A=(--status Assumed --source made-up); J=small.json
    $P new $J "Two made-up walls (not a real job)"
    $P level $J Main --elevation "0 ft" --height "9 ft" "${A[@]}"
    $P type $J wall Six --thickness "6 in" "${A[@]}"
    $P wall $J level-0002 type-0003 --points "0,0 24,0" --height "9 ft" "${A[@]}"
    $P wall $J level-0002 type-0003 --points "0,30 13,30" --height "9 ft" "${A[@]}"
    # Division 9 (line, then set unit_cost, cost-type): wall-0004 gypsum board $0.62/SF; hang and tape $64/hr at 40 SF/hr;
    # paint two coats $1.15/SF; wall-0005 gypsum board $0.62/SF; tile border 14 EA $31.  Division 16: wall-0004 5 receptacles $92.
    $P export subcontractor $J r9.csv --division 9        # and r9.xlsx; the Estimate is ~$1,234.46, 5 lines
    # "honest" = r9 with unit prices 0.70 1.75 1.20 0.70 33 and Bid by "Dana Birch" ($1,332.30)
    # "lump"   = r9 with 1100 beside Total and Bid by "Dana Birch"
    $P import bid w.json <sheet> --from Birch; $P bids w.json; $P show w.json bid-0006     # w.json: a fresh copy of small.json

## Part 1. The fourth judgment's findings, as call 468 ruled them

| finding | now | what was run and printed |
|---|---|---|
| A1 job changes the work after the bid | **closed** | `mark w.json wall-0004 demolish` (and existing, temporary), before and after the import, by the row and by one Total: `not like for like ... Work: his sheet new work, the job to demolish`, the same both ways |
| A2 text box | **closed** | openpyxl workbook + text box, and after LibreOffice; also a callout shape, grouped, in AlternateContent: `1 thing on his sheet not read: a text box on tab Scope: ...` |
| A3 picture, comment, chart tabs | **closed** | `a picture on tab Proposal letter`, `a comment on tab Exclusions: excludes painting`, `a chart on tab Excludes painting` |
| A4 struck / hidden row | **closed** | `1 row struck through or hidden, not counted: wall 1: Paint, two coats`; priced bid $1,073.10 |
| A5 words or currency in the format | **closed** | `0.00" labor only"`, `"$"#,##0" + tax"`, CA$, euro: each stops and says `write the figure plainly, in dollars`; dollar and accounting formats whole |
| B1 words in Bid by | **still open** | the judge's sentence is caught; shorter ones are not (finding 2) |
| B2 rows at a cent | **closed** | `next to nothing: wall 1: Paint, two coats, $0.01 against ~$248.40; ...` |
| B3 half/twice in `bids`; 1.100 | **closed** | said in `bids` at 0.02, 600, 2500; `1.100` stops |
| B4 "and 1 more" | **still open for tabs** | cells of the request are all named; another tab is not (finding 1) |
| H1 line in another division | **closed** | honest and lump stand, `+$97.84`, `-$134.46` |
| H2 words blame him | **closed** | after `measure w.json wall-0004 height "10 ft"`: `the job has 240 SF; his sheet says 216 SF`, ours ~$1,315.34, his $16.96 over |
| H3, H9 Good until; lump said once | **closed** | 30 days, 60 days, 30 days from date, end of January, a date with a time, none, none noted, n/a: all plain |
| H4 semicolon in the job name | **closed** | plain |
| H5 letters outside English | **closed** for the marked CSV and Windows text; Mac text marks (finding 9) |
| H6 letterhead, cover tab | **closed** as ruled | letterhead marks (left so), cover tab found and said (but see finding 1) |
| H8 | **closed** as ruled | `.70 per SF`, `0.70/SF`, `Unit Price ($)`, `sq ft`, rounded Amount taken; "216 SF" and "w/ above" still refused (479 owes them; finding 5 is their words) |
| H10 .ods | **closed** | `save it as XLSX or CSV`; .xls says the same |

## Part 2. The findings

### 1. Another tab is cut to its first row (silent loss). Seat: estimator.
Lump sheet as xlsx plus a tab "Exclusions", column A: `EXCLUSIONS`, `Painting and primer`, `Tile border`, `Permit fees`, `Price good only if awarded with Division 6`.
`import bid`, `bids` and `show` all print only:

    1 thing on his sheet not read: tab Exclusions: EXCLUSIONS (and 4 more rows)

`grep -i "primer\|permit\|awarded" w.json` finds nothing: the words are not kept either. Same for a cover tab (`tab Cover: Birch Finishes proposal (and 1 more row)`).
Expected: `show` names every row (call 468 point 6). A tab headed "Exclusions" is the commonest shape there is, so the estimator sees the heading and none of the exclusions.

### 2. "no paint" beside Bid by (a wrong comparison). Seat: estimator.
Request with Total 890 and Bid by one of: `Lee Dogwood, no paint`, `Lee Dogwood - w/o paint`, `Lee Dogwood, less tile`, `Lee, board not ours`. Each prints:

    Birch (bid-0006)       ~$890.00   -$344.46; Submitted

nothing under it. `Dana Birch plus tax` is caught. Expected: marked, as call 468 point 4. The rule is five words or a listed word; no, not, w/o, less, plus, add, extra are not listed.

### 3. A unit changed prints a figure he did not write (a wrong figure). Seat: both.
Honest sheet; paint row Unit `SY`, Unit price `10.80` (216 SF is 24 SY: he means $259.20).

    Birch (bid-0006)     ~$3,405.90   not like for like; Submitted
        1 row not at the job's quantity: wall 1: Paint, two coats: the job has 216 SF; his sheet says 216 SY
        his 5 priced rows come to $3,405.90, the Estimate for those same rows ~$1,234.46: $2,171.44 over

The program multiplied his per-SY price by our SF figure and calls the sum his bid. It is marked, but the dollars are not his. Expected: the sheet stopped (as a price "/SY" is), or that row not counted. "quantity" is also not what differs; the unit is.

### 4. A "Revised" tab (silent loss). Seat: both.
The program's workbook filled, the tab copied to "Revised" with lower prices (0.50 1.50 1.00 0.50 30; by hand $1,126.50), saved with either tab in front:

    his bid: $1,332.30, the sum of 5 rows
    ... tab Revised: Two made-up walls (not a real job): bid request (and 16 more rows)

The old price is taken, the revised one is nowhere, nothing says the tab read was "Scope", that "Revised" is a second filled request, or that `--sheet Revised` reads it. Expected: stop and ask which tab, or say all three.

### 5. Refusals that say the wrong thing. Seat: sub and estimator.
a. `w/ above` under Quantity or Amount:

    row 5: wall 1: Gypsum board 5/8 in: its Quantity, "w/ above" is a price per above, and this is priced per ; a price does not carry from one unit to another

(blank unit, and it is not a price per anything). Under Unit price: `"w/ above" is a price per above, and this is priced per SF`; `w/ hang`, `incl w/ above` the same.
b. `Total,1100,plus tax` or `Total,1100,labor only`:

    row 11: more than one figure for his Total: keep one

There is one figure and some words. Expected: name the words and say where to put them (Includes or Excludes).

### 6. A deduct among the rows (refusal of an honest sheet). Seat: sub.
Honest sheet, a row inserted under the last priced one: Scope `Alternate 1: delete tile border, deduct`, Amount `-434`.

    row 10: Alternate 1: delete tile border, deduct: its Amount, "-434" is under zero

Nothing comes in, and nothing says where a deduct goes (under the rows it is taken and said). The same words at the foot come in, marked.

### 7. Price words refused (refusal). Seat: sub.
In a Unit price cell each stops with `"<words>" is not a figure`: `1.20 SF`, `$1.20 SF`, `1.20 sq. ft.`, `1.20 psf`, `@ 1.20`, `33 each`, `33 ea.`, `LS 260`, `by GC`, `by owner`, `included above`, `incl. in tape`, `no bid`, `exclude`, `not incl`, `0 NIC`.
Taken: `1.20/SF`, `$33.00/ea`, `33 per each`, `NIC`, `by others`, `excluded`. The message never says to write the number alone, or NIC, or incl; a sub cannot guess that "by others" works and "by GC" does not.

### 8. A lump under another name (refusal). Seat: sub.
The empty request with one added foot row `Total Price,1100` (also `Grand Total`, `Bid Total`, `Total Bid Price`, `Our price`, `Lump Sum Bid`, `Total (materials and labor)`):

    nothing is filled in: no row is priced and there is no Total; not read: Total Price 1100

It was filled in. Expected: "write it beside Total". Likewise a heading `Unit price` changed to `Price` or `Unit cost` with every row priced: `nothing is filled in ...`, without saying the Unit price column was renamed.

### 9. Macintosh CSV (a word; a false mark). Seat: sub.
Job name "Peña cottage – 2½ story (made up)", a line "Backer board ½ in × 3 ft", our CSV re-encoded to Mac Roman (simulated; no Excel for Mac here):

    1 row the job no longer asks for: wall-0005 "Backer board ? in ? 3 ft"
    differs from the job now: his sheet Pe–a cottage Ð 2? story (made up): bid request, the job ...

His untouched rows are read as gone. The marked CSV (UTF-8) and Windows text are whole; UTF-16 is stopped in clear words.

### 10. A heading "Qty" (nuisance). Seat: sub.
`Quantity` renamed `Qty` on the honest CSV: `a Unit price, and no quantity to work it by: write the Amount`. The quantity is there, under Qty. Say the column was renamed.

### 11. The estimator cannot record what he decided (nuisance). Seat: estimator.
`set w.json bid-0006 status Accepted --status Known --source me` -> `"status" is not a field that can be set on bid-0006; an element takes pitch, height, ...`. `remove` is all there is.

## What held

The honest sheet by the row and by one Total (CSV, xlsx, xlsm, accounting-format CSV), a line in another division, the work marked after the bid, a measured wall after the bid, a line with no price of ours (`6 lines, 1 not in that figure`; marked), text boxes and shapes however nested, format words and currencies, struck and hidden rows, an autofilter's hidden row.

## Not run

No real Excel. No cargo test, gates, check.sh, window or `demos/bids.sh`. No `--system` or uncut request, no allowance, not the sample house (the fourth judge did it). Hidden columns, white text, part-struck cells: owed by 479, not retried.
