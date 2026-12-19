# Contract 411D: rows a yard can pull, part one: the unit a thing is sold by, and sheets rounded once (2026-12-19)

Call 410 point 5 (d), call 419 point 7 (N8), call 421 point 5 (C6, C8) and
call 423 (W5, ruled). Read those, `record/research/judgment-roofwood-1219.md`
and `record/research/judgment-yardnotes-1219.md` first. Part two (a size in a
material's name; a length from the member) is another contract and is not
touched here.

**What is built.**

1. **Sheet goods are worked exact on the line and bought whole once on the
   job** (`library/sixteen-divisions.csv`): the rows ordered by the sheet
   ("Subfloor", "Wall sheathing", "Gypsum board, inside face", "Gypsum
   board, both sides", "Ceiling board", both "Roof sheathing", "Cover
   board, 1/2 in") go from `Whole ones only` yes to no. Nothing else in a
   row moves. A wall's line then reads a fraction of a sheet, as a line of
   paint reads a fraction of a gallon; the yard's sheet asks for whole
   sheets, rounded once (call 411), and the recap's "Bought whole" carries
   what that adds. Rows whose thing is cut for its one place stay whole on
   the line: plates, the roof's bundles, rolls and drip edge on the whole
   roof, the slab's gravel and concrete.
2. **Tape by the roll, screws by the box, compound by the pail, paper by the
   roll** (the same table). For each of "Joint tape", "Board screws", "Joint
   compound" (and their "both sides" rows) and "Underlayment paper": open
   one maker's own page for the product, and order the row by the package
   that page sells (a roll of so many LF, a box of so many lb, a pail of so
   many gal, a roll of so many SF), `Whole ones only` no. The rate of use
   the row has now (0.37 LF/SF, 0.0027 lb/SF, 0.0094 gal/SF) stays the
   figure it is, with its source; the package's size is a second figure
   with its own source (the product, the page, the line read), Assumed.
   Both are to be visible in the row and in `show` of a line; if the table
   cannot hold a rate and a package as two sourced figures (try the
   quantity's formula with a named figure, as "Ice barrier, eaves and
   valleys" does, before saying so), stop and report: do not fold the two
   into one number. Primer and paint stay by the gallon. The made-up prices
   of the sample's price list move to the new units (a roll, a box, a
   pail), made up again.
3. **Ready-mix is ordered by the whole yard** (`crates/world/src/export.rs`,
   `SOLD_WHOLE`): `CY` joins the units sold whole. The sample's "Concrete"
   row (footings and walls) is then asked for whole, once, with `x CY worked
   out`, and "Bought whole" carries it. "Pad concrete" gains the 5 % waste
   the other concrete rows have, Assumed, sourced as theirs is.
4. **A note that many lines share is said once** (the yard's sheet,
   `lens_out_for`): where several lines of a row hold the same note, it is
   written once, followed by its places (`floor: ...` once, not per line;
   `wall 1, wall 2, wall 5: a count is whole` in place of three sentences).
   Notes that differ are each said, as now. In the workbook the Note
   column of the yard's sheet wraps (`crates/sheets`), so that no note is
   cut at the column's edge.

**The demonstration first** (`demos/yard.md`, new section y22, figures by
hand; `demos/yard.sh` beside it): on the assembled sample, by hand from the
lines' areas: gypsum board's sheets worked exact and the whole number asked
for; the same for wall sheathing; tape's rolls, screws' boxes, compound's
pails; concrete's whole yards; and the recap before and after (Material,
"Bought whole", job cost, price), with every difference named row by row.
Red on the program as it stands, then green.

**Tests** (`crates/world/tests/call411d.rs`): d1 a wall's gypsum line is a
fraction and the yard's row is whole and says what was worked out; d2 the
sum of the sample's Material and "Bought whole" for the sheet rows, against
the hand figure; d3 tape, screws and compound each ordered by the package,
both figures and both sources read from a line; d4 `CY` is asked for whole
and a row in LF, SF or lb is not; d5 a note on three lines is written once
with three places and two different notes are both written; d6 the
workbook's Note column of the yard's sheet is set to wrap.

**May touch:** `library/sixteen-divisions.csv`,
`crates/world/src/sample/assembled.rs` (prices only),
`crates/world/src/export.rs` (`SOLD_WHOLE`, the yard's Note), `crates/sheets`
(wrap), the new test, `demos/yard.md`, `demos/yard.sh`, and the expectations
named below.

**Expectations that may move, and only these, each shown by diff with its
hand figure:** the sample's Material, job cost, overhead, profit and price
and its count of rounded rows and "Bought whole" (down by the per-line
rounding of sheets, up or down by the new units' made-up prices: say each
part); the quantity, unit and Note of the rows named in points 1 to 3 where
a test or a demonstration reads them (`call410c.rs`, `call411.rs`,
`call411b.rs`, `yard.sh`, `samplejob.sh`, `unitprice.sh` and their pages);
the starter's count of rows only if point 2 needs a figure's columns and
not a row. The plain sample (`sixteen` without `--assembled`) does not move:
checksum 880d9fd3c364b5f7 and its printed estimate byte for byte.

**Must not change:** what a line marked whole does; `bought_whole`'s rule;
the saved job; any other row of the starter; any test's name; no test
removed or eased. A window demonstration is not run (list those that read a
moved figure).

**Stop and report, changing nothing further, if:** a maker's page cannot be
opened for a package (name what was tried; do not write a size from
memory); the table cannot hold two sourced figures on a row; the plain
sample's checksum moves; a test outside the list fails.

**Hand back:** the diff, the hand figures beside what the program wrote, red
then green, every moved expectation with its line, the runs (through
`tools/quiet.sh`), and what is not right.
