# five: one job file, five parties (call 547)

The finish line of call 547. One made-up whole house (`buildos sixteen`)
goes from the builder to the architect, into the field, to a yard, to a
plumber and an electrician, and to the homeowner, at the command line. It is
one file the whole way: each party's work lands in the same job and the price
the homeowner reads at the end is the sum of what each of them did. Every
name and price is made up. `demos/five.sh` makes every check below and
counts the ones that failed.

## The figures, by hand

The house as it starts: job cost $394,705.37 on 432 lines. Overhead is 10 %
of cost and profit is 8 % of cost and overhead, each rounded to the cent as
it stands on the sheet, and the price is the three added.

| step | what moves | job cost | overhead | profit | price |
|---|---|---|---|---|---|
| start | | $394,705.37 | $39,470.54 | $34,734.07 | $468,909.98 |
| the builder takes the yard's corner boards on the south wall | 14 LF x ($7.25 - $6.25) = +$14.00 | $394,719.37 | $39,471.94 | $34,735.30 | $468,926.61 |
| the plumber's price for the soil stack is taken | 13.1 LF x ($11.00 - $9.50) = +$19.65 | $394,739.02 | $39,473.90 | $34,737.03 | $468,949.95 |
| the electrician's bid is awarded | $5,150.00 in place of $4,707.09 = +$442.91 | $395,181.93 | $39,518.19 | $34,776.01 | $469,476.13 |

The third row in full: overhead 394,739.02 x 0.10 = 39,473.902, $39,473.90;
profit (394,739.02 + 39,473.90) x 0.08 = 34,737.0336, $34,737.03; price
394,739.02 + 39,473.90 + 34,737.03 = $468,949.95. (Cost x 1.188 in one go
is $468,949.96, a cent over: the sheet's figures would not add up to it.)

The homeowner's page never shows cost, overhead or profit. Its part
"Electrical" is the awarded bid with both folded in: 5,150.00 x 1.188 =
$6,118.20. Its parts add up to its Price to the cent.

## 1. The architect

- `export ifc`: an IFC4 model with 3 levels, 20 walls, 9 doors, 17 windows,
  2 floors, 10 rooms, 1 roof. Where IfcOpenShell is on the machine it finds
  no fault against the schema and counts the same.
- `import ifc` of that file into an empty job: the same 20 walls, 9 doors,
  17 windows, 10 rooms; every value arrives Assumed, sourced to "the
  architect's model". Nothing arrives Known on a file's say-so.
- `plan-set` writes a PDF of the first floor at 1/4" = 1'-0".
- `clashes`: 5 hard clashes, 2 Known and 3 to verify.
- `export page --for architect`: one page that opens in a browser, with no
  cost and no price on it.

## 2. The builder, in the field

The list to verify starts at 90 items, $29,586.20 (call 550: every line the
estimate marks in doubt by its thing is on a row; call 564: a door's hand
carries its unit and hardware; `demos/listwhole.md`).

- The heat pump is found as drawn (what it is, its size): it leaves the
  list with its $7,800.00. 89 items, $29,586.20 - $7,800.00 = $21,786.20. The price does not move.
- The west trunk duct and the soil stack that cross it are found as drawn
  (where each lies, what each is, the duct's 16 in and 8 in). The clash was
  a question and is now a finding: 3 Known, 2 to verify. Its two lines,
  $144.00 + $124.45 = $268.45, leave the list; so do the other two lines on
  ducts of that type, $511.20 - $144.00 = $367.20, now that its size is
  Known: 85 items, $21,786.20 - $268.45 - $367.20 = $21,150.55.
- `export estimate` writes a workbook whose formulas work out to the figures
  written beside them; its sixteen divisions come to the job cost.
- `export database`, then `import database` of that same workbook: the job
  file is byte for byte what it was.

## 3. The supplier

- `export supplier`: 42 rows to quote, and not one of our prices: no "$" in
  the file.
- Hollis Yard types two prices, cedar lap siding $9.10/SF and corner boards
  $7.25/LF, and leaves 40 rows empty. `import prices --supplier "Hollis
  Yard"`: 2 set, each beside ours ("ours stays"), 40 named as not quoted; the
  job cost is as it was.
- `price list` sets the yard beside the estimator: corner boards, 128 LF x
  $7.25 = $928.00.
- The builder takes the yard's corner boards on the south wall: the first
  row of the table above.

## 4. The subcontractors

- `copy --for "Reyes Plumbing"`: 247 things and 432 lines, and no hours, no
  costs, no markup: neither the job cost nor the price is anywhere in the
  file.
- The plumber, Lena Reyes, prices the soil stack at $11.00/LF in her copy.
  `compare` names the one line, both prices, who and when, and what the job
  cost would be with it taken. `take --all` takes nothing: a price of ours
  is left for the builder. `take --use-copy` takes it: the second row of the
  table. `taken` says whose price it is and what it was.
- `export subcontractor --division 16`: the bid request, with none of our
  prices. Volt Electric writes one Total, $5,150.00. `import bid`: $442.91
  over our $4,707.09. `award`: the third row of the table.

## 5. The homeowner

- `proposal`: Price $469,476.13; "Electrical" $6,118.20; the sixteen parts
  add up to the Price; "Price good until January 31, 2027".
- `export page --for owner` and `export owner` (a PDF): the same Price; no
  job cost, no overhead, no profit, and none of the three cost figures of
  the table.

## One file

The job that started as the builder's opens at the end with every party's
work in it: `taken` names the plumber, `bids` the electrician, `price list`
the yard, and the measurements name who found them.
