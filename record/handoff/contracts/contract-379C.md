# Contract 379C: a copy of the job comes back (2026-12-25)

`record/PROPOSALS.md` 51 (call 379: "I send a plumber the file they are
able to work on it"); `record/research/survey-shared-file-1216.md` (the
common pattern: a stable name on each thing, a name and a time on each
change, a list of what differs in four words, each change taken or
left, never one silently dropped).

## The work, at the command line first

1. **Who is working.** `buildos me "<name>" "<trade>"` keeps a name and
   a trade on the machine (not in the job, not in the repository; where
   the program already keeps what is kept between runs). Every change
   and measurement made from then on says who made it in its source, as
   the fixed rules say a value says where it came from. With none set,
   nothing changes from today.
2. **What differs.** `buildos compare <job> <copy>` lists what the copy
   has that the job has not, one line each, in four words: **added**,
   **removed**, **changed** (with the value before and after, and who
   and when if the copy says), and a count of unchanged. Grouped by the
   trade or division the thing belongs to, the party's own work first.
   Each line says what it moves in the price (the job cost with it taken
   and without), worked by the estimate itself on a trial copy, not by a
   second arithmetic. The total at the end is the price with all taken.
3. **Taken or left.** `buildos take <job> <copy> --all`, or `--only
   <names>`, or `--but <names>`: each change taken is made in the job
   through the same editing the program uses for that change (so every
   rule and check runs), its source saying whose copy it came from;
   each left is said. Nothing is taken silently and nothing is dropped
   silently: a change that cannot be made (the thing it was on is gone;
   the job changed the same value since) is listed as **both changed**
   with both values and left for the person.
4. **Names that hold.** A thing added in the copy and a different thing
   added in the job under the same name are two things: the copy's comes
   in under the next free name and the line says so. A thing is the same
   thing when its name and kind are the same and it was in the job when
   the copy was made (the copy says which job it was made from and when:
   `buildos copy <job> <file> --for "<party>"` writes a copy that
   carries that; a plain saved job compared without it is compared by
   name and kind and the reply says so).
5. A copy made by an older program, or a job file that is not a copy of
   this job at all, is said in one line.

## Checks, written first, by hand, red first

`demos/copyback.md` then `.sh`: a small made-up house; a copy for the
plumber; in the copy a fixture added, a pipe run moved, a water heater's
size measured; in the job meanwhile a wall moved and the same water
heater's size changed. By hand: the list (2 added or changed taken, 1
both changed), the price before, with each, and after. Then `take
--but` the conflict, and the job's price and `check`. Tests beside.

## Does not move

The job file's format but for what a copy carries about where it came
from (one optional header value, written only by `copy`; an old job
reads as today; `docs/SPEC.md` says it); any sample or checksum; any
existing verb.

## May touch

A new `crates/world/src/copyback.rs`; `crates/world/src/job.rs` and
`file.rs` for the one header value; the editing functions only to be
called; `crates/cli/src/main.rs` and a new file for the three verbs;
where the program keeps what is kept between runs (the window keeps its
own in `crates/app/src/screen.rs`: do not touch the window; put the
name where the command line can read it and say where); the checks
named; `docs/SPEC.md`, `docs/using.md`. The window's part (a copy
brought in from the window, its changes listed in a panel) is a later
piece.
