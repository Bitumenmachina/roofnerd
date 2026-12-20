# Contract 410D: the ceiling under the roof, a joist too long to buy, and the roofer's rows (2026-12-19)

Call 421 points 1 and 2, call 420 (the ice barrier) and call 410 point 5 (c)
(findings C1 and C2 of `record/research/judgment-roofwood-1219.md`; F1, F2 and
R3 of `record/research/judgment-sample-seats-1219.md`). Read those, and
`record/research/survey-roof-finish-1219.md`, first.

**What is built.**

1. **A joist no yard stocks is a question** (the model:
   `crates/world/src/building/figures.rs`, `joist_figures`, and the same for a
   roof plane's rafters where `rafter_longest` is worked). Where the longest
   member is over 20 ft, the four figures keep their values, are Assumed at
   best, and their note begins `28 ft is longer than lumber is stocked: say
   where these bear` (the longest as the figure prints it; "bear" for
   joists, `say how these are spliced or carried` for rafters). At exactly
   20 ft and under, nothing changes. The line that counts them therefore
   reads Assumed and its note carries the words; it stands on the
   verify-in-field list (`buildos vif`) as any Assumed line does, with its
   dollars. No quantity moves. Show the sample's second floor (28 ft, 31
   joists) before and after: `show`, the estimate's line, the yard's row,
   the VIF list's row.
2. **The ceiling under the roof** (`library/sixteen-divisions.csv`): a new
   assembly "Ceiling under a roof" (goes on a floor): "Ceiling joists, 2x8
   at 16 in", Material, `joists`, EA, made of "Joist, 2x8", Division 6;
   "Attic insulation, blown, R-49", Material, `plan_area`, ordered by the
   bag at the SF a bag covers at R-49 on one maker's coverage chart (open
   the maker's own page, say the product, the chart's line and the settled
   thickness in the row's "where from"; Assumed), whole ones only no, made
   of "Attic insulation, blown", Division 7; "Frame the ceiling", Labor,
   `plan_area`, hr, no production rate; "Blow the attic", Labor,
   `plan_area`, hr, no production rate. The joists run and are counted as a
   framed floor's are (point 1 applies to them). No subfloor, no rim.
3. **The sample house has that ceiling** (`crates/world/src/sample/assembled.rs`):
   a floor on the boundary of the upper storey's walls at their top, priced
   as "Ceiling under a roof", drawn the way the second floor is drawn and
   by the same editing calls (`ed::`); two made-up prices, Assumed, as the
   others are ("Joist, 2x8" by the EA in the lumber yards' three quotes if
   the sample quotes joists there, else its own; "Attic insulation, blown"
   by the bag). If a floor at the top of the walls changes any room's
   figures, any clash, or how the house is drawn other than by one more
   slab of framing under the roof, stop and say so with what changed.
