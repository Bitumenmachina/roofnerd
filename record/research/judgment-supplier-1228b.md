# Judgment: the supplier's seat (inside salesman, lumber and building-materials yard)

Commit judged: a0682a8. Built with `cargo build -p buildos` (debug; `--offline`
failed for want of crates). Every file in a folder of my own outside the
repository. Window not started. All names and prices are made up.

Common setup used below:

    B=target/debug/buildos
    $B sixteen a.json --assembled
    $B sixteen h.json
    $B export supplier a.json a-sup.xlsx     (and a-sup.csv)
    # the small job, s.json:
    S='--status Assumed --source "made up"'   (typed out on each verb)
    $B new s.json "Shed"
    $B level s.json ground --elevation "0 ft" --height "9 ft" $S
    $B level s.json loft --elevation "9 ft" --height "12 ft" $S
    $B type s.json wall "Ext 2x6" --thickness "6 in" $S
    $B wall s.json ground "Ext 2x6" --points "0,0 40,0" --height "9 ft" $S
    $B wall s.json loft "Ext 2x6" --points "0,0 40,0" --height "12 ft" $S
    $B import assemblies s.json starter
    $B apply s.json walls "Exterior wall, 2x6, lap siding"

Findings are worst first.

## F1. A price the program says it did not take is added into that yard's total
Wrong money. Seat: supplier, and the builder comparing yards.
s.json priced by one list ("Pine": gypsum 14, paint 40, studs 6 and 11, and so
on). Then a list "Oak" with Paint $300.00/gal and a list "Elm" with Gypsum board
$0.14/sheet (`import prices s.json oak.csv --supplier Oak $S`).
Said on import: "held: 1 ... a held price is not taken".
`estimate` then shows `~$540.00 held` and `~$720.00 held` in Oak's column and
"total ~$5,916.05". Those two are in the total: by hand Oak's taken lines are
4,656.05, and 4,656.05 + 1,260.00 = 5,916.05. Elm's total holds 1.73 + 2.31 held.
`export estimate s.json three.xlsx`, tab Suppliers: the cells read 540 and 720
with no mark at all, and "Total of what each has quoted" is a SUM over them.
The same on a.json: a plate price slipped to 900 per M is held, and the yard's
column still carries 66 x 0.90 = 59.40 for plates the job has at 897.60.
Right: a held price is in no total; its lines count as not quoted.

## F2. A price for another size of roll, sheet or pail is taken without a word
Wrong money, silent. Seat: supplier.
    printf 'Item,Size,UOM,Price\nGypsum board,4x12,sheet,19.50\nJoint tape,500 ft roll,roll,8.00\nWall sheathing,4x9 7/16,sheet,26.00\n' > big.csv
    $B import prices s.json big.csv --supplier Cedar $S
Said: "Gypsum board from Cedar: $19.50/sheet, a new quote" (and the same for the
other two), then "not read: the column "Size"".
The job buys 4x8 sheets (its own sheet says "4x8, 1/2 in") and 250 ft rolls of
tape. A 4x12 board (48 SF) is now the price of a 4x8 (32 SF), half again too
dear per SF; a 500 ft roll of tape is priced as 250 ft. A 9x150 roll of weather
barrier at $199 went the same way onto a 900 SF roll.
Right: a row that states a size other than the job's is not used, and said why.

## F3. One stud row with no size is applied to every length of stud
Wrong money. Seat: supplier.
On s.json's sheet the yard keeps `What to quote,Quantity,Unit,Unit price` and one
row `Stud, 2x6,35,EA,6` (the Note column deleted, the 12 ft row taken off).
Said: "Stud, 2x6 from Pine: $6.00/EA, a new quote" and "asked 70, quoted on 35 EA:
the quantity is the job's; the price is taken". Both walls' studs go to $6.00,
420.00, the 12 ft studs with them. (With two or three such rows the program does
refuse: "gives it three prices".) The size lives only in the Note column; a row
has no reference of its own.
Right: where the job asks by size, a row that names no size is not used.

## F4. The sheet cannot be filled by a yard as written
Misleading / unfillable. Seat: supplier. `a-sup.csv`:
- "Weather barrier,3,roll", "Vapor barrier,1,roll", "Joint tape,10,roll",
  "Joint compound,14,pail", "Underlayment,2,roll", "Underlayment paper,4,roll",
  "Thinset mortar,2,bag", "Grout,1,bag": no roll, pail or bag size. I cannot price
  one. The program knows them (library/sixteen-divisions.csv: 900 SF/roll, 2940
  SF/roll, 4.5 gal pail, 250 ft roll, 500 SF/roll) and leaves them off the sheet.
- "Header,198.33,LF" with "52 cuts from 8 ft": not a count of sticks. "Sill 69 LF",
  "Rim joist 81 LF", "Hip rafter 90 LF, 4 pieces, longest 22'-6"": no lengths.
- "Joist, 2x10,32,EA ... over 20 ft: ask the yard; longest 28'-6"": 32 of what
  length? I am the yard, and the sheet asks me.
- "Board screws,17.43,lb" and "Bar, #4,510.35,lb": screws go by the box, bar by
  the 20 ft stick; no yard sells .43 lb.
- "Stud, 2x6 ... 9'-0" wall": the wall's height, not the stud's length. 92-5/8,
  104-5/8 or a 10-footer to cut is my guess.
