# The yard's sheet's notes, judged from the counter, the estimator's seat and a remodeler's (2026-12-19)

A judge (Opus) that did not build it, on the program of commit ed454ab1 (contract 411C
merged, before the lead's mends of call 419), from the command line only: the sample whole
house (`sixteen --assembled`), small jobs drawn with the verbs, walls marked existing to
remain, to demolish and temporary, the yard's sheet as CSV and as a workbook, sheets filled
in and brought back. Every price and name in it is made up. What is decided about each
finding is `record/DECISIONS.md` call 419. The judge's notes follow as it wrote them; the
paths in them are of its own work folder.


## Step 1 (sample, `buildos sixteen j.json --assembled`)
- Recap: Material ~$123,336.42 (354 lines); Job cost ~$356,685.21 (709 lines); PRICE ~$423,742.03. j.json sha256 cba6b589... unchanged by both exports.
- `estimate | tail -15` shows only "? North Fork Millwork leaves out ..." lines; recap is ~line 1336-1350 of 2435. (minor: the brief's tail does not reach the recap)
- (e) HELD: reply "51 rows to quote" in both csv and xlsx; I count 51 rows under the header (csv lines 5-55). No "Not in this list" section on sample.
- (e) HELD: workbook Quantity whole 14,1,1120 -> number_format `#,##0`; fractions 198.36, 2253.49, 24.6816 -> `#,##0.00##` (keeps places up to 4). Column E width ~60.7.

## Step 2/3: sample, k.json = j0 + `mark k.json wall-0010 existing --keep --status Known --source "site walk (made up)"` + `mark k.json wall-0011 demolish --keep ...`
- `mark` without --status: "buildos: --status is required: say whether what is drawn is Known or Assumed" (help line for mark does not show --status/--source; only the drawing header says so). minor.
- After marks: Material ~$116,088.22 (346 lines), Job cost ~$345,187.20 (693), PRICE ~$410,082.39 (was 423,742.03). Marking moved the estimate by -$13.7k PRICE. The mark reply did NOT say rooms lost area (it lists lines kept, a meter against it, "Is it bearing").
- Hand sums (estk.txt, parse.py by `made of`), all MATCH the sheet:
  - Stud 2x6: 57+25+50+38+10+58+39+50+38+10 = 375; existing 57 (wall-0010), demolish 25 (wall-0011). Note "includes 57 EA on work existing to remain, 25 EA on work to demolish". OK.
  - Weather barrier: .3667+.3111+.4111+.2756+.3194+.2444+.3667+.2444 = 2.5394 -> 3 roll; Note "includes 0.3667 roll on work existing to remain, 0.3111 roll on work to demolish; 2.5394 roll worked out". Order (c) OK. Kinds sum 0.68 < 3.
  - Gypsum board: walls 88 + rooms 10 + walls 76 + rooms 39 = 213; room-0039 living room, room-0043 office "no figure" -> Note "2 of its lines have no quantity and are not in this: living room; office; includes 12 sheet ... 10 sheet ...". OK.
  - Paint: sum 29.2346 -> 30 gal; Note in order: missing; kinds; worked out. OK.
  - Hardwood: 156.8164+614.7188+156.8164+52.9375+179.9414 = 1161.2305 (was 1955.8907). How sure: Known. Note "2 of its lines have no quantity and are not in this: living room; office".
  - Exterior casing 305.34 unchanged; existing door-0019 16.34 + window-0021 20 + window-0022 20 = 56.34; demolish 0024 18 + 0026 14 = 32. OK.
  - Window unit 17 EA, 2 existing 2 demolish. Entry door 1 EA "all of it on work existing to remain".

### N-candidates
- N-A (seat 1, 2): hardwood row reads 1161.2305 SF **Known** while 2 rooms' lines (living room, office) are uncounted: ~795 SF (40%) short; only words far right in Note. How sure "Known" on a row the program itself says is incomplete. Sure.
- N-B (seat 3, 2): wall-0011 marked demolish **--keep** ("its 17 cost lines kept and priced, as work done to it") but its quantities moved without a word: studs 39->25, headers 15->0 LF, rough sills 7->0 LF, batt 248->280 SF, lap siding 166->196 SF, gypsum 9->10 sheets (its windows no longer cut it). And living room/office lost floor area -> hardwood, base, ceiling board, ceiling paint "no figure". Sheet Quantity of Stud row moved 389->375, Batt 2253.49->2285.49 (up). Claim (a) "Quantity does not move when work is marked" is false for demolish (it moves because the estimate moved, not because of the sheet). Sure.
- N-C (seat 1): "Header ... includes 27.5 LF on work existing to remain, 0 LF on work to demolish" and same for Sill: a zero part is said. Noise; counter wonders. Sure.
- N-D (seat 1, 3): material on work existing to remain / to demolish stays in the quantity to quote: Window unit 17 EA includes 2 existing + 2 demolish; Entry door 1 EA "all of it on work existing to remain". Nothing tells the counter whether to quote it; remodeler does not buy a new window for one existing to remain or one being torn out. Words describe, do not direct.
- N-E (seat 1): "; " is both the Note's part separator and the separator inside the where-list: Base and trim "2 of its lines have no quantity and are not in this: living room; office; bath: less 6.3 ft behind 2 things..." reads as three rooms left out (living room, office, bath). Sure.
- minor: unit words in Notes unpluralised: "13 sheet", "9 piece", "0.3667 roll" (row units are as the program writes them).

## Small job s1.json (new, level, 4 outside walls 30x20 closed + partition at 15, rooms kitchen, den; starter assemblies applied; no prices)
- s1 sheet: 16 rows; "Header,0,LF,Known,," and "Sill, 2x6,0,LF" and "Sill, 2x4,0,LF" are rows to quote at 0 (no openings) - header says "Quote every row". (pre-existing? a 0 row on a yard's sheet)
- s2 = s1 + wall-0102 existing --keep, wall-0104 demolish --keep, wall-0103 temporary --keep:
  - `mark ... temporary --keep` reply is only "wall-0103: temporary" (does not say its lines were kept, unlike existing/demolish).
  - Header: "includes 0 LF on work existing to remain, 0 LF on work to demolish, 0 LF on temporary work" on a 0 LF row: three zeros said. (brief edge: said; should not be)
  - Stud 2x6 90 EA "includes 27 existing, 27 demolish, 18 temporary" -> only 18 on new work; the row still asks the yard to quote 90.
  - Weather barrier 1 roll "includes 0.3+0.3+0.2 roll" (0.8 of 1), no "worked out" (exactly 1.0). OK.
  - Demolishing outside wall-0104 left BOTH rooms with no floor area: Hardwood "no quantity,SF,Unknown,2 of its lines have no quantity: kitchen; den" (b, held). Gypsum 67->47, Paint 10->7 (ceilings). Recap: Material "no figure" (no prices in this job).

## Step 4 (d) unit spellings: path = `material` verb new material bought by <unit>, two lines 2.4 + 1.3 (wall-0105, wall-0103) made of it with `set ... order "1 EA/<unit>"`, price list written out, "Whole ones only" set to no, brought back, yard sheet written (work/t2.sh)
- Read whole (3.7 -> 4, "3.7 <unit> worked out"): gallon gallons GALLONS gal pc pcs Pcs each EACH ea Ea bx Bx ctn CTN carton cartons bdl bdls rl rls Rl sht shts box boxes bundle rolls sheets. HELD.
- Left as worked out 3.7: sq SQ square squares (right per claim), lf (right), "roll(s)" (a counter would expect it whole; minor).
- `material` refuses "bag (80 lb)", "tube 10 oz", " box " (leading/trailing spaces not trimmed): 'its unit is "$/bag (80 lb)"; a price is dollars for a unit, like "$/lb" or "$/SF"' - software-ish, and a counter's "bag (80 lb)" cannot be made at all by this path.
- N-F (seat 2): a unit with a full stop does not come back in the program's OWN price list: `export prices` writes "Gal.", `import prices` refuses the row: "row 56: Thing (made up): priced by the Gal; the job buys Thing (made up) by the Gal." Same for pc., ea., EA., bdl. The list reader strips the stop, the job keeps it. Round-trip of the price list breaks; message reads as nonsense (Gal vs Gal.). Sure.
- Note: `set <material> order "1 EA/<unit>"` makes the material "Whole ones only: yes" (each LINE rounded: 2.4->3, 1.3->2, sheet 5 with no Note). Per-line rounding gives 5 where once-on-total gives 4; the sheet says nothing of it. (design? the Note claim covers only total rounding)

## Step 5 (f)
- j0 copy f.json sha cba6b589dc70adba unchanged after export supplier csv/xlsx, subcontractor, pm, estimate xlsx/csv, prices, ifc, vif. Recap unchanged ($123,336.42 / $356,685.21 / $423,742.03). HELD.
- Filled all 51 rows of fs.csv at made-up prices ($2.25..$64.75), `import prices g.json fs_filled.csv --status Known --source "Yard quote (made up)" --supplier "Test Yard (made up)"`: set 51, not used 0; per unit as the estimate holds it (Paint $19.75/gal x 33.0479 worked out = ~$652.73 riding, not x34; studs south wall 57 x 7.25 = $413.25). Recap unchanged (supplier column only). "check the unit" NOTEs on every price far from the estimator's: good. HELD.
- N-G (seat 1 -> seat 2): on the small job made with the starter assemblies (s1base.json), the yard sheet lists "Base and trim,136.3334,LF,Known" as a row to quote ("Quote every row"), but the line is not made of a material (estimate: "Base and trim 68.17 LF no price ... the line has no price"). Filled and brought back: `import prices s1c.json bt.csv --status Known --source q` -> "not used: 1 / row 2: the job has no material called "Base and trim"". The yard's quote for a row the program asked for is thrown away. (On the sample it is a material and came back.) Sure.
- s2 workbook: "no quantity" written as text with General format; whole numbers #,##0. OK.

## --clear (c.json: wall-0010 existing --clear, wall-0011 demolish --clear)
- Lines taken off, reply names each with dollars; studs 389 -> 293 (= -57 -39); Entry door row gone (50 rows to quote); no "includes ... existing" parts. Rooms still lose area (Gypsum/Paint missing living room; office). Behaves as a remodeler expects. HELD.

## Step 6 edges
- Empty job: "0 rows to quote", header only, still says "Quote every row". OK (minor).
- `mark` a room refused: "room-0107 is a room, which is not a thing that is built..." and the whole command (5 walls + 2 rooms) did nothing. OK, all-or-none.
- Every wall existing --keep (a.json): every wall row "all of it on work existing to remain", incl. "Header,0,LF,Known,all of it on work existing to remain". Sheet still asks the yard to quote 90 studs, 900 SF siding etc. for walls that stand. Room rows (hardwood, base) no part (rooms are not marked). Gypsum "includes 47 sheet on work existing to remain" (walls) of 67 (20 on room ceilings, new). Paint "includes 6.3 gal on work existing to remain; 9.1438 gal worked out".
- Temporary: `mark ... temporary --keep` works; part reads "18 EA on temporary work". 
- 0-quantity row with work not new: "includes 0 LF on work existing to remain, 0 LF on work to demolish, 0 LF on temporary work" - said; it should not be (N-C).
- `set m.json plane-0075 quantity unknown --line ...` refused "a quantity is a formula; it cannot be marked unknown"; so a no-quantity line comes only from rooms losing area.
- Could not get all four parts on one row through the verbs: whole-sold rows with prior notes (Rafter, Anchor bolt, Joist) round per line (no "worked out"); rows with "worked out" (Paint, Weather barrier) have no prior note. Three-part rows read in order: Paint "2 of its lines have no quantity and are not in this: living room; office; includes 1.65 gal on work existing to remain, 1.4 gal on work to demolish; 29.2346 gal worked out"; Anchor bolt "includes 8 EA on work existing to remain, 6 EA on work to demolish; wall 1: 7.3333 rounded up to 8: a count is whole; ...". Order (c) HELD.
- No "()" in any sheet I made. HELD.

## Step 7 length
- Longest Note: m.csv Rafter, 2x8, 464 chars ("includes 20 EA on work existing to remain, 14 EA on work to demolish; plane 1: 1 piece under 6 in left out; blocking, hangers ... x4"). Workbook column E is 60.7 wide, no wrap, no row height: once the yard types in F (Unit price, right of Note) the Note is cut at ~60 chars. Hardwood partial: "2 of its lines have no quantity and are not in this: living r..." - the warning survives the cut, the rooms do not. The same "blocking, hangers and doubled members are not in this count" is said 4 times (once per plane). (seat 1, medium)
- First part is "what is not in it" - right for the yard. But for a remodeler the first part a counter reads on a --keep row is "includes N on work existing to remain", which does not say "do not quote".

## Findings, by cost (final)
N1 hardwood partial row Known (N-A). N2 --keep demolish moves quantities and drops rooms' area silently (N-B). N3 starter-made row "Base and trim" quoted but quote refused on return (N-G). N4 work-not-new kept in quantity, words do not direct (N-D). N5 dotted units break price-list round trip (N-F). N6 "; " ambiguity (N-E). N7 zero parts said (N-C). N8 Note cut at 60 chars in workbook, repetition. N9 per-line rounding by `set order` unsaid. Minor: roll(s), " box ", bag (80 lb) refused; "13 sheet"/"9 piece" singular; mark help lacks --status; temporary reply terse.
