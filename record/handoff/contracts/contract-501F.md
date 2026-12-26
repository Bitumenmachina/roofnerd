# Contract 501F: the bid request, what a subcontractor is sent (2026-12-26)

Issued when contracts 469Y2b, 499B and 499P are in (they are the last
to have changed the request's files).

Read `record/handoff/cloud-builder.md` first, then
`record/research/judgment-bid6-1226.md` findings 8, 9 and 10,
`record/research/judgment-parties-1226.md` finding 10, calls 482, 499
and 501 in `record/DECISIONS.md`, `demos/bids.md` and `demos/yard.md`.
Your files: the subcontractor's request in
`crates/world/src/export.rs` and `crates/world/src/export/` (the
`Lens::Subcontractor` arms and `NONE_ON_JOB`; the supplier's arms are
not yours), where `crates/world/src/bids.rs` reads a request's Ref
back (that reading only), tests in files of their own
(`call501f.rs` in world and cli), `demos/bids.sh`, `demos/yard.sh`
and their pages.

Each point is a test first, red on the tip. No figure of the sample
house moves: the request's rows still add to the estimate's lines of
that scope, to the rounding point 3 states.

1. **A fixture is priced on one request.** Since 499P a fixture is on
   every system it is piped to. On requests by system
   (`export subcontractor --system`) its row to price is on one
   request only: the first of its systems in the job's own order.
   On the others it is listed under a head that says it is priced on
   that request, with no place for a price. A request for the whole
   of plumbing (no system) has it once. A bid that prices it on two
   requests cannot happen from sheets the program wrote; a test
   brings two such requests back and the fixture's dollars are in the
   job once.

2. **The request does not carry the builder's working notes.** The
   Note column holds what the sub needs to price the row (a size, a
   height, what it is set on), never a clash's sentence, "Where is
   still to verify", or "Measure either one" (call 482 point 6). What
   the sub must check on site is said as that, in a word or two
   ("verify on site").

3. **Quantities as a trade writes them.** A count is whole; a length
   or an area to two places at most; a roll, a sheet, a bundle whole,
   rounded up once for the row, as the yard's sheet does since 469Y2b
   (use its function; do not write a second). The rule is said in
   your notes and the row-by-row sum against the estimate still
   holds within it.

4. **The Ref survives a spreadsheet.** A Ref that comes back with its
   quotes curled, doubled or gone, or with spaces about it, is the
   same Ref (499B point 8 read it so on the way in: make the request
   write a Ref a spreadsheet does not want to change, if one can be
   found that still names the line, and keep reading the old ones).
   A Ref is explained in the request's own heading rows in a few
   words ("our line; leave as is").

5. **A roof row says the pitch; a row says its level and size.**
   Level and Size are blank on every roof row today, and `plane 1`,
   `hip 1-2` are the program's names: a roofer's row says the pitch
   and the plane as a roofer names it (search
   `record/research/survey-words-*` for roofing before choosing).

6. **A line at 0 reads as English.** "Not in this list: none on the
   job: wall 1: Corner bead" (`NONE_ON_JOB`) becomes a sentence a
   sub reads.

7. **Letters a Macintosh spreadsheet cannot keep.** A line's name
   with a fraction or a multiplication sign that comes back as a
   question mark still finds its row by its Ref, and the reply says
   the name was changed in transit, not that the job no longer has
   the line (bid6, 10; simulated, as the judge did).

Hand back by `record/handoff/cloud-builder.md`.
