# Judgment: every file a builder has, in and out (builder's office: estimator; HVAC contractor)

Commit judged: dd061aa7. Built with `cargo build -p buildos` (offline build refused: crates
not all on the machine). Command line only. Files made with python3 (csv, openpyxl, reportlab,
Pillow); all names and numbers invented. `B=target/debug/buildos`, work in a folder outside the repo.
Findings are numbered as found; the order of worst is at the end.

## Prior estimate (CSV, XLSX)

Sheet used (`prior.csv`): title row, "Prepared" row, blank, headings
`Item,Description,Qty,Unit Cost,Total,Notes`, rows `DIVISION 03 - CONCRETE`, lines with
`"12 CY"` / `"1,450 SF"` / `"1 LS"` in Qty, `$` and commas, subtotals, `Overhead 10%`,
`Profit 8%`, `TOTAL $39,432.69`. 9 real lines, $33,192.50 (one of them "TBD").
`$B new j.json Maple; $B import prior j.json prior.csv --status Assumed --source "old sheet"`

1. **A quantity with its unit in the same cell loses the whole line.** `row 6: Footing concrete: "12 CY" is not a figure`
   (also 320 LF, 28 SQ, 1 LS, 1 EA). Of the 9 lines, ONE came in (Blocking $450, which has no quantity);
   $32,742.50 of $33,192.50 was left out. Said row by row, and the total said apart. Right: 12 CY is
   quantity 12, unit CY; at least the line's $2,220.00 could be kept. Estimator. Wrong money.
2. **Overhead and profit come in as lines of the estimate.** The same run: `3 lines read add to $6,690.19`
   = Blocking 450.00 + "Overhead 10%" 3,319.25 + "Profit 8%" 2,920.94. Smallest case:
   `printf 'Description,Total\nFraming,1000\nSubtotal,1000\nOverhead,100\nProfit,80\nGrand Total,1180\n' > m.csv`
   -> 3 lines kept, and NO note because 1000+100+80 = the grand total. `compare` then lists Overhead and Profit
   as cost lines "in the prior estimate and not in this job". Right: markups are not cost; say them apart. Estimator. Wrong money.
3. **A real line whose name starts with "Total" is thrown away as a total.** `Total demolition,5000` and
   `Total station rental,300` -> `it is a total of rows above it, not a line`. They are not. The dollars are lost
   (said, but with a false reason). `Totalizer flow meter` and `Concrete Total` are kept as lines, so a
   trailing-"Total" subtotal is counted twice. Estimator. Wrong money.
4. **The accountant's negative `($500.00)` and `-$500` are "not a figure".** Excel's currency and accounting
   formats write credits exactly so. `$-500` is read. `500-`, `12k`, `~400`, `€500` refused too (those are fair).
   Test: `printf 'Description,Unit Cost,Total\nOk,,1\nX,"","($500.00)"\n' > n.csv`. A deductive credit drops out
   and the estimate reads high. Estimator. Wrong money.
5. **When no row can be read, no reason is given for any.** `neg.csv: no row of the estimate could be read as a line`
   (rows of `"-$500","($500.00)"`, `"3,20"` etc.). The user cannot tell what to fix. Estimator. Misleading.
6. **The refusal of "1,450 SF" is wrong and shows a figure that is not in the file**: `"1,450 SF" has a comma that
   does not part thousands; if it is the decimal mark, write a point (9.05)`. The comma does part thousands;
   the trouble is the "SF". The same "(9.05)" is printed for "3,20". Estimator. Misleading.
7. **Division headings are not used and not said.** `DIVISION 03 - CONCRETE` rows: `it says nothing of what the
   line is`. No line under it gets a division. A "Division" column is stored as typed ("03", "3",
   "Wood and Plastics", "15 Mechanical", "09 29 00") and `compare` never shows a division. Estimator. Silent loss.
8. **Columns "Material" and "Labor" are not read** (`not read: the column "Material"`), nor "Extended Cost"
   or "Quantite" (said by name, held). With "Quantite" the lines come in as `no quantity at $14.50`, with no
   word that a quantity is missing. Estimator. Untidy.
9. **A sheet with Description on the second tab needs `--sheet`, and the refusal does not say so.** A workbook
   with a "Cover" tab first and "Takeoff" second: `prior_f.xlsx: not a kind BuildOS reads` from `kind`, and
   import says `within its first rows it has no row of headings` without naming the tabs or `--sheet`.
   Estimator. Misleading.
10. **A workbook written by a program, with formulas and no saved figures**: `3 cells hold a formula with no
    figure saved and were read as empty` (said, held); the lines are then worked from quantity times unit cost.

