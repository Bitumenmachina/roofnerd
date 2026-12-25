# The money, from the estimator's seat (cloud judge, 2026-12-25)

As it arrived, whole, from the judge's session. The judge finds; what is decided is call 462.

```
JUDGE OF THE MONEY: REPORT. Commit 1201ff5a (working tree clean before and after; nothing changed, committed or pushed).

RESULT: the money path breaks. Worst: a priced line with no cost type ends a standing allowance and is itself in no total (F1); marking an allowance unknown takes priced work out of the job (F2); a roof priced whole plus allowances on its planes is counted twice without a word (F3); the program crashes when an allowance ends on a thing whose name starts with an accented letter (F4).

SETUP FOR EVERY REPEAT BELOW ("SETUP")
  P=target/debug/buildos; J=/tmp/x/j.json; K='--status Known --source made-up'
  $P new $J "Made-up"
  $P level $J Main --elevation "0 ft" --height "9 ft" $K          -> level-0002
  $P type $J wall "Out 6" --thickness "6 in" $K                   -> type is the third path; use what it prints as <T>
  $P set $J job-0001 overhead 10 $K ; $P set $J job-0001 profit 10 $K
  $P wall $J level-0002 <T> --points "0,0 20,0" --height "9 ft" $K    -> wall-0004, 180 SF   ("W1")
  $P wall $J level-0002 <T> --points "0,10 10,10" --height "9 ft" $K  -> wall-0005, 90 SF    ("W2", where named)
Price at 10 and 10 is cost x 1.21. All names and prices are invented.

README
- I built only the command line (tools/quiet.sh cargo build -p buildos): exit 0, about 6 minutes on 4 cores. The repository was already checked out and Rust and the libraries were already on the machine, so I did not test the apt step, rustup, the clone, `cargo build` of everything, or `cargo test`.
- "The first build takes a while" gives no figure.
- The brief names demos/d4.md. There is no such file and demos/README.md does not mention one; I read demos/d4.sh.

FINDINGS, WORST FIRST

F1. A priced line with no cost type ends the allowance and is in no total. WRONG FIGURE, and TWO TOTALS THAT DISAGREE.
  SETUP with W1 and W2, then:
  $P set $J wall-0004 allowance 24 $K
  $P line $J wall-0005 Siding net_area --cost-type material --division 7 ; $P set $J wall-0005 unit_cost 6 --line Siding $K
     hand 4,320 + 540 = 4,860.00, price 5,880.60. Program: the same.
  $P line $J wall-0004 Stucco net_area --division 9 ; $P set $J wall-0004 unit_cost 11 --line Stucco $K
     hand: 540 + 1,980 = 2,520.00 (price 3,049.20), or 4,860.00 if the allowance should still stand.
     Program: job cost ~$540.00, PRICE ~$653.40. Neither the $4,320 nor the $1,980 is in it.
  Said on the last command: "Wall 1's allowance of $4,320.00 is no longer carried in the price: it is priced by its cost lines now." That is not so: the line is not in the price.
  Elsewhere: CSV Amount column adds to 2,520.00. Workbook and PM job cost 540.00, but the PM's line rows add to 2,520.00. `buildos price` says detail $2,520.00 over 2 elements. The estimate does say the price "leaves out 1 line" and names it "no cost type".
  With W1 alone, the job cost goes from $4,320.00 to "none" and the CSV reads 1,080.00 (one line at $6).
  Where to look: allowance_stands() asks only whether a line has a figure, not whether it has a cost type. --cost-type is optional on `line`, and F12 makes labor pass through this state.

F2. An allowance cannot be taken off, and trying takes priced work out of the job. WRONG FIGURE.
  SETUP with W1, allowance 24. Lines at figures: Siding 1,080 + Hang 270 + Paint 90 = 1,440.00. Then one more line, New, with no price. Job cost 4,320.00, as ruled.
  $P set $J wall-0004 allowance unknown --status Unknown --source "taken off"
     hand: no allowance, so 1,440.00 with New named as left out. Program: job cost none, price no figure, CSV 0.00.
     Said: "wall 1's allowance stands, with no figure: 1 line still to price, $1,440.00 priced so far".
  "", none, remove and off are each refused as "not a price". I found no verb that removes an allowance.
  The other thing a person tries is 0. With Siding priced at 1,080.00 and one line unpriced, `allowance 0` gives job cost $0.00, PRICE $0.00, both Known. The estimate does say "allowance of $0.00 stands ... $1,080.00 priced so far".
  Call 456 keeps "an allowance with no figure stands too". This is what it does to someone who wants rid of one.

F3. A roof priced whole, with allowances on its planes: both are in the price and nothing is said. WRONG FIGURE (counted twice), SILENT.
  Job with level only, 10 and 10:
  $P roof $J "Main roof" --points "0,0 40,0 40,24 0,24" --pitch 6:12 --eave-height "9 ft" $K   -> roof-0004, plane-0005 to plane-0008
  $P set $J plane-000N allowance 10 $K   (N = 5 to 8)   job cost $10,733.12
     hand: 960 x 1.118034 = 1,073.31 SF; at $10, 10,733.13; the program's cent less is four planes each rounded
  $P line $J roof-0004 Shingles surface_area --cost-type material --division 7 ; $P set $J roof-0004 unit_cost 4 --line Shingles $K
     hand 1,073.31 x 4 = 4,293.25. Program: job cost $15,026.37, price $18,181.91, "1 line and 4 allowances".
  Neither `estimate` nor `price` says anything is counted twice. Give the planes an unpriced Shingles line each and the "counted twice" line appears with the same total, so the check sees lines and not allowances.
  Budgeting by the plane and then pricing the roof whole is an ordinary path from design phase to detail.

F4. Crash when an allowance ends on a thing whose name does not start with a plain letter. CRASH.
  Level and wall type as SETUP, then a closed box:
  $P wall $J level-0002 <T> --points "0,0 30,0 30,20 0,20 0,0" --height "9 ft" $K
  $P room $J level-0002 "Écurie" --at 6,8 $K ; $P set $J <room> allowance 50 $K
  $P line $J <room> Tile floor_area --cost-type material --division 9 ; $P set $J <room> unit_cost 9 --line Tile $K
     thread 'main' panicked at crates/world/src/view.rs:882:44: end byte index 1 is not a char boundary; it is inside 'É'
  The same crash comes at the end of `import prices` when the list completes the room. In both cases the job had already been written with the new price (job cost $5,177.25).
  The window calls the same function (crates/app/src/model.rs:483). I read that and did not run it; if it is reached there, unsaved work is at risk.

F5. The price falls and rises as detail is added a line at a time. The rise is silent. WRONG FIGURE to an estimator, though it is as call 452 rules.
  SETUP with W1, allowance 24:
     allowance alone                       $4,320.00
     Siding added, no price                $4,320.00
     Siding priced at $6                   $1,080.00   said: allowance no longer carried
     Wrap added, no price                  $4,320.00   said only: "added to wall-0004 ... with no price yet"
     Wrap priced at 0                      $1,080.00   said
     the line taken off, no lines left     back to the allowance; said only what came off
  Labor switched back on with no price does the same: 1,350.00 to 4,320.00, said only "labor is on".
  One priced line is taken as "whole". The first line typed drops the wall by 75 %, which is W1's complaint again for anyone who types lines instead of applying an assembly. With a price list: two walls at 6,120.00, one Wrap line each, import at $0.50: job cost $135.00. That one is fully said (was, is, moved most).
  At the least, the way up needs the sentence the way down has.

F6. A bid is set against a partial Estimate and called twice too high. WRONG FIGURE (the comparison).
  SETUP with W1 and W2, allowance 24 on W1. Board (subcontract, division 9) at $3 on both; Paint (subcontract, division 9) on W1 with no price.
  $P export subcontractor $J b.csv --division 9   -> 3 rows. Fill the Amounts 500, 900, 260 = 1,660.
  $P import bid $J b.csv --from "Bay Interiors"
     Program: "the Estimate: $270.00, 3 lines, 2 not in that figure; his bid is $1,390.00 over"; "his bid is twice the Estimate or more: check what it covers".
     hand: our Board is 270 SF x 3 = 810.00 and his rows for it are 500 + 260 = 760, so he is $50.00 UNDER on what we have priced. Paint, 900, has nothing to compare with.
  The $540.00 on W1 is a real figure for the same scope; that it is not in the job cost is no reason to leave it out of a like-for-like. Call 458 made it so. "2 not in that figure" is said, but the sentence a person acts on is wrong.

F7. The job's own CSV brought back as a prior estimate adds to more than the job. TWO TOTALS THAT DISAGREE.
  Same job as F6: job cost 4,320 + 270 = 4,590.00.
  $P export estimate $J e.csv ; $P import prior $J e.csv --status Assumed --source plan ; $P compare $J
     Program: "the prior estimate's lines add to $5,130.00 ...; this job's cost is $4,590.00". The $540.00 under the allowance is worked out again from quantity x unit cost and added to the allowance.
     hand: the CSV's Amount column adds to 4,590.00.

F8. Removing a wall that carries an allowance does not say the money left, or states the wrong amount. SILENT.
  W1, allowance 24, no lines: `$P remove $J wall-0004` says "removed wall-0004" and nothing else. $4,320.00 is gone.
  An Assumed wall at 159 SF net of a 3 x 7 door (3,816.00) with an $85.00 lockset on the door, copied once: job cost 7,802.00. `remove` on the first wall says "1 cost line went with it: $85.00 is out of the job cost". The job cost fell $3,901.00.

F9. A roof with only underlayment priced hides everything else on it. SILENT.
  The roof of F3 with no allowances: `price` says 13 things are not priced (4 planes, 4 eaves, 4 hips, 1 ridge).
  Add one line to the roof, Underlayment, surface_area, $0.20: job cost $214.66, and the 13 are no longer mentioned anywhere. No shingles, no sheathing, no edges, no caps, no word.
  This follows call 456's "by the roof's area" rule. Any one line by area is enough.

F10. Allowances that overlap are added without a word. SILENT.
  A 30 x 20 box: floor by --walls, 625.25 SF, at $150 = 93,787.50; the room in it, 575.25 SF, at $150 = 86,287.50; the walls' own on top. Job cost $186,555.00 with one wall at 24.
  Nothing says the room and the floor are the same area.

F11. The workbook does not come to what the program wrote in it. TWO TOTALS THAT DISAGREE. tools/workbook.py fails on both files.
  a) A supplier who has quoted none of the lines listed: the program and the stored value say none; the cell is =SUM(D4:D4) over "no quote", which works out to 0. When Excel recalculates, that yard reads 0, the lowest. FAIL: Suppliers!D5 comes to 0, and what is written with it is None.
     Repeat: one line made of a material, that material priced at two yards, and a third yard that has priced only some other material.
  b) W1, allowance 24, one Labor line priced, then switched off: Recap!B5 works out to "no figure" and "none" is written.

F12. Adding labor at the command line: the refusal gives advice the verb cannot take. HARD TO FIND.
  $P line $J wall-0004 Hang net_area --cost-type labor --division 7
     refused: "... give it a production rate as its order factor ("40 SF/hr" ...)". `line` has no flag for one in its usage, and the line was not added, so `set order` has nothing to set.
  What works: add it with NO cost type, `set order "40 SF/hr"`, then `cost-type labor`. That goes through F1's state. docs/using.md's `labor at 40 SF/hr` is the window's; as --cost-type here it is refused.

F13. A roof, a level and a door cannot carry an allowance. HARD TO FIND.
  Roof: "it has no area or length a rate could be on", though the same roof prices by surface_area (1,073.31 SF). The budget has to go on each plane, which leads to F3. A whole level or the job at $/SF has to go on a floor or a room, which leads to F10.

F14. An allowance put on a thing already priced whole is not in the price, and is not said to be. SILENT.
  W1 with Siding at $6 (1,080.00), then allowance 24: "set wall-0004 allowance = 24 (Known)". Job cost stays 1,080.00. `estimate` does not mention it; `price` shows both and the difference.

F15. The same edge under another name is counted twice without a word. SILENT, smaller.
  "Drip edge" on one eave (40 LF x 2 = 80.00) and "Metal edge, 2x2" on the roof by eave_length: nothing said. The same words are caught. Also, for a plane in a second material (copper over a roof of shingles) the warning says both carry "its sheathing, its shingles", when no sheathing is priced and the plane's line is copper.

F16. W8, where it shows (known, not dwelt on): Lockset, count 1, $85.00 on an Assumed door reads Known on the estimate line, in the Material row ($85.00) and in the verify list ("door 1 ... $85.00, 1 line"), while the job cost reads ~.

ITEM 6 OF THE DELIVERABLE (growing into lines, rolling back up)
The difference is given by `buildos price`, by thing and for the job: allowance 4,320.00, detail 1,080.00, "$3,240.00 under (-75.00 %)"; hand agrees. The estimate and the PM's budget give no difference once the detail is whole; the sentence said when the allowance ends gives the old allowance and not the difference. An estimator would look on the estimate. With F1 the difference is worked on money that is not in the price.

WHAT HELD, WITH FIGURES
- Allowance alone 4,320.00 / 5,227.20, and at every step of F5: estimate, recap, division table, CSV, recalculated workbook and PM job cost agreed with each other.
- An assembly of 20 unpriced lines on W1: 4,320.00 stands, "20 lines still to price".
- A line that comes to under half a cent has no figure, so the allowance stands. $0.00 typed is taken and said.
- Wall measured from 9 ft to 10 ft: 200 SF x 24 = 4,800.00. $/LF on an SF thing refused.
- Verify list with an allowance over an Assumed wall: ~$3,816.00; with the lockset ~$3,901.00; the job cost each time.
- Markup on 1,800.00 with the other at 10: overhead 0 -> 1,980.00; 0.1 -> 1,981.98 and answered; 0.99 -> 1,999.60; 1 -> 1,999.80; 10 -> 2,178.00; 100 -> 3,960.00; 250 -> 6,930.00; 1000 -> 21,780.00. 50 and up answered; negatives, words, blank, NaN refused. Profit is on cost and overhead, and says so. I saw no choice of basis and no markup by division. "1,000" is refused as a percent and "1,200" is taken as a unit cost.
- Stretch-out: 20 LF x 18 in = 30 SF, +10 % = 33, at 10 SF/sheet = 4 sheets x 42.50 = 170.00; at 24 in, 5 sheets, 212.50; 25 % waste, exactly 50 SF, still 5; exact at 0.1 %, 4.004 x 42.50 = 170.17. Waste of 150 answered, -5 refused; order of 0 or less refused.
- Labor: 180/40 x 60 = 270.00; 180 x 0.01 x 50 = 90.00; one line off and on, 1,350.00 and 1,440.00.
- Suppliers side by side: own 1,770.00; 1,692.50; 1,485.00 (2 of 3 lines, the missing one named); 1,778.25.
- Roof: hip cap on two hips 36 LF x 5 = 180.00; then roof cap 88 LF x 5 = 440.00, said to be bought twice, in that order too. A roof bought by a typed 10.73 SQ does not hide its planes.
- Fifty lines of odd quantities and prices: sum of the rounded lines by hand 92,817.08 (unrounded 92,817.1099); lines as printed, job cost, CSV, workbook and PM all 92,817.08; price 112,308.67.
- `sixteen`: 393,981.66 / 468,050.22. `sixteen --assembled`: 358,570.88 / 425,982.21. Estimate, CSV, workbook and PM agree on each. The 16 "Bought whole" rows add to 582.83.
- Price list over priced lines: the line with its own price kept it; the change from $6.00 to $7.00 was said.
- `check`: saving back writes the same file; setting the same profit on a copy left it byte for byte the same.
- demos/allowance.sh, roofwhole.sh and d4.sh pass here (a control, run after my own paths).

NOT DONE
- The window: nothing in it was run. So undo after a price change was not tried (I found no undo at the command line).
- The test suite, the gates and the whole check were not run.
- A level's allowance and a wall's together could not be tried: a level is refused one (F13).
- Overlaps and price lists were tried on small jobs only. No helper agents were used.
```
