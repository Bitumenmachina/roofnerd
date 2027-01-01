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
items, $29,586.20 - $342.00 = **$29,244.20 on 107 lines** (from the
list as call 564 left it, below). The price does not move: no figure
rested on the size.

## One mark for a line's money (call 553)

`show duct-0102` read "extension: Ductwork, installed 306 $" with no
mark; `estimate` has the same 17 LF at $18.00/LF as `~$306.00`,
because the duct's type is Assumed. `show` now gives the extension,
and what the duct's lines come to, the same `~`. Its true length,
17 LF, is Known and keeps no mark. The whole job's page has 23
ductwork extensions, each marked.

## A door's hand (call 564)

A door's hand in doubt carried every line on the door and every line
worked from it. What a wrong hand costs is what was ordered by it:
the unit at the yard and its hardware
(`record/research/survey-door-hand-1225.md`). The row carries the
door's own lines in Doors and Windows that are not labor.

The made-up whole house has nine doors, no hand said:

| Door | Unit | Hardware | Row | Was |
|---|---|---|---|---|
| front door | $2,400.00 | $185.00 | $2,585.00, 2 lines | $2,705.00, 3 |
| eight inside doors, each | $640.00 | $185.00 | $825.00, 2 lines | $945.00, 3 |

Nine lines of casing at $120.00 leave the hands' rows. One of them,
the door a water heater stands in front of, is still on that clash's
row. The other eight leave the list: $30,546.20 - 8 x $120.00 =
**$29,586.20 on 116 - 8 = 108 lines**, 90 items.

The house priced from assemblies, the same nine doors:

| What leaves the list | Lines | Sum |
|---|---|---|
| the front door's wall: studs $390.45, siding $1,088.59, corner boards $39.90, hanging the siding $409.50 | 4 | $1,928.44 |
| the front door: casing $88.00, exterior casing $39.20, hanging it $168.00 | 3 | $295.20 |
| seven inside doors: casing $88.00 and hanging $84.00 each | 14 | $1,204.00 |
| the partitions' studs: two at $178.45 (three doors each), two at $58.10 | 4 | $473.10 |
| | 25 | $3,900.74 |

The eighth inside door's casing and hanging stay: two clashes carry
them. $26,765.63 - $3,900.74 = **$22,864.89 on 102 - 25 = 77 lines**,
99 items. Its front door's row is $2,150.00 + $145.00 = $2,295.00 on
2 lines (it was $4,518.64 on 9); an inside door's, $310.00 + $145.00
= $455.00 on 2.

The front door's hand said (hinges left from outside, swings in),
its row leaves with its two lines: 98 items, $22,864.89 - $2,295.00 =
**$20,569.89 on 75 lines**. The wall's stud count is as unsure as it
was: it never rested on the hand.

A door with no line in Doors and Windows carries every line on it:
nothing is dropped for want of a division.

## Assumed and Unknown apart (call 565)

The made-up whole house has 190 subcontract lines, $142,907.22. In
`estimate`, 81 of them are marked `~` and 5 are marked `?`: piping
and fittings on pipes nobody has said the type of.

| Mark | Lines | Sum |
|---|---|---|
| `~` | 81 | $19,868.90 |
| `?` | 5 | $7.60 + $38.00 + $46.55 + $38.00 + $35.15 = $165.30 |
| | 86 | $20,034.20 |

The recap said "$20,034.20 of it Assumed". It says **$19,868.90 of
it Assumed** and **$165.30 of it Unknown**. The subcontracts' own
total keeps its `~`: a sum with a figure is Assumed at worst.

The foot of a written list says what its head says: "Rows share line
items: do not add them up. Each counted once, ~$29,586.20 cost impact
on 108 line items."

