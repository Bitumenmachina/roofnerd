# priorkept: a prior estimate as an estimator keeps it (call 543 point 9; contract 543Q)

Written before it was built. Every job, name and price is made up. A prior estimate is set against the job and is no part of its
price: nothing here moves a job cost.

    demos/priorkept.sh

## q1. The sheet an estimator keeps

A title, a date, a blank row, the headings `Item, Description, Qty, Unit Cost, Total, Notes`, and then:

| Row | Line | Qty | Unit cost | Total | By hand |
|---|---|---|---|---|---|
| 5 | DIVISION 03 - CONCRETE (in the Item column) | | | | a heading |
| 6 | Footing concrete | 12 CY | $185.00 | $2,220.00 | 12 x 185 = 2,220.00 |
| 7 | Slab on grade | 1,450 SF | $6.25 | $9,062.50 | 1,450 x 6.25 = 9,062.50 |
| 8 | Concrete Total | | | $11,282.50 | 2,220.00 + 9,062.50 |
| 9 | DIVISION 06 - WOOD AND PLASTICS | | | | a heading |
| 10 | Wall framing | 320 LF | $28.50 | $9,120.00 | 320 x 28.50 |
| 11 | Blocking | | | $450.00 | no quantity |
| 12 | Subtotal | | | $9,570.00 | 9,120.00 + 450.00 |
| 13 | DIVISION 07 - THERMAL AND MOISTURE PROTECTION | | | | a heading |
| 14 | Shingles | 28 SQ | $325.00 | $9,100.00 | 28 x 325 |
| 15 | DIVISION 08 - DOORS AND WINDOWS | | | | a heading |
| 16 | Front door | 1 EA | $1,240.00 | $1,240.00 | |
| 17 | Window package | 1 LS | TBD | TBD | no figure yet |
| 18 | DIVISION 01 - GENERAL REQUIREMENTS | | | | a heading |
| 19 | Dumpsters | 1 LS | $1,500.00 | $1,500.00 | |
| 20 | Portable toilet | 1 LS | $500.00 | $500.00 | |
| 21 | Subtotal | | | $33,192.50 | the eight figures |
| 22 | Overhead 10% | | | $3,319.25 | 10 % of 33,192.50 |
| 23 | Profit 8% | | | $2,920.94 | 8 % of 36,511.75 = 2,920.94 |
| 24 | TOTAL | | | $39,432.69 | 33,192.50 + 3,319.25 + 2,920.94 |

Nine lines come in. 2,220.00 + 9,062.50 + 9,120.00 + 450.00 + 9,100.00 + 1,240.00 + 1,500.00 + 500.00 = **$33,192.50**, the
window package in it for nothing and said. Twenty rows under the headings: nine lines, five headings, four totals, two markups. The two
markups come to 3,319.25 + 2,920.94 = **$6,240.19** and are in no sum of lines; 33,192.50 + 6,240.19 = 39,432.69, the sheet's own total.
`compare` gives the footing `12.00 CY` and Division 3, and lists neither Overhead nor Profit as a line the job has not. The same sheet
as a workbook, its money as numbers with a currency format, says the same.

## q2. Overhead and profit on a sheet of five rows

Framing 1,000; Subtotal 1,000; Overhead 100; Profit 80; Grand Total 1,180. One line, $1,000.00; two markups, $180.00. With the grand
total written 1,190: ten dollars apart, said.

"Overhead garage door", "Permit fee", "Bond beam" and "Property tax search" are work or cost, not markups on the sheet: lines.

## q3. A total is told by its sum

Demolition by hand 1,200; Total demolition 5,000; Total station rental 300; Concrete (a heading); Footings 2,000; Slab 3,000; Concrete
Total 5,000. The two "Total" rows are no sum of what is above them (1,200; and 1,200 + 5,000 = 6,200): kept and said. Concrete Total is
2,000 + 3,000. Lines: 1,200 + 5,000 + 300 + 2,000 + 3,000 = **$11,500.00**.

Footings 2,000; Slab 3,000; Concrete 5,000: the third is worded as a line and is the sum of the two above it. Two lines, **$5,000.00**,
and it is said. With a quantity and a unit cost of its own (100 at 50.00) it is a line, and that is said too: $10,000.00.

A TOTAL that is no such sum (Footings 2,000; TOTAL 9,000) names no work, so it is no line: it is said to be $7,000.00 apart, as before.

## q4. A credit

Framing 1,000.00; Credit, windows by owner ($500.00); Credit, stock lumber -$500: 1,000 - 500 - 500 = **$0.00**, three lines. A lone
credit "$ (250.00)" beside 1,000.00: **$750.00**.

## q5 and q6. Nothing read, and what is wrong with a cell

Rows whose only money is `3,20`, `1,450 SF`, `12k` and `about 9`: refused, the first three named by row, each with its own cell:
"3,20" has a comma that parts no thousands (3.20 with a point); "1,450 SF" has "SF" after its figure; "12k" has "k" after it. No
figure that is not in the file ("9.05") is said.

## q7. Divisions

The headings of q1 put two lines in Division 3, two in 6, one in 7, two in 8 and two in 1. A Division column written `03`, `3`, `Wood
and Plastics`, `15 Mechanical` and `09 29 00` is Divisions 3, 3, 6, 15 and 9; `26 05 00` and `Misc` are none of the sixteen, kept as
written and said by row. A heading "3. Framing" is an estimator's own number and gives no division; "DIVISION 26 - POWER" is said to be
none of the sixteen, and the lines under it have none.

## q8. A workbook with a cover

"Cover" first, "Takeoff" second: Takeoff is read and named, and `kind` says so. "Cover" and "Notes" alone: refused, both named. "Base
bid" and "Options", both estimates: refused, both named, with `--sheet`; `--sheet "Base bid"` reads it.