Held: semicolon, tab and Windows-1252 files read and said; UTF-16 refused with what to do; amount that is not
qty x unit cost is kept and said (Furnace $9,999 vs 1 x $8,900); a sheet with a grand total that disagrees is
said. A prior estimate never enters this job's price, and the program says so.

## Assembly library (CSV, XLSX)

Held: the program's own export of the assembled sample (298 rows) goes into an empty job and comes out again
row for row the same (0 of 299 differ); CSV and XLSX give the same. A three-line wall assembly of my own, applied
to a 20 ft x 9 ft wall with a 3 x 7 door, priced as by hand: drywall (180-21) x 1.10 = 174.90 SF x $0.55 =
$96.20; studs 20/1.333 x 1.05 = 15.754 x $4.50 = $70.89; sub 20 x $12 = $240; job cost $407.09.
Bad divisions ("99"), repeated lines and missing how-sure are refused whole with the row named.

A minimal wall assembly is `python3` csv with the program's 28 headings (copy them from any export) and, per line:
Assembly, Goes on=Wall, Line, Cost type, Quantity, Waste %, Unit cost "$0.55/SF", Division 6, and every
"how sure / where from" filled.

11. **The library a builder already has is not taken at all.** `Assembly,Part,Quantity,Unit,Waste %,Unit Cost,Labor`
    -> `this is not an assembly library this program wrote: its headings have to be, in order: ...` (28 headings).
    CLAUDE.md says assembly libraries a builder has are imported. Also a renamed or re-ordered column is the same refusal. Estimator. Missing function.
12. **Excel's percent cell is refused.** Waste cell = 0.10 shown `10%` (openpyxl `number_format='0%'`):
    `its waste, "10%", is not a percentage`. Typed `10%` in a CSV: the same. It is a percentage; only bare `10`
    is taken. The whole assembly is left out. Estimator. A word / refusal.
13. **A blank cost code must still "say how sure it is".** Own rows with `Cost code` empty and
    `Code: how sure` empty: `Shop wall: its cost code does not say how sure it is`. There is no code to be sure
    of; the answer wanted (`Unknown` / `not coded`) is not told. Estimator. Misleading.
14. **A money cell typed as a number is refused** (XLSX cell 0.55, shown `$0.55`): `"0.55" does not say what it is for`.
    Fair to ask for the unit, but the note `how its cells are shown ... was not read` means a currency format
    with "/SF" in it can never satisfy it; the fix (type it as text) is not told. Estimator.
15. **A labor line priced by the LF is refused with command words**, and the refusal is printed against every row,
    including the Drywall material row: `row 2: ... cost line "Labor": is Labor ... add the line with no cost type,
    give it a production rate (set <thing> order "40 SF/hr" --line "<line>")`. Row 2 is Drywall. The same for a
    unit mismatch on Studs (`$/EA` against `$/LF`): rows 2, 3, 4 all carry Studs' fault. A builder looks at the
    wrong row. Estimator. Misleading.
16. **A changed price or waste cannot come back into a job that has the assembly**: `the job already has an assembly
    called "Shop wall" ... and it is not the same: it was left as it is`, three times, with no word of how to
    replace it. (Export the library, raise drywall waste 10 -> 20, import.) Estimator. The round trip is one way.

## Makers' sheets (PDF of text) — HVAC contractor

Sheets made with reportlab, one string per line: `canvas.drawString(60, y, line)` for each line quoted.
Command: `$B new t.json t; $B import spec t.json X.pdf --as equipment`.

17. **WORST. "Dimensions (W x D x H): a x b x c" is read WRONG: only the first number, filed under the last letter,
    and said to be what the sheet says.** Lines `Unit A` + one of:
    - `Dimensions (W x D x H): 17-1/2 x 28 x 33 in` -> `height 17 1/2 in` (height is 33)
    - `Dimensions (H x W x D): 33 x 17-1/2 x 28 in` -> `depth 33 in` (depth is 28)
    - `Dimensions (W x H x D): 21 in x 33 in x 28 in` -> `depth 21 in` (depth is 28)
    - `Width x Depth x Height: 36 x 21 x 34 in` -> `height 36 in` (height is 34)
    - `Dimensions (W x D x H): 440 x 330 x 750 mm` -> `height 17.3228 in ... (440 mm on the sheet)` (height is 750 mm)
    The other two are called "not on the sheet". `36 in W x 21 in D x 34-1/2 in H`, `W 36 in D 21 in H 34 in` and
    an unlabelled `60" x 30" x 20"` are read right. This is the commonest way a submittal writes a size. HVAC
    contractor. Wrong quantity / wrong clashes.
