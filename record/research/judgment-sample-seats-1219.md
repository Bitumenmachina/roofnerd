# Judge 402: the sample house from five seats

Run on: /home/user/roofnerd/target/debug/buildos (as built), j.json made by `sixteen j.json --assembled`, in this folder.
Yard sheet: quote.csv (52 rows).

(notes written as I go; findings first raw, then sorted by seat at the end)

## Raw findings as found

- RECAP by hand (est.txt lines 1244-1278): 127,391.15 + 23,149.80 + 40,800.00 + 135,964.23 + 9,850.00 = 337,155.18 = Job cost. OH 10% = 33,715.518 -> 33,715.52. Profit 8% is on (job cost + OH) = 370,870.70 x .08 = 29,669.656 -> 29,669.66. Price 400,540.36. Divisions 1-16 sum 337,155.18, lines 628 = 344+77+1+202+4. All right to the cent. (Profit-on-cost-plus-overhead is not said on the recap: "Profit at 8.00 %" alone; an estimator who takes 8% of job cost gets 26,972.41 and a $2,697 gap.)

- HAND CHECK south wall (wall-0010, first floor), `show j.json wall-0010`: 40 ft x 10 ft, face 400, openings 70.01, net 329.99, header length 13.75, sill 10, plate 120.
  studs 51 x1.10 = 56.1 -> 57 x 6.85 = 390.45 OK; plates 120 x1.10 = 132 /16 = 8.25 -> 9 x 13.60 = 122.40 OK; headers 2 x 13.75 = 27.5 x 3.95 = 108.625 -> 108.63 OK;
  sills 10 x .86 = 8.60 OK; sheathing 400/32 = 12.5 -> 13 x 21.40 = 278.20 OK; WRB 329.99/900 = .36666 -> .3667 x 175 = 64.17 OK; batt 329.99 x .95 = 313.49 OK;
  siding 329.99 - 106 = 223.99 x 4.35 = 974.36 OK; corner 2 x (10-3) = 14 x 2.85 = 39.90 OK; stone 37 x 95 = 3,515 OK; GWB 329.99 x 1.1 = 362.99/32 = 11.34 -> 12 x 14.20 = 170.40 OK;
  paint 329.99/175 = 1.8857 x 46 = 86.74 OK; frame 400/40 = 10 hr x 58 = 580 OK; siding labor 223.99/30 = 7.4663 x 54 = 403.18 OK.

- HAND CHECK wet wall (wall-0017): 10 ft x 9 ft, face=net 90 SF, "Interior partition, 2x6 without its line Rough sills" (by its type "Wet wall, 6 in"). studs 9 x1.1 = 9.9 -> 10 x 6.85 = 68.50 OK; plates 30 x1.1 = 33/16 = 2.06 -> 3 x 13.60 = 40.80 OK; GWB 2 x 90 = 180 x1.1 = 198/32 = 6.19 -> 7 x 14.20 = 99.40 OK;
  paint 180/175 = 1.028571 gal; shown 1.0286 x 46 = 47.3156 -> $47.32 (program). Exact 1.028571 x 46 = 47.3143 -> $47.31. The program extends the 4-place shown quantity, so a hand check from the printed line agrees (47.32); one from the wall's area is a cent off. Consistent with "what is printed is what is multiplied"; note only. Labor 90/60 = 1.5 hr x 58 = 87 OK.
- HAND CHECK hall partition (wall-0014): 40 x 9 = 360, openings 52.2928 (three doors 7.84 ft wide total x 6.67), net 307.7072; headers 2 x 8.59 = 17.18 x 3.95 = 67.86 OK; GWB 615.4144 x 1.1 = 676.96/32 = 21.16 -> 22 x 14.20 = 312.40 OK; paint 615.4144/175 = 3.5167 x 46 = 161.77 OK; studs 43 x 4.15 = 178.45, plates 9 x 8.90 = 80.10, labor 6 hr x 58 = 348 OK. Stud count 39 (before waste) is the core's figure; not reproducible from the row's formula ("studs").
- south wall net area below wainscot 106 SF = 40x3 - door 3x3 - two windows 5 x 0.5 (sill 2.5 ft sits 6 in inside the 3 ft wainscot) -> OK by hand; the stone line is by LF (37 LF, only the door taken out), so the stone is priced full height under both windows while the siding gives those 5 SF back. Small, but the mason's and siding man's areas do not agree, and nothing says a window sill lands inside the stone.

