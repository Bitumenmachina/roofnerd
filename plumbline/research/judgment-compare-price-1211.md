# Judgment: each alternate's price on the compare (call 318), commit 0271792

Judge's notes, written as I go. Program: scratchpad/318/bin2/plumbline (frozen). Jobs: scratchpad/318/judge/ (made up).

## Part 1: command line

Read: demos/options.md, DECISIONS.md call 318, demos/options.sh 5b, view.rs price_needs / options / estimate's price.
Code note: the compare's price is `e.price` from `view::estimate` (one arithmetic); price_needs only names what is missing.
The estimate puts a note on the price when the job cost leaves lines out ("it is the price of the lines in the job cost, not of the job"); the compare's OptionFigure::Is drops that note. To be tested.

### Runs (jobs in scratchpad/318/judge/, made by jscripts/mk.sh: a 20x16 box, walls $10/SF div 6, floor $5/SF div 9)

Job cost by hand: walls 2*(20+16)*9 = 648 SF * $10 = $6,480.00; floor 19.5*15.5 = 302.25 SF * $5 = $1,511.25; job cost $7,991.25. Program agrees (Known in k.json, ~ in a.json where walls/room are Assumed).

| case | by hand | compare | estimate | ok |
|---|---|---|---|---|
| OH 10, P 8, Known (k1) | OH 799.125 -> 799.13 (half up); 8,790.38 * 8% = 703.2304 -> 703.23; price 9,493.61 | $9,493.61 | $9,493.61 | yes (half cent rounds up, same in both) |
| OH 0, P 0 (k0) | price = job cost 7,991.25, Known zero entered | $7,991.25 | $7,991.25 | yes: entered 0 is a real 0, not the silent kind |
| OH 100, P 100 (k100) | 15,982.50 * 2 = 31,965.00 | $31,965.00 | same | yes |
| OH 7.5, P 12.25 (kd) | 599.34375 -> 599.34; 8,590.59 * 12.25% = 1,052.347 -> 1,052.35; 9,642.94 | $9,642.94 | same | yes |
| OH 0.005, P 33.333 (kfrac) | 0.40; 7,991.65*.33333 = 2,663.857 -> 2,663.86; 10,655.51 | $10,655.51 | same | yes |
| OH 1000, P 1000 (kmax) | 7,991.25*11*11 = 966,941.25 | $966,941.25 | same | yes |
| OH -10 | refused: "has to be a percentage from 0 to 1000" | - | - | yes |
| Assumed job cost, Known markup (a1) | ~ | ~$9,493.61 | ~$9,493.61 | yes |
| Known job cost, Assumed markup (kas) | ~ | ~$9,493.61 | same | yes |
| OH only (koh) | needs profit | "needs profit" | no figure / profit not known (not entered) | yes |
| P only (kpr) | needs overhead | "needs overhead" | yes | yes |
| P entered unknown, OH 10 (kunk) | no figure (call 318 pt 3) | "no figure" | "profit is not known (made-up: not settled)" | as decided; see F3 |
| OH entered unknown, P never entered (kunk2) | ? | "no figure" | | see F3 |
| empty job, markup entered (e1) | no figure | "no figure", diff not worked | | yes |
| flooring left out, OH10 P8 (klo) | 6,480 * 1.1 = 7,128 * 1.08 = 7,698.24 | ~$7,698.24, nothing on the row says it is partial | ~$7,698.24 + "! it leaves out 1 line ... not of the job" | F1 |
| allowance only, $40/SF on 109.25 SF, OH 12.5, P 10 (al1) | 4,370; 546.25; 4,916.25*10% = 491.625 -> 491.63; 5,407.88 | ~$5,407.88 | same | yes |
| reversed (kd vs k1, k1 vs kd) | -149.33 / +149.33 | yes | | yes |
| same file twice | same | "same" | | yes |
| three jobs, middle needs markup | last less first worked | +$149.33 | | yes, as for other rows |
| three jobs, last needs markup | not worked | "not worked" | | yes |
| other rows with/without markup (k,a vs k1,a1) | unchanged | diff empty | | yes |
| files byte for byte after every options run (sha256 of all 20 jobs) | unchanged | unchanged | | yes |

No case gave $0.00 where nothing was entered, the job cost where markup was missing, or a Known mark over an Assumed base.

### Findings, command line

