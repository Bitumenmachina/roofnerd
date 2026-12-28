# Contract 542E: the field says it is another thing (2026-12-28)

Call 542. Found on dd061aa7 by the builder's judge
(`record/research/judgment-builder-1228c.md` finding 6). Reproduce it
first, by its commands. Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **What a thing is priced as does not change because the field
   found another thing, and that is said until someone prices it.**
   The field's sheet comes back with row "what it is" as found "Air
   handler, horizontal" where the job had "Air handler, vertical,
   Assumed". Today: the name changes, "the price is $468,909.98, as
   it was", the line stays at the vertical unit's $4,300.00, and the
   question leaves `vif`, with $4,300.00 still resting on a thing
   that is not there. Ruled: the reply says it in one line under the
   finding ("still priced as Air handler, vertical: 1 line,
   $4,300.00; price it as found"); `estimate` and the workbook carry
   the same note on the thing; and the question stays on `vif` as a
   question of price, with those dollars, in words a man can act on
   ("priced as Air handler, vertical; found Air handler, horizontal:
   price it").
2. **The question leaves when the thing is priced again.** Any of
   the verbs that set what it costs after the finding (its line's
   unit cost set with `--status` and `--source`, `priced_as`, an item
   of the found name with a price, a price list row that prices it by
   the found name) ends it, and so does the builder saying the price
   stands for the found thing: `set <thing> unit_cost` at the same
   figure with a new `--source` is that, and needs no new verb. Find
   the smallest change that does this with what the job file already
   holds (the finding's own record and the time of the line's price);
   if nothing in the saved job can carry it, stop and report before
   adding a field: the saved job's form is the lead's.
3. **The same for every finding that is not a size**: the field's
   sheet, `measure <thing> "what it is"`, and a copy taken where a
   party renamed what a thing is. A size found (a length, a height)
   is as today.

**Files.** `crates/world/src/measured.rs`, `fieldsheet.rs`,
`editing/taped.rs` only where "found on site" is said, `vif.rs`,
`crates/world/src/view.rs` only for the note on the thing (one other
contract adds a count to this file's receptacle note and a third
changes a sentence in `copyback.rs`: keep your edit to the function
you add). Not `bids.rs`, `tables/`, `trim.rs`, `solve.rs`.

**Checks, red first.** `crates/world/tests/call542e.rs` and
`demos/foundother.sh` with `demos/foundother.md`: the judge's steps
on the sample (the reply names the old price; `vif` keeps one row
for it at $4,300.00, and its total is worked by hand from the total
before); then `set` the line's unit cost to a made-up $4,650.00 with
a source (the row leaves, the price moves by $350.00 times the
markups, worked by hand); on a second copy, the same figure
confirmed with a new source (the row leaves, the price does not
move); a size found on the same sheet behaves as today. The two
samples save byte for byte as before.
