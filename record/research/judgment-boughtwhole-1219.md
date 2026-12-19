# Judge 411b notes

## Step 1 (assembled sample j.json)
Recap: Material ~$125,536.43 (475 lines); Bought whole ~+$410.23 "8 materials sold whole; not in the price"; Job cost ~$358,885.22; PRICE ~$426,355.64. Totals match claim (a). Overhead 10% 35,888.52, profit 8% 31,581.90 on cost+OH -> 358885.22*1.1*1.08 = check below.

## Step 2 (b) the eight adds, by hand
Yard sheet rows with "x unit worked out": Vapor barrier 1 roll (0.381), Weather barrier 3 (2.5039), Joint compound 63 gal (62.1296), Primer 19 (18.8844), Paint 34 (33.0479), Thinset 2 bag (1.8826), Grout 1 bag (0.9041), Underlayment 2 roll (1.4088).
Summed dollars of each material's lines off printed estimate ("made of"): 129.54, 438.18, 310.65, 604.34, 1520.23, 45.19, 19.90, 133.84.
dollars x (whole/worked - 1): 210.46, 86.82, 4.35, 3.70, 43.80, 2.82, 2.11, 56.17 -> sum 410.23. ALL EIGHT MATCH (b) to the cent. HELD.
(W-w)*unit price gives the same except Underlayment 56.16 (1c, from per-line cents rounding). Negligible.

## Step 2, edge cases of the formula (seat 1)
- Different unit prices in one row: `buildos set j2.json wall-0010 unit_cost 60 --line "Paint, inside face, two coats" ...` -> "the line has its own price and "ordered at" now; it no longer follows "Paint"". Yard sheet then has TWO paint rows: `"Paint, inside face, two coats",2,gal,...,1.65 gal worked out` and `Paint,32,gal,...,31.3979 gal worked out`. Recap: Bought whole ~+$415.13, 9 materials. By hand 99*(2/1.65-1)=21.00 + 1444.33*(32/31.3979-1)=27.69 -> +4.89 over 410.23 = 415.12 (1c). Figure = what yard bills for those two rows. HELD for the arithmetic. So a row never has two unit prices (own price splits it off) -> weighted average never arises.
  B-note (seat 2, pre-existing): the yard is asked to quote "Paint, inside face, two coats" as a product: a line name, not a material name; and two paint rows rounded separately (2+32=34 here; could be 1 gal more than one row in other cases, and that extra IS counted in Bought whole, so the recap is honest about it). Low cost.
- Existing work kept: `buildos mark j4.json wall-0010 existing --keep ...` -> recap unchanged ~+$410.23; yard notes read `includes 0.3667 roll on work existing to remain; 2.5039 roll worked out` and `includes 57 EA on work existing to remain; with 10 % waste`: order as claimed (f). HELD.
- Line switched off: only labor lines can be. `buildos labor j5.json wall-0010 off --line "Paint, inside face, two coats"` -> `is switched off, and only a Labor line can be`. Wording B (seat 1): reads as if the line IS switched off; meant "cannot be switched off; only a Labor line can". Low cost, certain.
- Supplier quote: `set j3.json "Paint" price '$40.00/gal' --supplier "Harlow..."`: there is no verb to choose a supplier for the job; the estimate stays at the estimator's price, and Bought whole stays at the estimator's price (410.23). The SUPPLIERS SIDE BY SIDE totals carry no "bought whole" for each yard. Yard's real overrun = its own price x whole-extra, so Bought whole is only right at the estimator's price. Expected; worth a word (seat 1). Medium-low.

## Step 4 (d)
- `set k1.json "Paint" price unknown ...` -> recap `Bought whole ~+$366.43  7 materials sold whole; not in the price; 1 more has a line with no price` (410.23-43.80 = 366.43). Material row says `? leaves out 26 lines`. HELD.
- `set k2.json wall-0010 unit_cost unknown --line "Paint, inside face, two coats"` -> line leaves "Paint"; recap `~+$394.13 8 materials...; 1 more has a line with no price`. By hand 410.23-43.80+27.69 = 394.12 (1c). HELD.
- B (seat 1, sure): a line with NO QUANTITY on a rounded material is not said on the Bought whole row. `set k5.json wall-0010 quantity "net_area * coats" --line "Paint, inside face, two coats" --with "coats=2"`, then `set k5.json wall-0010 coats unknown --line ...`. Line stays `made of "Paint"`, `no figure`. Yard: `Paint,32,gal,Assumed,1 of its lines has no quantity and is not in this: south wall; 31.3979 gal worked out`. Recap: `Bought whole ~+$394.13   8 materials sold whole; not in the price` -- no "leaves out"; Paint counted at +27.69 (31.3979->32), when the missing ~1.65 gal would take it to 34 (+43.80). Silent omission on that row (Material row above does say `? leaves out 1 line`).
- Same via `set k3.json wall-0010 order unknown --line "Paint..."`: line leaves Paint; reply says "it has no price of its own" yet estimate prints the line at `~$46.00/gal` (contradiction, seat 1, low). Yard `"Paint, inside face, two coats",no quantity,gal,Unknown,...`; Bought whole again says nothing of that row.
- Note: there is no `explain` verb (brief names one); `show` gives the line's figures.

