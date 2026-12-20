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
the wall it meets still bears the joist along that wall). The marks at or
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

## 6. A bearing that cuts nothing, and one at a joist's end

- A wall from 50,0 to 50,28 (outside the floor) named: nothing is cut, and
  the figures say `<wall> cuts none of these joists`.
- A wall from 0,0.25 to 40,0.25 (3 in from the joists' ends) named: a piece
  under 6 in is not a piece, so nothing is cut there, and the same is said.

In both the figures are those of step 1, Assumed at best (`~`): what was
said does not hold with what is drawn.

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
