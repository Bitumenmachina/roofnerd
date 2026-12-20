# A floor says what its joists bear on (call 428)

`demos/bearing.sh` drives the command line from an empty job. Every figure
below is worked by hand; the job is made up.

A joist is bought in a length a yard stocks. A floor 28 ft across whose
joists are each one piece from edge to edge asks for 28 ft lumber, which no
framer buys: the joists bear on something between their ends (a wall of the
level below, a beam) and are two pieces. The program does not guess where.
The floor says it, by naming the wall or the beam, and the joists are cut
at that line. Move the wall and the joists follow.

## The floor

Two levels, ground (0 ft) and upper (9 ft). On the upper level a floor 40 ft
by 28 ft (corners 0,0 40,0 40,28 0,28), "Floor joists, 2x10 at 16 in" on it
counted by `joists`, and a second line "Joist lumber" by `joist_length`.
Joists span the short way (said, Known): they run the 28 ft, on marks 16 in
apart along the 40 ft.

Marks: 40 ft / 1.3333 ft = 30 marks (0 to 29; the next would be at 40 ft),
the first of them the member along the near edge, and the member along the
far edge: **31 joists**.

## 1. Nothing said: as today

31 joists of 28 ft: `joists 31 EA`, `joist length 868 LF` (31 x 28),
`joist longest 28 ft`, `rim length 80 LF` (2 x 40). The saved job has no
word of bearing in it.

## 2. A bearing wall down the middle

A wall on the ground level from 0,14 to 40,14. `set <floor> joists_bear_on
<wall>`, Known. Every joist crosses it at 14 ft and is two pieces of 14 ft:

- `joists 62 EA` (31 x 2)
- `joist length 868 LF` (62 x 14: nothing is added or lost)
- `joist longest 14 ft`
- `rim length 80 LF`
- the line "Floor joists, 2x10 at 16 in" is 62 EA; "Joist lumber" 868 LF.

The reply: `set <floor> joists bear on = <wall> (Known)`. `show` says
`joists bear on <wall>`. The figures are Known where the floor's boundary,
the way its joists run, the wall's line and the bearing are all Known.

## 3. The wall is not in the middle

The wall moved 2 ft south (`move <wall> --by "0,-2" --alone`): it is at
12 ft. Each joist is a 12 and a 16.

- `joists 62 EA`, `joist length 868 LF`, `joist longest 16 ft`.

Nothing was set on the floor: the joists followed the wall. Moved back.

## 4. A beam under part of the floor

A second floor like the first on the ground level (over a crawl space),
and a beam under it from 0,14 to 20,14. Its joists bear on the beam.

A bearing's line is taken 6 in past each end (a wall drawn to the middle of
the wall it meets still bears the joist along that wall; a wall that ends
free bears one joist it may not, call 431 point 12). The marks at or
before 20.5 ft are 0 to 15 (mark 15 is at 20 ft; mark 16 at 21 ft 4 in):
16 joists are cut and 15 are not.

- `joists 47 EA` (16 x 2 + 15)
- `joist length 868 LF`
- `joist longest 28 ft`

## 5. Two bearings, one of them scaled off a plan

The first floor also named to bear on a second wall, 0,21 to 40,21 (with
the wall at 14), drawn Assumed: each joist is 14, 7 and 7.

- `joists 93 EA` (31 x 3), `joist length 868 LF`, `joist longest 14 ft`,
  each Assumed (`~`): a figure is as sure as the least sure line it is cut
  at. The line that counts them is Assumed with them.

## 6. A bearing no joist crosses, and one under the joists' ends

- A wall from 50,0 to 50,28 (outside the floor) named: nothing is cut, and
  the figures say `no joist crosses <wall>`. They are those of step 1,
  Assumed at best (`~`): what was said does not hold with what is drawn.
  The band (`rim length`) is as sure as it was.
