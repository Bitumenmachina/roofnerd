# The yard's sheet that buys whole, judged from the counter, the estimator's seat, a painter's and a roofer's (2026-12-19)

A judge (Opus) that did not build it, on the program of commit 1a2af596 (contract 411A
merged), from the command line only: the sample whole house (`sixteen --assembled`), the
yard's sheet as CSV and as a workbook, sheets filled in and brought back. Every price and
name is made up. Its marks are W1 to W8; call 418 rules on them. The report first, then its
notes as it wrote them.

## The report

Costliest first.

- **W1 (the estimator).** The estimate prices the exact fraction while the yard was asked
  for whole units. On the sample, the sheet's quantities at the estimator's own prices come
  to $397.24 more Material than the estimate carries, on four rows (vapor barrier 0.381 to
  1 roll, weather barrier 2.5039 to 3, paint 33.0479 to 34 gal, underlayment 1.4088 to 2).
  Only the yard's sheet says it: nothing in the estimate, the price list, the other sheets
  or the import's reply tells the estimator 34 gal was asked for and 33.0479 is priced.
- **W2 (the counter, the estimator).** Existing and demolished work are not split from new
  work. With one wall marked existing to remain and one to demolish, lines kept, the sheet
  has one row "Window unit, 17, EA, ... new work and existing to remain and to demolish":
  the counter cannot tell how many of the 17 to quote. "Entry door, prehung, 1, EA, Known,
  existing to remain" asks a price for a door already standing.
- **W3 (the counter).** One line with no quantity blanks the whole row: "Gypsum board, no
  quantity, sheet, Unknown, ...; 2 of its lines have no quantity: living room (); office
  ()". The other 24 lines' sheets drop out of the quote; the same for paint, hardwood
  flooring and base. The brackets are empty.
- **W4 (the counter).** Some ways of writing a unit sold whole are not rounded: gallon,
  gallons, pcs, bx, ctn, bdl (and sq, arguable). Rounded rightly: GAL, Gal, Gals, rolls,
  ROLL, Sheet, Sheets, ea, Box, boxes, bags, bundles, pieces, pail, tubes, cases, qt.
- **W5 (the estimator).** The estimate itself still rounds line by line where a row says
  whole ones only: anchor bolts are 28 EA (8 + 6 + 8 + 6, each wall rounded; once would be
  26); a material given an "ordered at" by `set ... order` rounds each line up by default
  (2.3 becomes 3 gallons, priced at 3, and the sheet then shows 3 with no note).
- **W6 (the counter, the trades; mostly found before).** The price list's sources name the
  products (the paint, the wrap, the underlayment by maker) and the sheet does not carry
  them. Still not pullable: framing with no lengths, a header with no size, board and
  sheathing with no thickness, windows and doors with no sizes, rows that are not stock
  (casing "EA", flashing and sealant "EA", appliances, cabinets); SF to two places,
  hardwood 1955.8907 SF, concrete 24.6816 CY, bar by the lb; the rafter's note is the same
  words four times, 424 letters.
- **W7 (the painter, the roofer).** One "Paint" row for walls and ceilings, no primer, no
  sheen or colour. The roof is standing seam by the sub, rightly off the sheet, but "Hip
  cap, metal 90 LF" and "Ridge cap and vent 12 LF" are on the yard's. No drip edge, no ice
  barrier, no fasteners; underlayment has no waste.
- **W8 (the counter; small).** A new job's sheet has headings, no rows and "Quote every
  row". The `sample` job's reply says "8 rows under its headings" when none is to quote
  (it counts the rows of "Not in this list"). A material totalling 0 is a row to quote. In
  the workbook 34 gal shows as "34.00" and the heading row is not held in place.

**What held.** All 51 rows of the sample equal the sum of their lines (354 material lines);
paint's 26 lines come to 33.0479 and are rounded once to 34; rows already whole are
untouched with no note; 0.0004 roll goes to 1 with its note; LF, SF, CY and lb are left as
worked out; the Note's words and the headings are as stated; the job file and the printed
estimate are the same bytes before and after both exports; the sheet comes back by its
headings as CSV and as a workbook, with and without a supplier, the money per unit on the
exact quantity, the job cost before and after said.

