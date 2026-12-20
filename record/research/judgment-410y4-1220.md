# Judgment: a far-off price is held (contract 410Y4), and four mends of the bearing (2026-12-20)

A judge on Opus that did not build it, on the program of the lead's tree over 110b5134 with
410Y4 carried on: as the builder's estimator, a yard's contractor desk and the bookkeeper for
the price list; as a structural engineer for call 435's four points. Its notes as it wrote
them; what was decided is `record/DECISIONS.md` call 437. Every job, yard and price in it is
made up.

# Judge notes j410y4

## Part one
Setup: sixteen j.json --assembled; job cost $358,552.98 confirmed. quote.csv 59 rows.
(a) fa.csv: all rows est x1.10, Stud 2x6 = 2933.06 (389x7.54 row total), Header 1.32 (1/3), Window unit 2160 (exactly 2x), Cabinets 7400 (exactly half), Paint 91.54 (1.99x, set), Gravel 19.01 (0.5003, set).
 -> set 55, held 4 with right words; job cost 368,449.59. My hand figure from price list riding/price = 368,449.72 (0.13 off: my q derived from rounded riding; to check).
 -> file with held rows emptied (fa0.csv): byte-identical to ja.json. HELD.
 -> line-by-line diff of estimate (est0 vs estA): 55 materials changed, each line's new price = sheet price; 4 held not changed; delta 9,896.61 = 368,449.59-358,552.98. moved most: Hardwood +1,601.85, Paint +1,504.99, Kitchen +820.00 -- match per-material line deltas, largest first.
