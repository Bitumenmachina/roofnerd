# Contract 461S: the yard's own units and files (2026-12-25)

Call 461 point 5; `record/research/judgment-files-1225.md` S1, S3, S5
and the two refused kinds of file.

1. **One table of unit words.** Wherever a unit written by someone else
   is read (a price list, the yard's sheet come back, a prior estimate,
   the database workbook, a field sheet), the words a yard writes are
   taken for the unit they mean, case and full stops and spaces aside:
   sheet (SHT, sht, sheets, shts); SF (SQFT, sq ft, Sq. Ft., s.f.,
   square feet); LF (lin ft, lin. ft., l.f., linear feet); EA (each, pc,
   pcs, piece); gal (gallon, gallons); roll (rl, rolls); box (bx, boxes);
   SQ (square, squares); CY (cu yd, yd3, cubic yards); LB (lbs, pound);
   bundle (bdl, bndl); bag; M and C as the trade's thousand and hundred.
   The table is one place in the model (the one `unit_named` is, or
   beside it) and every reader uses it. Confirm each word against a
   published source (a supplier's or an estimating guide's unit list)
   and cite it in the table's comment; a word you cannot confirm is left
   out and listed.
2. **A price by another size of the same measure is converted and
   said**, where the conversion is exact and the trade's own: by the SQ
   on a line by the SF (1 SQ = 100 SF), by the M or the C on a line by
   the each or the LF or the BF as the row says, by the SY on a line by
   the SF. The reply names it ("$310.00/SQ taken as $3.10/SF"), the
   price's source keeps the yard's own figure and unit. A piece against
   a length, a roll against an area and every other pair that needs a
   size the row does not give stay refused by name, as today.
3. **"13.90 per sheet"** and "$13.90 / sheet", "13.90/sht", "13.90 ea"
   read as "$180.00/roll" does.
4. **A character that cannot be read** in a list not in UTF-8 is shown
   as the list's own character where the encoding is plain (Windows
   1252), never as a code.
5. **A file of a kind not read says what to do**: an old Excel workbook
   and a LibreOffice sheet say "save it as XLSX or CSV".

Checks first, by hand, red first: `demos/yardunits.md` and `.sh`: the
judge's eight-row list and nine-row workbook, made by the script, each
row's outcome and each price by hand. Existing price list and yard
checks pass with no expectation moved (a row refused today for one of
the words above is the only kind that may move: list each).

May touch: the unit table and its readers in `crates/world/src/`
(`formula.rs` or where units are named, `pricelist.rs`, `tables/`),
`crates/files/src/` for the refusal's words, the command line's reply;
the checks named.
