# demos/partiestrue.sh: what each party is sent is true, and is theirs (contract 533E)

Everything is made up. The program is driven at the command line from its two sample houses: H (`buildos sixteen`) and
A (`buildos sixteen --assembled`, priced from the starter's assemblies). Overhead is 10 % and profit 8 % on both.

## 1. One price

A's price is **$422,152.46**, from Example Homes. Sent `--with price`, 20 of its costs are another yard's price and are never sent, and a
copy that added up what was left said $389,334.51.

| | the copy says |
|---|---|
| proposal, owner's page, estimate, workbook | $422,152.46, as sent by Example Homes, and the day |
| each part of the work | as the builder's own page has it |
| a unit cost, a labor rate, an overhead, a profit | none, with `--with price` |
| `--with costs` | those too, and the same $422,152.46 |

H's price is $468,909.98. The owner makes one window 5 ft × 5 ft in the copy: the price is still $468,909.98, and the page says
"1 thing changed since: not in this price". The builder's `compare` prices it: $468,757.09 with it taken.

## 2. The builder's hours

A sub's copy of A: every line in hours has no rate and no hours, and the superintendent's 60 days are not in it. `--with hours` sends
40 SF/hr and 480 hr, and no cost.

## 3. What it is made of now

A's living room floor is made of Tile flooring: the page has the room, 615 SF, under Tile flooring. The price: $421,078.94.

## 4. Over an allowance

H's living room at an allowance of $8.00/SF on 614.72 SF: 614.72 × 8 = **$4,917.75**. Its lines, with the hardwood at $20.00/SF:

| | |
|---|---|
| Hardwood flooring, 614.72 × 20 | $12,294.40 |
| Base and trim, 99.33 LF × 7.50 | $744.66 |
| Ceiling, 614.72 × 3.40 | $2,090.05 |
| together | $15,129.11 |
| over the allowance: 15,129.11 − 4,917.75 | $10,211.36 |
| overhead, 10 % of that | $1,021.14 |
| profit, 8 % of 11,232.50 | $898.60 |
| **as it reaches the price** | **$12,131.10** |

The page says the three in cost and then the last (contract 542H): "Allowance $4,917.75; chosen $15,129.11; $10,211.36 over", "With
overhead and profit, $12,131.10 more than the price". At the allowance the price is $462,621.18; with the lines carrying it,
$474,752.26. The two are 12,131.08 apart: each price is rounded to the cent by itself, at the overhead and at the profit. Taken off for
the lines, the allowance is still said, with what took its place.

## 5. What the price leaves out

A door put in wall-0012 of H, not priced: "Leaves out: 1 door, not priced" stands with the price, $468,249.45, and nothing is under
"Yours to decide".

## 6. What you are buying

H has 1 exterior door and 8 interior doors, and by name the elevator, the sauna, the appliances, the shelving and the fixtures: two water
closets are "water closet (2)". A cottage with one outside door and two inside has three doors on its page.

## 7. What is drawn and not priced

6 LF of 3/4 in pipe is drawn on H's cold water. The bid request for Division 15 has a row for it: 6 LF, "no price of ours". The 3/4 in
pipe is 67.12 LF before and 67.12 + 6 = **73.12 LF** after. The plumber writes $30.00/LF on it: 6 × 30 = $180.00 comes back. Drawn in
his copy instead, `compare` and `take` say the job cost is as it was, $394,705.37, and that 1 thing has no price.

## 8. The trade's own word

`--system Plumbing`: 96 rows, as the page counts them; each Ref once; no ducts. Division 15 has 147 lines, so 147 − 96 = **51** are said
as not in the list. A Total of $14,500.00 comes back against those 96 lines.