- A wall from 0,0.25 to 40,0.25 (3 in from the joists' ends) named: the
  joists cross it and a piece of 3 in is no joist (step 12), so nothing is
  cut and the figures say `no joist is cut at <wall>: a piece there would
  be under 4 ft`. They are those of step 1 and as sure: the joists do bear
  on it.

## 7. What is refused

- A name that is not in the job: `<name> is not in the job`.
- A floor, a door or a level named: `joists bear on a wall or a beam`.
- A wall of the floor's own level: `it stands on this level: joists bear on
  a wall of a level below, or on a beam`.
- Said of a wall: refused; it is not a field a wall takes.

Nothing is changed by a refusal.

## 8. The bearing itself Assumed

The same wall named with `--status Assumed`: the reply says `(Assumed)`,
and the figures of step 2 are Assumed. Said Known again, they are Known.

## 9. Saved and read back; the wall taken out of the job

The job copied and opened says the same, line for line. A job that says
nothing of bearing (the sample houses) saves byte for byte as it did:
`demos/trim.sh` step 7 holds their checksums, and step 1 here checks that
its job has no `joists_bear` in its file.

Then `remove <wall>` with the floor still naming it: the joists are whole
again (step 1's figures), Assumed at best, and say `<wall> is not in the
job: say what these bear on`.

## 10. What the wall says of itself

`buildos carries` on the wall of step 2, before the floor names it: `the
joists of the floor above cross it`. Once the floor names it: `the joists
of floor 1 [<floor>] bear on it, as that floor says`, in place of the
crossing, and the wall counts among those with something standing on
them. What a floor says and what its wall says do not disagree.

## 11. The frame as drawn

The window draws a floor's frame from the same pieces (`frames`): 62 for
the floor of step 2, none longer than 14 ft. No verb of the command line
lists them, so this is a test (`crates/world/tests/call428.rs`), not a step
of the script.

## What the judge found, mended by call 431

A second job, the same floor and the wall at 14 ft, the joist line priced
at a made-up $12.50/EA.

## 12. No piece under 4 ft

A second wall at 17 ft, both named: the pieces would be 14, 3 and 11. A
piece under 4 ft is not cut (half the shortest stick a yard stocks; a
framer laps over the next bearing): the 3 ft piece joins the shorter of
its neighbours, the 11, and the cut at 17 is not made.

- `joists 62 EA`, `joist longest 14 ft`, Known, and the line says `no joist
  is cut at <wall at 17>: a piece there would be under 4 ft`.

The wall moved 1 ft to 18: the pieces are 14, 4 and 10, and all are cut:
`joists 93 EA`, `joist longest 14 ft`.

## 13. A price per EA

With the wall at 14 named: 62 EA x $12.50 = **$775.00**, where the whole
joists were 31 x $12.50 = $387.50. The count is of pieces, and the line
says so on the estimate: `an EA is one piece between bearings`, and `the
lap over a bearing is not in these lengths` (joists from opposite sides lap
3 in over a bearing or are spliced, IRC R502.6.1). Pieces by the length a
yard stocks, the lap on and the band off, are not worked yet.

## 14. The bearing said unknown

`set <floor> joists_bear_on unknown --status Unknown`: 31 joists of 28 ft,
Assumed (`~`), and the line says `what these bear on is not known`. The
band is Known still: its length does not turn on what the joists bear on.

## 15. Named as the screen names it

`show <wall>` heads the wall with its path and its name ("wall 1"). The
name typed in capitals is taken, and the floor holds the path: `set
<floor> joists bear on = <wall> (Known)`.

## 16. What cannot be what joists bear on

Refused, the job unchanged:

- a wall of the ground level 4 ft high under the floor at 9 ft: `<wall>
  stops 5.00 ft under this floor` (9 - 4);
- a wall 7 ft high: `<wall> stops 2.00 ft under this floor`. The top of a
  bearing is at the floor's level or under it by no more than the floor's
  own thickness and an inch (10 in here: 8 ft 1 in is the lowest top taken);
- a beam on the floor's own level whose top is 8 ft over it: `<beam> tops
  out 8.00 ft above this floor's level`;
- a wall said not bearing: `<wall> is said not bearing`;
- the name of a level: `ground is a level: joists bear on a wall or a beam`.

Said after the floor named it:

- the wall at 14 set `not bearing`: it cannot be the bearing, so nothing
  is cut there: 31 joists, Assumed (`~`), the line says `<wall> is said not
  bearing`, and `check` says the wall is said not bearing and the floor
  says its joists bear on it. Set `bearing` again: 62, Known.
- the wall marked to demolish: it still cuts (the joists over it are cut
  today): 62, Assumed, and the line says `<wall> comes down`.
- the wall marked temporary (shoring): 62, Assumed, `<wall> is temporary`.

## 17. The outside wall under the joists' ends

A wall from 0,0 to 40,0, under the joists' ends, named alone: the joists
end on it, nothing is cut, and nothing is said of it: 31 joists of 28 ft,
Known. (A wall 3 in inside the ends is another matter: step 6.)

## 18. A typed height, what `carries` says, and a bearing no joist crosses (call 435)

- Under the 10 in floor at 9 ft a wall's top may be 11 in under: 8 ft 1 in.
  A wall from 0,11 to 40,11 typed 8.0833333 ft high is that height to less
  than a sixteenth of an inch and is taken: 62 pieces, 31 of 11 ft and 31
  of 17 ft, Known. `carries` says the floor's joists bear on it, as that
  floor says.
- That wall said not bearing: the joists are whole, 31, Assumed, and
  `carries` says `<floor> says its joists bear on it and they do not:
  <wall> is said not bearing`, and no longer that they bear on it.
- A wall from 60,0 to 60,28, 20 ft off the floor, named: no joist crosses
  it, 31 whole, Assumed, and `check` says `<floor> says its joists bear on
  it: no joist crosses <wall>.` `carries` says the same of that wall, and
  not that joists bear on it (call 437).

## Not in the script

An Unknown under reach is no surer than an Assumed (call 435; tests b21 and
b22): a floor whose type gives no thickness takes a wall 1 ft under it by
the 2 ft allowance, and the 62 pieces are Assumed and say whether it
reaches is not known (call 437, test b24); a wall on a level with
no elevation still cuts, Assumed, and the figures and `check` say `whether
<wall> reaches this floor is not known`, where a wall whose top is held to
the floor's own level reaches by how it is drawn, Known.


What reach rests on is in how sure the pieces are (a wall 9 ft high on a
level whose elevation is Assumed leaves them Assumed; a wall whose top is
held to the floor's own level does not), and a piece of exactly 4 ft on a
skewed wall is cut. A joist stands 3/4 in past its mark, so the wall from
0,0 to 40,30 (rising 3/4 ft a foot) cuts the joists of marks 4 to 23: 20
of them, 51 pieces; the joist of mark 24 would leave 3 ft 11 7/16 in. The
same wall 9/16 in lower meets the joists of marks 4 and 24 at 4 ft
exactly, and cuts 21: 52 pieces. Tests b17 and b19 of
`crates/world/tests/call428.rs`.
