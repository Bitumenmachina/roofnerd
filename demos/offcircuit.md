# demos/offcircuit.sh: a device moved off its circuit says so; what has no price is counted (contract 542F)

Everything is made up. The program is driven at the command line on its sample house (`buildos sixteen`), in copies made for an
electrician and a plumber. The figures are worked by hand from the sample's own plan (`crates/world/src/sample.rs`).

## 1. A receptacle raised off its cable

The living room's receptacle is on the end of its circuit: the cable comes down the wall to **1.4 ft**, where the box's connection is.
The box is measured at 18 in where it was 1.2 ft (14.4 in): it goes up 3.6 in = 0.3 ft, and its connection with it, to **1.7 ft**. The
cable did not move. Its end at 1.4 ft is open, and it now runs past the connection with no end there.

| who says it | what |
|---|---|
| `measure`, the field's sheet, `move`, `compare`, `take` | its power connection stayed behind: **1 open end** |
| `takeoff`, Power, before | 1 open end: the service entrance's, at the street |
| `takeoff`, Power, after | **2**: that one and the cable's second end; the cable passes the box, "no end of it is there" |

`set` does not take a height: how high a thing hangs is a measurement, and `set` says the `measure` to type, as it did.

Moved 1 ft east by `move`, the box meets nothing: the same words. `takeoff` has 3 open ends then, the cable's and the box's own beside
the service's.

## 2. The same words for every trade

The living room's west register moved 1 ft east leaves its branch: its supply connection, **1 open end**. Lavatory 1 raised from 2.3 ft
to 36 in leaves its cold, its hot and its waste: **3 open ends**. Lavatory 1 turned half round: its three, the same.

## 3. A run taken out

"cold to water closet 1" is one pipe from the cold main to the water closet. Taken out in the plumber's copy, the water closet's cold
connection is open: **1 open end**, said by `remove`, `compare` and `take`, as the bid request has it.

## 4. Drawn, and priced

The sample has 2 receptacles, each with its price, and its rooms count 25 on each of 2 floors, 50. The electrician's copy is sent with
no prices. A third receptacle copied in it comes back with a line and no price: **3 drawn, 2 priced**. The electrician's request has
its row, "no price of ours", and the other two rows are as they were. `compare` counts **1** thing with no price.

With a cable of 19 ft (from 2 to 21) and a switch as well: a run, a thing placed and a thing copied, **3**. On the request the three
are rows with no price of ours.

## 5. A system by the name of its kind

The takeoff heads the cold water "Cold water (Domestic Cold Water; ...)". `--system "Domestic Cold Water"` is that system, and the reply
says "in Cold water": its 22 pieces and 69.62 LF are **23 and 75.62** with one of 6 ft. With a second system of that kind in the job, "Cold, upstairs", it is refused with the job's systems by name: 9
in the sample, and the one made, 10. A kind the job has none of (Exhaust Air) is refused the same way.

## The samples

`sixteen` and its printed estimate do not move: `demos/samplejob.sh` and `demos/trim.sh` hold their checksums.