- HAND CHECK slab (floor-0009), 1120 SF plan, 4 in: gravel 1120/81 = 13.83 -> 14 CY x 38 = 532 OK; vapor 1120/2940 = .38095 -> .3810 x 340 = 129.54 OK; WWR 1120 x .28 = 313.60 OK; concrete 1120/81 = 13.83 -> 14 CY x 165 = 2,310 OK; excavation 1120 x 1.85 = 2,072 OK; place/finish 1120 x 2.40 = 2,688 OK. Slab total 8,045.14 OK.
  BUT: "Slab on grade, 4 in" carries no waste on concrete (0.17 CY over on the round-up, 1.2%), while the library's own "Slab on grade, by its thickness" carries 5%; and no edge form. Vapor barrier and WWR have no lap.
- HAND CHECK framed floor (floor-0044), 40 x 28: subfloor 1120/32 = 35 exactly x 36.50 = 1,277.50 OK (no waste at all, no cut-off: 35 sheets for 1,120 SF is zero allowance); joists 40x12/16 + 1 = 31 x 24.80 = 768.80 OK; rim 2 x 40 = 80 x 2.95 = 236 OK; labor 1120/45 = 24.8889 x 58 = 1,443.56 OK.
  `show` says "joist longest 28 ft", "joist length 868 LF" (31 x 28). A 2x10 at 16 in o.c. does not clear-span 28 ft, and 28 ft 2x10 is not stock (yards stock to 20 or 24 ft). The hall partition at y = 16 ft sits under it; joists would be two pieces lapped over it (16 + 12), i.e. 62 pieces of two lengths, not 31 of 28 ft. Joists Assumed (~) with the direction note; the length is not on the yard's sheet at all ("Joist, 2x10, 31 EA").
- HAND CHECK roof plane 1 (plane-0073): (42+12)/2 x 15 = 405 plan x 1.118034 = 452.8038 SF OK; sheathing 452.80/32 = 14.15 -> 15 x 23.60 = 354 OK; underlayment 452.8038/1000 = .4528 x 95 = 43.02 OK (43.016); standing seam 452.8038 x 11.50 = 5,207.24 OK; sheathe 452.8038/55 = 8.2328 x 58 = 477.50 OK; rafters 20 x 18.40 = 368 OK; frame 452.8038/35 = 12.9373 x 58 = 750.36 OK. Plane total 7,200.12 OK.
  Four planes' rafters 20+20+14+14 = 68 x 18.40 = 1,251.20 OK.
- CERTAINTY on the roof: "rafters 20 EA", "quantity: Rafters ... 20 EA", "extension: Rafters 368 $" all print with NO ~ (Known); the yard sheet row "Rafter, 2x8, 68, EA, 4, Known". Yet the floor's joists, counted the same way (spacing read from the line's name "at 16 in"), are ~ Assumed. The brief says lines made from the model were made Assumed; the rafters are not. Also the rafter count depends on the 24 in spacing read from the line's words ("at 24 in", demos/samplejob.md l.182) and a layout start (3/4 in from the first side) nobody measured. Sure (what is printed); medium on whether Known is meant.
- MAKERS' PAGES: Tyvek HomeWrap 9 x 100 ft = 900 SF: DuPont page lists the 9 x 100 roll (dupont.com/products/tyvek-homewrap.html, via search) OK. IKO Stormtite 48 in x 250 ft, 1,000 SF a roll: IKO product page and TDS (iko.com/na/product/stormtite-synthetic-underlayment/) OK. Stego Wrap 10-mil 14 x 210 ft = 2,940 SF (Stego/retailer spec table) OK.
  Paint: the row cites "Benjamin Moore, Ultra Spec 500 Interior Eggshell N538 technical data sheet: 350 to 400 SF a gallon a coat". The current US TDS is coded T538 (media.benjaminmoore.com/.../T538_TDS_US.pdf, dated 012725) and says "Spread Rate Per Gallon ... 400 - 450 Sq. Ft."; 350-400 is the retail product page's figure. The chosen 175 SF/gal for two coats is conservative (buy over), but the source named does not say it. Sure.