18. **A sheet with two models gives one, silently, and can name the item after the other.** Lines
    `Model BX-060 / Width: 17 in / Height: 33 in / Depth: 28 in / Model BX-100 / Width: 24 in / Height: 40 in /
    Depth: 30 in` -> `type-0002: Model BX-100, ...  model BX-060  width 17 in depth 28 in height 33 in`. The item is
    CALLED BX-100 and IS the BX-060; no word that there are two. A table (`Model Width Depth Height` + two rows)
    gives `model Width` (the column heading) and no sizes, no word of two models. HVAC contractor. Wrong equipment.
19. **The first "Width/Height/Depth" wins, whatever it is the width of.** Heat recovery ventilator sheet with
    `Duct collar width: 6 in`, `Shipping width: 30 in`, `Shipping height: 20 in`, `Shipping depth: 18 in`,
    `Cabinet width: 24 in`, `Cabinet height: 14 in`, `Cabinet depth: 16 in` -> `width 6 in`, `depth 18 in`,
    `height 20 in` (the unit is 24 x 16 x 14). Two `Width:` lines (30, 36): 30, no word. HVAC contractor. Wrong quantity.
20. **A size given as a range takes the low end of one and drops the others as "not on the sheet".**
    `Width: 33 to 35 in / Depth: 14-16 in / Height: 28 in - 32 in` -> `height 28 in` only, Assumed, nothing says
    it was a range. HVAC contractor. Wrong quantity / silent.
21. **What is on the sheet is said to be "not on the sheet"**: `Diameter: 22 in` (water heater; width and depth);
    `Height: 0.75 m`; `Width (in): 21 / Depth (in): 28 / Height (in): 33` (all three). Supply and return openings,
    gas, vent, electrical, clearances, rough opening, U-factor are neither read nor said as not read; CLAUDE.md:
    "what was not read said by name". HVAC contractor. Silent loss.
22. **The sheet's own word for the thing is not used to say the kind.** Furnace (`Borealis Comfort / Gas Furnace
    Model BX96-080`), water heater, vanity, window, heat pump: `“Borealis Comfort” does not say what kind of thing
    it is. Say which with --as ...` — the first line is taken as the name. Then the item is named after the maker
    (`Borealis Comfort`, maker field Unknown), `No trade said`, `drawn as a box, its name saying nothing else`.
    A second model from the same maker is refused: `there is already something called "Borealis Comfort"`.
    HVAC contractor. Misleading / untidy.
23. **A window unit from a sheet is a furnishing**: it is not a window, cuts no wall, is priced as no window.
    The rough opening (24 x 48) is not read. Builder. Missing function.
24. **A placed maker item cannot be priced by any of the obvious ways.** Sample house (`$B sixteen f.json`),
    import furnace.pdf `--as equipment`, place in "first floor". Then:
    `price-item ... '$2,450'` before placing: `none ... set yet ... one set later takes none`; after placing:
    `1 of Borealis Comfort has no line of that name and took nothing`, and `run this again then`.
    `set ... price '$2450'`: `prices nothing on the job yet`. `import prices` (Item,Unit,Price) and `import items`
    with Unit cost filled: `1 price was set`, job cost unchanged. What works: `buildos line f.json equipment-0294
    "Borealis Comfort" 1 --of-material` then the price, which none of the messages says. `priced_as "Bought and set"`
    exists only in the --assembled sample; `import assemblies <job> starter` into the sample house is refused
    whole (`already something called "Slab on grade, 4 in"`). HVAC contractor. Wrong money (equipment left out;
    the estimate does say it is left out).
25. **`vif` says "no cost impact" for the unpriced furnace** the estimate says is left out of every total
    (`Borealis Comfort [equipment-0294] (equipment), on first floor: no cost impact`). Estimator. Misleading.

Held: feet-and-inch marks (`2'-10"`, `3'`), `28-1/2`, mm/cm and kg with the sheet's own figure shown; every read
value is Assumed with its line quoted; a scanned sheet is refused with "enter the item's sizes by hand"
(though not which command); a placed furnace with three sizes is drawn, counted and clashes with the wall it is put in.

## Plans (vector PDF, scanned PDF, PNG, JPEG)

Held: all four are said correctly by `kind` and `page`/`drawing` (pages, size, "no lines to snap to", "it is a
scan", "it is a picture"); words on the page are said as not read; page 9 of 2 refused; calibrate refuses a
bare number, 0, negative, one point twice and a point off the page; 30 ft over 540 pt reads 1/4" = 1'-0"
(right); recalibrating after tracing says `NOT MOVED: ... wall-0005` and records it (good). Not run: `find-walls`.

26. **A calibration ten times wrong is taken without a word.** `calibrate ... --distance "3 ft"`, `"30 in"`,
    `"300 ft"` on a sheet 11 x 8.5 in: accepted; only `the sheet covers 9' 2" x 7' 1"` (or 916'). On a PDF no
    such line appears beside an architectural scale, and nothing says the result is unlike any drawing scale or
    unlike the `SCALE: 1/4" = 1'-0"` printed on it (said as not read). Builder. Misleading.
