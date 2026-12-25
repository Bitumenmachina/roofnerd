# Contract 473O: the job's counts are the job's (2026-12-25)

Call 473 point 5. Base: the branch's tip (the second nine are on it,
call 474). Read `record/handoff/cloud-builder.md`.

**What is wrong.** The heading reads "140 assumed, 255 unknown" over a
price with no mark, and Open items on a job holding two vanities lists
"Range, 30 in, width: 30 in, and 83 more for the same reason": rows of
the item list and the tables, set down nowhere. `view::tallies`
(`crates/world/src/view.rs`, call 209 point 8) already tells the
building from the items and nothing calls it; the window counts with
`view::tally` and leaves out only a material no line buys
(`crates/app/src/model.rs`, `idle`, call 446); Open items leaves
nothing out.

**The rule** (the lead's: what a figure means). A value is the job's
when the job's model or its price rests on it:
- everything drawn or set down in the building, and the job itself;
- an item, a type, an assembly, a material, a shape or a rule **that
  something of the job uses**: a thing set down follows the item, a
  wall is of the type, a thing is priced as the assembly, a line buys
  the material.
Everything else is the tables': a row nobody has used yet.

One function in the core says which (`crates/world/src/view.rs`; keep
`tallies` or replace it, and say which). Everything that counts or
lists by certainty calls it and nothing recounts:
1. the window's heading chips and the price's "N lines not priced"
   are of the job;
2. Open items lists the job's only;
3. the next step never sends a person to a row of the tables;
4. `buildos show` (`crates/cli/src/show.rs`) says both, each named:
   the job's count, then the tables' count;
5. the tables' own count is shown where the tables are shown (the
   Items list, the bench), never in the heading;
6. the printed estimate's head and a party's page count the job's.

**Checks first, red first**, in `demos/jobcounts.md` and `.sh`, from
an empty job on the command line, counted by hand: a new job with the
starter in and nothing drawn counts nothing assumed and nothing
unknown of the job, and says how many of the tables; one wall drawn
Assumed adds its own values and its type's; an item set down adds the
item's; a second item never set down adds nothing; taking the placed
thing off takes the item's count out again. Then in the window
(`demos/jobcountsw.sh`): the heading and Open items on that job.

**Expectations.** Counts in the heading, Open items and the printed
head move on jobs that hold unused rows. Run call 426's list (every
demonstration holding a checksum: `grep -l sha256 demos/*.sh`) and
every window script that reads a count from the heading or Open items;
for each that moves, give old and new and the rows that left the
count, set it, and list it. A sum that moves for any other reason is
not set: say so. Neither sample's price, lines, clashes or verify list
moves.

Not this contract: the price's mark, the words of the chips, a total
that is the sum of the figures above it (the samples' one move).
