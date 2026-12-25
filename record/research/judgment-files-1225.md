# Judgment: every file in and out, from five seats (2026-12-25)

A judge in a cloud session of its own (Opus), on 72105b06, command line
only, on the assembled sample (830 lines, job cost $358,570.88, price
$425,982.21). It did not build what it judged and changed nothing. Filed
as it came, shortened only in its wording. Every file and figure is made
up. The lead's rulings are call 461.

## The five that matter

1. **Architect:** a wall whose profile is a polyline or an indexed
   polycurve is refused though it is a plain rectangle; IfcOpenShell's
   own wall tool writes the second kind. 0 of 8 walls came in, nor the
   door or windows, and the reason given is wrong (A1).
2. **Builder:** a price changed in the database workbook comes back
   Known, sourced to the supplier's price list, which says another
   figure (B1).
3. **Builder:** an assembly changed in the database workbook cannot come
   back under its own name; the whole workbook is refused (B2).
4. **Supplier:** SHT, sht, sheets, SQFT, "Sq. Ft." and gallon are not
   taken for sheet, SF and gal: 6 of 8 rows of an ordinary list did not
   land (2 of the 6 rightly). All were said (S1).
5. **Homeowner:** nothing is written for him: no price by room, no
   one-page summary (H1).

No import put in a silent zero or priced a unit mismatch.

## The README and the command line

- apt worked as written. rustup was already on the machine; the clone
  line was not run. `cargo build -p buildos` 4 min 34 s on 4 cores.
- `sixteen --assembled <file>` is refused: the flag goes after the file.
  The refusal's first line is useful but the whole verb list (about 30
  KB) follows and pushes it off the screen.
- `new s.json` with no job name prints only the verb list and never says
  a name is missing; the same for `drawing` with no level and
  `calibrate` with no drawing.

## In

