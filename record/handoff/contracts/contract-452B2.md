# Contract 452B2: the starter's waste, and two rows that read as one (2026-12-25)

Contract 452B, issued again on the tip, with one fault a join found added.
Read `record/handoff/cloud-builder.md` first, then `contract-452B.md`: its
table of rows, wastes and sources stands word for word and is not repeated
here. Base: the branch tip once it holds the commits "starter rows by size,
rows of nothing (464X)", "labor by crew, in the job's database (464L)" and
"forms are priced once". Every price and quantity you use is made up.

## 1. The waste (452B, as written)

Build 452B's table on that tip. The starter has moved since 452B was
written: its rows are found by size (464X), 56 labor rows carry a
production rate (464L), poured walls and pads have "Place the ... concrete"
(call 483). None of that changes 452B's rows; where a row 452B names is
now two rows by size, both take the waste.

## 2. Two rows of one assembly are never one name

Found on the tip: "Interior partition, 2x4" and "Interior partition, 2x6"
each have a Material row "Paint, both sides" and a Labor row "Paint both
sides". The program's rule for one name (`same_name`, in the model's
checks: search for it) reads them as one, so a database that changes the
labor row is read against the material row ("Cost type Material becomes
Labor") and the change does not reach priced walls.

- Ruled (wording is the lead's): the Material row is "Interior paint, both
  sides"; the Labor row is "Paint the partition". A labor row says the
  work, verb first, as "Frame the ceiling" and "Place the wall concrete"
  do; a material row says the thing.
- Write the check first, red: over every assembly of the starter, no two
  rows are one name to `same_name`. If it finds others, rename them by the
  same rule, list each old > new in your notes, and say so.
- A job saved before the rename still opens and its lines keep their
  prices: say how (the rows of a saved job are its own) and prove it with
  one test on a job written by the tip.
- The window's and the command line's messages when two rows of a brought
  database ARE one name stay as they are; do not loosen `same_name`.

## What follows, and is moved by this contract

Every figure resting on a row that takes a waste, and every expectation
that names one of the two paint rows. Work each moved figure by hand and
list it old > new. Run the three standing lists of
`record/handoff/README.md` (calls 426, 430, 439): the printed estimate's
checksums, the counts of starter rows, the orders read off a line. Plain
`sixteen` is not built from the starter: if its job file's mark
(945f47204b9a39b0, or what the tip's notes give) moves, stop and say why.

## May touch

`library/sixteen-divisions.csv`; the model's starter tables and their
tests; `crates/world/src/assembled.rs` only where a row's name or waste is
written out; demonstrations and tests holding a moved figure or name;
`docs/divisions/README.md` where it names a row. No file format, no rule
of the model, no meaning of a column.

## Done when

The red check is green; `cargo test` of world, cli, sheets, files and the
window crate pass with none red; every command-line demonstration passes;
the four gates pass. Hand back `452B2.diff` and `452B2.md` (first line
`Hand-back, not applied: contract 452B2`): each row and its waste, each
rename, each figure old > new with its hand working, the list 452B asks
for of rows by area or length still without a waste, what you did not run.