- "Lap siding 2085.05 SF", "Soffit 108 SF", "Corner board 128 LF", "Base and trim",
  "Exterior casing", "Fascia": no board size, exposure or lengths. "Cabinets 1 EA",
  "Kitchen appliances 1 EA" say nothing that can be priced.
- "Plate ... includes 10 % waste": 2x6 plates come to 888 LF; 66 pieces of 16 ft
  is 19 % over (10 % on the total would be 62). Each wall is rounded up by itself.
`h-sup.csv` (`sixteen` without `--assembled`) is not a material list at all:
"Wall framing, 2x6 at 16 in,2622,SF", "Gypsum board, hung and finished,2187,SF",
"Cedar lap siding, installed", "Paint, two coats": installed work, asked of a yard.

## F5. A yard's total is worked on part sheets, not on what the sheet asked
Wrong money (small per row, adds up). Seat: supplier.
The sheet asks "Wall sheathing,87,sheet"; at $20.00 I will bill 1,740.00; the
program's cost impact for me is ~$1,720.68 (86.0346 sheets). Gypsum 222 x 16 =
3,552.00, said 3,549.80. Tape 10 x 5 = 50.00, said 47.77.
On s.json with no prices of the builder's own, the estimate after my list is
6,804.08; my sheet extends to 7,043.62, so the job moved 239.52 less than my
prices times the quantities asked. It is printed as "Bought whole ~+$239.52 ...
not in the price" for the job; no such line stands under a yard's column.

## F6. A yard's price list with a Size column cannot price studs by length
Lost prices; one reply is false. Seat: supplier.
`birch.csv` with columns `SKU,Item Description,Size,U/M,Price Each`: studs 9' at
6.20 and 12' at 10.90 are both refused ("two prices ... neither was used"), since
only a column headed Note is read for size. With the program's own headings and
the size typed `9 ft`: "Stud, 2x6, 9 ft: the job has none of that size". It has:
the sheet calls it 9'-0" wall. Typed `9'` and `12 ft wall`: "gives it two prices".

## F7. Lumber priced per MBF is refused for studs and joists
Lost prices. Seat: supplier.
`Per` = MBF at 900 on the a.json sheet: plates, sill, rim joist, rafters, hip are
converted (rafter 8 ft = $9.60, right by hand); "Stud, 2x4" and "Joist, 2x10":
"its Per, "MBF", cannot be worked to the EA ... write it by the EA". The studs
are listed by size and MBF is how framing stock is quoted. Also: `MSF` in a Per
column converts for gypsum board; `MSF` typed in the Unit column, or "$20/MSF" in
the price, is refused ("the job buys Gypsum board by the sheet") without saying
that a Per column would do it.

## F8. "not read: the column "Note"" is said while the Note column is what was read
Misleading. Seat: supplier. Any filled a-sup sheet brought back: the reply sets
"3 prices by size: 8'-0" wall ..., 9'-0" wall ..." (read from Note) and then says
"not read: the column "Note"". I would think my sizes were ignored.

## F9. Nothing marks the low price on a line
Seat: supplier / builder. Three yards side by side in `estimate` and in the
Suppliers tab: no lowest marked on a line, no unit prices, no fill or bold in the
workbook. Columns of 5, 10 and 24 of 30 lines are totaled beside each other (the
count is printed under the text table).

## F10. Words and small things
- "generic" heads the builder's own prices in the side by side; the price list
  calls the same "estimator". Not a builder's word.
- Two walls on two levels are both "wall 1" in the side by side and its tab.
- Plates are "bought by the piece" and "pieces" in the estimate, "EA" on the sheet.
- A size with no quote reads "Unknown" in text and "no quote" in the workbook.
- One import says "15 set" and on the next line "set: 7".
- MBF on rafters: one line repeats "$900.00 per MBF is ..." six times.
- The usage line `export <supplier|subcontractor|pm> ... [--division] [--system]`:
  for supplier both are refused, "export supplier does not take --division", with
  nothing on what to do instead. A yard cannot be sent the lumber alone.
- a.json draws tubs, water closets, lavatories and a water heater; I found no line
  for them in its estimate (grep), and the sheet does not say they are left off.

## What held
- No builder's cost, markup, overhead, or other yard's price in the CSV, the XLSX
  (all parts), or the supplier page, before and after three yards' quotes.
- Counts on the way back add up: 73 = 15 set + 1 held + 55 no price + 2 not used.
- A renamed row and an added row are each named by row number; rows taken off are
  named, a single stud size included.
- Sizes priced one at a time come out right by hand: 2x6 studs 2,897.00, 2x4
  612.00, rafters 1,168.00; a size left blank is said.
- $900 per M plates and $500 per MSF board and $440 per SQ siding convert right.
- "call", "N/A", -5 and "12,50" are each refused with the reason; a price 7.5
  times or 1/100 of the job's is held at import (but see F1).
- The same item twice at two prices: neither taken, both rows named. CSV and XLSX
  of the messy list gave the same result; the second tab was said.
- Studs, sheathing, board and weather barrier quantities on s.json match my hand
  takeoff.

## Not run
The window; the `demos/*.sh` scripts; `--take-far`; `--add`; `--sheet`; a list in
another currency or encoding; the 3D part of the supplier page (read as text and
searched only). Quantities on a.json were checked for studs (389 against the
price list), plates and the sheet-rounding, not re-taken off wall by wall.