## The notes, as written

## Setup
- sixteen j.json --assembled. Recap: Material ~$123,336.42 (354 lines); Job cost ~$356,685.21; PRICE ~$423,742.03.
- export supplier y.csv: 51 rows. Columns as claimed. Row 2 says quote every row / Assumed can change.
- First read: rows Vapor barrier 1 roll (0.381), Weather barrier 3 (2.5039), Paint 34 gal (33.0479), Underlayment 2 roll (1.4088) carry "worked out".
- Anchor bolt 28 EA: Note says per-wall rounding 7.33->8, 5.33->6 x2: sum of exact 25.33 -> 26 if rounded once. (Rounding done in estimate itself, per line.)
- No shingle row at all on the sheet (roofer seat) - to check.
## Step 1/2 hand sums (parser over `estimate`, each line with its `made of`): all 51 rows equal the sum of their lines; 354 material lines covered = recap's 354.
- Paint gal: 26 lines 1.65+1.24+1.85+1.24+3.0771+0.9133+1.08+0.9+3.0736+0.7841+0.2677+0.2647+0.8997+1.4375+1.1+1.65+1.1+2.6771+0.7933+0.96+0.8+3.0736+0.7841+0.2677+0.2647+0.8997 = 33.0479 -> 34 (once). Line-by-line would be 26+ rolls... (26 lines each ceil -> far more). HELD.
- Weather barrier 8 lines = 2.5039 -> 3 roll. HELD. Underlayment 4 lines 1.4088 -> 2. Vapor barrier 1 line 0.381 -> 1. HELD.
- Window unit 17 lines x1 = 17 EA, no note. Door hardware 9 EA, no note. HELD (already whole untouched).
- Hardwood 1955.8907 SF, Bar #4 510.352 lb, Concrete 24.6816 CY: left as worked out. HELD per claim.
- Units on sheet: CY, roll, SF, EA, piece, LF, sheet, gal, lb. Whole-sold: roll, EA, piece, sheet, gal -> all whole. LF/SF/CY/lb left.
- Anchor bolt 28 EA = 8+6+8+6, the ESTIMATE rounds each wall's 7.3333/5.3333 up ("a count is whole"); exact sum 25.33 -> 26 once. Pre-existing per-line rounding in the estimate, physically defensible (bolts per wall). Gypsum board 241 sheet = 26 lines each already whole in estimate (per-wall).
- xlsx: 1 tab "To quote", Quantity is a number, format #,##0.00## (34 gal shows "34.00"), no frozen header.
## Unit spellings (small job e.json from `sample`; materials made with `material`, lines with `line`, `set ... order "1 EA/<u>"`, `set made_of`)
- With `order` the ESTIMATE itself rounds each line up (round_up true by default): 2.3 -> 3.00 gallon on the line, priced at 3. Sheet then shows 3 with NO note. So the per-line round-up still exists in the estimate for any material given an "ordered at" with the default; the sheet hides that 2.3 was worked out (Note empty).
- To probe the sheet's own rule I set round_up false in a copy (e2.json, edited by hand in the job file: not a path a person uses).
  W? gallon 2.3 -> 2.3 (NOT rounded); pcs 4.1 -> 4.1; bx 0.5 -> 0.5; ctn 1.01 -> 1.01; bdl 6.7 -> 6.7; sq 2.25 -> 2.25 (sq arguable).
  Rounded: rolls 1.2->2, Sheet 3.5->4, ea 2.2->3, ROLL 0.0004->1 (note "0.0004 ROLL worked out"), Gal 3 whole no note.
- estimate shows 0.0004 ROLL as "~0.00 ROLL" (reads as nothing).
## Step 5 marks (jm.json = copy of j.json; `mark jm.json wall-0010 existing --keep --status Known --source ...`, `mark jm.json wall-0011 demolish --keep ...`)
- Rows are NOT split by kind of work: one row "Window unit,17,EA,...,new work and existing to remain and to demolish". Counter cannot tell how many of 17 to quote. "Entry door, prehung,1,EA,Known,existing to remain" - a door that is already there, on a sheet to quote. 
- One Unknown line blanks the whole row: "Gypsum board,no quantity,sheet,Unknown,...; 2 of its lines have no quantity: living room (); office ()" - the other 24 lines' sheets vanish from the quote; same for Paint, Hardwood flooring, Base and trim. "living room ()" empty parentheses.
  (rooms lose area because a demolished wall bounds no room: estimate flags it; Material 123,336.42 -> 116,088.22.)