27. `drawing` without `--status` answers only `buildos: --status: Known or Assumed?` - nothing on what the status
    of a drawing means or the `--source` that also has to go with it. Builder. A word.

## IFC from another trade (briefly; another judge has this) and damaged job files

Held: the sample written out and brought into an empty job gives the same counts of walls, doors, windows,
runs, fittings and 9 systems; a file cut short and a text where a number goes are refused with a line number.
A damaged job file is refused by name for: cut short, a number made text ("twelve", "12"), value, unit,
status or a whole field removed, negative, zero, metric unit, an unknown field, a deleted wall.

28. **An IFC with a wall's line deleted is opened, and the missing wall is never said.** Export the sample, delete
    the one line `#106=IFCWALL(... 'south wall' ...)` (`grep -v '^#106='`), import: 19 walls instead of 20;
    `not brought in: 3 things` names only 1 door and 2 windows that `fill no hole`. 7 other lines still point at #106.
    A damaged file is opened as though whole. Builder. Silent loss (the windows are said, the wall is not).
29. A job file with `"dataVersion": "9.0.0"` (a newer program's) or with the `schemas` block removed opens without a
    word. Untidy / risk. Also the refusals speak software: `level-0007 lists child "south wall" at wall-0010`,
    and none says what to do next (open the recovery or an earlier copy). Builder. A word.

## The whole database workbook

Held: exported from the assembled sample and brought back unchanged the estimate is the same to the line
($355,347.19, 830 lines); a price change (38 -> 45: cost +$99.75), a quantity change and a deleted assembly row
are applied and said; `call`, `-45`, a changed unit and a doubled row refuse the whole workbook with tab and row;
a deleted row or tab is left as it is and said; an added tab or column is said as not read.

30. **A price cell emptied in the Prices tab is counted as "the same as the job already has" and nothing is said.**
    Clear C2 (Gravel base, 4 in, was 38), import: `brought in whole ... in all: 0 set; no row refused`; the price
    stays $38 and is in the next export. (A formula with no saved figure in that cell IS refused: "for no price,
    write Unknown".) Estimator. Silent loss of a change.
31. A material renamed `Gravel base, 4 in` -> `Gravel base 4in` is matched and listed under `the same as the job
    already has`; the new spelling is dropped without a word. Estimator. Untidy.
32. The import report prints the same name many times (`Subfloor; Subfloor; Subfloor; Subfloor`) and six tabs of
    `set: 0 / not used: 0` before the one line that matters. Estimator. Untidy.

## CSV out and back

Held, byte for byte: items (58 starter rows; and the 2 sheet-made items), shapes, connections, cabinet rules,
crew rates; prices out of the assembled sample into an empty job with `--add` and out again, 0 rows differ;
assemblies (above). The estimate CSV's amounts add to the job cost exactly ($355,347.19). A renamed heading in an
item library is refused (the message lists what it needs, not which heading is wrong). `export crew-rates` and the
import of a crew marked Unknown with `--status Known` is refused: `a rate that is unknown is marked Unknown` (fine).

## Price list (only quickly; another judge has it)

A heading `Net Each` for the price is not taken (refused, with the headings it wants). A list with no Unit column
is refused with why. Nothing else is judged here.

## Not run

The window; `find-walls`, scans, maker models (IFC/OBJ/STEP/DWG), DXF, marked-up PDFs (`import marks`), bids,
field-sheet and vif round trips, glTF/BCF/page/owner exports, opening the exported .xlsx formulas in a
spreadsheet program. No outside request was made and no web search.

## Worst first

17 (dimension strings read wrong), 18 and 19 (wrong model or wrong figure taken from a sheet), 24 (placed maker
item left out of the money by every obvious route), 2, 1, 3, 4 (prior estimate: markups in as cost; lines and
credits lost), 20, 21 (ranges and unread sizes), 28 (IFC wall gone unsaid), 30 (cleared price ignored),
11 (a builder's own assembly library not taken), 15 and 12-14, 16, then the rest.
