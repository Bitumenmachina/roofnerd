# The yard's own units (call 461 point 5, contract 461S)

Checked by `demos/yardunits.sh`, at the command line. The job is the sample whole
house priced from the starter (`buildos sixteen <file> --assembled`), which holds
the materials below at the prices below (`crates/world/src/sample/assembled.rs`).
Every name and price is made up.

The unit words are one table, `UNIT_WORDS` in `crates/world/src/units.rs`, with the
published lists each word was confirmed against.

## y1. A list of eight rows, the units as a yard writes them

| Material | The job has | The row says | By hand |
|---|---|---|---|
| Wall sheathing | $21.40/sheet | SHT 22.00 | $22.00/sheet |
| Roof sheathing | $23.60/sheet | sht 24.00 | $24.00/sheet |
| Subfloor | $36.50/sheet | sheets 37.00 | $37.00/sheet |
| Welded wire reinforcing | $0.28/SF | SQFT 0.30 | $0.30/SF |
| Batt insulation | $0.95/SF | Sq. Ft. 1.00 | $1.00/SF |
| Paint | $46.00/gal | gallon 48.00 | $48.00/gal |
| Weather barrier | $175.00/roll | SF 0.20 | refused: how many SF to the roll is not on the row |
| Plate, 2x6 | $13.60/piece | LF 0.90 | refused: how long the piece is is not on the row |

6 set, 2 not used. The job cost moves by the quantities worked out (`export
supplier` gives each) times the change: 86.0346 x 0.60 = 51.62; 48.4248 x 0.40 =
19.37; 37.8738 x 0.50 = 18.94; 1,154.25 x 0.02 = 23.09; 2,291.50 x 0.05 = 114.58;
32.2707 x 2.00 = 64.54; in all **$292.14** ($290.88 before contract 488F2, $288.98 before call 511 put the batts on the outside face, $285.64 before the starter's waste, contract 452B2, and $286.49 before call 464),
within ten cents for each line's own cents.

## y2. A workbook of nine rows, priced by another size of the same measure

| Material | The job has | The row says | By hand |
|---|---|---|---|
| Lap siding | $4.35/SF | SQ, 450 | 450 / 100 = $4.50/SF |
| Soffit | $3.65/SF | SF, $380/SQ | 380 / 100 = $3.80/SF |
| Hardwood flooring | $7.80/SF | SY, 72 | 72 / 9 = $8.00/SF |
| Stud, 2x4 | $4.15/EA | C, 430, on a row for 8 ft and a row for 9 ft (call 538) | 430 / 100 = $4.30/EA |
| Anchor bolt | $2.40/EA | M, 2500 | 2,500 / 1,000 = $2.50/EA |
| Subfloor | $36.50/sheet | sheet, $37.00 / sheet | $37.00/sheet |
| Gypsum board | $14.20/sheet | sheet, 13.90 per sheet | $13.90/sheet |
| Door hardware | $145.00/EA | EA, 150 ea | $150.00/EA |
| Underlayment | $95.00/roll | SQ, 30 | refused: a roll is not an area |

9 rows set (8 materials), 1 not used. A price converted says so ("$450.00/SQ taken as $4.50/SF"), once
for each of the five; `export prices` holds $4.50 by the SF, and its Where from ends
with the yard's own figure, "($450.00/SQ)". The same workbook again changes nothing.

## y3. The yard's sheet come back

`export supplier`, its last column typed: Gypsum board "13.90 per sheet", Roof
sheathing "$24.00 / sheet", Subfloor "37.00/sht", Stud 2x6 "7.00 ea", Paint
"$48/gallon", Lap siding "$450/SQ": 6 materials set, on 8 rows (the studs stand on three; call 538), none refused. "call for price" on Header
is refused as before.

## y4. One material at two prices, in two units

Lap siding by the SQ at 450 and by the SF at 4.60: $4.50 and $4.60, two prices, and
neither is used. By the SQ at 450 and by the SF at 4.50 they are one price, and it is
set. On the program before, the SQ row was refused and the SF row stood alone.

## y5. A character of an older list

A list saved in Windows-1252 whose row reads "Stud, 2x6 (a dash) kiln dried", the dash
one byte, 0x96: said with the dash itself, and no code.

## y6. A file of a kind not read

An old Excel workbook, a LibreOffice sheet, and each under a name ending .xlsx: `kind`
and `import prices` both say "save it as XLSX or CSV". The job is as it was.

## y7. A heading that names a unit of two words

"Price/Sq. Ft." over 4.50 for Lap siding is $4.50/SF, and never a price by the SQ
($0.045). "Price/M" is still refused (contract 410Y4 point 4).
