# Judgment, not ruled: the supplier's seat (2026-12-28)

Commit built: b3975d51 (`cargo build -p buildos`; `--offline` failed, a plain build worked). Command line only.
Seat: inside salesman at a lumber and building-materials yard. Every name and price is made up.

## Setup

    B=target/debug/buildos
    $B sixteen h.json ; $B sixteen a.json --assembled
    $B export supplier a.json a.xlsx ; $B export supplier a.json a.csv     # 73 rows
    $B export page a.json a.html --for supplier

The small job, `j.json` (used below; `A="--status Assumed --source made-up"`):

    $B new j.json "Made-up shed"
    $B level j.json Main --elevation "0 ft" --height "9 ft" $A            # level L
    $B type j.json wall "Ext 6" --thickness "6 in" $A
    $B type j.json window W3040 --width "3 ft" --height "4 ft" $A
    $B type j.json window W6040 --width "6 ft" --height "4 ft" $A
    $B import assemblies j.json starter
    $B set j.json "Ext 6" priced_as "Exterior wall, 2x6, lap siding"
    $B wall j.json L "Ext 6" --points "0,0 40,0" --height "9 ft" $A       # wall W
    $B window j.json W W3040 --offset "4 ft" --sill "3 ft" $A
    $B window j.json W W6040 --offset "14 ft" --sill "3 ft" $A    # and again at "26 ft"
    $B apply j.json windows Window --source made-up

`m.json` is `j.json` with a second wall: `$B wall m.json L "Ext 6" --points "0,20 40,20" --height "12 ft" $A`.

## Findings, worst first

### 1. A price by length is averaged, and the average stays after the job changes. Wrong money.
`$B export supplier m.json q.csv` asks "Stud, 2x6" twice: 60 at 9'-0", 35 at 12'-0". Fill $6.00 and $11.00.
`$B import prices m.json q.csv --status Known --source q` says "2 prices by size; $7.8421/EA carried".
- The 9' wall's studs are $470.53 (I quoted 60 x 6.00 = $360.00); the 12' wall's are $274.47 (35 x 11.00 = $385.00).
- `$B remove m.json <the 12 ft wall>`: the 9' studs stay at $7.8421, $470.53. **$110.53 over my quote**, and the
  price list still says "the average of 2 sizes" with a 12' size that is no longer on the job.
