# listwhole: every dollar the estimate marks in doubt is on a row of the list

Call 550 (contract 543V, ruling 1). `demos/listwhole.sh` checks it on
`buildos sixteen`, the made-up whole house.

## The fault

The estimate marks a line Assumed where the thing it is on is (call
482: a line is no surer than its quantity, its price and its thing).
A duct whose type's size is Assumed is such a thing: its line reads
`~$306.00`. The list asked for that size on the type's row and said
"no cost impact", because the length and the rate do not move with
it. So 36 lines the estimate marks Assumed, $3,779.31, were on no row.

## The rule

A priced line the estimate marks for its thing alone (its quantity
and its price Known, its thing not), that no answer on the list would
otherwise reach, rides on the row that asks for what makes its thing unsure: the
thing's own row where it has one with a value of its place or size
not Known, else its type's. A line at an Assumed price is not one: no
tape makes it Known (call 83). Nor does a line ride on its wall's
outside corners or a door's hand for this (538E). A type's row that takes one takes every line in doubt on
things of that type, so the row reads as one figure.

## By hand

The sample's ducts are priced at $18.00/LF and its cable at
$0.75/LF, all by Known lengths. Every one of their lines is marked
`~` in `estimate`; by type:

| Type | Lines | Sum |
|---|---|---|
| Duct 6 in round, assumed | 13 | $1,501.20 |
| Duct 12 in × 8 in, assumed | 3 | $1,043.10 |
| Duct 16 in × 8 in, assumed | 3 | $511.20 |
| Duct 20 in × 10 in, assumed | 3 | $399.55 |
| Cable 0.4 in round, assumed | 16 | $389.85 |
| Duct 14 in × 8 in, assumed | 1 | $342.00 |
| | 39 | $4,186.90 |

Three of the 39, $407.59, were on a row already (a clash's). The
other 36 are $4,186.90 - $407.59 = $3,779.31.

The list was 90 items, $26,766.89 on 80 lines. It is 90 items,
$26,766.89 + $3,779.31 = **$30,546.20 on 116 lines**, each counted
once. No type's row says "no cost impact".

The test `crates/world/tests/call550.rs` holds the rule on both
samples: every priced line marked for its thing alone is on a row.
The house priced from assemblies has the same ducts and cable at
Assumed prices: they ride on no measurement (call 83) and its list
is as it was, 99 items, $26,765.63 on 102 lines.

## A size measured

The 14 in × 8 in duct is one line, $342.00. Its type's width and
depth found as drawn, its row leaves the list with that line; so
does the duct's clash with a partition, which had no other dollars on
it and is a finding now that everything it rests on is Known: 88
items, $30,546.20 - $342.00 = **$30,204.20 on 115 lines**. The price
does not move: no figure rested on the size.

## One mark for a line's money (call 553)

`show duct-0102` read "extension: Ductwork, installed 306 $" with no
mark; `estimate` has the same 17 LF at $18.00/LF as `~$306.00`,
because the duct's type is Assumed. `show` now gives the extension,
and what the duct's lines come to, the same `~`. Its true length,
17 LF, is Known and keeps no mark. The whole job's page has 23
ductwork extensions, each marked.
