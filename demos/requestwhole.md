# demos/requestwhole.sh: the bid request asks for all of the work, and says what it does not carry (contract 538F)

Everything is made up. The program is driven at the command line on its sample house (`buildos sixteen`). The figures are worked by
hand from the plan the sample is drawn from (`crates/world/src/sample.rs`, the plumbing and the electrical).

## 1. Drawn with no price of ours

Five things are added with no line item: a hose bibb and 5 LF and 12 LF of 3/4 in pipe on Cold water, a smoke alarm and 19 LF of cable
on Power (from 2 to 21 ft).

| request | rows with no price of ours |
|---|---|
| plain | 5 |
| `--system Plumbing`, `--system "Cold water"`, `--division 15` | 3 |
| `--division 16`, `--system Power` | 2 |
| the subcontractor's page, the same way | 5, 3, 2 |

3/4 in pipe on the Plumbing request: 67.12 LF as drawn, and 5 + 12: **84.12 LF**.

## 2. In no trade

A floor drain and a receptacle set down with no `--system`: `place` says each is in no system and on no trade's request, and how to
give it one. The plain request lists the two under "In no trade"; a request by division or by system says that 2 are not in its list.

## 3. The rooms' rule

The sample's rooms count 10 + 4 + 3 + 3 + 5 = 25 receptacles on each of two floors, **50**. Two are drawn, each with its price.
Said on the estimate and the electrician's request: "Receptacles: 2 drawn and priced; the rooms' rule counts 50".

## 4. No fitting drawn

Where a run ends on another along its length, as `takeoff` counts them. The size is the run's it ends on, then what ends there.

| system | places | sizes |
|---|---|---|
| Cold water | 6 | the kitchen's 1/2 in off the 1 in service: 1. The riser at its foot and its head, 3/4 in on 3/4 in: 2. Lavatory 1 and water closets 1 and 2, 1/2 in off 3/4 in: 3 |
| Hot water | 3 | the riser at its foot and its head, 3/4 in on 3/4 in: 2. Lavatory 1, 1/2 in off 3/4 in: 1 |
| Sanitary | 4 | the 3 in stack, on each floor a water closet's 3 in and a tub's 2 in at one place: 2. Lavatory 1, 1 1/2 in: 1. The kitchen's 2 in on the 4 in drain: 1 |
| Vent | 0 | |

The elbows, by size: 1 in 3; 3/4 in 3 cold and 3 hot, 6; 1/2 in one for each lavatory and tub, cold and hot, on two floors, 8;
size unknown 2; 1 1/2 in 2; 2 in 2 for each tub and 2 for the kitchen, 6; 3 in 2. In all 29.

## 5. A resized run's elbow

The cold main to the baths is two pieces of 3/4 in pipe with one elbow between them. The first piece at 1 in: the elbow joins two
sizes, and `size`, `compare`, `take` and the request's row each say to check it. The second at 1 in too: the elbow is **1 in**, so the
1 in elbows are 4 and the 3/4 in are 5.

## 6. A fixture moved off its pipes

Lavatory 1 moved 2 ft east: its cold, its hot and its waste connection meet no pipe now, **3 open ends**, said by `move`, by `compare`
and on its row of the request. Cold water has 3 open ends then, as `takeoff` has them: the water service's own at the street, the lavatory's connection
and the pipe that met it.

## 7. What the price leaves out

With 2 pipes drawn and not priced, the proposal says "Leaves out: 2 pipes, not priced". The workbook says it under the Price and the
project manager's file under the Job cost, in the same words.

## 8. They and their

A bid of $18,500.00 from Test Pipe Co on Plumbing. `award` takes it by the company's name; with a second bid of theirs, on Power, it
says which two there are and awards neither. No reply says "his" or "he". A change that moves no price has no job cost with and without it.