**F1 (should fix; close to a block, the lead to weigh).** A price over a job cost that leaves a line out is given on the compare as a plain figure, and the difference is worked from it as if it were the change in price between the alternates.
How: `cp k1.json klo.json; plumbline set klo.json room-0008 unit_cost unknown --line "Flooring" --status Unknown --source "..."; plumbline options k1.json klo.json`:
```
job cost                  $7,991.25   ~$6,480.00   -$1,511.25
left out of the job cost       none       1 line      +1 line
price                     $9,493.61   ~$7,698.24   -$1,795.37
```
`plumbline estimate klo.json` puts "! it leaves out 1 line, named below: it is the price of the lines in the job cost, not of the job" under the same PRICE. The compare takes `e.price.value` and drops that note (`view::options`, `OptionFigure::Is(x, e.price.status)`). The only word is the row above, and it names the job cost, not the price. The figure is correct for what is in it, and it carries the "~" mark, but on the row an owner is quoted from, nothing on that row says the price is not the price of the job. The -$1,795.37 is in fact the unpriced flooring plus markup on it. The rule says "A total that leaves something out says what it left out." The job cost row has had this since call 157 and was accepted because of the "left out" row; the price is a second total over the same gap, and the row's name ("left out of the job cost") does not cover it. Suggest: the price cell reads as the partial job cost's does, or the row "left out of the job cost" becomes "left out of the job cost and price", or the price difference is "not worked" while lines are left out. The window was not pictured in this state.

**F2 (small).** A price with no figure because a percentage was *entered as not known* reads "no figure" (window: "Unknown"), the same as an empty job, with no reason given on the compare. Case kunk2 (overhead entered unknown, profit never entered) also reads "no figure", although profit is still a box nobody has typed into, so the row does not say everything the price waits on. This is what call 318 point 3 decided. Noted for the seats: the estimator sees "Unknown" under a job that has a job cost and markup half entered and has to open the Estimate tab to find out why.

**F3 (small, came before this piece).** "walls, existing to remain  none  none  not worked", where "left out of the job cost  none  none  same": two rows where both alternates have none get different differences. Not this piece's row. Recorded only.

No figure was wrong. Half cents round up (799.125 -> 799.13, 491.625 -> 491.63), and the estimate rounds them the same way every time. The marks were right in every case I tried. No file changed.

## Part 2: the pictures

03: two jobs (Addition 12 ft and a copy, B), the same figures. 04: three jobs. 05: the picker only, with no table, so nothing on the price. 06: Addition 12 ft against 16 ft. In every table, price reads "needs markup" in red under each job, with "not worked" as the difference. Nothing is cut at the side of a cell in 03, 04 or 06. The heading "Addition 12 ft (addition-12-ft) less Addition 12 ft (addition-12)" in 04 wraps to three lines of small type, and all of it can be read.

### The builder (quoting one of these alternates to an owner)
- **W1 (should fix), 03/04/06:** "needs markup" says what is missing, and a builder understands it at once. But nothing in the table or under it says where markup is entered, and there is no step from the cell to the overhead and profit on the Estimate tab. He has to know already that it is on the Estimate tab.
- **W2 (should fix), all three:** the same thing has three names across the screens: "needs markup" on the compare, "needs overhead and profit" on the Estimate tab and the command line, "needs both" in the Recap. CLAUDE.md says "One thing has one word on every screen." Call 318 point 5 knows this and puts it off to V4d. Recorded so it is not lost.
- No picture shows the price row with a figure in it (markup entered). He cannot see what the quote looks like on this table, and whether "~$966,941.25"-wide figures fit is not shown (the evidence for the window covers only the "needs" state). Should fix, as missing evidence: one picture with markup entered on one job and not on the other (the cases of demos/options.md 3 and 4).

### The estimator (has entered the lines, not yet markup)
- 03/04/06: she reads "needs markup" correctly and knows it is overhead and profit. Like the builder, she is not told where to enter it (W1).
- The red is the Unknown colour, and the key above the table ("~ Assumed ? Unknown (no mark) Known") gives marks but not colours. She can trust it: it never shows a figure she did not enter.
- The price row comes under "left out of the job cost". With every job at "None" that is fine. With a line left out (F1), she would see a price figure with nothing on its own row; she knows better, but the sheet she sends on will not say it.

### The homeowner (across a kitchen counter)
- **W3 (should fix), 06:** two bold rows of money, "job cost ~$5,777.00 / ~$7,137.00" and "price needs markup". The only dollar figures in bold are the job cost. He takes ~$7,137.00 as what the 16 ft addition costs him. Nothing tells him the job cost is the builder's cost and not what he pays. "needs markup" in red reads to him as something wrong, or as the builder's markup still to be added on top (which is true, but it is not said). The "~" before each figure is explained only by a small grey key above the table. In the builder's hands this is acceptable, since the builder is the one who explains. Shown alone, it is not.
- "not worked" (difference) is not a homeowner's phrase. It came before this piece. Small.
- File names in brackets, "(addition-12-ft-b)", in 04 read as a computer's. They came before this piece. Small.

