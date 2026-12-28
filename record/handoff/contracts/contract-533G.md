# Contract 533G: a thing is taken by the name the program prints (2026-12-28)

Call 533. Found by three judges on b3975d51
(`record/research/judgment-builder-1228.md` finding 5;
`judgment-architect-1228.md` 12; `judgment-subcontractor-1228.md` 6 and
7). Reproduce each first. Read `record/handoff/cloud-builder.md` first.
Words and lookup only: it changes no number, no meaning, no file
format.

**Ruled.**
1. **Every verb that takes a thing takes its name.** Where a verb asks
   for a level, a type (floor, wall, door, window), a wall, a room, a
   fixture, a run or any other thing of the job, it takes the number
   the job gave it (`level-0002`) and the name a person gave it or the
   program prints for it ("First floor", "F", "4in slab", "lavatory
   1"), in any letter case, with or without quotes where it is one
   word. One lookup, in one place, used by every verb: find it
   (`crates/world/src/editing/find.rs`, the command line's own
   resolving) and bring the verbs that go round it to it.
2. **A name that is more than one thing is refused by listing them**:
   each with its number and where it is ("lavatory 1: fixture-0153,
   first floor, bath"), ten at most and the count. A name that is
   nothing in the job says what is closest, if anything is.
3. **A refusal is true.** "F is not a floor type" where F is a floor
   type, and "Not in this job: First floor" where a level has that
   name, are gone. `find` prints each thing's number beside its name.
4. **`place` takes an item by its name the way `copy` of a placed one
   does**, and says in its reply whether what it placed has a price
   and from where: a receptacle placed and one copied read the same
   on the estimate and on the electrician's bid request, or the reply
   says why not in one line.

**Files.** `crates/world/src/editing/find.rs`; `crates/cli/src/main.rs`
(resolving only), `drawing.rs`, `show.rs`, `found.rs`, `usage.rs`.
Not `money.rs`, `copyback.rs`, `tables_cmd.rs` beyond the one call to
the lookup (say each line).

**Checks, red first.** `crates/cli/tests/call533g.rs`: each refusal
the judges met, by its commands, now taken; a name of two things
listed; a name of nothing. Run every command-line demonstration: a
script that counted on a name being refused is a finding in your
notes.

**Does not move.** Every figure, every file. A number still works
wherever it did.

**Hand back** as `record/handoff/diffs/533G.diff` and `.md`.
