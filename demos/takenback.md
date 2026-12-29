# demos/takenback.sh: many copies out at once, each taken back (contract 544T)

Everything is made up. The program is driven at the command line from an empty job.

## The house, and its price by hand

One level, 8 ft. Four outside walls 6 in thick, 24 ft by 12 ft on their center lines. A partition ("wall 5") across it at 13 ft,
and a wet wall ("wall 6") from the partition at (13, 6) to the outside wall at (24, 6). Three ducts, 6 in round. The kitchen is
the room west of the partition: 12.5 ft by 11.5 ft inside its walls, 143.75 SF.

| what | how much | at | comes to |
|---|---|---|---|
| Partition framing, wall 5 | 12 ft x 8 ft = 96 SF | $4.37 | $419.52 |
| duct 1, (2, 2) to (13, 2) | 11 LF | $18.00 | $198.00 |
| duct 2, (2, 4) to (12, 4) | 10 LF | $18.00 | $180.00 |
| duct 3, (2, 9) to (10, 9) | 8 LF | $18.00 | $144.00 |
| kitchen, an allowance | 143.75 SF | $9.25 | $1,329.69 |
| **job cost** | | | **$2,271.21** |

Overhead 13.7 %: $311.16. Profit 9.3 % on $2,582.37: $240.16. Price **$2,822.53**.

Three copies: the HVAC contractor's and the architect's with no price, the owner's `--with price`.

## 1. The job goes first

`take hvac.json house.json --all` would write the job, its $4.37 and its markup into the HVAC contractor's file. Refused in one line
that says whose copy the first is and the order to type; the file is the same to the byte. The architect's copy into the HVAC
contractor's is refused as well.

## 8. The owner's allowance is in the owner's copy

`show`, `estimate`, `proposal` and the owner's page say one figure: $9.25/SF, $1,329.69, "sent by the builder". The rest of the
builder's costs are not in the file, and neither is where the allowance came from.

## What each does

| who | in which file | what |
|---|---|---|
| Sam Ortiz, HVAC | the HVAC copy | duct 1 moved 1 ft north; duct 2 to 8 in; duct 3 removed |
| Lee Marlow, architect | the architect's | wall 5 moved 1 ft east, to 14 ft, and wall 6's end with it |
| Jo Harlan, homeowner | the owner's | the kitchen's allowance to $12.00 |
| Dana Pruitt, Project manager | the job | duct 1 removed; duct 2 to 7 in; wall 5 moved 1 ft west, to 12 ft; the allowance to $10.00 |

The kitchen is now 11.5 ft by 11.5 ft, 132.25 SF at $10.00, $1,322.50. Job cost 419.52 + 180.00 + 144.00 + 1,322.50 = **$2,066.02**.

## What comes back

| point | typed | job cost by hand |
|---|---|---|
| 6 | `compare`: duct 3 removed by Sam Ortiz with the day; duct 1 removed in the job by Dana Pruitt with the day | |
| 7 | `compare`: both files number their new duct type alike; the 7 in one is said by its number, the 8 in one is "new in the copy" | |
| 5 | `take --all`: duct 3 goes. Duct 2 was sized by both and is left, so the 8 in type is not brought in | 2,066.02 - 144.00 = $1,922.02 |
| 2 | `--use-copy` duct 1: back with no price, the copy having none; it was $198.00. The number said is the one `show` finds | $1,922.02, one line left out |
| 3 | `--use-copy` wall 6: wall 5 comes with it, to 14 ft, and wall 6 ends on it. Kitchen 13.5 x 11.5 = 155.25 SF, $1,552.50 | 419.52 + 180.00 + 1,552.50 = $2,152.02 |
| 4 | the allowance, $10.00 here and $12.00 there, is both changed with who on each side; left, then taken: $1,863.00 | 419.52 + 180.00 + 1,863.00 = $2,462.52 |

From the duct put back on, the job cost carries ~: it leaves out one line with no price.

In another copy the architect moves wall 5 alone (`--alone`). Taken, wall 6 still starts at 13 ft: it runs 1 ft past wall 5, and the reply says so.

## 9. What was taken is kept

Four takes that took something are four entries: the owner's, the architect's, and two of the HVAC contractor's, the newest first,
each with who took it, whose copy, and each change with what it was before. A second take of all three takes nothing and changes
no byte of the job. A job that took nothing has no list and says "nothing yet"; the PM's page has the head only where there is a
list, and a copy sent on carries none.
