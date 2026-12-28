# demos/copycarries.sh: what a copy carries (contract 499Y; contract 533E)

Everything is made up. The program is driven at the command line from an empty job.

## The job, and its price by hand

One wall, 10 ft by 8 ft: 80 SF. The builder's crew hangs board at 40 SF an hour.

| line | how much | the builder's price | comes to |
|---|---|---|---|
| Board, made of Board 1/2 in | 80 SF | $1.37 | $109.60 |
| Sheathing, made of OSB 7/16 in | 80 SF | $0.87 | $69.60 |
| Lap siding, 10 % waste | 88 SF | $4.17, on the line | $366.96 |
| Hang board | 80 / 40 = 2 hr | $61.50, the crew's | $123.00 |
| **job cost** | | | **$669.16** |

Overhead 11 %: $73.61, and with it $742.77; profit 13 % of that: $96.56. The price is **$839.33**.

Board 1/2 in is quoted by two yards: Ridgeback Supply $1.29, Cedar Yard $1.43. Bay Interiors bid $913.25 on Division 9.

## 1. The copy for Cedar Yard

`buildos copy job.json yard.json --for "Cedar Yard"` says what went and what did not. Searched as plain text, `yard.json` has:

| in it | not in it |
|---|---|
| 1.43, Cedar Yard's own price | Ridgeback, 1.29 |
| the four lines, their formulas, 10 % waste | Bay Interiors, 913.25 |
| | the crew's 40 SF/hr, and so its 2 hr |
| | 1.37, 0.87, 4.17, 61.5, and where they are from |
| | an overhead or a profit: both Unknown, kept by the builder |

The job's own file is as it was, to the byte. The copy reads as a takeoff: 80, 80 and 88 SF, no hours, no job cost and no price.

**Untouched and brought back:** 0 of everything, and after `take --all` the job's bytes are as they were.

## 2. Cedar Yard works on it

* the sheathing goes on both sides: `face_area * 2`, 160 SF;
* the board line is priced at $1.55, "our list". The line is made of Board 1/2 in, so it is that material's price.

`compare` lists those two and nothing else. `take --all`:

| | |
|---|---|
| Sheathing, 160 SF at the builder's $0.87 | $139.20, where it was $69.60 |
| Board, still at the builder's $1.37 | $109.60 |
| **job cost** | 669.16 + 69.60 = **$738.76** |
| Cedar Yard's quote on the list | $1.55, where it was $1.43 |
| Ridgeback's quote, the bid, the overhead and the profit | as they were |

The price: overhead $81.26, and with it $820.02; profit $106.60: $926.62.

**A price on a line that has the builder's own** (the siding at $3.95) is listed as Cedar Yard's and is left: the job's own price
stands until `--use-copy` says otherwise. Then 88 × 3.95 = $347.60, and the job cost is 738.76 − 366.96 + 347.60 = $719.40.

## 3. When the builder sends more

| | in it | not in it |
|---|---|---|
| `--with costs` | 1.37, 0.87, 4.17, 61.5, 11 %, 13 %; job cost $669.16; the price $839.33 | Ridgeback, 1.29, Bay Interiors, 913.25 |
| `--with price` | the price $839.33 and each part's, as sent | 1.37, 0.87, 4.17, 61.5, overhead, profit, hours; Ridgeback, 1.29, Bay Interiors, 913.25 |

`--with quotes` is refused: no word sends another party's prices.
