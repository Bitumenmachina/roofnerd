# countsure: a count says how sure it is (call 542, contract 542D)

Written before it was built. The jobs, the names and the prices are made up.

    demos/countsure.sh

## By hand

**A count typed on a line.** 4 survey stakes at $100.00 are $400.00. The 4 is a guess, so the line is
Assumed and its $400.00 is on the list to verify.

**A formula.** A wall 20 ft long and 9 ft high is 180 SF. `face_area*1.1` is 180 x 1.1 = 198 SF, as sure
as the wall is: Known here.

**A count of things** is as sure as the least sure of them. The sample house, from its saved values:

| level | what | how sure | the count |
|---|---|---|---|
| first floor | 5 doors, 8 windows | each Known | `doors 5, windows 8` |
| first floor | 5 pieces of equipment | the air handler's, heat pump's and water heater's sizes Assumed; the meter and the panel Known | `~5` |
| first floor | 13 fixtures | each Known | `13` |
| second floor | 4 doors, 9 windows, 9 fixtures | each Known | `doors 4, windows 9` and `9` |
| foundation | 0 doors, 0 windows | nothing counted, nothing to doubt | `doors 0, windows 0` |

One line of the sample's takeoff takes a mark, and no other line moves. The same house written out as a
BIM file and read into an empty job as Assumed has every thing in it Assumed: `~5`, `~8`, `~4`, `~9`,
`~5` pieces of equipment, `~13` and `~9` fixtures.

The architect's page says the same in its words, beside each count: "Doors 5 Assumed 5" there, "Doors 5"
and "Pieces of equipment 3 Assumed 5" for the sample as drawn. It said so before this contract; the
check holds it there.

## The points

- **c1** `4` with no `--status` is refused in the words `4 EA` gets, one line, and the job is as it was.
- **c2** `4` with `--status Assumed --source "a guess"` is taken. `export estimate` reads 4 EA, $400.00,
  Assumed (it has no column for a quantity's source, of "60 SF" neither); `show` says the source; `vif` lists it with its $400.00.
- **c3** `face_area*1.1` with `--status` is refused; without it, it is 198 SF.
- **c4** The sample from its BIM file, as Assumed: every count of its takeoff marked `~`, and its page
  says so beside each count.
- **c5** The sample as drawn: the counts of the table above.
- **c6** The two samples' job files are byte for byte what they were.