## Step 4/5 on a small job made by hand (s*.json, "Small test (made up)")
- `buildos show s.json` prints a header line `(the working name)/small-test-made-up`: the old name "(the working name)" on screen (seat 1, words, low, sure).
- A material made with `buildos material s.json "Paint" gal` + `set s.json "Paint" order "350 SF/gal"` rounds EACH LINE up (job file round_up true; line 0.514 gal -> `~1.00 gal`, in the price). No command-line way found to have it rounded on the job total instead ("350 SF/gal on the job" etc. refused). So a hand-built job never shows Bought whole; per-line rounding over 26 walls would put up to ~26 gal extra INTO the price. (Brief (h) knows per-line rounding; seat 1: I can live with it for board by the sheet, not for paint by the gallon wall by wall.) Medium.
- `set ... overhead 10` reply `no measure changed` though overhead was set (low, words).
- Only rounded material with no price (job file edited to round_up false, s3.json): `Bought whole  no figure   ? 1 material sold whole has a line with no price`. HELD (d).
- s4 at $40/gal (made up): 0.5143 gal $20.57 -> `~+$19.43 1 material sold whole`. HELD.
- Tiny (s5, 9000 SF/gal): 0.02 gal $0.80 -> `~+$39.20`. Right. Words "not in the price" for an add 49x the material: fair but seat 1 would want it in.
- B (seat 1, low, sure): rounding amplified. s7 (7700 SF/gal): worked 0.023377 gal, line $0.94, recap `~+$39.23`; the yard bills (1-0.023377) x $40 = $39.06. The formula dollars x (whole/worked-1) multiplies the line's cent-rounding (and the 4-place worked figure) by the factor (~42 here). (W-w) x unit price would be exact. Pennies to tens of cents; only bites on tiny rows.
- Already whole (s6, 180 SF/gal -> exactly 1 gal): no row, no note. HELD.
- Not-sold-whole units (SF, LF, lb, CY) in the sample: no rows. HELD.
- Same name, other unit: `material s8.json "Paint" qt` / "paint" / "Paint " all refused ("already has a material called"). A line price in another unit refused. HELD.