4. **The roofer's rows** (`library/sixteen-divisions.csv`): a new assembly
   "Roof edges and flashing" (goes on a whole roof, `Roof`): "Drip edge",
   Material, `eave_length + rake_length`, ordered by the piece of 10 ft,
   whole ones only no, Assumed (a maker's page for the 10 ft piece), made of
   "Drip edge", Division 7; "Ice barrier, eaves and valleys", Material, the
   same quantity, figures, order (the roll of 200 SF, whole ones) and
   material ("Ice barrier") as the row of that name on "Asphalt shingle
   roof, whole roof", copied cell for cell; "Pipe boots", Material, a figure
   `boots = unknown EA`, Unknown, "how many is the job's to say: give the
   count", as "Downspouts" does its count, made of "Pipe boot", Division 7.
   The sample's whole roof is priced as it, with a made-up price for the
   drip edge and the boot (the ice barrier's if the sample has none), and
   its boots given a made-up count of 3, Assumed. If the sample's whole
   roof cannot be priced as an assembly while its planes are priced as
   "Standing seam roof" (one counts the other's lines), stop and say so.

**The worker may touch**: `crates/world/src/building/figures.rs` (point 1
only, and the rafters' figures where they are worked if that is another
file: name it), `library/sixteen-divisions.csv`,
`crates/world/src/sample/assembled.rs`, `docs/divisions/README.md` and
`docs/using.md` (the counts and the new rows, every note kept),
`demos/samplejob.md` and `.sh`, `demos/starterrows.md` and `.sh`, a new test
`crates/world/tests/call410d.rs`, and the tests and command-line
demonstrations whose expectations move by points 1 to 4. No new public
item in `crates/world/src/building*` or `editing*`. Nothing of
`crates/app`, `export.rs`, `tables*`, `lines.rs`, `view.rs`, the saved
job's format.

**Must not change**: how any quantity is worked; any existing row of the
starter; the plain `sixteen` house's job file (880d9fd3c364b5f7) and the
`house` and `sample` checksums (142cf01e4b86939d, 6b0eb1955d4381e6). The
plain house's printed estimate (fingerprint f4e624b8646cd803) moves only if
point 1 marks one of its lines, only on that line and by those words: show
the difference whole. No gate, no file format. No test is removed, renamed
or made easier. An expectation moves only where it holds a count of the
starter's rows, assemblies or materials, a line or total of the sample that
points 2 to 4 move, a status or a note point 1 moves, or a checksum of a
job that carries the starter: each is listed, file and line, before and
after, with the point that moves it.

**Order.** First `demos/samplejob.md` gains a round, by hand from the
program's own figures before the change: the second floor's joists (count,
longest, the words); the ceiling's joists counted by hand from the
boundary and the spacing (the count, the longest, the total length), its
area, the bags of insulation; the eaves' and rakes' length and the pieces
of drip edge; the ice barrier's SF and rolls; the boots; each new line's
dollars; the recap's Material, labor, job cost, overhead, profit and price
before and after, to the cent; the yard's sheet's rows to quote and rows
rounded, before and after; the VIF list's count and dollars before and
after. Then the points in `demos/samplejob.sh` and `demos/starterrows.sh`
and the test, red on the program as it is. Then point 1, then the rows,
then the sample. Then, through `tools/quiet.sh` only: `cargo test -p
buildos-world -p buildos --no-fail-fast`, and every command-line
demonstration contract 410C's hand-back lists
(`/tmp/claude-0/s/966883648747/scratchpad/w410c-notes/notes.md`), each run
and read.

**The machine is shared.** No cargo command but through `tools/quiet.sh`; no
window demonstration is run by the worker (list what each window
demonstration that counts the starter's rows or the sample's lines must
move to; the lead runs them); the window lock and the files beside it are
not touched by hand; the worker's own build folder only.

**Hand back**: the diff, the hand figures beside what the program said, each
run and its result, the list of moved expectations, what is not right.
Notes as you go in the folder the lead names. Nothing is committed or
pushed. Every price and name is made up.

## Added by call 433 (the judge of 411D), to be done in this same piece

5. **The slab's gravel and concrete are exact on the line** (`library/sixteen-divisions.csv`,
   "Slab on grade, 4 in": the rows "Gravel base, 4 in" and "Concrete, 4 in slab"):
   "Whole ones only" goes from yes to no, as the sheet rows did in 411D. The
   yard's sheet rounds each once on the job (CY is bought whole), and what
   that adds is under the price with the rest. The judge found the slab's
   concrete priced at 15 CY where 14.5185 is worked out ($79.44 in the
   price, outside the rule, and not said under it), and the gravel at 14
   from 13.827. Work the sample's new figures by hand in `demos/yard.md`
   before the rows move.
6. **A roof plane's sheathing takes waste** (the rows "Roof sheathing" of
   "Asphalt shingle roof" and "Standing seam roof"): 10 %, Assumed, with the
   where-from the whole-roof assembly's row already has ("cuts at the hips
   and valleys: the estimator's allowance; no standard sets it"). The
   judge found the hip roof's 45 sheets only 2.2 % over its 1,408.72 SF.

Both move the assembled sample's totals; they are worked by hand with
this contract's other moves and named once in the hand-back, with every
demonstration and test that holds them (calls 426 and 430: run every
demonstration that holds a checksum or counts the starter's rows).
