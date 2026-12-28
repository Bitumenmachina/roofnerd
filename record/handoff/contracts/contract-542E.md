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

**Added 2026-12-28 19:10 UTC, before the work was far along** (the
superintendent's judge, `record/research/judgment-field-1228d.md`
findings 2, 3 and 8; reproduce each first):
4. **The old thing's price does not turn firm.** The sheet's row "96
   what it is" filled "Gas furnace, 80k BTU": the heat pump's "Set
   and connected $7,800.00" loses its `~` in `estimate`, `vif` drops
   the $7,800.00 question (90 rows to 89, $26,766.89 to $18,966.89),
   and the owner's page still says "heat pump". Under point 1 the
   line keeps the mark it had (a price for a thing that is not there
   is no surer for the finding), the question stays with its dollars,
   and every page that names the thing names it as found.
5. **"Not there", "unknown", "?", "n/a" are not names.** `measure
   <thing> "what it is" "not there"` stores "not there" as the
   thing's measured name with its $640.00 line still priced;
   "unknown" and "?" make "what it is" read Known and take the
   question off the list. The field's sheet takes the same words as
   a note only. Ruled, one answer for both roads: such a word is
   never stored as what a thing is. "Not there" (and "none", "not
   installed", "removed") is kept as the field's note on the thing,
   the question stays, and the reply says what to do ("to take it
   out of the job: remove <thing>"); "unknown", "?", "n/a" and a
   blank change nothing and say so. "what it is is" is said once.
6. **A thing at the price of what it replaced is a question on the
   list.** A window type measured 6 ft wide: "4 doors and windows
   are at their old price" is said once and `vif` asks nothing.
   Contract 542H makes the pages say it; here the four are rows of
   `vif`, each a question of price with its unit's dollars, by the
   same test 542H uses (the thing's size changed and the line that
   buys its unit kept its price). 542H's builder owns the test in
   `copyback.rs`; read it from there if it is in when you join, or
   work it in `vif.rs` in the fewest lines and say so in your
   hand-back so the lead can make them one.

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
move); a size found on the same sheet behaves as today. Added: the furnace of point 4 (the line keeps `~`,
`vif` keeps 90 rows and $26,766.89, the owner's page says what was
found); "not there" and "unknown" by `measure` and by the sheet (the
same answer on both roads, nothing stored as a name, `remove` named);
the 6 ft window type (four rows on `vif`, their dollars worked by
hand). The two
samples save byte for byte as before.
