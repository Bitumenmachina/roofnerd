# Contract 544T: a copy taken back, with many out at once (2026-12-28)

Call 544. Found on dd061aa7 by the project manager's judge
(`record/research/judgment-pm-1228d.md` findings 1 to 9 and 14; its
setup is at the top of that file). Reproduce each first. Read
`record/handoff/cloud-builder.md` first. Call 379's test is the one
this answers: a party's copy comes back into the job with what it
changed said and who changed it.

**Ruled.**
1. **The job is never taken into its own copy.** `take ts.json
   t.json --all` with the two names the wrong way round writes every
   cost, the overhead and the profit of the builder into the copy
   that was sent without them, and calls the builder's job "a saved
   copy". A file that says it was copied from a job (`copiedFrom`)
   is refused as the first name of `take` and of `compare` when the
   second is the job it names, or any job that is not itself a copy
   of the first: one line, naming whose copy it is and the order to
   type. Nothing is written. This is also why the swapped `compare`
   ran for minutes with nothing printed.
2. **A thing put back comes back with its price, or says it has
   none.** The builder removed a duct ($198.00 of his own price); the
   sub's copy changed it; `--use-copy` puts it back with "no price
   entered" and "the job cost was ... and is now ..." unchanged, and
   under a number other than the one the reply prints. Ruled: what a
   type's own rule or the job's price list prices is priced again as
   any new thing of that type is; where the price was the builder's
   own on the line that went with the thing, the reply says "back
   with no price: it was $198.00 when it was removed" if the job
   still knows it and "back with no price" if not; and the reply
   prints the number the thing has now.
3. **Things that moved together are taken together.** A partition
   moved by the architect took the wall that ends on it along; the
   conflict offers each as its own `--use-copy` name, and taking one
   leaves the other running 2 ft through it, "clashes: none gone,
   none new" and `check` silent. Ruled: the rows of one move are one
   choice (taking one takes the set, said; or it is refused naming
   the others), the first `compare`'s words "moved with it" are on
   the conflict's rows too, and after any `take` the reply names a
   wall left crossing or short of the wall it ended on. (Contract
   542B makes a teed wall follow a moved wall in the job itself; use
   its function if it is in when you join.)
4. **What both changed is a conflict, whatever it is.** The builder
   set a room's allowance 9.25 to 10, the owner 9.25 to 12: "left
   for you: the job's own price stands", "0 both changed". An
   allowance, a price, a rate or a markup both sides moved from what
   was sent is "both changed", with who on each side, as a size is.
5. **Nothing is added that no taken change needs.** `take --all`
   adds the copy's new duct type while the resize that uses it is
   left as a conflict. A type, an item or an assembly comes in only
   with a taken change that uses it, and with `--use-copy` later.
6. **A removal says who and when**, as a change does: the person,
   the trade and the date from the copy's `me`, on `compare` and
   `take`; a thing the builder removed says the same of the job.
7. **One number names one thing in one report.** A `compare` that
   prints "type-0421" for the job's 7 in duct type and again for the
   copy's 8 in type: each thing of the copy that the job does not
   hold is printed by its name and "new in the copy", never by a
   number of the job's that means something else. (The same piece
   carrying different numbers in the sub's file and the builder's
   after a take is held, 533Z: a copy's own numbers are its own.)
8. **A party's own allowance is in its copy.** A copy sent `--with
   price` to the owner: `show` says "allowance unknown" and
   `estimate` "with no figure ... kept by the builder" while
   `proposal` and the owner's page of the same file print $8.75/SF.
   One file, one answer: what the copy's record of the price sent
   holds for that thing is what `show` and `estimate` say of it,
   marked as sent by the builder; a change the owner then types is
   set against it.
9. **What was taken is kept.** After three takes no verb says what
   a height was before, who changed it, what was removed or who took
   it; the `take` printout is the only record. Ruled, and the saved
   job's form is the lead's: one optional list in the job's heading,
   beside `copiedFrom`, named `taken`, absent from a job that has
   taken nothing (so no job saved today changes by a byte): each
   entry the date, who took it (the job's `me`), whose copy, and the
   rows of the reply as data (the thing by name and number, what it
   was with its source, what it is, or "removed" / "added"). `taken
   <file>` prints it, newest first; the PM's page has it under its
   own head. `docs/SPEC.md` gains the paragraph. If this point grows
   past a day's work, hand points 1 to 8 back first and this as a
   second difference.

**Files.** `crates/world/src/copyback.rs` and `copyback/` (three
contracts of call 542 are in `copyback.rs` at single functions: the
count of what has no price, one sentence of a bid's reply, the
owner's page function: add, do not rework theirs),
`crates/cli/src/` for the two verbs' refusals and `taken`,
`crates/world/src/job.rs` only for point 9's list (read and written
through the heading's own extra map as `copiedFrom` is),
`crates/world/src/page/` for the PM's page head, `docs/SPEC.md`. Not
`bids.rs`, `owner.rs`, `vif.rs`, `editing/changes.rs`.

**Checks, red first.** `crates/world/tests/call544t.rs`,
`crates/cli/tests/call544t.rs` and `demos/takenback.sh` with
`demos/takenback.md` worked by hand: the judge's small job swapped
(refused, the copy's bytes unchanged, no "4.37" in it) and `compare`
swapped; the duct removed and put back (its price or the sentence,
the job cost by hand, the number printed found by `show`); the
partition and the wet wall (one choice; nothing left crossing); the
allowance both changed; `take --all` with the resize in conflict (no
new type in the job); the removal's who and when; the two types in
one report; the owner's copy (`show`, `estimate`, `proposal`, the
page: one figure); three takes and `taken` (each row, newest first;
a job that took nothing saves as before). The judge's "what held"
list still holds: a copy changes no byte of the job, holds no cost,
and a second take takes nothing. The two samples save byte for byte
as before.