### The architect (asked for the alternates)
- 06: he finds the difference he asked for on job cost (+$1,360.00), by division and by area. Price "not worked" tells him the cost of the alternate to the owner is not settled yet. That is clear enough. "Not worked" is not his word ("not priced" or "pending" would be). Small, and it came before this piece.
- 04: with three columns, two of them titled "Addition 12 ft", he can tell them apart only by the file names in brackets. This came before this piece. Small.

## Count

Blocks: 0
Should fix: 5 (F1 partial price with no word on its row; W1 where markup is entered; W2 one thing, three words; W3 job cost read as the price by a homeowner; no picture of the row with a figure)
Small: 5 (F2 "no figure" with no reason; F3 none/none difference; "not worked" wording; file-name slugs in headings; the red read as an error by a homeowner)

Does anything stand in the way of accepting the piece? No figure is wrong, and every price agrees to the cent with `plumbline estimate`. F1 is the one to weigh before accepting: a price over a job cost that leaves lines out is shown, with its difference worked, and nothing on its row says it is not the price of the job. The estimate says that with "!", and the compare drops it.

## Second reading (commit f0224a4, program scratchpad/318/bin3/plumbline; pictures pics5/11-sheet.png and pics5/04-sheet.png)

### Command line
- F1 case, `options k1.json klo.json`: the rows are now job cost $7,991.25 / ~$6,480.00 / -$1,511.25; price $9,493.61 / ~$7,698.24 / -$1,795.37; **left out of job cost and price** none / 1 line / +1 line. The count stands directly under the price and names it. The figures are unchanged and still equal `plumbline estimate` (9,493.61; ~7,698.24; and kd 9,642.94, al1 ~5,407.88, kfrac 10,655.51 also unchanged).
- Reversed (klo then k1): +$1,511.25, +$1,795.37, -1 line. Right.
- Three jobs, with the empty one last: price "no figure", not worked; left out none/1 line/none, "same" (last against first, both none). Right as the rule stands.
- Empty against empty with markup: no figure, no figure, not worked; none, none, same.
- al, al1, kunk: "needs overhead and profit", ~$5,407.88, "no figure"; none x3. Right.
- Every other row unmoved: I diffed bin2 against bin3 on `options k.json a.json`. The only changes are column padding (the new label is wider) and the left-out row renamed and moved under the price. No figure moved.
- Files: sha256 of every job before and after all the bin3 runs is the same.

### Does the mend answer F1 for a builder quoting from the price row?
Yes, for anyone who reads the table: the line under the price now says "1 line" and names the price. What is left (small, not a block): the price's own cell still shows a bare "~$7,698.24", and the difference -$1,795.37 is still worked over a partial price. It reads as a real difference between alternates unless the next row is read. The job cost row has always done this (call 157), so it is consistent. I count F1 as **answered**. One residual, small: there is no window picture of the left-out case, so "1 line" under a priced figure is shown only at the command line.

### Pictures
**11-sheet.png** (this job with overhead 10 and profit 8 typed, against Addition 16 ft with neither): price ~$6,863.08 against "needs markup" (red), with the difference "not worked". ~$6,863.08 matches the hand figure in demos/options.md (5,777.00 + 577.70 + 508.38). Under it, "left out of job cost and price  None  None  same". Nothing is cut. **04-sheet.png** (three jobs): "needs markup" x3, then "left out of job cost and price  None x3  same". The label fits its column, and nothing is cut.

- **Builder:** 11 is what he quotes from. The 12 ft price is there, with its ~, and he can see that the 16 ft one still needs markup. The row under it tells him the price leaves nothing out. "left out of job cost and price" reads rightly. W1 stands: nothing says where markup is typed.
- **Estimator:** 11 shows her the markup took on one job and not the other, and she can see what to do next. She reads the new row's name rightly. In 11 the ~ on ~$6,863.08 is right: the job cost is Assumed.
- **Homeowner:** in 11 he now sees a price, ~$6,863.08, which is better. But the price is in regular-weight figures like the job cost, and the job cost (~$5,777.00) still comes first. Nothing tells him which of the two he pays, so W3 stands. "left out of job cost and price: None" reads to him as "nothing missing", which is right. In 11 the price difference "not worked" sits beside a figure, and he does not know why there is no difference (W3, and the "not worked" wording, stand).
- **Architect:** in 11 he can see that one alternate is priced and the other is not, and he understands why the difference is not worked. The new row's name is clear to him.

Nothing on either picture is cut, wrong or newly misleading. The renamed row is two words longer and still fits.

### Second count
- Answered: F1 (the count now stands under the price and names it); the missing picture (11 shows a figure beside "needs markup").
- Still stands: W1 (where markup is entered), W2 (three words for one thing), W3 (the homeowner cannot tell job cost from price): 3 should fix. The 5 small from the first reading stand.
- New: 1 small. The price difference is still worked over a partial job cost, and there is no window picture of that case.
- Blocks: 0. Nothing stands in the way of accepting the piece.
