# Contract 399D: the sample whole house made the way a job is made (model, command line)

Read first: `CLAUDE.md`; `record/DECISIONS.md` calls 396 (point 3) and 399 only;
`record/research/seats-1218-B.md` (the supplier's seat, and "How the two differ");
`demos/yard.md` and `demos/yard.sh` (the road a yard's sheet takes on a small job);
`crates/world/src/sample.rs` (`house`, `house_priced`).

**What is wanted.** `plumbline sixteen <file> --assembled` writes the same house as
`plumbline sixteen <file>` (the same levels, walls, openings, floors, rooms, roof,
runs, fixtures and equipment, from `sample::house()`), priced the way a job is
priced since call 384: the starter's assemblies brought in (`import assemblies ...
starter`'s road), each type, kind or thing priced as the starter assembly that fits
it by the same verbs a person uses (`priced_as`), and a made-up price list behind
the lines: materials with prices, labor lines with a production rate and a labor
rate. Then, on that house: the price list is not empty; the recap has Labor with
hours and dollars; the yard's sheet lists what a yard sells, in the units it sells
them by; a yard's prices typed on that sheet come back and price the job.

**Decided by the lead (do not reopen; say in your notes if one cannot be held).**
1. A flag on the verb, no new verb. With no flag, `sixteen` is byte for byte what it
   is (880d9fd3c364b5f7). The flag is the road by which `sixteen` is later switched,
   in a call of its own.
2. The prices are made up and say so, and they come in the way a job's do. Three
   made-up yards ("Cedar Flats Lumber (made up)", "Harlow Building Supply (made
   up)", "North Fork Millwork (made up)") quote the framing lumber, the sheathing
   and the gypsum board, so that three suppliers stand side by side on those; one
   of them quotes the siding and the trim. A yard's quote is Known, sourced to that
   yard's made-up price list. Every other material price, every labor rate and every
   production rate is the estimator's own, made up: **Assumed**, source "made-up
   price book". No price is a real one: invent each (CLAUDE.md, the fixed rules).
3. Where the starter has no assembly for a thing in the house (the stone wainscot
   and the corner boards may be such), the thing keeps the lines `house_priced`
   gives it, priced by themselves, and your notes list each one. The starter's
   table (`library/sixteen-divisions.csv`) is not changed in this contract.
4. The house's shape is not changed: a fixture whose run ends inside it stays as it
   is (a later piece).
5. The sample's made-up prices live in the sample's own code or in one table beside
   it under `crates/world/src/` (not in `library/`: the program ships no prices, Q41).

You may touch: `crates/world/src/sample.rs` and new files beside it for this house;
`crates/cli/src/main.rs` (the flag and its words in `usage`); new
`crates/world/tests/call399.rs`; new `demos/samplejob.md` and `demos/samplejob.sh`;
`demos/README.md` (one row); `docs/PORTMAP.md` only if a public item of `building*`
or `editing*` is added (none should be). Nothing of `crates/app`. No other file.

What does not change: `plumbline sixteen` with no flag, `plumbline house`,
`plumbline sample`, byte for byte; any quantity the model works out; the saved
form of a job; any test, gate or demonstration's expectation (if one must move,
stop and write it in your notes: do not move it); no arithmetic is added outside
the model (the sample only calls the verbs a person uses).

Order.
1. `demos/samplejob.md` first, with the figures worked by hand: for one outside
   wall of the ground level and one partition, every line the assembly gives
   (quantity from the wall's own size, waste, what is ordered, the made-up price,
   the amount), the wall's total, and the labor line's hours and dollars; the yard's
   sheet's rows for those materials summed over the house for two materials; five
   prices to type and what each moves the material total by. Write the list
   `thing or type -> assembly` and the list of made-up prices to your notes file
   before building, and go on: the lead reads both at hand-back.
2. `demos/samplejob.sh` and `crates/world/tests/call399.rs`, red on the program as
   it is.
3. The house. Then green.

`demos/samplejob.sh` checks, on `sixteen --assembled`: the price list is not empty
and names every material a Material line is made of; no Material line of an
assembly is priced by itself; the recap's Labor has hours and dollars; the figures
of the two hand-worked walls; `export supplier` gives rows in bought units with no
row of 0; five prices typed into that sheet (openpyxl, as `yard.sh` does) and
`import prices` says "set: 5" and "not used: 0", and the material total moves by
the hand-worked amount; the three yards stand side by side on a framing material;
`estimate` marks an Assumed amount with its mark and a Known one with none;
`sixteen` with no flag is still 880d9fd3c364b5f7.

Every cargo command through `tools/quiet.sh`, with `CARGO_INCREMENTAL=0
CARGO_PROFILE_DEV_DEBUG=0`. Build only `-p plumbline-world -p plumbline` (the window
is not needed). A window run is going on this machine: your builds wait for its
gaps, and that is right. No commit, no push. Notes as you go in the notes file your
brief names. Hand back: files changed; tests added; any existing test or
expectation changed (there should be none); each run's result line or "not run";
the two lists; the job's price and its recap; what is not right.
