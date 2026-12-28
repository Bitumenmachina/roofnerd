# Contract 538B: a typed quantity keeps its unit; a price list keeps its own word (2026-12-28)

Call 538. Found by the builder's judge on a0682a87
(`record/research/judgment-builder-1228b.md` findings 2, 3, 8, 9 and
the small ones under 13). Reproduce each first. Read
`record/handoff/cloud-builder.md` first.

**Ruled.**
1. **A plain number typed as a quantity is in the line's own unit.**
   `set <thing> quantity 500 --line "Lap siding"` on a line that comes
   out in SF is 500 SF, and the reply says so and says "the price was
   X and is Y" as the other verbs do. A line never changes its unit
   without the unit being typed. The judge's: 500 turned the line to
   EA, $1,015.74 left the price, and the reply named neither.
2. **A row of a price list that carries its own certainty and source
   keeps them.** `import prices` takes a row's "How sure" and "Where
   from" where the row has them; `--status` and `--source` are for the
   rows that have none, and are not asked for where every row has its
   own. The program's own list written out, brought back and written
   out again is the same file, byte for byte (fixed rule: CSV
   round-trips without loss).
3. **The job is taken by what the program calls it**: "the job",
   "job" and its title, in every verb that takes a thing (533G's one
   lookup).
4. **A line is typed in any unit the estimate prints.** LS, hr, day,
   wk, mo, sheet, roll, box, bag, pail, gal, lb, bundle and M are
   measures of a typed line beside LF, SF, SQ, CY and EA; the unit is
   kept as typed and nothing converts one count unit to another. A
   permit is `1 LS`.
5. `labor ... off` on a line that is not Labor says it was not
   switched off ("Permit runner is General conditions: only a Labor
   line is switched off"); "9 lines of 0" says of what.

**Files.** `crates/cli/src/main.rs` (the `set` of a quantity),
`crates/world/src/units.rs` (the typed measure), `crates/world/src/
tables/prices.rs` (the two columns on the way in; 533D's `Fate` is
kept), `crates/world/src/formula.rs` only where a bare number is
given its unit. Not `lines.rs`, `derive.rs`, `pricelist.rs`.

**Checks, red first.** `crates/cli/tests/call538b.rs` and
`demos/typedunit.sh` with its `.md` by hand: the judge's m3 house, 500
typed on the siding line is 500 SF (550 with the 10 % the assembly
carries, at $2.85: $1,567.50) and the reply says the two prices; the
price list out, in and out is byte for byte the first, with one row
Known from "yard quote 114" and one Assumed; `line ... "the job"
Permit "1 LS"` at $450.00 is $450.00 under General conditions; "8 hr"
and "2 sheets" are taken; "3 furlongs" is refused with the units a
line takes.
