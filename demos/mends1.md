# mends1: four small faults the whole-set trial found (calls 357 M1, 361)

Written before the mends. Every job here is made up. Each line was seen wrong on the
program as it stood (the fault is said under "today"); the script proves each red on
that program before the mend and green after.

    demos/mends1.sh

## n1. A saved database comes into a new job in one step

Job A: `new`, `import database A starter`, `import assemblies A starter`, then
`set A "Range, 30 in" priced_as "Electrical equipment"`, then
`export database A db.xlsx` (tabs: Shapes 100, Items 57, Cabinet codes 8,
Connections 5, Assemblies 202, Prices 0).

Job B: `new`, then `import database B db.xlsx`.

- **today:** refused whole, exit 1: "1 place in it cannot be used ... tab Items, row 2:
  Range, 30 in: priced as: no assembly "Electrical equipment" in this job". The item is
  read before the assembly it is priced as, and both are in the same workbook.
- **wanted:** exit 0, "brought in whole". `export database B` to a folder and
  `export database A` to a folder give the same seven tables (six, and since call 493 Mounting heights), byte for byte.
  `show B "Range, 30 in"` says it is priced as "Electrical equipment".
- **stays refused:** the same workbook with the row of the assembly "Electrical
  equipment" taken out of its Assemblies tab, into a new job: refused whole, the row and
  the assembly named, "the job is as it was", and the job file is byte for byte what
  it was.
- **wherever the tabs lie:** the workbook's tabs put in the reverse order come in the
  same (this holds today and is kept).

The rule: a tab is taken after every tab it names things from. An item names a shape
and may name an assembly; a connection names an item; a price names a material or an
item. No table of the seven names things round a ring, so one order serves.

## n2. The project manager's list does not say "no price" over dollars

`sixteen h.json`, then `export pm h.json pm.csv` (and `pm.xlsx`).

- **today:** the list's second line ends "No overhead, no profit and no price are in
  this list." and the command says "with no overhead, profit or price"; the column
  Amount under it holds dollars on every priced line. "Price" was meant as the price
  to the owner; a reader takes it as any dollar figure.
- **wanted:** the second line ends "Cost only: no overhead, no profit." The command
  says "at cost, with no overhead or profit". Neither holds "no price" or "or price".
  Unchanged: every row and every figure. The Amount column of the lines adds to the
  job cost that `estimate h.json` prints (the script adds the column and compares to
  the cent).

## n3. `find-walls` says when its box lies off the sheet

The made-up sheet of `demos/bandwalls.py`: 1224 x 792 pt at 18 pt to the foot, so the
sheet is 68 ft by 44 ft in plan feet.

- `find-walls job sheet.pdf --within "700,300" "1100,700"` (a box typed in the sheet's
  points where plan feet are wanted; it lies wholly off the sheet).
  **today:** exit 0 and "0 straight lines", as if the sheet were empty there.
  **wanted:** refused, exit 1, one line: the box lies off the sheet, and the sheet is
  68 ft by 44 ft. Nothing is found and nothing laid.
- `--within "2,2" "66,42"` (on the sheet): as today, the ten walls of `bandwalls`.
- `--within "40,20" "100,60"` (half on, half off): found within the part on the sheet,
  as today, and one line says the box runs off the sheet.

## n4. A unit is taken whatever its letters' case

A price typed with its unit is refused when the unit is another unit, and taken when it
is the same unit in other letters.

- `parse_price("$1.10/lb", "$/LB")` and `("$1.10/LB", "$/lb")`: 1.10 (today: refused,
  "a price does not carry from one unit to another").
- `parse_price("$4.25/lf", "$/LF")`, `("$2/sf", "$/SF")`, `("$30/Ea", "$/EA")`: taken.
- `parse_price("$4.25/LF", "$/SF")`: still refused, in the same words.
- At the command line, on a job with a strip footing whose bars are a line by the
  pound: the bars' price typed as `$1.10/LB` and as `$1.10/lb` is taken both ways, and
  the estimate carries bars at weight x 1.10 (the script reads the weight from the
  line and multiplies).
- A price list brought in with the unit column in other letters (`lb` where the
  material is bought by the `LB`) sets its material's price, and a row per `LF` for
  the same material is said not to be used ("priced by the LF; the job buys ... by the
  LB"). This holds today and is kept.

How a unit is written on screen is not changed by this line.