- ROUND TRIP: quote.csv with five prices typed (Stud 2x6 7.10, Wall sheathing 22.00, Weather barrier 180.00, Gypsum board 15.00, Paint 40.00) -> `import prices j2.json quote5.csv --status Known --source "made-up yard"`: "set: 5", each named old -> new. Material 127,391.15 -> 127,527.62 = +136.47. By hand line by line over the 58 lines (each line's shown qty x new price, rounded to the cent, less the old): +136.47 OK to the cent. By the yard's own row totals x price difference (389 x .25 + 84 x .60 + 2.5039 x 5 + 163 x .80 - 25.6778 x 6) = +136.50: three cents apart, from rounding line by line. Assumed part moved +86.07 (the four assumed-quantity materials) OK.
  Small: the importer says "not read: 2 rows above the headings"; the sheet has three (title, note, blank).

- WRONG UNIT: quotebad.csv with Weather barrier "0.20/SF", Paint "$0.27 SF", Underlayment "0.10" -> "row 14: Weather barrier: it is bought by the roll and priced by the SF" (refused, by row, good); Paint refused as "not a figure; write a price as dollars, like $4.25/SF or $180/EA" (the example offered is per SF for a gallon material); Underlayment "0.10" with no unit taken without a word: "$95.00/roll becomes $0.10/roll".
- EXTENDED PRICE: quoteext.csv with the stud row's Price = 2664.65 (389 x 6.85, the row's extended amount, as a yard's quote writes it): "Stud, 2x6: $6.85/EA becomes $2,664.65/EA", no warning; Job cost ~$337,155.18 -> ~$1,371,039.38, PRICE ~$1,628,794.79. The sheet's column says only "Price" (csv and xlsx alike), not "per unit".
- MISSING WORK, grep of est.txt lines 1-1243: no labor line for hanging/taping drywall, painting, insulating, laying hardwood or tile, setting cabinets; labor lines are only frame/sheathe, siding, partitions, floor, roof, doors, windows, base, footing, wall forms. "Gypsum board, hung and finished" is a Material line at $14.20/sheet (a board's price). No ceiling joists, hip rafters, ridge board, attic insulation, drip edge, pipe boot, exterior paint/stain/primer/caulk anywhere ("attic|blown|ceiling joist|hip rafter|ridge board|drip|boot|stain|primer|caulk" = 0 hits on the sheet's lines).
- VIF: 89 questions, ~$17,316.62 riding, while Material alone has $113,178.26 resting on something assumed; nothing about rafter spacing, joist direction or wainscot (count 1 hit for those words, and it is "vent through the roof").

==========================================================================
## FINDINGS BY SEAT (most serious first)

### THE YARD (contractor desk)

Y1. The Price column does not say per what; an extended price is taken as a unit price and the job quadruples without a word. (i) `import prices j4.json quoteext.csv` with the stud row's Price 2664.65 (389 x 6.85). (ii) "Stud, 2x6: $6.85/EA becomes $2,664.65/EA"; Job cost ~$1,371,039.38. Same with a bare "0.10" in the Underlayment row: "$95.00/roll becomes $0.10/roll". (iii) A yard quote writes quantity, unit price, extended; the sheet's heading should say "Price per unit" (or have both columns) and an import that moves one material 389-fold, or to a tenth of a cent a roll, should stop and ask. Call 402 noted "a price far from its neighbours taken without a word: not built"; this shows the cost of it from the yard's side: one ordinary keying habit, $1.2M. (iv) Sure.

Y2. The rolls and gallons are fractions the counter cannot pull (KNOWN, call 408 point 2; how bad it reads): "Weather barrier, 2.5039, roll", "Underlayment, 1.4088, roll", "Vapor barrier, 0.381, roll", "Paint, 25.6778, gal". A counter person reads 0.381 roll as a typo, and four decimals on a gallon as a machine's sheet: it undercuts trust in every other row on it. Worse, the header line of the sheet says "by what is bought and the unit it is bought by" right above them. Paint is also a single row with no product, sheen, colour, base or interior/exterior: unquotable even rounded. The estimate is short by 0.32 gal, 0.50, 0.59 and 0.62 roll ($368.26 at the made-up prices). Sure.

Y3. Rows a yard cannot quote as written (new beyond call 402's studs/windows/allowances):
  - "Header, 198.36, LF": no size or material (2x8? 2x10? 2x12? LVL?), no ply count (the lines are "two plies" but the row is LF of what?), mixes 2x4 partition and 2x6 outside-wall headers and every span; fractional LF.
  - "Sill, 2x6, 69, LF" and "Plate, 2x6, 66, piece" / "Plate, 2x4, 30, piece": the plate row's piece length (16 ft, in `show`: "16 LF/piece") is not on the sheet; sills by LF, not by piece length.
  - "Joist, 2x10, 31, EA": no length; the model's own is 28 ft (`show floor-0044`: "joist longest 28 ft"), which is not stock 2x10 (see F1).
  - "Rafter, 2x8, 68, EA": no length; on a hip roof these run from 16.77 ft commons to short jacks (`show plane-0073`: rafter length 225.84 LF for 20).
  - "Rim joist, 80, LF": no size.
  - "Wall sheathing, 84, sheet", "Roof sheathing, 46, sheet", "Subfloor, 35, sheet", "Gypsum board, 163, sheet": no thickness, product or sheet size (the 4x8 is only in the library row).
  - "Batt insulation, 2253.49, SF": no R-value/thickness; batts are sold by the bag.
  - "Lap siding, 1863.49, SF": no product, width, exposure; sold by the piece or square.
  - "Hardwood flooring, 1955.8907 SF", "Tile flooring, 160.0157 SF": four places, no species/size, no waste at all (see E4); sold by the carton.
  - "Welded wire reinforcing, 1120, SF": sold by the sheet or roll, with laps; "Bar, #4, 510.352, lb": sold by the 20 ft stick; "Concrete, 24.6816, CY" and "Concrete, 4 in slab, 14, CY": two concrete rows, and ready-mix is ordered in quarter yards; a lumber yard does not sell ready-mix.
  - "Ceiling, gypsum board and paint, 2115.9064, SF": an installed system, not a stock item, and the ceiling board is therefore missing from the 163 sheets (2,116 SF = 67 more sheets before waste).
  - "Steel ridge beam, 12, LF": a steel fabricator's, not a yard's.
  - "Hip cap, metal, 90, LF", "Ridge cap and vent, 12, LF": standing-seam trim comes from the metal roofer's supplier in the panel's colour (see R2).
  - "Downspout, 4, EA": downspouts are sold by the 10 ft length, and this is a two-storey wall (about 20 ft each).
  - "Fascia, 144, LF" (no size/material), "Soffit, 108, SF" (vented or not), "Exterior casing, 305.34, LF", "Base and trim, 493.54, LF" (no profile), "Corner board, 128, LF".
  - "Casing and trim at the door/window, EA", "Flashing and sealant at the window, EA", "Window treatment, 17, EA", "Toilet and bath accessories", "Closet shelving", "Kitchen appliances", "Cabinets", "Countertops", "Laundry appliances": kits or allowances (allowances KNOWN, call 402).
  - "Door hardware, 9, EA": entry lockset, privacy and passage are one row at one price ($145).
  - "Entry door, prehung, 1" and "Interior door, prehung, 8": no size, swing, jamb width.
  Rows a yard could quote as written: "Gravel base, 4 in, 14 CY" (if it sells aggregate), "Anchor bolt, 1/2 in, with nut and washer, 28 EA", "Gutter, aluminum, 144 LF" (size not said but quotable). Every other row needs a phone call. Sure.

Y4. Columns that are the program's, not the yard's: "Lines" (16, 17, 4: a count of estimate lines, meaningless at the counter), "How sure" ("Assumed" on studs, plates, gypsum, paint: the yard does not know whether to quote it or wait), "Work: new work" on every row. The sheet has no job name/address, delivery, or "quote good until"; fine for a sample, but the yard will ask. (iv) Sure on the words; medium on how much it matters.

Y5. Small: the importer says "not read: 2 rows above the headings" when the sheet it wrote has three (title, note, blank); and the refusal for a bad paint price offers "$4.25/SF or $180/EA" as the example for a material bought by the gallon. Sure, minor.

### THE FRAMER

F1. The second floor's joists are 2x10 at 16 in spanning 28 ft in one piece. (i) `show j.json floor-0044`. (ii) "joist longest 28 ft", "joist length 868 LF", "joists 31 EA"; yard row "Joist, 2x10, 31, EA". (iii) A 2x10 at 16 in does not clear-span 28 ft in any common species and 28 ft 2x10 is not stock; with the hall partition at y = 16 under it, a framer would lap two pieces over it (16 ft + 12 ft): 62 pieces, two lengths, plus the bearing wall's top plate detail. The note asks "say which way these run" but not whether they can. (iv) Sure on the figures; sure that one 28 ft 2x10 is not how it is built.

F2. The hip roof is framed with commons and jacks only. (i) est.txt planes 1-4, ridge 1-3, hips; grep. (ii) Rafters 68 EA 2x8 at 24 in; the ridge is "Steel ridge beam, 12 LF ~$38.00/LF"; hips carry only "Hip cap". The rafter note says "blocking, hangers and doubled members are not in this count" but not the four hip rafters (22.5 LF each, usually a size up, 2x10 or 2x12), no ridge board, and no ceiling joists or rafter ties at the second-floor ceiling, which holds a hip roof's rafters from spreading the walls. (iii) A total that leaves something out says what it left out: the hips and ties are left out silently. A steel ridge beam on a 12 ft hip ridge is an engineer's call, never priced as a matter of course. (iv) Sure on what is absent; medium on whether ceiling joists are meant to come from another line (none found).

F3. Rafters read Known while joists, counted the same way, read Assumed. (i) `show plane-0073` and `show floor-0044`. (ii) "= rafters 20 EA" and "= quantity: Rafters, 2x8 at 24 in 20 EA", no ~; yard row "Rafter, 2x8 ... Known". "= ~ joists 31 EA". (iii) Both are counts laid out at a spacing taken from the line's words ("at 24 in", "at 16 in", demos/samplejob.md l.182) from a start nobody measured; the brief says model-made lines were made Assumed. The framer reading "Known" on his rafter count would take it as checked. (iv) Sure on what is printed.

F4. One "Header" row for every wall and opening (2x4 interior doorways and 2x6 bearing window walls alike), at $3.95/LF, "two plies", no depth; the partition headers in a non-bearing 2x4 wall (hall partition 17.18 LF) priced the same as a bearing header. And the lines "Headers, two plies 0.00 LF $0.00" still print on partition at 24 and the wet walls (KNOWN, call 402 point 5). Sure.

F5. Floor: subfloor 1,120 SF / 32 = exactly 35 sheets, no waste, no allowance for the stair opening or cut-off; no blocking, hangers, squash blocks (said in the note) and no stair framing at all for a two-storey house. Sure on the figure.

F6. Labor rates are all "~" Assumed and fine; but the framer's own lines would show his hours: "Frame and sheathe the wall 40 SF/hr" on face area, "Frame the roof 35 SF/hr" on surface. Nothing wrong arithmetically (hand checks below).

### THE PAINTER

P1. Painting has material and no labor, anywhere. (i) grep of the sheet's labor lines (est.txt). (ii) The labor lines are frame, siding, partition, floor, roof, door, window, base, footing, forms: no "Paint" labor; "Paint, two coats ~1.8857 gal ~$46.00/gal" is the whole of it on each wall. (iii) A painter's number is mostly labor; the house's painting comes to $1,181.20 of paint for 4,494 SF of walls. (Same for drywall: "Gypsum board, hung and finished" is a Material line at $14.20/sheet, a board's price; no hanging or taping is priced anywhere, nor insulation, flooring or cabinet setting.) (iv) Sure. This is the most serious finding of the review for money: every finish trade's labor is absent while the line names ("hung and finished") say it is there.

P2. The paint row on an outside wall cites an interior paint's sheet and does not say which face. (i) library row "Exterior wall, 2x6, lap siding ... Paint, two coats | net_area | 175 SF/gal | Benjamin Moore, Ultra Spec 500 Interior Eggshell N538 ..."; `finishes j.json`: "lap siding, on its south face" and nothing about the inside face. (ii) The quantity is net_area, the same as the gypsum board, so it is the inside face; the line just says "Paint, two coats". (iii) The painter would read it as the inside of the outside wall only after working the formula; he would then look for the outside and not find it: no exterior paint, stain, primer or caulk is priced on the siding (1,863 SF), corner boards (128 LF), exterior casing (305 LF), fascia (144 LF) or soffit (108 SF), and nothing says the siding comes prefinished. No trim or door paint inside either (493 LF base, 9 doors' casing, 8 prehung doors). (iv) Sure.

