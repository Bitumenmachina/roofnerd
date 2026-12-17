# Judgment of call 392 (a typed price prices its material), 2026-12-17

Judge: did not build it. Command line only (`plumbline` of the build under test; `m5b/new2` as the old). Every figure made up.
Job: Judge house, 4 walls (w1 20 ft and w2 30 ft lap siding; w3 20 ft and w4 30 ft brick veneer), 9 ft, starter assemblies.

## What HELD
- Estimator, line by line: typed $18.40 on w1 Wall sheathing -> material priced, "prices 4 lines on 4 things", job cost "no figure" -> $552.00 (hand 30 sheets x 18.40 = 552.00). Typed on w3 studs $3.10 -> +279.00 (90 EA). Lap siding $4.25 on w2 -> prices w1 and w2 (450 SF = 1,912.50). Then plates, weather barrier, batt, corner boards, gypsum, paint: each step's "was/now" matched my hand figure to the cent; final job cost $4,212.80 = hand sum (279+552+1912.50+44.40+108+495+50.40+501.50+270). Estimate total and price-list riding agree on the figures I checked. "Lines left out" count fell 46 -> 18 and headers/sills (8 lines) are named as left out.
- Second price on a following line ($20 on w2 sheathing): says "the line has its own price ... no longer follows"; w2 9 x 20 = 180.00, others stay $18.40, price list stays $18.40 with 3 lines on 3 things, riding $386.40 (21 sheets, hand ok).
- Same figure as the material typed on a following line: nothing changes, job byte for byte.
- Last month's job (old program: $18.40 on w1 sheathing, $3.10 w3 studs, $4.25 w2 lap, $14.75 w4 gypsum, no material priced): `estimate`, `priced`, `compare`, `vif`, `check`, `price list` byte for byte the same on old and new. One new price ($19.00 on w2 sheathing) prices w2, w3, w4 ("prices 3 lines on 3 things"), job cost $1,461.20 -> $1,917.20 (hand 110.40+55.80+1147.50+147.50 = 1,461.20; +171+114+171 = 1,917.20) and says w1 keeps its own $18.40 and the command to tie it back.
- Refusals leave the job byte for byte: $0.46/SF, $18.40/lb, -5, abc, $18.40/sheets (cmp against the saved file).
- $18.40, 18.40, $18.4, $18.40/SHEET, "$18.40 /sheet" all take the same road as $18.40/sheet; $1,840.00 is read as 1840 (ok).

## Findings

### T1  seat 2 (framer)  CONFUSES (words, a false clause)
Job: Judge house with the build as made by me (`h1.json`: material "Wall sheathing" priced $18.40/sheet).
`plumbline set t.json wall-0101 unit_cost unknown --line "Wall sheathing" --status Unknown --source made-up`
Said: `set wall-0101 unit cost = unknown (Unknown)` / `the line has its own price and "ordered at" now; it no longer follows "Wall sheathing" in the price list`.
Expected: the line has NO price now, so it must not say it "has its own price"; and it should say what it cost the job (the line was $110.40 and now reads "no figure", the job cost drops by $110.40). Estimate then reads "no price / no figure / ? the line has no price". Same clause on `$0` ("has its own price" is true there). Job file changed (as designed). Nothing was said of the dollars lost.

### T2  seat 2  CONFUSES (words)
Two different refusals for the same mistake, a price per another unit:
- material unpriced: `set h0 wall-0101 unit_cost '$0.46/SF' --line "Wall sheathing"` -> `Wall sheathing: it is bought by the sheet and priced by the SF`
- material priced: same command on h1 -> `"$0.46/SF" is a price per SF, and this is priced per sheet; a price does not carry from one unit to another`
Also `$18.40/sheets` -> `it is bought by the sheet and priced by the sheets`. Expected one wording, and the first does not say what to type. Job unchanged on all.

### T3  seat 1 (estimator) / seat 2  CONFUSES (told how many, not which)
Job: `d.json` = Judge house + door types "Entry 3 ft" priced_as "Entry door", "Interior 2 ft 8" priced_as "Interior door", door-0107 (entry) in wall-0102, door-0108 (interior) in wall-0104. Both doors' "Door hardware" line is made of the one material "Door hardware" (the starter's Entry door and Interior door share it; likewise Fascia/Soffit in Gutter and Rake trim, Exterior casing in Entry door and Window, Concrete in footings, walls and slab).
`plumbline set d.json door-0107 unit_cost '$185' --line "Door hardware" --status Assumed --source made-up`
Said: `Door hardware: $185.00/EA` / `the estimator's price for Door hardware prices 2 lines on 2 things` / `the job cost was no figure and is now $370.00 (57 lines left out of it)`.
Expected: the figure is right by the rule (2 x 185 = 370.00). But a man who typed an entry lockset on door 1 is told "2 lines on 2 things" and not which; the other thing is the interior door, which now carries a $185 lockset he did not type on that door. He has to open `estimate` and look for the line that moved. Job file changed as designed.

