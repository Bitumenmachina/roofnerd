# Judgment, supplier's seat, third (1228c)

Seat: inside salesman at a lumber and building-materials yard.
Commit built and judged: dd061aa (`cargo build -p buildos`; `--offline`
failed for a missing crate, so it was built with the network).
Piece: what a yard is sent and what comes back from it.
Work folder outside the repository. All names and prices made up.
The cold walk below (C1 to C9, worst first) was written before reading
judgment-supplier-1228b.md; C2a was found while trying its F2 again.

## Findings of the cold walk

### C1. A yard's own sheet, filled in completely, prices nothing (plain sample house)

    buildos sixteen h.json
    buildos export supplier h.json h-sup.csv      # 42 rows to quote
    # put 10 in "Unit price" on all 42 rows; change nothing else
    buildos import prices h.json h-ret.csv --supplier "Y" --status Known --source q

Program: `42 rows read, 0 set: 42 not used`, and 42 lines of
`row 5: the job has no material called "Wall framing, 2x6 at 16 in"`.
Right: the sheet the program wrote, sent back filled, should price every
row. It is the program's own row name. The refusal does not say what to
do (`--add` takes them: `36 materials new to the job`), and a builder
would tell the yard its quote was wrong.
Seat: supplier, builder. Bad: silent-to-the-money loss of a whole quote
(each row is named, but nothing is taken).

### C2. The same on a job built from the starter library: window units, casing, flashing, window treatment

Small job: `new`; `import assemblies m.json starter`; a 24 x 16 ft box of
`2x6 ext` walls, one door 3'-0" x 6'-8", two windows 3'-0" x 4'-0", one
2'-0" x 3'-0"; `apply` "Exterior wall, 2x6, lap siding", "Entry door",
"Window", "Asphalt shingle roof, whole roof"; `export supplier m.json
m-sup.csv` (36 rows).

Put $500 on both `Window unit` rows and import with `--supplier "Y"`:
`0 set ... row 24: the job has no material called "Window unit"`, row 25
the same. `Window treatment` 340 and `Casing and trim at the door` 88:
both refused the same way. With every row filled at $10, six rows are
refused: casing and trim at the door, both window units, flashing and
sealant, casing and trim at the window, window treatment.
But with the two window sizes at DIFFERENT prices ($800 and $200) both
are taken (`set on its 2 lines`, `set on its line`), without `--add`.
So whether a window quote is taken depends on whether the yard quoted
the two sizes alike. The windows are the dearest rows on the sheet.
Right: all taken, either way. Run twice, same result.
Seat: supplier. Bad: loss of the quote; inconsistent.