P3. Ceilings are not in the painter's gallons. "Ceiling, gypsum board and paint 2115.9064 SF ~$2.60/SF" is one Material line per room; the 25.6778 gal is walls only. A painter adding up his gallons will be short about 12 gal (2,116 / 175) and will not know the ceiling's $2.60 includes his paint or how much. Sure.

P4. The coverage's source does not say what the row says. Row: "N538 technical data sheet: 350 to 400 SF a gallon a coat". The current US TDS is T538 (media.benjaminmoore.com/WebServices/prod/assets/stage/datasheets/TDS_0538/T538_TDS_US.pdf, revision 012725): "Spread Rate Per Gallon ... 400 – 450 Sq. Ft."; 350-400 is the retail product page's figure (benjaminmoore.com/en-us/product/ultra-spec-500-interior-paint-eggshell/T538, via search). 175 SF/gal for two coats errs toward buying more, which is right, but the source should be the page that says it. Sure.

P5. Gallons are fractional per wall and in total, 25.6778 gal (KNOWN, call 408); a painter buys 5-gallon pails and gallons. Sure.

### THE ROOFER

R1. The roof's coverage rows by the roll are fractional (KNOWN, call 408): "Underlayment 1.4088 roll"; the roofer orders 2. The estimate is under by $56.16. Sure.

