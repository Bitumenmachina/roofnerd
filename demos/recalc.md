# A workbook comes to what was written in it (call 462 part F; contract 462W)

The estimate is written out as a workbook, LibreOffice works it all again with no window, and
`tools/workbook.py` passes on what comes out. Every name and price is made up.

## The wall

A level, a 6 in wall type and one wall 20 ft long by 9 ft: 180 SF, 20 LF.

## r1: a yard that has quoted none of the lines listed

One line, Wallboard, made of Board by the SF. Board is $0.50, North Yard $0.55, East Yard $0.45.
West Yard has priced only Lath, which no line is made of.

| Column      | By hand             | Total    |
|-------------|---------------------|----------|
| Generic     | 180 x 0.50 = 90.00  | 90.00    |
| East Yard   | 180 x 0.45 = 81.00  | 81.00    |
| North Yard  | 180 x 0.55 = 99.00  | 99.00    |
| West Yard   | nothing quoted      | no quote |

Worked again, West Yard's total reads "no quote", never 0. A price typed into its cell in the
workbook ($70.00) is then its total: 70.00.

## r2: a yard that has quoted some of the lines

A second line, Trim, 40 LF, made of Casing by the LF: $2.00, West Yard $1.50, nothing from the
others. Totals: Generic 90.00 + 80.00 = 170.00; East 81.00; North 99.00; West 60.00.

## r3: no line has a generic price

Board has no price of its own (set unknown); North Yard quotes it at $0.55. The Generic total reads
"no figure", North Yard's 99.00.

## r4: a labor line switched off under an allowance

The wall carries an allowance of $24.00 a SF: 180 x 24 = 4,320.00. One labor line, Hang: 180 SF at 40 SF an hour
is 4.5 hr, at $60.00 is 270.00; then switched off. Worked again: the recap's Labor reads "none" (as written), never
"no figure"; Allowances 4,320.00; job cost 4,320.00.

## r5: the only labor line switched off, no allowance

The same without the allowance: Labor "none", job cost "none".