## Step 6 (c) workbook
`buildos export estimate j.json est.xlsx` (the brief's `export xlsx` is not a verb; `export estimate` is). Recap tab: A17 "Bought whole", B17 410.23 (a plain number), E17 "8 materials sold whole; not in the price; as written: Assumed". Below Price (A15), one blank row between. No formula on the tab names B17 (Job cost = SUM(B4:B9); Price = B10+B12+B14). HELD.
Note (seat 1, low): B17 is fixed; if the estimator changes a price on the Estimate tab the formulas follow and B17 does not. "as written" says so only obliquely.

## Step 7 (f) waste where read
Lines: wall-0010 "Studs, 2x6 at 16 in" 10 %; room-0039 "Hardwood flooring" 5 %; room-0041 "Tile flooring" 10 %; footing-0285 "Footing concrete" 5 % and "Footing bars, #4, continuous" 12.5 %; floor-0009 "Concrete, 4 in slab" 5 %; none: wall-0010 "Batt insulation".
- Printed estimate under each: `made of "Stud, 2x6", with 10 % waste` etc.; batt: `made of "Batt insulation"`. `buildos show` agrees for each (`~ waste: Studs, 2x6 at 16 in 10 %`, `with waste: ... 57 EA`; hardwood 614.7188 x 1.05 = 645.4547; tile 53.5391 x 1.1 = 58.893 by hand). HELD.
- Estimate CSV Note: `made of ""Stud, 2x6""; with 10 % waste`; batt: `made of ""Batt insulation""`. PM CSV same. HELD.
- Sub sheet: only Subcontract lines, and a line made of a material cannot be Subcontract (`cost-type j7.json room-0039 subcontract --line "Hardwood flooring"` -> refused, "its cost type is Material"). So in the sample no drywall or flooring sub line carries waste. Made one: `line j7.json room-0039 "Hardwood, furnish and install" floor_area --cost-type subcontract`, `set ... waste 8`, `unit_cost '$11/SF'` (made up). Sub sheet: `living room,"Hardwood, furnish and install",663.8963,SF,Assumed,with 8 % waste,...`; PM and estimate CSV same. HELD.
- Seat 3 (flooring sub, medium): he is given 663.8963 SF with waste in it and not the net 614.72 SF he measures and bids per SF installed; he must divide back out or he adds his own waste twice. Four decimals of a SF is not how he writes it. Would want "614.72 SF net, 663.90 SF with 8 % waste".
- Word collision (seat 3, plumber, low): sub sheet already has rows "waste from water closet 1, piece 1 of 2"; a waste % on such a line would read "waste from water closet ... with 10 % waste".
- Yard sheet rows WITH waste: Concrete 4 in slab 5, Stud 2x6 10, Plate 2x6 10, Gypsum board 10, Stud 2x4 10, Plate 2x4 10, Hardwood 5, Tile 10, Concrete 5. WITHOUT: Bar #4 (lines mixed: 12.5 % on footing bars, none on vertical bars -> correctly no note, but the yard is not told any of 510 lb is waste); Lap siding and Wall sheathing (no waste on any line; the starter puts no waste on siding, sheathing, subfloor, roof sheathing, roof underlayment -- library, not this change; seat 1 would question siding at 0 %).
- Seat 2 (counter): "389 EA ... with 10 % waste" reads to me as "waste is in the 389". Mostly clear; "incl. 10 % waste" would leave no doubt. Low.
- Studs: 51 x 1.1 = 56.1 -> 57 on the line with no word of the rounding (anchor bolts do say `rounded up to 6: a count is whole`). Inconsistent; low.

## Step 8 (g) waste values, on wall-0010 "Batt insulation" (w.json)
- 50 -> `set wall-0010 waste = 50 % (Assumed)` no warning; 50.5, 60, "60 %", 150, 1000 -> `...: over half again; check it`. 0 taken, note drops off the line. -5 and 1001 -> `its waste has to be a percentage from 0 to 1000`. "abc" -> not a number. HELD as claimed.
- Words (seat 1, low): for 150 % or 1000 % "over half again" understates (1000 % is eleven times the quantity) and it is still taken. An estimator would want 1000 % refused or said plainly ("eleven times what is drawn").
- Display: at 50 % `~494.99 SF`, at 50.5 % `~496.6350 SF`: two places one time, four the next (low).
- Waste is taken on a LABOR line: `set w.json wall-0010 waste 10 --line "Insulate the wall"` -> estimate `Insulate the wall ~2.4199 hr ... with 10 % waste`. Waste of hours is not a trade's idea (labor factor / allowance is); seat 1, low-medium.

## Step 9 (e) and nothing else broke
- `sixteen p.json` (plain): recap has no Bought whole row; yard sheet 0 rows "worked out"; p.xlsx Recap ends at Price. HELD.
- `house h.json` + `estimate h.json`: runs, "Nothing in this job has a cost line" (no prices; expected).
- clashes, vif, export ifc, export supplier .xlsx, pm .xlsx, subcontractor .xlsx, estimate .csv on j.json: all rc=0.
- Round trip: `import prior j8.json est.csv --name self ...` -> 830 lines, "not used: 0"; `compare j8.json` -> every line +0.00, "the prior estimate's lines add to $358,885.22", same as job. The waste words in Note do not break reading back. HELD. Workbook Estimate tab Note carries `made of "Stud, 2x6"; with 10 % waste`. HELD.

## Step 3 (words, seat 1) -- my reading
- I understand "Bought whole ~+$410.23" only because I was told. "sold whole" / "bought whole" is not how a yard or estimator says it; "round-up to full units (rolls, gal, bags)" or "Ordering overage" is nearer. An owner would not understand it, and "not in the price" next to a "+" figure reads like a hidden extra.
- Placement: it sits indented as if a cost type, between Material and Labor. Add the column and you get $359,295.45, not the Job cost $358,885.22. Medium risk of someone (owner, PM) adding it in, or thinking Job cost is short.
- In or out: I would want it IN the job cost (as its own line, Material, Div of each material) -- the yard WILL bill it; leaving $210 for 0.62 roll of vapor barrier out of the price is money given away. At minimum the same rule as gypsum board (which IS in the price, rounded per line). Two rules for one fact (whole units) is what I would not trust. Not mine to decide.
- Missing: which eight. Nothing in `estimate`, `price list` or the workbook names them; only the yard sheet's Note "x unit worked out" tells. Per-material adds (b) are nowhere on screen. Medium.