### C2a. A size under "Dimensions", "Dim", "Spec" or "Pack size" is dropped and the price applied
Found while trying the earlier F2 again. On the two-wall job `s.json`
(the earlier judge's setup; the job asks 4x8 board):

    printf 'Item,Dimensions,UOM,Price\nGypsum board,4x12,sheet,19.50\n' > d.csv
    buildos import prices s.json d.csv --supplier Cedar --status Assumed --source "made up"

`Gypsum board from Cedar: $19.50/sheet, a new quote` and `not read: the
column "Dimensions"`. The same for `Dimension`, `Dim`, `Pack size`,
`Spec`. Headed `Size`, `Note` or `Length` it is refused, rightly. A
4x12 price (48 SF) stands as a 4x8 price (32 SF).
Right: a size under any of these heads is read, or the row is not used.
Seat: supplier. Bad: wrong money.

### C3. The sheet names rolls, pails, bags and pieces but not their size

`export supplier` on `sixteen a.json --assembled`:
`Vapor barrier,1,roll` / `Weather barrier,3,roll` / `Underlayment,2,roll` /
`Underlayment paper,4,roll` / `Joint compound,14,pail` /
`Joint tape,10,roll` / `Thinset mortar,2,bag` / `Grout,1,bag`;
on the small job also `Drip edge,9,EA`, `Ice barrier,2,roll`,
`Field shingles,19,bundle`, `Underlayment, synthetic,1,roll`.
No size anywhere on the row. The job HOLDS them (`export prices`: vapor
barrier 2940 SF/roll, weather barrier 900 SF/roll, compound a 4.5 gal
pail, tape a 250 ft roll, thinset a 50 lb bag, grout 25 lb). A yard stocks
9x100 and 10x150 wrap, 1 gal and 4.5 gal mud: "3 roll" cannot be quoted,
and the price that comes back per roll may be for another roll. Drip edge
has no length (10 ft assumed, not said).
Seat: supplier. Bad: misleading; a price applied to the wrong size.

### C4. Quantities a yard cannot fill as written

On the sheets above: `Header,198.33,LF` with `2x10, 8 ft; 52 cuts from
8 ft` (how many 8 footers is never said: the yard is asked for 198.33 LF
of 8 ft stock, which is 24.8 sticks); `Joist, 2x10,32,EA` with `over
20 ft: ask the yard; longest 28'-6"` (32 of no stated lengths: not
orderable); `Exterior casing,305.33,LF`; `Base and trim,493.57,LF`;
`Board screws,17.43,lb`; `Bar, #4,510.35,lb` (sold by the 20 ft bar);
`Welded wire reinforcing,1154.25,SF` (sheets or rolls; no waste either);
`Batt insulation,2291.5,SF` (bags; no waste said); `Lap siding,2085.05,SF`
(pieces or squares); `Hardwood flooring,2053.69,SF`; `Tile,176.02,SF`;
`Cabinets,1,EA`, `Countertops,1,EA`, `Kitchen appliances,1,EA` (nothing to
quote from). Studs say the wall height (`9'-0" wall`), not the stud to
send (104-5/8 precut or 9 footers).
Seat: supplier. Bad: quantity not fillable.

### C5. The plain sample's list asks a yard for installed work and square feet of framing

`h-sup.csv`: `Cedar lap siding, installed,1895.5,SF`, `Gypsum board, hung
and finished,2187,SF`, `Paint, two coats,2187,SF`, `Wall framing, 2x6 at
16 in,2622,SF`, `Floor framing and subfloor,1154.25,SF`, `Roof sheathing,
1408.72,SF`. A yard does not install, hang or paint, and does not sell
framing by the square foot. Nothing on the sheet is by size or whole.
The page `export page --for supplier` carries the same rows.
Seat: supplier. Bad: a word / not fillable.

### C6. A workbook price list behind a cover sheet is called "not a price list"

`import prices m.json yardB.xlsx` (sheet 1 `Cover`, one cell; sheet 2
`Pricing` with `Description | U/M | List | Your Price`):
`this is not a price list this program can read: within its first rows it
has no row of headings ...`. With `--sheet Pricing` it reads at once. The
refusal names neither the other sheet nor `--sheet`.
Seat: supplier, builder. Bad: refusal that does not say what to do.

### C7. The suppliers side by side marks no lowest price

Three lists in (`Bramble`, `Oxbow`, `Tamsin`). `estimate`'s SUPPLIERS,
SIDE BY SIDE and the workbook's `Suppliers` tab (A1:E85) show amounts
line by line, per wall (78 lines: `wall 1: Plates`, `wall 2: Plates` ...),
with no unit price, no quantity, no mark, colour or column for the lowest,
and no total per material. The totals compare different sets of lines
(Oxbow 12 of 78, ours 42 of 78; said on the row below). `price <file>
list` does show the three unit prices under each material, unmarked.
Seat: builder; the yard never sees it. Bad: untidy.

### C8. A list row by length, as a yard writes it, is not matched

`"Rafter, 2x8 8 ft",EA,9.80` in a price list: `the job has no material
called "Rafter, 2x8 8 ft"`. `"Board screws",#,5.50`: `priced by the #; the
job buys Board screws by the lb` (# is pounds in the trade).
`Gypsum` in `MSF`, lumber in `MBF` or per `M`, rebar by the `stick`,
paint by the `5 gal`, insulation by the `bag` are all refused by name
(said, nothing applied). None is converted although the sheet sizes are
known to the job (32 SF/sheet), and the message does not say which unit
to send instead beyond "the job buys ... by the sheet".
Seat: supplier. Bad: a word.

### C9. A first price with nothing to compare it to goes straight into the job

On a job with no prices, `"Roof sheathing",Sheet,"$1,024.00"` was taken:
the job cost moved +$18,418.07. Said only as `14 prices had none before
them: nothing to check them against`, which does not name them.
Seat: builder. Bad: misleading (small).

## What held

- None of our prices, costs, markup, overhead, profit or another yard's
  prices in any file a yard is sent (xlsx: one visible sheet, no hidden
  sheet, column or formula; CSV; the HTML page and the model inside it).
- Waste is said on the row (`includes 10 % waste; 48.4248 sheet worked
  out`), and sheets, pails, gallons, CY are rounded up to whole (49, 14,
  33, 25). Material rows on the assembled sheet match the estimate's lines
  summed by material (389 + 136 studs, 66 + 30 plates, 68 rafters, 221.86
  to 222 gypsum, 86.03 to 87 sheathing). Small job: shingles 5.23 SQ x
  1.15 x 3 = 19 bundles; roof sheathing 523.24 x 1.1 / 32 = 18.
- Prices move the estimate exactly: every material price x 1.1 (two left
  blank) moved job cost by $12,643.28, the sum of the lines' amounts
  (12,643.40 before each line's cents).
- A yard's total on whole quantities is right to the cent ($139,605.52;
  $138,781.52; by hand on the small job $3,290.50 and $4,506.45).
- With `--supplier`, the job's own price and cost stay as they were.
- Two blank rows, a renamed row (`row 22: ... no material called`, and
  `1 row of the sheet to quote is not on it: Joint tape`), an added row,
  deleted rows, re-sorted rows: all said, by name.
- Another unit: `SQ` to `SF` converted and said; MSF, MBF, stick, bag, box,
  5 gal, LF for EA refused and said; `N/A`, `0`, `-7`, `incl.`,
  `1,58.00` refused and said.
- A figure under "Your price" in a new column: `4 rows have a figure ...
  not read; a unit price was wanted`.
- Far prices held, with the ratio (`1/141 of the job's $2,150.00/EA`).
- Same item twice at two prices: neither used, both rows named.
- A formula with no saved figure: said.

## The earlier findings, tried again

The earlier judge's setup (`s.json`: two 40 ft walls, 9 ft and 12 ft,
starter assembly) typed as written; the wall verb took it. Its sheet has
13 rows. Lists were written afresh with the prices the notes give and my
own for the rest.

- **F1 (held price in a yard's total): held (mended).** Pine, then Oak
  with paint $300, Elm with gypsum $0.14. Held amounts print
  `~$540.00 held`, the workbook cell reads `held`, and the totals leave
  them out (Oak 6,703.42 - 72 - 96 + 183.20 = 6,718.62; Elm 6,512.62).
- **F2 (another size taken without a word): changed.** `big.csv` with a
  `Size` column, and a 9x150 wrap row: all 4 refused (`the job has none of
  that size; it asks ...`). Still taken silently under `Dimensions`,
  `Dim`, `Spec`, `Pack size`: finding C2a.
- **F3 (one stud row applied to every length): held (mended).** `Stud,
  2x6,35,EA,6` with no Note: `its row says no size; the job asks 9'-0"
  wall and 12'-0" wall`. Same for 70 EA and for a bare list row.
- **F4 (the sheet cannot be filled as written): not held (still so).**
  Sent to contract 538Y in call 538; seen (C3, C4, C5). Not counted as a
  new break.
- **F5 (yard total on part sheets): held (mended).** `to the sheet's whole
  quantities` row; $139,605.52 and $138,781.52 on the assembled sample
  match my sheets extended by hand.
- **F6 (Size column cannot price studs; "none of that size"): held
  (mended).** `9 ft`/`12 ft`, `9'`/`12 ft wall`, and the program's own
  heads with `9 ft`/`12'`: all `2 prices by size: 9'-0" wall $6.20,
  12'-0" wall $10.90`.
- **F7 (MBF refused for studs, MSF in the unit): not held (still so).**
  `Per MBF` on `Stud, 2x6`: `cannot be worked to the EA ... write it by
  the EA`; `MSF` in the Unit column: `the job buys Gypsum board by the
  sheet`. MBF on studs is named in 538Y; not counted as a new break.
  `Per MSF` still converts ($500 = $16.00/sheet).
- **F8 ("Note not read" while Note is read): changed.** Gone on a sheet of
  material rows (rafters by size). Still printed when the rows priced are
  ones set on lines: `Window unit, 3'-0" x 4'-0": $800.00/EA` (read from
  Note) then `not read: the column "Note"`.
- **F9 (no low price marked): not held (still so).** In 538Y (C7).
- **F10 (words): changed.** "generic" is now `ours` (mended). The set
  counts agreed (`8 set` / `set: 8`). Still: two walls on two levels both
  `wall 1` side by side and in the tab; plates `piece` in the estimate and
  `EA` on the sheet; `$900.00 per MBF is ...` six times in one line
  (rafters); `export supplier does not take --division` / `--system` with
  nothing on what to do instead; lavatories, water closets and the water
  heater are on no row of the yard's sheet and it does not say they are
  left off. Filed to 533Z; not counted as new breaks.

## Not run

The window. `export supplier --division/--system`. The bid request
(`import bid`). `price-item`. XLSX round trip on the small job (C1 and C2
were run as CSV; the assembled sample's filled XLSX was imported). The
`demos/` scripts. The 3D part of the supplier page was not looked at, only
its text and the model's data searched.