## Step 4 round trip
- f1.json (no --supplier): import sets the estimator's own price for all 51 rows; reply lists each "was/becomes", NOTE on price half/twice ("check the unit"), "not read: Quantity, Note, How sure", job cost before/after. With silly prices the checks fire. HELD.
- f2.json (--supplier "Pine Hollow Yard (made up)", prices = 0.95 x estimator's, made up): 51 set, job cost unchanged, side by side: Pine Hollow total ~$117,162.92, 354 of 354.
- Sheet qty x price summed = $117,540.14. Gap $377.22 = (1-0.381)x323 + (3-2.5039)x166.25 + (34-33.0479)x43.70 + (2-1.4088)x90.25 = 199.94+82.48+41.61+53.36 = 377.39 (cents from per-line rounding).
- Paint: estimate prices 33.0479 gal x $43.70 = $1,444.25 riding (price list). Yard bills 34 x 43.70 = $1,485.80.
- At the estimator's own prices the four rows understate Material by (0.619x340)+(0.4961x175)+(0.9521x46)+(0.5912x95) = 210.46+86.82+43.80+56.16 = $397.24; x1.10 x1.08 on price ~$472.
- Nothing in `estimate`, `price list`, `export estimate`, `export pm`, or the import reply says "the yard was asked for 34 gal; 33.0479 is priced". Only the yard's sheet's Note says it.
## Edges
- `new z.json`: sheet with headings and no row, says "0 rows"; nothing tells the yard there is nothing to quote; row 2 still "Quote every row".
- `sample s.json` (all lines no cost type): "8 rows under its headings" but 0 rows to quote (counts the trailer "Not in this list" rows). Misleading count.
- Zero total: "Zero,0,roll,Assumed,," a row to quote 0 rolls.
- Whole total 1.5+2.5 = 4 roll: 4, no note. HELD. 0.0004 roll -> 1, note. HELD.
- Line-level "ordered at" (set ... order --line): line leaves its material, becomes own row "TW b,3,bag" (7 EA / 3 = 2.33 rounded per line by default round_up, no note). Two rows for one material in two units: defensible.
- Unit changed by yard (Paint priced per "pail"): "not used: 1 / row 19: Paint: priced by the pail; the job buys Paint by the gal". HELD.
- demolish --clear: lines off, sheet drops them (Stud 389->350, Window etc). HELD.
- xlsx filled and imported (no --supplier): 51 set; Material ~$117,162.92 = yard's prices x exact quantities; cell format note. HELD.
## Seat 3
- Materials' sources name products (Paint: "Benjamin Moore, Ultra Spec 500 Interior", 200 SF/gal; Weather barrier: Tyvek HomeWrap 900 SF/roll; Underlayment: IKO Stormtite 1000 SF/roll; Vapor barrier: Stego Wrap 2940 SF/roll) but the yard sheet's "What to quote" says only "Paint", "Weather barrier", "Underlayment", no product, roll size, sheen or coverage. NEW-ish.
- Paint: one row for walls and ceilings (ceiling lines "Ceiling paint, two coats" made of same "Paint"); no primer row; 200 SF/gal for two coats.
- Roof: standing seam is Subcontract (not on sheet, right); Underlayment 2 roll on yard sheet; Hip cap, metal 90 LF and Ridge cap and vent 12 LF on the yard's sheet while the metal roof is the sub's. No drip edge, no eave ice barrier, no fasteners/cap nails on the sheet.
- More spellings (round_up off): GAL, Gals, Sheets, Rolls, Box rounded; PCS 1.5 left 1.5.
## Claim (d): j.json sha256 unchanged after both exports; `estimate j.json` byte-identical to before; estimate shows 1.65 gal etc. HELD.
## Final ordering in the reply.
