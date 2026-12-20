# Judgment of contract 411D: sheets, rolls, pails and whole yards (2026-12-20)

A judge on Opus that did not build it, briefed cold as a drywall subcontractor, a lumber yard's contractor desk, the builder's estimator and a concrete finisher, on the program of commit b4ffbd40. Its notes as written, with the program's old working name replaced by "(the working name)". What is decided about each finding is call 433 in `record/DECISIONS.md`.

# Judge 411D notes
Judge of contract 411D. Program: ./buildos. Jobs: j.json (sixteen --assembled), p.json (plain).

## Running notes
- Recap read: Material ~$125,204.19, job cost ~$358,552.98, OH ~$35,855.30, profit ~$31,552.66, price ~$425,960.94, Bought whole ~+$506.31 on 14 rows: sum of the 14 by hand = 506.31 (held).
- Yard sheet: 59 rows to quote (held). gypsum 228 (227.2027 + "includes 10 % waste"), tape 10 (9.7819), compound 14 (13.8066), underlayment paper 4 (3.9117), concrete 25 (24.6816 "includes 5 % waste"), wall sheathing 81 (80.75), roof sheathing 45 (44.0226), subfloor 35 (no worked-out figure).
- South wall (wall-0010): net 329.99 SF; board 329.99*1.10=362.989 SF /32 = 11.3434 sheet (held by hand). Tape 329.99*0.00148=0.4884, mud *0.002088889=0.6893 (held). Screws 0.891 lb.
- To check: "Concrete, 4 in slab" 15 CY separate row and not in Bought whole; subfloor no worked figure; rafter note grouping; order factor shown 0.0015/0.0021 rounded.
- Job title reads "(the working name)/sample-whole-house-not-a-real-job" in `show` (old name).
- Board by hand (seat 1): south 329.99*1.1/32=11.3434, north 370*1.1/32=12.7188, east 248*1.1/32=8.525, living ceiling 614.7188*1.1/32=21.131, subfloor 1120/32=35: all agree with show. Sum of 16 Gypsum board lines 154.4683 + 10 Ceiling board 72.7344 = 227.2027 -> 228: held. $/sheet ~14.20 consistent; +$11.32 = 0.7973*14.20 held.
- Concrete: footings 2*(3.1112+2.1778) + stem walls 2*(4.1481+2.9037) = 24.6816 CY -> 25: held arithmetic. Slab is a different material "Concrete, 4 in slab", whole on its line (15 CY from 14.5185, $2,475 = 15*$165), and gravel 14 CY from 13.827 whole on its line: these two are rounded per line and priced whole (Whole ones only = yes in the starter), so not in Bought whole.
- FINDING candidate: first floor level 10 ft, framed floor 12 in above; ceiling light at 8.8 ft (+0.2) = 9 ft ceiling; but first-floor wall board is net_area of 10 ft high walls -> ~1 ft x 2,390 SF/10 = ~240 SF too much board on first floor.
- Yard CSV vs workbook: 59 rows, every Name/Qty/Unit/How sure/Note equal (held). Note column E style wrapText=1, width 60.7; other columns plain; no customHeight rows (Excel may not grow rows on open: unverified).
- Notes on yard sheet: rafter row "plane 1, plane 2, plane 3, plane 4: 1 piece under 6 in left out" — each plane's own line says 1 piece; grouped it reads as ONE piece for four planes (4 left out). Anchor bolts "wall 1..wall 4: a count is whole" — lines say 7.3333->8, 5.3333->6 (x2); 28 bought vs 25.33 worked; figures lost on yard sheet.
- Test 6a: `set t2.json wall-0010 order "32 SF/sheet whole" --line "Gypsum board, inside face"`: line 12 sheet $170.40 (held); Material +$9.32 (held); Bought whole 506.31-11.32+2.00=496.99 (held). BUT the line leaves the price list ("no longer follows Gypsum board") and the yard sheet gets a second row "Gypsum board, inside face 12 sheet" beside "Gypsum board 216 sheet" (total 228 held). Seat 2: same board on two rows, one named by a line not a product. `whole`/`exact` after an order is only told in an error message, not in `buildos` usage.
- Test 6b: wall height cannot be set (comes from drawing/level; measure of first-floor level refused as conflicting with second floor's Known elevation: good). Measured second floor level 8' : second-floor walls keep their own 9 ft height, nothing moved (they carry their own height).
- Test 6c: remove wet wall (wall-0017): utility room merges into bath (bath ceiling 111.2891), utility's lines go unknown and are named on the yard rows and recap. Board 227.2027-6.1875+(111.2891-53.5391-52.9375)*1.1/32 = 221.1806 = program 221.1807 -> 222 (held). Bought whole recomputed. Utility named "not in this" though its area is now in bath (conservative, P4).
- Test 6d: waste 10 on south wall's Joint tape line: 0.4884*1.1=0.5372, job 9.8307 (held); yard row still "10 roll, 9.8307 worked out" with no word that one line carries waste (P4).
- Test 6e: Joint tape price unknown: 26 lines out, job cost -46.94 = 9.7819*4.80 (held); Bought whole 13 + "no figure ... a line has no price" (held, said).
- (b) arithmetic: 0.37/250=0.00148, 0.0094/4.5=0.0020889 true; show prints the factors rounded as 0.0015 roll/SF and 0.0021 pail/SF (shown factor x SF does not give the line: 329.99*0.0015=0.495 vs 0.4884) P4. Ceiling (living 614.7188) and both-sides (hall 615.4144) tape/mud worked right.
- Yard rows name no product size: "Gypsum board 228 sheet" (no thickness, no length), "Joint compound 14 pail" (no 4.5 gal, no lightweight), "Joint tape 10 roll" (no 250 ft), "Concrete 25 CY" (no mix). Seat 2 cannot pull them.
- Starter has no corner bead, no setting compound, no cement board/MR board at the bath; one gypsum board everywhere.
- (e) by hand: 16 divisions sum 358,552.98; cost types sum 358,552.98; est.csv Material lines sum 125,204.19; OH 10% 35,855.30; profit 8% on cost+OH 31,552.66; price 425,960.94; 14 Bought whole rows sum 506.31; checked gypsum 0.7973*14.20=11.32, mud 0.1934*21.75=4.21, tape 0.2181*4.80=1.05, concrete 0.3184*158=50.31, roof sh 0.9774*23.60=23.07, paper 0.0883*58=5.12, vapor 0.619*340=210.46: all held.
- est.xlsx Recap: Bought whole rows (17-31) are typed values, not formulas; every other recap figure is a formula. Edit a quantity in the workbook and Bought whole does not follow (seat 3, P3).
- (7) `export subcontractor j.json sub9.csv --division 9`: EMPTY (header, then "202 other lines, in other divisions, are not in this list"). Board is Material + Labor, so the drywall sub has no scope sheet at all; he must read the yard sheet or the PM sheet. Seat 1 P2.
- `export pm`: lines in fractions (Gypsum 11.3434 sheet, tape 0.4884 roll); budget by cost type = Material 125,204.19; no Bought whole anywhere on the PM sheet: the PM buys 228 sheets against a budget of 227.2 (P2 seat 3/PM).
- (g) plain p.json recap: no Bought whole row (held); no baseline to compare "as it was".
- Roof: plane 1 (42 eave, 12 ridge, 15 deep)=405 SF plan *1.118=452.80 SF/32=14.1501 sheet (held). Whole roof 1408.72 SF, no waste on Standing seam's sheathing on a HIP roof -> 45 sheets = 2.2 % over; starter's own "Asphalt shingle roof, whole roof" sheathing carries 10 %. Seat 2/3: short on a hip.
- clashes, vif, check, export ifc, estimate by-item, export supplier/estimate on p.json: all ran rc=0.
- by-item splits Footing concrete 10.5780 CY and Wall concrete 14.1036 CY; yard sheet pools them as one 25 CY (two pours).
- Test: waste 15 on south board line, 0 on east: 227.2027+0.5156-0.775=226.9433 -> 227 (held) but the yard note drops "includes ... waste" entirely when lines differ (25 of 26 carry 10 %): reads as no waste (P3).
- D-candidate P1: `set t8.json "Gypsum board" order "48 SF/sheet"` (4x12): yard 152 sheet, lines re-figured, but price stays $14.20/sheet (a 4x8's price) for a 4x12: Material falls $1,075.44 (125,204.19 -> 124,128.75), PRICE 425,960.94 -> 424,683.31, and the command says nothing about the price or the job cost (unlike `set ... price`, which says job cost before and after). Seat 3.

## Findings, by cost (final)
D1 P1 seat 3: `set "Gypsum board" order "48 SF/sheet"` keeps $14.20/sheet: Material -$1,075.44, PRICE -$1,277.63, nothing said. High sure (behaviour).
D2 P2 seat 1/3: first-floor wall board figured at 10 ft (level height) under a 12 in framed floor; ceiling is 9 ft (ceiling light 8.8+0.2). ~266 SF / ~9 sheets too many, plus mud, tape, screws, hang labor. Medium sure.
D3 P2 seat 3/PM: Bought whole ($506.31; vapor barrier $210.46) in no total, absent from PM sheet, typed values in workbook. High sure.
D4 P2 seat 2: yard rows carry no size/product (board thickness/length, pail size, roll length, concrete mix). High.
D5 P2 seat 4: footings + stem walls pooled as one 25 CY though two pours (11 + 14.25/14.5); whole CY vs quarter yard; slab is a second material rounded on its line (15 CY, $79.44 over 14.5185) outside the rule and outside Bought whole. Medium-high.
D6 P2 seat 1: subcontractor --division 9 empty. High.
D7 P2 seat 2/3: hip roof sheathing 0 % waste (45 sheets); starter's other roof assembly 10 %. Medium.
D8 P2/P3 seat 1: mud light, no setting compound, no corner bead, no MR/cement board; screws by 25 lb box in my trade (unchecked). Medium.
D9 P3 notes: mixed waste drops waste word; rafter group reads 1 piece for 4; "a count is whole" loses figures; "includes 10 % waste; 227.2027 worked out" order ambiguous.
D10 P3 seat 2: a "whole" line leaves the price list and makes a 2nd yard row for the same board.
D11 P4: show factors rounded 0.0015/0.0021; whole/exact only in an error; "81 sheet" singular; show header "(the working name)/..."; paper with no lap allowance (unchecked).
Held: (a)(b)(c)(d)(e) arithmetic, (f) wrap and no repeated notes, (g) plain recap has no Bought whole (no baseline to compare).
