# Judgment: allowances and the roof, the estimator again (2026-12-25)

A cloud judge (Opus) on tip 58658701, command line only; it found and did not decide; filed by the lead from its report as sent. Ruled in record/DECISIONS.md call 480.

```
JUDGMENT, NOT RULED: ALLOWANCES AND THE ROOF (462A + 462R together)

NOT COMMITTED, NOT PUSHED. My brief forbids both, and a message relayed from another session does not lift that. This text is the whole report, for you to file as record/research/judgment-allowance-1225.md if you want it.
Judged on tip 58658701, built in a scratch copy. "Old" is the program at 2df5a7d9. Where I say "462A alone", it was run on 2df5a7d9 + 462A.diff (applied cleanly) and not again on the tip. Command line only; no window was run.

TEN LINES, WORST FIRST
1. The same Oak line on the floor and on the room over it: both in the price, nothing said. Wrong figure, silent.
2. A wall marked to demolish keeps its new-work allowance: $5,227.20 goes on the homeowner's page. Wrong figure, silent.
3. Two roofs on one outline, each at an allowance: $21,466.26, nothing said. Wrong figure, silent.
4. A floor by its lines under a room's allowance, or the reverse: the overlap warning stops when either is switched to lines. Silent.
5. Hip to gable and back: the new plane has no allowance, and $3,756.59 is gone with no reply saying so. Silent.
6. Planes at $10 plus a roof line typed as 10.73 SQ: $15,561.62, nothing said. Silent.
7. "Counted twice" is on `estimate` and `price` only: not in the reply that causes it, nor in the CSV, workbook, PM sheet or homeowner's page. Silent.
8. The workbook brought back as a prior estimate loses its allowances: $4,602.00 against a job of $11,802.00. Two totals that disagree.
9. Suppliers side by side vanishes for lines under an allowance; the old program showed it. Hard to find.
10. `show` does not say which carries; `price` totals allowances the price does not carry. Hard to find.

SETUP FOR REPEATS
K='--status Known --source made-up'; `new`, `level ... Main` (level-0002), `type ... wall "Out 6" --thickness "6 in"` (type-0003), overhead 10, profit 10. Price = cost x 1.21.
W1: `wall $J level-0002 type-0003 --points "0,0 20,0" --height "9 ft" $K` = wall-0004, 180 SF.
ROOF: `roof $J "Main roof" --points "0,0 40,0 40,24 0,24" --pitch 6:12 --eave-height "9 ft" $K` = roof-0004, plane-0005 to 0008, 1,073.31 SF.
BOX: walls "0,0 30,0 30,20 0,20 0,0"; `type $J floor "Wood floor 12" --thickness "12 in" $K`; `floor $J level-0002 <type> --walls $K` (floor-0009, 600 SF); `room $J level-0002 Den --at 6,8 $K` (room-0010, 575.25 SF).
My BOX jobs were drawn with the old program and then priced on the tip.

F1 TO F15 ON THE TIP
F1 mended: 4,860.00 / 5,880.60 by hand and by program; carry lines refused, naming Stucco.
F2 mended (462A alone): off gives ~1,440.00, New named as left out. Unknown and 0 say how to take it off.
F3 mended for this recipe: 15,026.37, said on the estimate. See 3, 6 and 7.
F4 mended (462A alone): no crash, 5,177.25.
F5 mended: 4,320.00 at every step; each reply says what is carried.
F6 mended: "his 2 priced rows come to $760.00, the Estimate for those same rows $810.00: $50.00 under"; Paint named.
F7 mended for the total: 4,590.00 on both sides. See 8 for the line-by-line.
F8 mended: $4,320.00 said; 3,901.00 with the lockset (that one on 462A alone).
F9 mended: one line by area leaves the 9 edges listed.
F10 mended while both are at allowances; not once either is by lines (1 and 4).
F11 mended, a and b: tools/workbook.py passes both files.
F12 not mended: `line ... --order "40 SF/hr"` gives `unexpected "--order"`; the refusal still advises a rate `line` cannot take.
F13 roof mended (10,733.13). Level still refused, as ruled. Fixture refused too (462A alone): "no area or length". A light or plumbing fixture is the commonest allowance there is.
F14 mended: goes to 4,320.00 and says so.
F15 mended: demos/rooftwice.sh t6 passes. I ran my own recipe only before 462R.

FINDINGS

1. WRONG FIGURE, SILENT. BOX. `set floor-0009 allowance 12`, `set room-0010 allowance 35`. `line $J floor-0009 Oak plan_area --cost-type material --division 9`, unit_cost 8, `carry lines`. Then `line $J room-0010 Oak floor_area --cost-type material --division 9`, unit_cost 8, `carry lines`.
Hand: one oak floor is 575.25 x 8 = 4,602.00. Program: 4,800.00 + 4,602.00 = 9,402.00, price 11,376.42. Same word, division, cost type and ground. The roof has this check for its planes; a floor and its rooms do not.

2. WRONG FIGURE, SILENT. W1, allowance 24, then `mark $J wall-0004 demolish $K`. The reply does not mention the allowance. Job cost 4,320.00, price 5,227.20; `estimate` does not say the wall comes down. `proposal` lists "Allowance: Wall, Out 6 $4,320.00" and "The price covers everything drawn". Hand: new work on a wall coming down is 0.00.
With lines under it, `--keep` says "its 3 cost lines kept and priced", which is not so: they are in no total. `--clear` says "what comes down is not built" and leaves the 4,320.00 in, though it does say the allowance stands. `existing` behaves the same (462A alone).

3. WRONG FIGURE, SILENT. Draw ROOF twice under two names, allowance 10 on each. Hand 10,733.13. Program 21,466.26, price 25,974.18; `estimate`, `price` and `check` say nothing. A second floor on one outline is refused as "counted twice".

4. SILENT. BOX, floor allowance 12 (7,200.00) and room 35 (20,133.75): said to be over the same floor. Switch the floor to its Oak line (4,800.00): 24,933.75 and the warning is gone. The other way, floor at its allowance and Den by Oak: 7,200.00 + 4,602.00 = 11,802.00, nothing said. It may be meant (framing under finish), but a roof's allowance over a priced plane is said.

5. SILENT. ROOF with 10 on each plane, 10,733.12. `set roof-0004 edge:3 gable`, then `edge:3 6:12`. The same roof as at the start, now 6,976.53. The step back restates the surviving planes and does not say the job cost fell or that a new plane has none. The estimate lists "1 roof plane" among things not priced. An allowance on the roof itself survives the same steps, 10,733.13. The old program loses it too.

6. SILENT. ROOF, planes at 10, `line $J roof-0004 Roofing 10.73 --cost-type subcontract --division 7`, unit_cost 450. 10,733.12 + 4,828.50 = 15,561.62, nothing said. Roofers price by the SQ.

7. SILENT. ROOF, planes 2 to 4 at 10, Shingles on the roof at 4: 6,976.53 + 4,293.25 = 11,269.78. The unit_cost reply that made the overlap says nothing. The CSV, workbook and PM CSV do not contain "twice". `proposal` prints Price $13,636.44 with both in it and warns nobody.

8. TWO TOTALS THAT DISAGREE. BOX at 11,802.00 (floor at its allowance, room by lines): `export estimate p.xlsx`, `import prior`, `compare`: "the prior estimate's lines add to $4,602.00". The 7,200.00 is missing and not named; the only note is about the $4,800.00 line. Its hand-back lists this as known. The CSV comes back right.
Same place: a job compared with its own CSV shows Board "+180.00 SF; ~+$540.00", though the reply says the two prior lines "are added together", and lists Allowance $4,320.00 as "not in this job" when it is.

9. HARD TO FIND. W1 with Siding made of a material at 6.00, Yard A 5.00, allowance 24. The old program shows 1,080.00 against 900.00. The tip shows no table and no reason, and `price list` shows no dollars riding. Yards are compared before the allowance is given up. With some lines under an allowance the table reads "10 of 10" and omits the rest unsaid (462A alone).

10. HARD TO FIND. `show wall-0004` gives "comes to, allowance 4320" and "comes to, detail 1080", not which is in the price. `price` totals "allowances $49,236.75" where the estimate's Allowances row is $15,120.00, both unexplained (462A alone).

SMALLER
11. Carried by lines, then every line taken off, on the only priced thing: `estimate` says "Nothing in this job has a cost line." and not that a $4,320.00 allowance is not carried. The remove reply says it. (462A alone)
12. "wall 1's allowance stands, with no line under it" is said when its one line is switched off. It has a line.
13. `plane-0005 allowance off` says "nothing prices it now" when the roof's Shingles by area does.
14. The new sentences drop the certainty mark: "wall 1 is carried by its lines, $1,440.00" where the estimate has ~$1,440.00.
15. A roof at $0.00 with one plane at 10 reads "counted twice ... ($0.00)".
16. Changing the assembly on a wall carried by lines says "$1,499.09 is out of the job cost"; it went from 2,399.09 to 2,373.69. What came in is not said. (462A alone)
17. 14 walls bought out give 14 "!" lines on the recap and no total of the differences. Carry is set one thing at a time; `walls carry lines` is refused. A refusal names every line, 13 on one partition. (462A alone)
18. Labor on or off, and `measure`, on a thing with no allowance move the job cost without saying so. Not new.
19. docs/using.md does not mention allowances. From reading, not running: I found no carry control in crates/app/src.

ITEM 6, OVER A WEEK (462A alone, before the roof could take an allowance)
Start: 4 walls, floor, room, 4 planes at allowances, 55,274.13 by hand and by program.
Wall: 270 x (5 + 4 + 2.50) = 3,105.00, 3,375.00 under.
Floor: 625.25 x 14 = 8,753.50, 1,250.50 over.
Room: 632.775 x 8.25 + 98 x 3.15 = 5,529.09, 14,604.66 under.
Allowance, detail and difference are on the estimate for each.
Roof, on the tip: one allowance on the roof works, 10,733.13 to 4,293.25, 6,439.88 under. Budgeted by the plane and priced whole, the only way out is to take four allowances off, and the difference is lost.
The standing sentence, with its "to have its lines carry it" line, is longer than one short line.

WHAT HELD
- 540 random steps on four walls (360 on 462A alone, 180 on the tip): add, price, unprice, remove, cost type, labor on/off, carry, allowance, height. Job cost, CSV and PM lines matched my own separate model every time, and each refusal of carry lines came where it should.
- Six old jobs opened at their old job cost and price; each of the five with a thing carried by lines said so once, on the first change. Among them ~540.00, ~1,440.00, 3,240.00 and a doubled roof at 12,396.76.
- A new job file is refused by the old program, naming "carry".
- sixteen 393,981.66 / 468,050.22; --assembled 358,570.88 / 425,982.21, on the tip.
- 55 odd lines at 12.5 and 7.25 %: 114,189.37 / 137,776.61 by hand, estimate, CSV, PM and LibreOffice. (462A alone)
- Assembly, price list, copy, repeat, remove, measure and a door taken out, tried around the switch: totals agreed, apart from the wording above. (462A alone)
- Three yards: 1,080.00, 900.00, 990.00, and a fourth "no quote". (462A alone)
- demos carry, allowance, rooftwice and roofwhole pass on the tip.

NOT DONE
The window; the test suite, gates and whole check; README steps 1 and 2 (the tools were already on the machine) and its full `cargo build` (I built only -p buildos). There is no undo at the command line. No helper agents.
My checkout still has 462A.diff applied, uncommitted.
```
