# printing: every workbook written out prints (call 461 point 6, contract 461W)

Written before it is built. A command-line demonstration (`demos/printing.sh`): it
drives `buildos` on two made-up sample houses, one priced as a job is (`sixteen
--assembled`) and one with the starter's items and connections in it (`sixteen`, then
`import items` and `import connections`), and writes the thirteen workbooks the
program has. `tools/prints.py` reads them and knows nothing of the program.

The finding (`record/research/judgment-files-1225.md` B7): no heading was frozen or
repeated, the estimate printed to 93 pages, and page 2 had no headings.

## What each sheet has

- Its rows down to its headings stay in sight and are at the top of every page.
- It is one page wide, on letter, 1/2 in margins (3/4 in at the foot), and as many
  pages long as it takes.
- It lies on its side where its columns are wider than an upright page between its
  margins (8 1/2 less 1/2 and 1/2 is 7 1/2 in), and stands where they are not.
- At the foot of every page: the job's name on the left, "page N of M" on the right.

The heading rows, as a workbook counts rows:

| workbook | sheets and the row their headings are on |
| the estimate | Estimate 4; Recap 3; Divisions 3; Suppliers 3 |
| the yard's sheet | To quote 4 |
| the bid request | Scope 4 |
| the project manager's | Lines 4; Budget 3; Verify in field 3 |
| the verify list | Field list 1 |
| the field's sheet | Field sheet 1 |
| my database | seven tabs, 1 each |
| items, prices, assemblies, shapes, connections, cabinet codes | 1 each |

4 + 1 + 1 + 3 + 1 + 1 + 6 + 6 = 23 sheets.

The Budget's columns are 26 + 14 + 10 + 8 + 10 = 68 characters of 7 pixels and 5
pixels a column: 501, under the 720 pixels of 7 1/2 in, so it stands. The field
list's are 6 + 14 + 24 + 44 + 52 + 30 = 170, 1,220 pixels: on its side.

## Widths

A column is as wide as its writer has it, and wider where its heading or a figure in
it would be cut. A digit is 7 pixels, a comma or a point 4, a space 3, and a cell has
7 of margin; a heading is in bold, a tenth more.

- Recap, "Lines with no price": L 6, i 4, n 8, e 8, s 6, space 3, w 11, i 4, t 5, h 8,
  space 3, n 8, o 8, space 3, p 8, r 5, i 4, c 6, e 8 = 116; and 7 is 123; a tenth more
  and 1 is 136 pixels, (136 - 5) / 7 = 18.7 characters. Its writer has it 10. (It was
  "Hours, as written", 17 characters, until call 543 made the hours a formula and the
  heading "Hours".)
- Field sheet, "Cost impact": 11 letters, and nothing under it longer than 14 ("not worked
  out"); its writer has it 14, which holds. (It was "Riding on its question", 22 letters,
  at least 18 characters, until call 561.)
- Cabinet codes, "12, 15, 18, 21, 24, 27, 30, 33, 36 in": 18 digits 126, eight
  commas 32, nine spaces 27, "in" 12 = 197; and 7 is 204 pixels, 28.4 characters.
  It was 20.
- An amount has room for one digit more than it has, for when a price is typed.

Other words are shown as wide as their writer has them.

## No cell changes

With `BUILDOS_BEFORE=<an earlier buildos>` each workbook is written with both programs
from the same job, and every cell's formula, value and format is the same in the two.
A test in `crates/sheets` holds the same byte for byte: a workbook's cells, words and
formats with the page set up and without.

## Printed

Where LibreOffice is on the machine each workbook is printed to PDF and every page is
read: it has all the headings of one of its sheets, the job's name, and its number of
the number there are. Without LibreOffice that part is said to be left out.