(b) fb.csv / fb2.csv ratio words. Correct: 15x, 68x(68.46), 201x, 241x, 151x, 2.5x, 10x (9.96), 12x (12.4), 9.9x, 10x (10.085), 45%, half (0.49), 1/5, 1/3 (3.003, 3.04), 40%, 1/4, 43% (1/2.3), 13% (1/7.6), 33% (1/3.06), 1/10 (1/10.04), 1/200, 1/42,000.
 BROKE (letter of b): 1/N given where 1/ratio is not whole to one place, once 1/ratio >= 10:
   Window treatment $3.44 vs $340 (1/98.84) -> "1/99 of" (expected 1%)
   Subfloor $0.37 vs $36.50 (1/98.65) -> "1/99 of"
   Door hardware $7.11 vs $145 (1/20.39) -> "1/20 of" (expected 5%)
   Closet shelving $12.50 vs $620 (1/49.6) -> "1/50 of" (expected 2%)
   Cabinets $98.40 vs $14,800 (1/150.4) -> "1/150 of"
   Laundry $221.15 vs $2,300 (1/10.4) -> "1/10 of" (expected 10%)
  Looks like the rule rounds 1/ratio as N times is rounded (whole at 10 and over). P4.
 BROKE (letter): "Q x P is the held price" fails where held/Q is not whole cents:
   Plate, 2x6 $931.00 -> "(66 x $14.11)" = 931.26; Rafter 2x8 $1,240 -> "(68 x $18.24)" = 1,240.32. P4.
 Row-total phrase threshold: Stud 2x4 $625.60 = 136 x 4.60, 4.60 is 10.8% over 4.15 -> phrase rightly absent. Concrete slab 2475 = 15x165 -> "(15 x $165.00)" (the job's own price times quantity; true).
(c) --supplier Harlow: Stud $3.50 held "half of its earlier $7.10" (vs job's 6.85 it would be 0.511 = not held) -> compared with the yard's own. Window unit (Harlow never quoted) vs job's $1,080. HELD.
 No own price (set Stud estimator unknown): 3 yards 6.85/7.10/7.25 -> median 7.10: 3.55 held, 3.56 set (+1,384.84 = 389x3.56 ok), 14.20 held, 14.19 set (+5,519.91 ok). "the yards' $7.10" said.
 2 yards (North Fork unknown) median 6.975: 13.95 held, 13.94 set, 3.49 set, 3.48 held. HELD. Words "$6.975/EA" (three places) P4.
 1 yard (Cedar 6.85): 13.70 held, 13.69 set -> words "the yards' $6.85" with one yard: P4.
 None: taken, "1 price had none before it: nothing to check it against" (known; job cost to $1.5M on a row total -- known, not reported).
 New yard Pine Ridge quoting 4 times: 10.00 set ("had not quoted"); 20.50 held "2.1 times its earlier $10.00"; 5.00 held "half of its earlier"; 19.99 set (2.92x the job's 6.85) -- a yard compared only with itself can ratchet by just-under-2x each time. P3 observation, by design per claim.
 Same material twice in one sheet: neither used, both rows named. Good.
 Finding: Lap siding's estimator price reads '$4.35/SF (North Fork Millwork's price list...)' after North Fork re-quoted $4.50 via --supplier; the job's price still names the yard as its source though the yard's figure moved. P2/P3, seat estimator/bookkeeper.
(d) --take-far on fa.csv: set 59, notes "twice it or more; check the unit" per far row; job cost 1,517,183.58; diff = 1,158,630.60 = 9,896.61 + 1,138,295.69 (stud) - 521.70 (header) + 18,360 - 7,400. HELD. (P4: the take-far note for Stud says "check the unit" and drops the "reads like the row's total" hint the held reply gave.)
 Row totals sheet ft.csv (Price = Q x est*1.05 every row): set 7 = the Q=1 rows (Vapor barrier, Entry door, Kitchen appl, Cabinets, Countertops, Grout, Laundry), each right to land (total of 1 = unit price). held 52, all with "reads like the row's total". Job cost +1,609.97, hand: 6.48+107.50+410+740+230+0.99+115 = 1,609.97. HELD.
(e) Per-many headings alone, all refused "the column "X": priced by more than one; a price for one is wanted", file unchanged: Price per M, Price/C, Price per 100, Price per thousand, per 1000, $/MBF, Unit price (per M), PRICE/M, price / m, Price per MBF, Price/CWT, Price per C, PRICE PER M, Price per 1,000, Price /100, Price per hundred, Per M, Cost/M, $/M, Price/MLF, Price/MSF, Price per Mbf, Price (per C), Price per Cwt, Price/Mbf, Price, per M, Price/1000, Price per 1000 ft.
 BROKE: "Price (M)" and "Price (C)" are read as a price for one (rc 0; all 59 held at 1000x/100x, so no money moved here; but where nothing is there to compare -- a first price -- they would be taken). P2, clerk/estimator.
 "Price @M", "Cwt price", "M price", "Price-M" -> "no Unit price column: write the sheet again" (refused, safe; wording known).
 Unit headings: Price/LF, Price per LF, Price/lf set 12 LF rows, other 47 "it is bought by the CY and priced by the LF" ok. $/EA, Price/ea, Price per piece, Price/pc set 22 (EA + piece rows: piece taken as EA). Price per sq / Price/SQ: all 59 not used naming both units.
 Price (each), Each, PRICE EACH, Price per unit, $/unit, Your price, Net price: read, set 59, cost 361,080.57.
 BROKE-ish: "ea." and "Price ea." refused as no price column (a clerk's commonest heading). P3 clerk.
Total headings alone (Ext, Extended, Amount, Total, Ext. price, Extended price, Line total, Ext Price, Total price): refused 'no Unit price column', file unchanged. Beside Price: named 'not read: the column "Ext"', Price read; 361,080.57 checked line by line (+2,527.59). Price (M) beside Price: 'not read: the column "Price (M)"' with no reason.
 Cell forms: $7.54, $4.10/LF, $1,100.00, 15,200 read. '47.50 ea', '150.00 EA' refused 'not a figure' though '$4.10/LF' is read (P4). 'Fascia 3.20/ft' refused 'bought by the LF and priced by the ft' (known unit spellings). BUG P4: '3,05' -> 'if it is the decimal mark, write a point (9.05)': the example figure is not the row's (should read 3.05). Negative, zero, N/C, call, (5.00), 4.6K refused sensibly.
(f) Refused as claimed: "Unit cost"+"Price", "Cost"+"Price" -> 'two columns could be the price: ... keep one', file unchanged. Either alone read. "Unit price"+"Price" (either order) reads Unit price, names "Price" not read. Cost+Unit price, Cost+Each, Net price+Cost, Unit cost+Unit price: the price-word column read.
 BROKE P1 (estimator/bookkeeper): "Unit cost" beside a per-one price word other than "Unit price" -- "Price each", "Each", "Net price", "Your price", "Price/EA", "$/unit" (either order) -- reads UNIT COST and names the price column 'not read'. With Unit cost at 1.5x and Your price at 1.02x, all 59 set at 1.5x (under 2x, so nothing held): job cost 358,552.98 -> 421,133.62 (+62,580.64, checked line by line against f15.csv), from the yard's cost column. Also "Unit cost"+"Price"+"Your price" -> Unit cost read, both price columns not read: not refused.
 P2: "Cost each" beside "Price" -> Price read, "Cost each" quietly not read (not refused as "Cost" beside "Price" is).
(g) p.json (job cost 393,981.66, 36 rows). Lines each hold one price. fp.csv: Gypsum hung $5,633.73 held "2,347 times the job's $2.40/SF; reads like the row's total (2253.49 x $2.50)"; Door hardware $92.50 held half of $185; Cabinets and countertops $37,000 held 2x; Window unit 1200 and Hip cap 23 set on their lines, +850 +90 = +940 hand = program. 
 Set wall-0010's gypsum line $2.60: row 10 "its 8 lines hold 2 prices ($2.40/SF, $2.60/SF): not set; price each line". HELD. (P4: "2253.49" without thousands comma beside "2,347 times".)
(h) fm.csv: Window +170, Cabinets -170: 'the job cost is as it was' + 'moved most: Cabinets -$170.00; Window unit +$170.00' HELD. fm2.csv five moves (-170,+170,+10,-10,+1; net +1.00): names three (sum +10), the -9 rest not said anywhere; tie at third place (Kitchen +10 shown, Laundry -10 not). Bookkeeper cannot reconcile from the reply: P3. Earlier fa: three named match line deltas.
(i) fa.csv brought twice onto ja.json: set 0, held 4 (same words), same 55, byte-identical. HELD. Window unit set by hand to $2,160 (source 'the yard confirmed by phone'), then fa.csv again: 'set: 1  Window unit: $2,160.00/EA still, where from now a yard's prices (made up)', the other three still held, cost as it was 386,809.59; the hand source is overwritten by the sheet's (P3 bookkeeper: the phone confirmation is lost from the price's where-from).
(j) Every refusal above left the file byte for byte (cmp): heading refusals, two-columns, missing --source, --status Unknown, no file, --sheet on CSV. HELD.
 XLSX fx.xlsx: Stud row total held; Header formula with no saved figure named and not used; rest set. Good.
 Clerk's Unit column changed to M / C / MBF / EA: each row not used, naming both units. Good.

## Part two
(p) floor 10 in at level 9 ft: wall heights taken: 8.0833333 ft, 8 ft 1 in, 8.08 ft (0.04 in under), 8 ft 0 15/16 in, 9.0833333 ft, 9 ft 1 in, 9.0867 ft, 9 ft 1 1/16 in. Refused: 8 ft 0 7/8 in ("stops 0.93 ft under this floor"), 8.0775 ft, 8 ft 0 29/32 in ("0.92 ft"), 9 ft 1 1/8 in, 9.0890 ft, 9 ft 1 3/32 in ("tops out 0.09 ft above this floor's level"). HELD.
 P3 engineer: "stops 0.93 ft under this floor" is measured from the level (9 ft), not from the floor's underside (8 ft 2 in): the wall is 1 1/8 in short of the joists, the words read 11 in. Same in carries/check: 7 ft wall "stops 2.00 ft under this floor" where the gap to the joists is 1 ft 2 in.
(q) sound (8 ft 2 in wall named): carries "the joists of floor 1 bear on it, as that floor says"; 62 joists, longest 14 ft, 868 LF, Known. 
 not bearing: carries "floor 1 says its joists bear on it and they do not: wall-0007 is said not bearing"; joists ~31 ~28 ft ~868. check gives two cautions for the one fact (P4 duplication).
 measured to 7' 0": carries "... they do not: wall-0007 stops 2.00 ft under this floor"; check caution; counts ~31/~28. HELD.
(r) r.json: wall-0007 off the floor (y=40), wall-0008 runs with joists (x=20), wall-0009 sound: check "no joist crosses wall-0007." and "... wall-0008.", none for 0009. HELD.
 BROKE-adjacent P2 (engineer): carries, same job, says of wall-0007 (12 ft off the floor's edge) and wall-0008 "carries: the joists of floor 1 bear on it, as that floor says ... Known: every position it was worked from is Known", and counts both among "walls whose bearing is not said, with something standing on them: 3". check says no joist crosses them. Claim (q) as written names only not-reaching and not-bearing; carries contradicts check for a bearing that crosses no joist.
(s) thickness Unknown, 8 ft wall named (hand edit of q.json; check first refused 'figures in the file do not agree' until a set reworked them): joists ~62, ~14 ft, ~868 LF, extension ~775: HELD for the ~. But check silent and carries says 'the joists of floor 1 bear on it, as that floor says ... Known: every position it was worked from is Known' though whether an 8 ft wall reaches a floor of unknown thickness is not known: P2 engineer. Estimate note does not say reach not known in this case.
 ground elevation Unknown, 9 ft wall: joists ~62 ~14 ~868, check 'whether wall-0007 reaches this floor is not known.', estimate note says it. HELD. BUT carries s2.json says 'No wall is drawn.' and '0 in the job'; carries wall-0007 'is not a wall or a level of this job that has walls'; show wall: 'cannot be placed (its line, its type or its level is not known)'. P2 engineer: carries says as sure there is no wall.
 upper elevation Unknown (wall 8'2"): ~ on all three, check and estimate note say reach not known. HELD. carries still 'bear on it, as that floor says ... Known: every position it was worked from is Known' (P2, contradicts check).
 wall height Unknown (wall-0007 named): ~ on all three, check + note say reach not known. HELD. carries: "No wall is drawn." (P2 again).
 Wall drawn --top upper (t5.json), then by hand:
   ground height Unknown -> 62 / 14 ft / 868 LF no ~ (defensible: top follows the upper level).
   floor thickness Unknown -> no ~ (defensible: a wall to the level reaches whatever the thickness).
   UPPER ELEVATION Unknown -> joists 62 EA, longest 14 ft, 868 LF all WITHOUT ~, check silent; yet show wall-0007 says "cannot be placed (its line, its type or its level is not known)" and carries says "No wall is drawn." The three figures stand Known on a wall the program says it cannot place. P2 engineer, medium sure (reach is by construction, but the program contradicts itself).
   top_level or line marked Unknown with a value: file refused "marked Unknown but carries a value" (fine).
 s1 (thickness Unknown, 8 ft wall): ~ present, but neither check nor the estimate's note says whether the wall reaches is not known (they do in the elevation and height cases). P3.