The sizes are asked a row each, so a yard believes each row is priced by itself. Windows are (each window's line takes
its own size's price); studs and rafters are not (material lines). Stud, 2x4 and interior doors also said "carried by
quantity"; I did not check how doors land on their lines. Seats: supplier, estimator.

### 2. A "Per" column is ignored and the price goes on the wrong unit. Wrong money.
    Material,UOM,Price,Per
    "Gypsum board",sheet,440,MSF
    "Stud, 2x6",EA,6900,M
`$B import prices j.json per.csv --supplier Elk --status Known --source x` (job with no price yet):
"$440.00/sheet" and "$6,900.00/EA" are set, "the job had no price for it and takes Elk's", and
"the job cost was no figure and is now $418,537.50". The only signs are "not read: the column \"Per\"" and
"nothing to check them against". Right: $14.08 a sheet (440 x 32/1000) and $6.90 a stud, or refuse both.
UOM with a price per M, C or MSF is how yards print a quote. Where the job has a price already they are held
("1,007 times"), with no word that "Per" was why; `--take-far` would then take them.

### 3. A price that is held is lost, and the yard is then said not to have quoted. Silent loss, misleading.
From `a.json`, fill `a.xlsx` and bring it back with `--supplier "Pine Yard"`: 42 materials are "held".
`$B price a.json list` then says of them "Pine Yard   has not quoted it", and the estimate's side by side says
"no quote" and "Pine Yard has not quoted \"Window unit\"". Pine quoted all of them. Small form: a job with gypsum
at $14, bring `"Gypsum board",sheet,40` with `--supplier Pine` ("held: 1"): the list has no Pine row at all.
The only way to keep one is `set ... price` by name, or `--take-far`, which takes every far price at once.
A yard that really is high (or a markup item) disappears from the comparison.

### 4. The assembled job's sheet cannot be quoted as sent. A yard would phone.
From `a.csv`:
- "Joist, 2x10 | 32 | EA | over 20 ft: ask the yard; longest 28'-6\"": **no lengths**. I cannot price 32 joists.
  "Hip rafter, 2x10, 90 LF, 4 pieces, longest 22'-6\"", "Rim joist 81 LF", "Sill 69 LF": no pieces by length.
  "Header 198.33 LF, 52 cuts from 8 ft": how many 8-footers is not said, and LF is not how I would fill it.
- Roll, pail and bag sizes are not on the sheet: vapor barrier "1 roll", weather barrier "3 roll", underlayment,
  joint tape, joint compound "14 pail", thinset and grout "bag". The program has them (export database:
  "900 SF/roll", "2940 SF/roll"); only sheet goods carry "4x8, 7/16 in" to the yard.
- "Window unit" and "Entry door, prehung" carry a size and nothing else: no type, operation, material or glass.
  (`h.csv` does say "clad wood, double-hung, divided lites, bronze" and "mahogany, six panel".)
- Not whole or not a sales unit: "Board screws 17.43 lb", "Welded wire reinforcing 1154.25 SF", "Batt insulation
  2291.5 SF", "Lap siding 2085.05 SF", "Hardwood flooring 2053.69 SF", "Exterior casing 305.33 LF",
  "Base and trim 493.57 LF", "Bar, #4 510.35 lb". Batt, casing, base and welded wire name no waste or lap.
- "Concrete 25 CY" beside "Concrete, 4 in slab 15 CY": nothing says the first is footings and walls, or a strength.

### 5. The plain sample (`sixteen`) sends a yard installed work. Misleading.
`h.csv`: "Wall framing, 2x6 at 16 in 2622 SF", "Cedar lap siding, installed 1895.5 SF", "Gypsum board, hung and
finished 2187 SF", "Paint, two coats", "Kitchen appliances 1 EA". A yard sells none of these that way, and
"installed" asks me for a labor price. No studs, sheets or gallons. Six rows read "Window unit, clad wood, ..."
with only the Note to tell them apart.

### 6. A row taken out of the sheet comes back unsaid. Silent loss.
`head -6` of the filled small-job sheet (2 of 20 rows) imports with "NOTE: 1 row Pine did not quote". The 18 rows
that were asked and are gone are not mentioned. Nothing compares what came back with what was sent.

### 7. "PC" is taken, "EA" is refused, for a thing the sheet calls "piece". Friction.
"Plate, 2x6" goes out as "66 piece" (studs as "EA"). Unit "EA" on the way back: "priced by the EA; the job buys
Plate, 2x6 by the piece". "pc" and "PCS" are taken. Also refused: "14.00 ea" in the price cell ("is not a figure"),
a unit "/EA" ("priced by the /EA; the job buys ... by the EA"), and "yard" for CY on concrete ("priced by the yard";
"yd3" is taken). The sheet's own two words for one thing are the trap.

### 8. The counts in the import's answer do not add. Misleading.
`--supplier "Pine Yard"` with 74 rows: "74 prices read, 13 set: 42 held, 2 with no price to take, 3 not used"
= 60. 13 counts materials, the others are mixed; without `--supplier` it says "21 set: 48 held" and adds to 74.
With one price filled: "73 prices read, 1 set: 72 with no price to take": 1 price was read.
"NOTE: 2 rows Pine Yard did not quote" does not name the two (Gravel base, Base and trim).

### 9. A penny off my own prices. Wrong money, small.
The three stud lengths at $11.00, $11.25, $11.50 (10, 195, 184) are $4,419.75. The job carries $11.3618 x 389 =
$4,419.74 (the price list prints it). Rounding the average to four places; goes away with finding 1.

### 10. What I quote whole is priced in part. Said, by design; a yard would still query it.
The sheet asks 222 sheets of gypsum, 38 of subfloor, 49 of roof sheathing; the estimate moves by my price x 221.8599,
37.8738, 48.4248 (small job: 11 asked at $20, $206.25 carried, not $220.00). `estimate` says "Bought whole ~+$13.75 ...
not in the price". So the estimate does not move by my price times the quantity on my sheet, and an order at my
prices is more than the figure the builder carries.

### 11. My changed quantity is not said to be changed. Misleading.
Quantity 300 against 222 asked: the price is taken; the answer says only "not read: the column \"Quantity\"", the
same words as for an untouched sheet. A yard that can only fill part, or rounds up to a unit of sale, is not heard.

### 12. Words and untidiness.
- Side by side marks no lowest price on a line. It does give totals with "lines in the total", which is honest.
- An XLSX whose first tab is a cover: "this is not a price list this program can read: within its first rows it has
  no row of headings..." It does not name the other tabs or say `--sheet "Prices"`. (Supplier.)
- "Not in this list: none on the job: Corner board": I could not read this sentence. (Supplier.)
- "49 sheet", "3 roll", "14 pail": plural. "0.3926 roll worked out": means nothing on my side of the counter.
- "carried" ("$11.3618/EA carried") under `--supplier`, where "the job cost is as it was": carried into what?

## What held
- No builder's cost, markup, labor or other yard's price or name in the sheet (XLSX, CSV) or the supplier's page,
  including after three lists and mine were in the job (grep of `f.csv`, `f.html`). No hidden tabs or columns.
- Sheet counts that add up by hand: gypsum, subfloor and roof sheathing sheets with waste; weather barrier;
  slab concrete and gravel; hardwood + tile = the floor area; window and door counts against the takeoff.
- Renamed row and added row: each named with its row number. A wrong unit (bag for SF, LF for EA, MSF, per-bag
  price on CY) is refused and named. "$/SQ" is converted to SF and said so. "M" as the unit is converted.
- "N/C", "call", "13-14", "-14", "0", "14,00": each refused with the row and why.
- The same item twice at two prices: neither used, both rows named. Blank rows and title rows are passed over.
- Three lists from the sample house side by side; a line with no price says "no quote", not $0.
- `--supplier` does not overwrite the builder's prices where the builder has one; "pine " is the same yard as "Pine".

## Not run
The window; the supplier page's 3D in a browser (only its text); a workbook saved by Excel or LibreOffice with
formulas in the price cells; `--add`; a counted-by-hand check of studs, plates, bars and anchor bolts.