R2. Who furnishes the metal trim is not said. "Standing seam roofing [Subcontract] 452.8038 SF ~$11.50/SF" is the sub's, but "Hip cap, metal 90 LF" ($1,152) and "Ridge cap and vent 12 LF" ($174) are materials sent to the lumber yard. A standing-seam roofer's per-SF number normally includes his panel-matched trims; the sheet either double-counts them or sends the yard an item it does not stock. Medium (depends on the sub's scope, which the sheet does not state).

R3. Missing from the roof with nothing said: drip edge / eave trim, any flashing at the vent through the roof (pipe-0254 is in the house and on the VIF clash list) and a boot for it, ice barrier at the eaves (the whole-roof shingle assembly in the library has one; the plane assembly used here does not), attic insulation (no blown or batt line over the second-floor ceilings), and attic ventilation beyond the 12 LF ridge vent (soffit is "Soffit 108 SF", not said vented). Sure on absence.

R4. The roofer works in squares; the sheet and yard sheet give SF only (`show` has "squares 4.528 SQ", the estimate does not print it). Low.

R5. A steel ridge beam on a 12 ft hip ridge (see F2) will make the roofer ask whether the ridge is structural, which matters for his ridge vent detail. Low.

### THE ESTIMATOR

E1. No labor for drywall, paint, insulation, flooring, cabinets (P1). The labor row of the recap ($23,149.80, 413 hr) is the framer's, carpenter's and siding man's only, and nothing on the recap says what it leaves out. Sure.

E2. The certainty marks disagree with each other on the same kind of figure (F3: rafters Known, joists Assumed). And the VIF list carries ~$17,316.62 while $113,178.26 of material "rests on something assumed"; the things that drive the framing (joist direction, rafter spacing, wainscot height) are not on it (KNOWN from call 402 point 5 for joists and wainscot; rafters new). Sure.

E3. The yard's sheet times the yard's prices will never equal what the estimate carries: five typed prices move Material by +$136.47 (line by line, the program, and the hand agree), while the yard's rows x price difference give +$136.50. Three cents on five rows; on a full quote the yard's extended total and the job's material will differ by some dollars, and nobody will know which is right. Sure; minor in dollars, real in trust.

E4. No waste where an estimator puts it: hardwood and tile flooring (0%), slab concrete (0%; the library's own "Slab on grade, by its thickness" uses 5%), subfloor (0%: exactly 35 sheets for 1,120 SF), roof sheathing on a hip roof (only per-plane round-up), siding (0%), WWR and vapor barrier laps. Studs, plates and gypsum carry 10%. Sure on the figures; the waste levels are the estimator's call, but zero on hardwood and on a slab pour reads as forgotten.

E5. The recap says "Profit at 8.00 %" without "on cost and overhead"; it is (job cost + overhead) x 8% = $29,669.66. Taken on job cost it would be $26,972.41. The workbook labels it, the printed recap does not (as the earlier judge noted for the workbook). Sure, minor.

E6. The program multiplies the quantity as printed (four places), not as held: wet wall paint 1.0286 gal x $46 = $47.32 (from 180 SF / 175 exactly it would be $47.31). This is the right choice for a hand check from the sheet, and samplejob.md round 5 says so; noted so the next estimator is not surprised. Also displays differ: "Vapor barrier 0.381 roll" on the yard sheet, "~0.3810 roll" on the estimate; "Hardwood flooring 614.7188 SF" beside "Ceiling 614.72 SF" for the same room (KNOWN, call 402 point 5). Sure, minor.

E7. The stone wainscot is priced by LF on the wall's net length (37 LF on the south wall; only the door taken out) while the siding gives back the 5 SF of the two windows whose sills (2.5 ft) sit 6 in inside the 3 ft wainscot. The mason and the siding man disagree about 5 SF a wall, and nothing flags a window sill landing in the stone. Sure on the figures; low in dollars.

E8. A material priced in the wrong unit: "0.20/SF" on a roll row is refused by its row ("it is bought by the roll and priced by the SF"): right. A bare number is taken in the row's unit with no range check (Y1). Sure.

## CHECKED AND FOUND RIGHT (to the cent)

- Recap: 127,391.15 + 23,149.80 + 40,800.00 + 135,964.23 + 9,850.00 = 337,155.18; OH 10% = 33,715.52; profit 8% on 370,870.70 = 29,669.66; price 400,540.36. Sixteen divisions add to 337,155.18; lines 628 = 344 + 77 + 1 + 202 + 4. Column totals: labor column 63,949.80 = labor + supervision; general column 145,814.23 = subcontract + general conditions.
- South wall, first floor (wall-0010): every line, 16 of them, by hand from `show` and the library row (studs 390.45, plates 122.40, headers 108.63, sills 8.60, sheathing 278.20, WRB 64.17, batt 313.49, siding 974.36, corner 39.90, stone 3,515.00, GWB 170.40, paint 86.74, frame 580.00, siding labor 403.18); net area below wainscot 106 SF from the door and the two windows.
- Wet wall (wall-0017), "Interior partition, 2x6": studs 68.50, plates 40.80, header 0, GWB 99.40, paint 47.32 (as printed), labor 87.00.
- Hall partition (wall-0014): studs 178.45, plates 80.10, headers 67.86, GWB 312.40, paint 161.77, labor 348.00.
- Slab (floor-0009): 532.00, 129.54, 313.60, 2,310.00, 2,072.00, 2,688.00 = 8,045.14.
- Framed floor (floor-0044): 1,277.50, 768.80, 236.00, 1,443.56 = 3,725.86 (and no "Floor framing" line: framed once).
- Roof plane 1 (plane-0073): 354.00, 43.02, 5,207.24, 477.50, 368.00, 750.36 = 7,200.12; all four planes' rafters 68 x 18.40 = 1,251.20.
- Weather barrier east wall 0.2756 x 175 = 48.23; shares on the yard sheet add (2.5039 roll; 25.6778 gal).
- Round trip: five typed prices on the yard's sheet move Material by exactly the sum of each line's shown quantity x new price less old (+136.47), and the assumed part by +86.07; each change is named old -> new.
- A roll material priced per SF is refused by its row with a plain reason.
- Makers' figures: Tyvek HomeWrap 9 x 100 ft = 900 SF (DuPont product page); IKO Stormtite 48 in x 250 ft = 1,000 SF (IKO product page and TDS); Stego Wrap 10-mil 14 x 210 ft = 2,940 SF (spec table). Paint: see P4.
- No line at $0 or quantity 0 on the yard's sheet; the four $0.00 header lines on the estimate each carry "! the line's quantity is 0, so it comes to nothing" (KNOWN).