### T4  seat 1 / seat 2  LOSES OR HIDES SOMETHING (a Known on a thing he did not measure)
From T3's job with the material's price taken off (`set k.json "Door hardware" price unknown --status Unknown --source x`):
`plumbline set k.json door-0107 unit_cost '$185' --line "Door hardware" --status Known --source "quote 7, entry set"`
Said: the same three lines as T3, no word that the other door's line is now Known.
Estimate, door 2 (the interior door, nobody priced it): `Door hardware  1.00 EA  $185.00/EA  $185.00` with no tilde (Known), `made of "Door hardware"`; `price list`: `estimator $185.00/EA (quote 7, entry set)`.
Expected: his quote was for the entry door; the interior door's line reads as a Known price with no mark that it rests on another door's quote. The source text travels, but the Known mark does not say "from another thing". The VIF list (`vif k.json`) shows nothing about hardware. A line made of a shared material that took its price from a quote typed on a different thing should at least not read as Known as typed. Job file changed as designed (call 392 rule 1 says "how sure as typed").

### T5  seat 2  words
`plumbline set t.json wall-0101 unit_cost '$18.40' --line "Wall sheathing" --status Assumed --source ""` (h0, material unpriced)
Said: `plumbline: Wall sheathing: material-0016 price: no source given; every value says where it came from`
Expected: a builder's word; "material-0016" is an internal number and the line road says `wall-0101 cost line "Wall sheathing" ...`. Same road says `it has a price and says the price is Unknown` for '$18.40' with --status Unknown. Job unchanged. Grade: words.

### T6  seat 4 (builder)  CONFUSES (the price list and the estimate do not meet, and nothing says why)
Job: `l3.json` = last month's job (4 lines priced by hand under the old program: w1 sheathing $18.40, w3 studs $3.10, w2 lap $4.25, w4 gypsum $14.75) plus one new $19.00 typed on w2 sheathing (which priced w2, w3, w4).
`plumbline estimate l3.json` -> `column totals ~$1,917.20`, `THE RECAP Material ~$1,917.20  7 lines`; `plumbline price l3.json list` -> Wall sheathing `~$19.00/sheet ... ~$456.00 riding`, `lines 3 lines on 3 things`, and every other row "no price"; the estimate's SUPPLIERS section ends `total ~$456.00 / lines in the total 3 of 36`.
Expected: the hand figure is 1,461.20 (four own lines) + 456.00 = 1,917.20 and the program is right. But the price list says nothing of the four lines that carry their own price ($1,461.20 of the $1,917.20): they are in no row, and the SUPPLIERS section, headed "the lines made of a material", omits them without a word (36 of 40 lines; the "leaves out" list names only lines whose material has no price). A builder adding the price list up gets $456.00 against the sheet's $1,917.20. On the sheet itself, a line that follows says `made of "X"` and a line with its own price says nothing: he must infer own from the absence. Job file untouched (read only).

### T7  seat 2  LOSES OR HIDES SOMETHING (call 392 rule "Unknown takes the road by name": it does not)
Job h0 (nothing priced): `plumbline set t.json wall-0101 unit_cost unknown --line "Wall sheathing" --status Unknown --source "waiting on quote"`
Said: `set wall-0101 unit cost = unknown (Unknown)` / `the line has its own price and "ordered at" now; it no longer follows "Wall sheathing" in the price list`. Job changed: w1's line cut from its material, "no price", source "waiting on quote" on the line; the price list row for Wall sheathing carries nothing of it.
Compare `plumbline set t.json "Wall sheathing" price unknown --status Unknown --source "waiting on quote"` on the same job: `nothing changed: Wall sheathing has no price of the estimator's to clear / ... prices 4 lines on 4 things; 4 of them still have no figure`, lines still follow.
Expected (call 392, last ruling: "takes the road the material's price by name takes with the same words, and answers as that road does"): the same words and the line still made of its material. Instead the man who typed "unknown, waiting on quote" on one line cut that line from the material, and the clause "has its own price" is false (it has none). With the material priced (h1) the same typed unknown cuts the line from a priced material and takes $110.40 out of the job with no dollar said (T1).

### T8  seat 2  CONFUSES (same figure typed on a following line cuts it)
h1 (material $18.40/sheet): `set q.json wall-0102 unit_cost '$18.40' --line "Wall sheathing" ...` -> `the line has its own price and "ordered at" now; it no longer follows "Wall sheathing" in the price list`. Per rule 2, as designed; but the figure is the material's own, nothing is different on the sheet, and the line is now frozen: a later `set "Wall sheathing" price '$19.00/sheet'` leaves it at $18.40 and says so for each such line. The brief's "same figure the material already has" case: no loss, no word that nothing changed in dollars. Job changed (the line only).
