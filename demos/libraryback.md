# An assembly library brought in and brought back (contract 543R, call 543)

`demos/libraryback.sh`. Every name and figure is made up. Command line only; Python 3 with
openpyxl makes the workbooks.

**The wall.** 20 ft long, 9 ft high, one door 3 ft by 7 ft. Its face is 20 x 9 = 180 SF, net of
the door 180 - 21 = 159 SF.

**The assembly, "Shop wall".** Three lines.

| line | quantity | with its waste | unit cost | amount |
| Drywall | 159 SF | x 1.10 = 174.90 SF | $0.55/SF | $96.195, $96.20 |
| Studs | 20 / 1.333 = 15.0038 LF | x 1.05 = 15.7539 LF | $4.50/LF | $70.89 |
| Hang and tape | 20 LF | none | $12.00/LF | $240.00 |

96.20 + 70.89 + 240.00 = **$407.09**.

1. **Six columns.** A sheet with only Assembly, Goes on, Line, Cost type, Quantity and Unit cost,
   in another order. It has no waste column, so the waste is in the quantity
   (`net_area * 1.10`, `plan_length / 1.333 * 1.05`). $407.09, each price Assumed from the file; the
   columns it has not got are said once.
2. **A builder's own headings** (Assembly, Part, Quantity, Unit, Waste %, Unit Cost, Labor):
   refused for what it lacks, "Goes on", "Line" and "Cost type", and for nothing it has.
3. **A percentage three ways.** Waste typed `10%`; a workbook's 0.10 shown 10%; `10`. Each
   $407.09. A workbook's plain 0.10 is a tenth of one percent, and is said:
   159 x 1.001 = 159.159 SF x $0.55 = $87.54; 87.54 + 70.89 + 240.00 = $398.43.
4. **No cost code, and nothing said of how sure:** taken.
5. **A money cell.** A workbook's 0.55 shown "$0.55": the line is in SF, so $0.55/SF, and said;
   $407.09. Shown "$0.55/EA": it is $0.55/EA, which the line is not, and its row is refused.
   Where the quantity gives no unit the refusal says to write it "$0.55/SF".
6. **A fault on its own row.** Hang and tape as Labor at $12.00/LF: row 4 has the fault, rows 2
   and 3 have not. Studs at $4.50/EA: row 3 has it. No command in either.
7. **The waste raised, 10 to 20, and brought back.** Without `--change`: the row says Waste % 10
   and 20, the assembly is left and the job stays $407.09. With it: 159 x 1.20 = 190.80 SF x
   $0.55 = $104.94; 104.94 + 70.89 + 240.00 = **$415.83**, said beside the $407.09 it was. The
   same file again changes nothing.
8. **The program's own library, its columns shuffled.** The assembled sample's 298 rows out, the
   columns turned about, into an empty job, and out again: the same file, byte for byte. With
   Code title, Waste: where from and Unit cost: how sure taken out: every assembly comes in, the
   three are named, and each price is Assumed where it has a figure. In their own order the 298
   rows still come back row for row.
9. **A column the program has no place for** ("Notes") is said as not read, by name.