| File | What happened |
|---|---|
| Price list CSV; XLSX with a merged two-row heading, a section row, a total row | works, loss said |
| CSV by semicolons with 7,25 decimals | refused, useful word; none land |
| CSV by tabs; UTF-8 with BOM; Windows-1252 | works (1252: loss said) |
| CSV in UTF-16; empty file; no unit column | refused, useful word |
| XLS (old Excel) | refused; does not say save as XLSX |
| ODS (LibreOffice's own) | refused, useless word ("damaged, locked with a password, or not a workbook") |
| Prior estimate XLSX, CSV | works, loss said (B4) |
| Assembly library, the program's own | adds; does not change one (B2) |
| Assembly library, anybody else's | not there (B3) |
| Database workbook or folder | unchanged: exact; changed: B1, B2, B5 |
| IFC4 and IFC2x3, rectangle profiles | works, loss said |
| IFC4, polyline or polycurve walls | walls refused, wrong word (A1) |
| PDF drawn; PDF scanned; PNG; JPEG | works, loss said |
| A PDF cut short; a workbook given as a plan | refused, useful word |
| Maker's sheet PDF | works, one misreading (A4); scanned: refused, useful word |
| Field sheet XLSX | works; whole sheet refused for one row (P1) |
| Job file | works; cut short is refused, useful word |

Not tried: a bid, an aerial image, TIFF, DXF in, a marked-up PDF.

## Out

Workbook: works, to the cent in LibreOffice. Estimate CSV: 830 of 830
rows quantity x unit cost = amount, sum $358,570.88. Yard's sheet, bid
request, PM's sheets, verify list, field sheet: written and opened.
Database, prices, assemblies: work. IFC4: 0 schema faults. GLB: opened
in another reader, 236 parts. BCF, DXF, plan set PDF: written, loss said
for BCF and DXF. By room, a summary, a picture of the house: not there.

Round trips that held: the database workbook back in (also after
LibreOffice saved it): the job file identical byte for byte; the
database folder into an empty job and out; prices and assemblies CSV.

## Findings by seat, worst first

**Architect**
- A1. As above. Cause as the judge read it: the profile is an
  IfcIndexedPolyCurve and `crates/ifc/src/lib.rs` (about line 407) reads
  only IFCPOLYLINE; and with an IfcPolyline of the same four points all
  8 are still refused ("its body is not a rectangle on plan"). With
  IfcRectangleProfileDef all come in.
- A2. A cased opening (a hole with no door) is listed as not brought in;
  the wall's net area is then over by it (907.40 SF by hand, 930.00) and
  the takeoff does not say so.
- A3. A plan drawn as two nested rectangles (outside and inside faces)
  and one partition, no border: `find-walls` finds 1 wall and calls 4
  lines "the sheet's border".
- A4. A maker's sheet with the maker on line 1 and the model on line 2:
  the item is named for the maker and "maker" is Unknown.
- A5. The name of before is in the BIM file 241 times and in the job
  file's header (contract 409N).

**Builder / estimator**
- B1. As above: the figure carries right ($5.00 on 1,863.49 SF) and its
  source is false.
- B2. As above. Neither `import database` nor `import assemblies` says
  what to do; a new name works. With no "how sure" on the changed row,
  19 rows of "nothing wrong with this row" bury the one that matters.
- B3. An assembly library from anywhere else is refused with a list of
  this program's own headings.
- B4. A prior estimate whose first tab is a recap: says there is no row
  of headings, does not name the other tab. "Overhead 10%" comes in as a
  line of work.
- B5. Silent: a material's row deleted from the Prices tab: "0 set; no
  row refused", the price stays, nothing said. A renamed row adds a
  second material; the lines stay on the first.
- B6. A price cell left empty refuses the whole workbook and does not
  say to write Unknown.
- B7. Printing: no frozen heading, print titles or page setup on the
  first sheet of six workbooks; the estimate prints to 93 pages, page 2
  with no headings.
- B8. `kind` and `import` disagree on a CSV named .xlsx.

**Supplier**
- S1. As above; also a workbook of 9 rows: 3 set. $310/SQ refused
  against SF (it is $3.10/SF).
- S2. 7,25 and 1.021,50 in a semicolon file refused, not converted.
- S3. On the yard's sheet come back, "13.90 per sheet" is refused where
  "$180.00/roll" is taken.
- S4. 8,000 rows 9.7 s; 200,001 rows gave no word in over 7 min (a
  debug build).
- S5. A dash in a Windows-1252 list is shown as code ("\u{96}").

**Subcontractor and PM**
- P1. The field sheet: "24 x 30", or "Different unit, 4 ton", written in
  As found is refused and every other row of the sheet with it; there is
  no way to say it is not as drawn. A count of "2" with no EA refuses
  the whole sheet.
- P2. The Division 9 bid request has 241 rows, material and labor not
  told apart; sheets in ten-thousandths.
- P3. The builder's waste shows on that sheet (36 rows say "includes
  ... % waste"). No price, hours, overhead or markup found on it.
- P4. The uncut bid request is by the piece: "Piping, installed" 63
  times; no total by size.
- P5. The PM's lines add to the job cost; no markup on its sheets.

**Homeowner**
- H1. As above (`estimate <job> by-room` is refused); the nearest is the
  workbook's Recap, which shows him cost, overhead and profit.
- H2. What there is: the 3D file, the plan set PDF with room names and
  areas, `estimate by-item` on screen.
- H3. The plan set prints lettering on lettering at the bath (and says
  so itself); its title box reads "SHEET 1 OF 2" on a one-page PDF.

## What held

Price and its markups by hand; a workbook edit recalculated in
LibreOffice; the architect's model with rectangle walls (lengths, gross
and net areas) and the same model out again to the millimeter; the
sample's BIM file against its takeoff; a field sheet's count carried to
the price. LF against piece, SQ against SF, SF against roll refused by
name; a row's total typed as its price held; $0.00, negative, words, no
unit, no name: each row named, none priced; the same model brought in
twice refused; a prior estimate never enters the price.
