# demos/copyback.sh: a copy of the job comes back (contract 379C)

Everything is made up. The program is driven at the command line from an empty job.

## The house, and its price by hand

One level, 8 ft. Four outside walls, 20 ft by 10 ft, with nothing priced on them. A partition 8 ft long
("wall 5"). A water heater from the starter items (22 in wide, Assumed). A pipe run of 10 ft, (2, 2) to (12, 2).

| line | how much | at | comes to |
|---|---|---|---|
| Partition framing, on wall 5 | 8 ft × 8 ft = 64 SF | $4.00 | $256.00 |
| Water heater, set | 1 | $1,450.00 | $1,450.00 |
| Copper pipe, installed | 10 LF | $9.50 | $95.00 |
| **job cost** | | | **$1,801.00** |

Every job cost `estimate` prints here carries ~ since contract 482E: the water heater is an item whose sizes are the
starter's, Assumed, and a line is no surer than the thing it is on. The dollars are the same.

Overhead 10 %, and profit 10 % on cost and overhead: the price is 1.21 times the job cost, **$2,179.21**.

## Part 1: the plumber's copy

`buildos copy house.json plumber.json --for "Reyes Plumbing"`. The house's own file does not change by a byte.

In the copy, by Ana Ruiz, plumbing (`buildos me`):

* a lavatory is set down at (3, 8), with a line of $620.00;
* the pipe run is moved 1 ft north, to (2, 3) to (12, 3): as long as it was, so its $95.00 stands;
* the water heater is measured: 20 in wide.

In the job meanwhile: wall 5 is moved 1 ft north, and the same water heater is measured at 24 in.

| | in four words | job cost with it taken | without |
|---|---|---|---|
| Lavatory | added | 1,801 + 620 = $2,421.00 | $1,801.00 |
| the pipe run | changed | $1,801.00 | $1,801.00 |
| the water heater's width | both changed: 24 in and 20 in | not taken | |
| wall 5 | the job's own: not listed | | |

1 added, 0 removed, 1 changed, 1 both changed. With all taken: job cost $2,421.00, price
2,421 × 1.21 = **$2,929.41**. The heater set down follows its item and is not listed a second time. `compare` changes neither file.

`take --but "Water heater, 50 gal"`: the lavatory and the run are in the job, each source says it was taken from
the copy and by whom it was drawn; the heater is 24 in as the job has it; wall 5 is where the job moved it (0, 7);
the job cost is $2,421.00 by `estimate`; `check` passes. Taken a second time, nothing is left but the heater.

## Part 2: one name on two things, one removed, one gone

A second copy, of the house as it was. In the copy: a lavatory at (3, 8), $620.00; the pipe run removed. In the job: another
lavatory at (15, 3), $700.00.

* job cost now: 1,801 + 700 = $2,501.00
* the copy's lavatory is another thing, and comes in as **Lavatory 2**: $2,501 + 620 = $3,121.00
* the run removed: 2,501 − 95 = $2,406.00
* both: 2,501 + 620 − 95 = **$3,026.00**

`--only "Lavatory"` takes the one and says the run is left: $3,121.00. Then `--all`: $3,026.00, and no third lavatory.

A thing the copy changed and the job has since removed is **both changed** and is left.

## Part 3: what is not a copy of this job

* a job saved without `copy` is compared by name and kind, and says so; what it lacks is taken only when it is named;
* another job is refused in one line, by `compare` and by `take`, and the job is not changed;
* a name that is nothing in the list is refused, and nothing is taken.

## Part 4: who is working

With no name kept, a source is what was typed. With one kept, `laser` becomes `laser, Ana Ruiz, plumbing, <the day>`.
The name is in neither file's heading, only on what was changed.
