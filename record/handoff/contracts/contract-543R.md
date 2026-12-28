# Contract 543R: an assembly library brought in and brought back (2026-12-28)

Call 543. Found on dd061aa7 by the imports judge
(`record/research/judgment-imports-1228d.md` findings 11 to 16).
Reproduce each first. Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **Headings are found by name, in any order.** Today the library
   must carry the program's 28 headings in order, and a renamed or
   moved column is refused with the whole list. Ruled: each heading
   is found by its name wherever it stands; the six a line cannot be
   without (the assembly, what it goes on, the line, its cost type,
   its quantity, its unit cost) must be there, and a missing one is
   named with what its cells hold and an example; every other column
   may be absent, and what it would have said is Unknown or, for how
   sure a figure is, Assumed with the file as its source, said once
   for the file. A column the program has no place for is said as
   not read, by name. A builder's own sheet ("Assembly, Part,
   Quantity, Unit, Waste %, Unit Cost, Labor") is then refused for
   exactly what it lacks, not for its shape: the program does not
   guess what a quantity is per.
2. **A percentage is read as people write it.** "10%", a workbook's
   0.10 shown as 10%, and 10 are all ten percent of waste; a
   workbook cell's own number format is read to tell 0.10 the
   percent from 0.10 the figure.
3. **A blank needs no certainty.** An empty cost code with an empty
   "how sure" is no code, not a fault.
4. **A money cell typed as a number says what to do.** A workbook
   cell 0.55 shown "$0.55" under "Unit cost": the unit is taken from
   the line's own unit where the quantity gives one, and where it
   cannot be, the refusal says to write it "$0.55/SF".
5. **A fault is printed on its own row.** A labor line priced by the
   LF, or a unit that does not match, is said against every row of
   the assembly. It is said once, on the row that has it, in a
   builder's words with no command in it but the one to type.
6. **A changed library comes back.** Export, raise a waste from 10
   to 20, import: "the job already has an assembly called ... and it
   is not the same: it was left as it is". Ruled: the reply says
   what differs (the line and the two figures) and that `--change`
   takes the file's; with `--change` the job's assembly is replaced,
   everything priced by it is worked again, and the reply gives the
   price before and after. Without it, as today.

**Files.** `crates/world/src/tables/assemblies.rs`,
`crates/sheets/` only to read a cell's number format,
`crates/cli/src/tables_cmd.rs` for `--change` on `import assemblies`
and its usage line (another contract is in this file where a bid's
reply is printed). Not `tables/prices.rs`, `tables/prior.rs`,
`library/`, `lines.rs`.

**Checks, red first.** `crates/world/tests/call543r.rs` and
`demos/libraryback.sh` with `demos/libraryback.md` worked by hand:
the program's own export with its columns shuffled and three
dropped (taken, the dropped ones said); the judge's three-line wall
assembly with only the six needed columns, applied to a 20 ft x 9
ft wall with a 3 x 7 door (drywall (180 - 21) x 1.10 = 174.90 SF x
$0.55 = $96.20; studs; the sub at 20 LF x $12.00; $407.09); the
builder's own seven headings (refused, naming what it lacks); "10%"
three ways; the blank cost code; the faults each on its own row;
the waste raised and brought back with and without `--change` (the
price before and after by hand). The round trip of the assembled
sample's 298 rows is still row for row the same. The two samples
save byte for byte as before; `library/` is not touched.
