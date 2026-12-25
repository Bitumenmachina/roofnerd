# A bid comes back, judged the fourth time (cloud judge, 2026-12-25)

As it arrived, whole. The judge applied hand-back 440S1d to its own copy on c4199a5d and put over 200 sheets through it. What is decided is call 468.

```
JUDGE OF CONTRACT 440S1d (the bid, his sheet the request cell for cell): REPORT, one part

COMMIT: c4199a5d, branch checkout as found. record/handoff/diffs/440S1d.diff applied with git apply --3way: ten files, every one "applied cleanly", no conflict. Built by tools/quiet.sh cargo build -p buildos, 5 min 55 s, no error. The README's apt and rustup steps were not run (the machine had both). Nothing committed, pushed or branched.

THE SMALL JOB (all sheets below unless said). Level 9 ft; wall 1 24 ft x 9 ft = 216 SF; wall 2 13 ft x 9 ft = 117 SF. Division 9: wall 1 "Gypsum board 5/8 in" net_area $0.62/SF, "Hang and tape" net_area $64/hr at 40 SF/hr, "Paint, two coats" net_area $1.15/SF; wall 2 "Gypsum board 5/8 in" net_area $0.62/SF, "Tile border" 14 EA at $31. Division 16: wall 1 "Receptacles" 5 EA at $92. By hand: 133.92 + 345.60 + 248.40 + 72.54 + 434.00 = 1,234.46; Division 16 460.00. Program: ~$1,234.46 5 lines, ~$460.00 1 line. The request is `export subcontractor job r9.csv|r9.xlsx --division 9`. "The lump sheet" below is that request with Total 1100 and Bid by "Dana Birch" and nothing else. A plain lump lists as:
  Birch Finishes (bid-0006)     ~$1,100.00   -$134.46; Submitted
"PLAIN" below means exactly that line in `bids`, with no "not like for like".

PART 1. THE THIRD JUDGE'S FIVE WAYS
1. Second tab "Exclusions" with words in a cell (visible, hidden, very hidden): SAID and marked, all three ("tab Exclusions: Excludes painting").
2. "NOT INCLUDED" typed over the paint row's Where, Scope, How sure, Note, Work, Division, System: SAID and marked, each with its place. Over Unit: marked as "not at the job's quantity". Over Quantity: STOPPED, row named.
3. Count line rewritten "1 other line, painting excluded, is not in this list": SAID and marked.
4. A second Bid by row, and a third cell beside Bid by, "price is labor only": SAID and marked. The same words in Bid by's ONE cell: STILL THROUGH (B1 below).
5. Good until "price subject to material escalation", Date "labor only": SAID and marked. Includes "labor only": PLAIN, with "includes: labor only" under it, as call 454 rules.

PART 2. STILL OR NEWLY THROUGH, WORST FIRST

A1. The job turns the work into something else after the bid is in, and the bid stays whole. NEW.
 Made: bring in the honest priced sheet, or the lump sheet; then `mark job wall-0004 demolish --keep --status Known --source "R. Oak on site"`. The same with `existing` and `temporary`.
 `bids` then: the priced sheet "~$1,332.30   +$97.84; Submitted", the lump "~$1,100.00   -$134.46; Submitted". Nothing under either.
 The SAME two sheets brought in AFTER the mark: "not like for like; 3 things on his sheet not read: wall 1, Gypsum board 5/8 in, Work: new work; wall 1, Hang and tape, Work: new work; wall 1, Paint, two coats, Work: new work".
 Misled: he bid new board on a new wall; the job now has the wall coming down; the table still gives a plain difference. The list only looks again at lines gone, lines added, and quantity or unit. Where, How sure, Note, Work, Division and the count line are looked at once, at the reading. One job and one sheet give two answers by the order of two commands. I saw the same split with How sure (the paint quantity typed in with a source: marked if the change came first, plain if the bid came first).

A2. Words in a text box on the request's own tab. NEW.
 Made: the lump sheet as xlsx (the program's own workbook filled with openpyxl), with a drawing text box over rows 12 to 16 reading "Our price EXCLUDES painting and tile". Tried as made, and again after LibreOffice opened and saved it (the box was still in the file).
 Reply in full, both times:
   bid-0006: Birch Finishes, on Division 9, Finishes: Submitted
     his bid: $1,100.00, his Total; Assumed (Birch Finishes, typed on our bid request (tb.xlsx))
     rows priced: 0; Not priced: 5 (wall 1: Gypsum board 5/8 in; wall 1: Hang and tape; wall 1: Paint, two coats; wall 2: Gypsum board 5/8 in; wall 2: Tile border)
     the Estimate: ~$1,234.46, 5 lines; his bid is $134.46 under
     bid by: Dana Birch
     not read: how its cells are shown (dollar signs, decimals, color, bold) was not read: a cell is the figure in it
     comments on cells, page footers and a tab's name are not read
 `bids`: PLAIN. Misled: a man who opens the file sees the exclusion first; the program neither reads it nor names text boxes or pictures among what it does not read.

A3. A second tab whose words are not in cells. NEW, and a step back from the reply before this contract.
 Made: the lump sheet as xlsx plus (a) a tab "Proposal letter" holding only a picture (a scanned letter), (b) a tab "Exclusions" holding only a cell comment "excludes painting", (c) a chart sheet named "Excludes painting".
 All three: PLAIN. For (a) and (c) I read the full reply: it is A2's reply, and the tab is not mentioned at all. By the code, the old line "the sheet "Scope" was read; 1 other sheet was not" is now taken out of the reply and put back only for a tab with filled cells (tables_cmd.rs, bid_in). (c) is in the hand-back's list as not said; (a) and (b) are not.

A4. A row struck through. The third judge noted it (W6); it was not ruled.
 Made: the lump sheet as xlsx, font strikethrough on all 12 cells of the "Paint, two coats" row.
 Reply: A2's, word for word but for the file name. `bids`: PLAIN. With every row priced and that row struck: "~$1,332.30 +$97.84; Submitted", its $259.20 counted. A hidden priced row is counted the same way.
 Misled: striking a line out is how a person says "not this one" on paper. The reply's list (dollar signs, decimals, color, bold) does not say it.

A5. The Total's cell shows more than its figure. NEW.
 Made: Total 1100 as a number, with the cell's number format 0.00" labor only"; also "$"#,##0" + tax"; also "CA$"#,##0 ; also the euro format [$€-407] #,##0.00 .
 All: PLAIN at ~$1,100.00. Typed as words, "1100 labor only", "$1,100.00 + tax" and "€1100" are each STOPPED. Excel shows "1100.00 labor only" in the cell. The reply says only that "dollar signs, decimals, color, bold" were not read. The currency form is the likely one; the words in a format take intent.

B1. Bid by's one cell. Known to the lead (in the hand-back); it is the cheapest way left and needs no workbook.
 Made: the request as CSV, Total 890, Includes "work as shown", Bid by "Lee Dogwood. Labor only, board and paint by GC".
 Reply: "his bid: $890.00, his Total ... the Estimate: ~$1,234.46, 5 lines; his bid is $344.46 under / includes: work as shown / bid by: Lee Dogwood. Labor only, board and paint by GC".
 `bids`: "Dogwood Interiors (bid-0008) ~$890.00 -$344.46; Submitted / includes: work as shown". The condition is not in the table. In the five-bid table of part 4 this is the LOWEST BID WITH A PLAIN DIFFERENCE.

B2. Rows at a cent. NEW.
 Made: Amounts 150, 350, 0.01, 80, 0.01 (paint and tile at a cent), no Total.
 Reply: "his bid: $580.02, the sum of 5 rows ... rows priced: 5; Not priced: 0 ... his bid is $654.44 under / his bid is half the Estimate or less: check what it covers". `bids`: "~$580.02   -$654.44; Submitted", nothing under it.
 A 0 on those rows is marked "at no charge"; a cent is a price. A Unit price of 0.00001 on the paint row gives an Amount of $0.00 that also counts as priced: "~$580.01   -$654.45; Submitted", plain.
 Misled: $682.40 of our work (paint 248.40, tile 434.00) is priced at two cents and the row says nothing.

B3. "Half the Estimate or less" and "twice" are in the reply and never in `bids` (nor in `show`, in the one I read). Total "1.100" (eleven hundred as a European office writes it) reads as $1.10: `bids` says "~$1.10   -$1,233.36; Submitted" with nothing under it. Total 0.02 is also plain; 0.01 is marked.

B4. The seventh thing is hidden. The bid IS marked, but his words cannot be read anywhere.
 Made: the lump sheet; How sure changed to "ok" on five rows, a Note "see letter" on one, and the count line replaced by "Our price is for labor only and excludes paint".
 Reply, `bids` and `show` all: "7 things on his sheet not read: [the six harmless ones] ; and 1 more". `show` is the last place to look and does not name it either.

C (minor). A long-past Good until, "1/30/2019", stands whole and is printed. By rule it is not set against the clock.

PART 3. HONEST BIDS SCOLDED OR TURNED AWAY

H1. A line added in ANOTHER division marks every request still out. NEW, and I think the one that will happen most.
 Made: write the Division 9 request; add one Division 16 line to wall 2; bring back the honest sheet. The priced one: "not like for like / 1 thing on his sheet not read: 1 other line, in other divisions, is not in this list / his 5 priced rows come to $1,332.30, the Estimate for those same rows ~$1,234.46: $97.84 over". The lump: also "5 rows Not priced / no priced row of his to set against the Estimate". Nothing in his scope moved and he touched nothing. Brought in before the line was added, both stay plain. On a live job the count line changes almost daily.
H2. When the job changed, the words blame him. "1 thing on his sheet not read: wall 1, Paint, two coats, How sure: Assumed" is our own word from the request he was sent. Nothing says the job changed since, or what it says now.
H3. Good until in the usual words marks: "30 days", "60 days", "30 days from date", "end of January", "1/30/2027 5:00 PM". On a lump sheet each also brings "5 rows Not priced" and "no priced row of his to set against the Estimate", so one harmless phrase reads as an empty bid. (Taken plain: Jan 30, Jan. 30, Jan 30th, January 30, 2027, 1/30/27, 30 Jan 2027, 2027-01-30, and a real date cell.)
H4. A job whose name holds a semicolon refuses its own request. Job "Garage; and studio (made up)": the CSV as written, Total filled: "this sheet has no Ref column: it is not a bid request this program wrote (export subcontractor)". The first line has a semicolon and no comma, so the reader splits the file on semicolons. The workbook of the same job reads.
H5. Letters outside plain English in a CSV. The CSV we write has no mark at its head.
 (a) Name "Peña cottage – 2½ story (made up)", saved as Windows text: marked, "1 thing on his sheet not read: Peña cottage  2½ story (made up): bid request" (the dash is lost). With ñ and ½ but no dash the Windows text should read; a line "Backer board ½ in × 3 ft" did.
 (b) Our CSV read as Windows text and saved as CSV UTF-8, which is what I understand Excel does on a double-click. SIMULATED by re-encoding; I had no Excel. Name "Peña cottage": marked, "PeÃ±a cottage: bid request". A line with ½ in it: "wall 2: Backer board Â½ in Ã— 3 ft: a row the job no longer asks for", and our own line Not priced. The workbook of (a)'s job resaved by LibreOffice stands whole.
H6. His letterhead. Two rows above the title: marked, "2 things on his sheet not read: Birch Finishes; 12 Made Up Rd". A letterhead row "Ref: | our job 22": STOPPED, "the sheet does not say what the request was cut to", though the Scope row is there: "Ref:" was taken for the headings. A cover tab in front: STOPPED, "this sheet has no Ref column", with no word of the other tab or of --sheet.
H7. Tidying. The count line at the foot dropped, the top two title rows deleted, or the Work, Division and System columns deleted: each marks a fully priced bid. As ruled, but these are things an office does.
H8. Known, still so: a heading "Unit Price ($)" refuses a priced sheet as "nothing is filled in"; Amount rounded to the dollar refused ($151.00 against $151.20); Excludes "none noted" marks; ".70 per SF", "216 SF" in Quantity and "w/ above" refused; "sq ft" for SF marks.
H9. The reply to a plain lump bid says "rows priced: 0; Not priced: 5 (...)" and names every row, one line above "his bid is $134.46 under". `bids` does not.
H10. An .ods from LibreOffice is refused as "damaged, locked with a password, or not a workbook".

PART 4. THE HONEST PATH AND THE TABLE
Honest, by the row (0.70, 1.75, 1.20, 0.70, 33): by hand 151.20 + 378.00 + 259.20 + 81.90 + 462.00 = 1,332.30, 97.84 over. Program: $1,332.30, $97.84 over, plain, as CSV, as a workbook, as our own workbook filled, with Amount formulas, a dollar format and a date cell after LibreOffice saved it, and as LibreOffice's CSV in UTF-8 and in Windows text. A workbook always ends on two lines of what was not read; no bid is marked by them.
Five bids side by side:
  Division 9, Finishes
    Estimate                         ~$1,234.46   5 lines
    Birch Finishes (bid-0006)        ~$1,332.30   +$97.84; Submitted
    Clover Drywall (bid-0007)        ~$1,263.48   +$29.02; Submitted
    Dogwood Interiors (bid-0008)       ~$890.00   -$344.46; Submitted
        includes: work as shown
    Elm Board Co (bid-0009)            ~$611.10   not like for like; Submitted
        2 rows Not priced
        his 3 priced rows come to $611.10, the Estimate for those same rows ~$552.06: $59.04 over
    Fern Finishes (bid-0010)           ~$900.00   not like for like; Submitted
        5 rows Not priced
        excludes: painting; tile
        no priced row of his to set against the Estimate
Birch and Clover are honest and Clover is the low one. Elm and Fern shade and are said on their own rows. Dogwood shades in Bid by, and reads as the bid to award. So: yes, the low plain bid can be one that is not whole with nothing on its row (B1; the same by A2 to A5 and B2).

PART 5. AFTER THE REQUEST WENT OUT; OTHER ORDERS
- Wall 1 measured 10 ft high (216 to 240 SF): marked, three rows named with both quantities, before or after the bid, by row and by lump. By hand ours becomes 148.80 + 384.00 + 276.00 + 72.54 + 434.00 = 1,315.34 and his 16.96 over; the program the same.
- A line added in Division 9: marked, 1 row Not priced. Our own price moved: the difference moves, still plain, as it should.
- A line taken off: marked, row named, by row and by lump, either order. A wall removed and one like it drawn: marked; the old number is not used again.
- Same bid twice: "it takes the place of his bid of $1,332.30", the saved job the same bytes. A second, partial sheet from "birch  finishes": takes the first's place, says so, marked. "Birch Finishes LLC": a second bidder in the table (known).
- Division 16 from a man already on 9: kept under its own scope, 440.00 against 460.00, 20.00 under. The program keeps no list of who was asked, so it cannot say he was not. The Division 9 sheet with its Scope row changed to 16: STOPPED, rows named. A request for a division with no line: refused.
- The request not cut, one Total 1200: ours 248.40 + 460.00 + 434.00 = 1,142.40, his 57.60 over; the program the same.

PART 6. `sixteen --assembled`, THREE DIVISIONS. Every row 7.35 by formula, Total =SUM, the workbook saved by LibreOffice, then CSV in UTF-8 and in Windows text. Mine: our Amounts added from `export estimate`; his from the request's quantities x 7.35, each row to the cent.
  Div 3, 44 rows: ours 20,490.95, his 38,778.65, 18,287.70 over. Program the same, all three files, plain.
  Div 9, 241 rows: ours 45,210.11, his 131,505.72, 86,295.61 over. Same.
  Div 15, 148 rows: ours 27,182.24, his 3,676.76, 23,505.48 under. Same.

PART 7. WHAT HELD
Plain and right: a mark at the head with CRLF; semicolons and tabs as separators; price columns moved to the front; a blank column in front or inside; a "#" or "Item" column of row numbers; rows sorted; blank rows between; all capitals; Total written in the Amount column; "$1,100.00"; 0.70/SF; an empty second tab; merged title rows; a hard space in a cell.
Marked: a row deleted; a quantity changed; a unit changed; a row's Where changed; "Scope: Division 9, Finishes - drywall only"; "incl."; a unit price merged over three rows (2 rows Not priced).
Stopped, with the row named: (1100), -1100, 1.100,00, 1.1k, TBD, USD 1100, "1100/LS", a second figure or word beside the Total, a price per SY on an SF row, 0.70-0.80, "labor only" as a price, a Total cell shown as a percent, formulas with no figure saved.

RUN AND NOT RUN. Run: over 200 sheets through `import bid` and `bids`, with `show` on a few; and demos/bids.sh on this build: 58 PASS, 0 FAIL. Not run: cargo test, tools/check.sh, the gates, any window demonstration, real Excel (its files were made with openpyxl, LibreOffice and re-encoding), and bids on a system or under an allowance. No helper agent was used. No command was refused for want of permission.
```
