# Contract 461W: every workbook written out prints (2026-12-25)

Call 461 point 6; `record/research/judgment-files-1225.md` B7.

Every sheet of every workbook the program writes (the estimate, the
three lenses, the yard's sheet, the bid request, the field's sheet, the
verify list, the database workbook) carries:

1. its heading rows frozen on screen and repeated at the top of every
   printed page;
2. a page set up for printing: landscape where the sheet is wider than
   it is long, fitted to one page wide, margins and a footer with the
   job's name and "page N of M";
3. column widths that show each heading and figure whole.

It is one place in `crates/sheets` that every writer calls; no writer
sets it up for itself. Nothing a cell holds changes: every formula and
value is byte for byte what it is today (a test reads each workbook's
cells before and after and finds them the same).

Checks first, red first: a test that reads each written workbook's XML
for the frozen pane, the print titles and the page setup; and, where
LibreOffice is on the machine, each workbook printed to PDF headless
with its page count before and after (the judge's: the estimate at 93
pages) and page 2 read for its headings.

Does not move: any cell; any checksum of a CSV or of the printed
estimate. A checksum held over a whole .xlsx file's bytes may move:
list each such check, and move it only after showing the cells are the
same.

May touch: `crates/sheets/src/`, `crates/world/src/export.rs` and the
other writers only to call the one place; the checks named.
