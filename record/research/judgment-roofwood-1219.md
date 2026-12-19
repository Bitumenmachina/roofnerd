# The roof's wood, waste and what a finisher buys, judged from five seats (2026-12-19)

A judge (Opus) that did not build it, on the program of commit d7f9b994 (contract 410C
merged), from the command line only, with the starter's table and the divisions' page to
read: a framer and roofer, a drywall finisher and painter, a tile setter and a hardwood
floor man, the builder's estimator, and the yard's counter. Every price and name in it is
made up. What is decided about each finding is `record/DECISIONS.md` call 421. The judge's
notes follow as it wrote them; the paths in them are of its own work folder. Where its
notes name the job's id, they show the word call 409 is to change.

## Step 1 recap (buildos sixteen j.json --assembled; buildos estimate j.json)
Material ~$125,536.43 475 lines; Labor ~$46,734.56 148 lines 841.4611 hr; Supervision 40,800; Subcontract 135,964.23; General 9,850; Job cost 358,885.22; OH 10% 35,888.52; Profit 8% 31,581.90; PRICE ~$426,355.64. Matches (e). Div 5 Metals: none (no steel). Supplier sheet: "59 rows to quote" (said and 63 lines of file incl 3 header lines + col header).
## Supplier sheet (sup.csv) first read
- No roofing (shingles) row on the yard sheet; no starter/ice/drip (f known). Check if roofing is subcontract.
- Joint tape 2445.5245 LF, Board screws 17.8457 lb: not whole, not by roll/box. Compound 63 gal (not pails/boxes). Primer 19 gal.
- Hip rafter 90 LF, ridge board 12 LF (by LF, (f) lengths known).
- Thinset 1.8826 bag = 160 SF/85 (no waste on setting materials), tile 176.0173 = 160.0157*1.10.
- Concrete (footing?) 24.6816 CY not whole, while slab 15 CY whole.
## Seat 1 roof
- Hip hip-0081: plan (41,-1)->(26,14) = 21.2132 LF; pitch 6/12, run 15 ft -> rise 7.5; sqrt(450+56.25)=22.5. Program 22.5 LF true length. HOLDS.
- Ridge 12 LF (26,14)->(14,14), 2x10 by LF. 2x10 ridge on 2x8 at 6/12: plumb cut 7.25*1.118=8.1in > 7.25, so 2x10 right. 2x10 hip ok.
- Ridge cap and vent: one line 12 LF ~$14.50 (made up). Hip cap metal 22.5 LF each. Roofing = Standing seam [Subcontract] so no roofing row on yard sheet - consistent.
- MISSING not in (f): ceiling joists / rafter ties, any collar ties, hurricane ties. No line found (grep ceiling joist|rafter tie|collar|strap|truss). 2x8 @24 in rafters on ~14 ft horizontal run with no ceiling joists - likely over span (IRC table ~11-12 ft; medium sure, from memory).
## Seat 2 by hand (all to 4 places HOLD)
- south wall-0010 board 329.99 SF: cmpd .0094*329.99=3.1019 gal; tape 122.10 LF; screws 0.8910 lb; primer 0.9428 gal; paint 1.65 = 2 coats @400. HOLDS.
- hall partition wall-0014: 615.41 SF both faces: 5.7849 / 227.70 / 1.6616 / 1.7583. HOLDS. Exterior one face, partition both faces HOLD.
- living room ceiling 614.72 SF: 5.7784 / 227.45 / 1.66 / 1.7563. HOLDS.
## Seat 3 by hand
- living hardwood 614.72*1.05=645.456 (645.4547) HOLDS; paper 614.72 no waste. bath tile 53.539*1.1=58.893; thinset /85=0.6299; grout /177=0.3025 HOLD. utility 52.9375 -> .6228/.2991 HOLD. Waste not on thinset/grout/paper (reasonable).
- CONCERN: living/kitchen/office hardwood are on floor-0009 = the 4 in SLAB, with "underlayment paper" (felt). Solid hardwood nailed on slab with felt is not how it's done: needs sleepers/plywood over vapor retarder, or engineered glue-down + moisture barrier. No such line.
- Upper bath room-0069 is on the FRAMED floor (floor-0044 subfloor+2x10): tile + thinset with no cement backer board / membrane line. Missing.
- No attic / ceiling insulation anywhere (grep attic|blown|ceiling insul). Top-floor ceilings under the hip get board and paint but no insulation and no ceiling joists.
- Foundation "Concrete" 24.6816 CY on yard sheet unrounded and no waste, while slab 15 CY whole with 5%. Inconsistent.
- Slab: 1120 SF*1.05=1176/81=14.52->15 CY. HOLDS. Gravel 1120/81 -> 14 CY no compaction.
- FINDING waste not said on the estimate line: `buildos estimate` line "Hardwood flooring ~645.4547 SF" and `export estimate e.csv` row "living room,Hardwood flooring,Material,645.4547,SF,...,Note: made of Hardwood flooring" - no "5 % waste" or net 614.72. Only `show room-0039` says "waste 5 %", "with waste 645.4547". Same for slab concrete line 22 (no waste note). Claim (b) "a line with waste says so" not met on the sheet a person reads.
## Library sources (seat 4)
- USG Sheetrock finishing handbook table per 1,000 SF (compound 9.4 gal lightweight, tape 370 ft, screws 2.7 lb Type W): specific enough to check.
- Benjamin Moore Ultra Spec 500 primer N534 TDS 350-400 SF/gal, low end: specific. Ceiling paint source is Eggshell T538 (ceilings are normally flat) - minor.
- VersaBond 85-95 SF/50 lb at 1/4 sq notch; grout card 177 SF/25 lb 12x12 1/4 joint: specific.
- Tile waste 10 %: "a tile maker's guidance read from a search extract, not opened" - NOT checkable, no maker named. Weak.
- Hardwood 5 %: AHF (Bruce) solid strip instructions. Note those instructions are for solid strip, which (as I recall, medium) is not to be laid on a slab on grade - and this sample lays it on the slab.
- Underlayment paper row: no ordered-by, no source, no unit size; yard sheet 1955.89 SF Known.
- Ridge board/hip rafter 2x10: no where-from for the size.
- Library still carries "Ridge, steel beam and cap" assembly (not used in the sample: Div 5 none). OK.
- Yard sheet units: compound 63 gal (sold in pails/boxes 4.5 gal / 3.5 gal), primer 19 gal (5 gal pails), tape 2445.5245 LF (rolls 250/500 ft), screws 17.8457 lb (5/25 lb boxes) - the counter cannot pull tape or screws as written; gal rounding is not a pail count. 8 rounded rows = vapor, weather, compound, primer, paint, thinset, grout, underlayment: matches (e).
## Seat 4 money tries
- `set m.json room-0039 waste 0 --line "Hardwood flooring"`: line 614.7188, Material -239.74, PRICE 426,070.83 (diff 284.81 = 239.74*1.1*1.08), yard 2022.9493. HOLDS.
- waste -5 refused (0 to 1000), "ten" refused, "1e3" refused, "" refused, "5%" taken as 5. 100 accepted silently (doubles the floor); 1000 % is the cap - no caution on an outlandish waste. Message "set room-0039 waste = 0 %" does not name the line.
- FINDING: the line's rate cannot be changed. `set r.json wall-0010 "order factor" 0.0188 --line "Joint compound"` (and ordered_at / "ordered at" / rate) refused: 'carries "order_factor", which its quantity, "net_area", does not use'. `show` lists "~ order factor" as an Assumed value; the estimator cannot correct USG 9.4 -> his own rate on the line. Same refusal for slab "order factor" 80. Workaround: quantity formula "net_area * 1.2" works, moves line (3.7223), Material (+3.10), PRICE (+3.68), yard (62.75). Message is misleading.
- Tape set Known $0.03 (made up): job cost +24.44, says 26 lines on 26 things. HOLDS. Then price unknown: 26 lines "no figure", recap "leaves out 26 lines", PRICE says so and names each. HOLDS.
- remove-line wall-0010 "Primer, one coat": -$30.17, 448 lines, yard primer 17.9416 -> 18. HOLDS.
- Board: 26 rows each rounded up to whole sheets = 241 sheets; once on the job at 10 % = 228 (6609.53 SF). Per-row rounding, while thinset/grout round once. Low (pre-existing).
- CORRECTION: the rate field is `order` (hint printed by an error elsewhere): `set q.json wall-0010 order "0.0188 gal/SF" --line "Joint compound"` works: line 6.2038, Material/PRICE move. But (i) `show` calls it "order factor", library "Ordered at", message "ordered at", and `set ... "order factor"` is refused with a misleading message; (ii) setting the rate detaches the line's PRICE from the price list: later `set "Joint compound" price $6.00` leaves wall-0010 at $5.00 (it says so, names the fix: made_of). A coverage-rate fix should not freeze the price. Yard sheet still counts it (65.2315). Medium.
## Step 7: sixteen p.json (Material 203,387.93; PRICE 468,050.22) ok; house h.json makes, estimate says "Nothing in this job has a cost line" + names 239 unpriced things (ok, unpriced by design); clashes 11 (5 findings 6 VIF); vif 89 questions ~$17,316.62; export estimate csv/xlsx (885 formulas), ifc (576 KB, 830 lines said not written), supplier xlsx 59 rows, subcontractor 202, pm 830; check j.json agrees. ALL RAN. `export csv` is not a verb (prints a usage hint).
- Sample job name in `show` header still "(the working name)/sample-whole-house-not-a-real-job" (old folder name). Low.
- Brief says one storey; the sample has two levels (slab floor-0009 + framed floor-0044 with 2x10 joists, walls on both, eave at 19 ft). Not a defect of the program; the brief is off.
- divisions.md: 291 rows / 45 assemblies matches the library file (292 lines incl header). Ridge 2x10 says IRC R802.3 "read in an extract" - but the library row has no cell for it (said).
## DONE - see final report
