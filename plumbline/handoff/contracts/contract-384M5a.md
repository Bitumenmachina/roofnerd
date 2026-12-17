# Contract 384M5a: a line says what it is made of (model, tables, command line)

Read first: `CLAUDE.md`; `DECISIONS.md` call 384 only; `demos/madeof.md`;
`research/survey-pricebook-1216.md` (its closing section).

You may touch: `crates/world/src/components.rs` (CostLine), `check.rs`,
`entered.rs`, `lines.rs`, `derive.rs`, `view.rs`, `job.rs`, `pricelist.rs`,
`tables.rs`, `tables/assemblies.rs`, `tables/prices.rs`, `file.rs` only if a
saved job needs it (say why first, in your notes), `library/sixteen-divisions.csv`,
`crates/cli/src/*` for words only, new `crates/world/tests/call384.rs`, new
`demos/madeof.sh`, `README.md` (one row), `SPEC.md` (the line's new field),
`PORTMAP.md` if a public item of `building*` or `editing*` is added.
Nothing of `crates/app`.

What does not change: any quantity; any figure of a job that has no made-of
line; the saved form of such a job; a test, a gate or a demonstration's
expectation (if one must move, stop and write to the lead in your notes: do
not move it). `plumbline house` byte for byte.

Order: the test file and `madeof.sh` first, red on the frozen program
(the folder your brief names); then the model; then the starter's table. Before the starter's
table is changed, write the list `line -> made of` (every Material line of
the starter, the name you propose, how many assemblies share it) to your
notes file and go on: the lead reads it at hand-back and may change names.
The rule for a name: the stock a yard sells, in the words the line already
uses, without the layout ("Studs, 2x6 at 16 in" is made of "Stud, 2x6");
nothing the row does not say (no grade, no length that is not in "ordered
at", no brand).

Every cargo command through `tools/quiet.sh` with the lean settings in your
brief. No commit, no push. Notes as you go in the notes file your brief names.
Hand back: files changed; tests added; any existing test or expectation
changed (there should be none); each run's result line or "not run"; the
list of names; what is not right.
