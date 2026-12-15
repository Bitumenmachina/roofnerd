# Judgment: "priced as" by type or by kind, at the command line (2026-12-15)

A judge that did not build it (Sonnet), on the program of a973e0f, with a made-up
cottage (30 by 20 ft, five walls, two doors, three windows, two rooms, a floor, a hip
roof) and made-up unit costs. It found; call 367 rules. No crash, and no job file
harmed.

## Found, most serious first

- **J5, wrong money, no warning.** A rule puts lines for building new on a wall marked
  existing to remain or to demolish, and they are charged (a made-up $1,127.74 on the
  existing wall). The command says nothing of the marks. `apply` on that wall by hand
  warns.
- **J8, hand work taken by the rule.** A wall given, by hand, the same assembly the
  rule then names is counted among those that take it, and `priced_as unknown` takes
  that assembly and its lines off it. What had been entered is said as it goes.
- **J9, stays unpriced.** A thing of a type that missed the rule (its assembly was
  not in the job when it was drawn; or it came in a BIM file) is not caught up:
  saying the rule again answers "already priced as ...; nothing changes".
- **J2, says what is not so.** With `roofs` and `low-slope areas` each priced by
  kind, a low-slope area as it is drawn is said to be priced as both; it holds the
  low-slope assembly only.
- **J6, a rule left pointing at nothing.** An assembly no thing holds can be removed
  while a type or a kind is priced as it, and nothing is said of the rule.
- **J7, the rule cannot be read back.** `show` of a type says its size only; `show` of
  the job says nothing of what rooms or eaves are priced as. Only a thing's own `show`
  says where its assembly came from.
- **J3, wording.** `set <job> <a word that is no type and no kind> priced_as ...`
  answers "--status is required".
- **J4, wording.** `set <job> "<type>" priced_as` with nothing after it prints the
  whole usage.
- **J1, wording.** After a change of rule the count of lines "with nothing entered on
  them" does not read as the lines listed above it.
- **J10, wording.** A stray colon in "footings are priced by their type: and this job
  has no footing type yet"; a source that reads "every eave: Gutter, said once"; one
  older sentence about a line being known by its description.

## Tried and held

- One arithmetic: the cottage priced by rule and a twin priced thing by thing come to
  the same total to the cent (a made-up $39,510.76), and the same in the estimate, by
  item, the field list, the takeoff, the lines, finishes, trim, the CSV and the lenses.
- A change of rule names each line that comes off with what was typed on it; a line
  the two assemblies share keeps what was typed.
- A thing given another assembly by hand is left and named.
- No value is surer for having come by a rule: statuses equal the twin's.
- About thirty-five refusals each leave the job byte for byte.
- A job with no rule is the same bytes from the program before and after; a job file
  edited by hand to hold a bad rule is refused plainly.
- A wall, a footing, a door, a room and a new roof with its planes and lines arrive
  priced and the command says so; a copy keeps its lines.
- Removing an assembly or a type that things hold is refused.

Not covered: a wall cut in two (no verb for it was found).

## The estimator's seat

The rule is seen only thing by thing (J7). The count of unpriced things helps. The
charge on existing work (J5) is the one he would not trust.
