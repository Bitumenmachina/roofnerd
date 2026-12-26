# Contract 493H: mounting heights are the builder's table (2026-12-26)

Call 493, point 2. Contract 490D1b hangs a panelboard with its top 6 ft
up, from `library/mounting-heights.csv`, which ships inside the program
(`crates/world/src/tables/mounting.rs`). A builder cannot see the
table, change a height or add a row, and it is in no workbook: it
fails call 220's second test ("every table of the program is theirs,
in the open, written out and brought back whole").

Read `record/handoff/cloud-builder.md` first, then call 464 part B and
contract 464L in `record/DECISIONS.md` (crew rates: the table this one
is to be kept, saved, written out and brought back exactly as), and
`crates/world/src/crews.rs`, `tables/crew_rates.rs`, `database.rs`,
`file.rs` (search `K_CREW_RATES`), `tables/mounting.rs`.

The table, fixed by the lead:

- Its tab in the workbook of tables is **"Mounting heights"**, written
  after "Crew rates". Its headings are the file's: `Drawn as`, `Hangs`,
  `How sure`, `Where from`. A row is one kind of thing (the word a
  thing is drawn by) and where it hangs, written as the file writes it
  ("top 6 ft up"); if a second way to hang is needed ("center 4 ft
  up", "bottom 1 ft 6 in up") say so in your notes and build only what
  a row of the starter needs.
- The job keeps its own rows under the saved key `pl::mounting`, as
  crew rates are kept under `pl::crew_rates`. **A job that has never
  changed a height saves as it always did**: the key is written only
  when the job's rows differ from the starter's. An old job opens with
  the starter's rows.
- `hung` reads the job's rows, then the starter's. A height a builder
  enters arrives as he says it (Known or Assumed, with his source); a
  row with no source is refused in one line, as a crew rate is.
- A thing already set down keeps its height when the table changes; a
  thing set down after it takes the new one. Say so in the message
  that the table was brought in ("3 heights read; things already set
  keep theirs").

1. The table is in the job: `mounting_heights_out`, `_in`, the tab
   written and read by `database.rs`; `buildos tables` (or the verb
   that lists the job's tables: find it) names it.
2. The window's list of tables (where Crew rates is offered, if it
   is) offers it the same way; if crew rates are not yet in the window
   (464W piece W3 is not built), say so and stop at the command line.
3. `docs/SPEC.md`: the key's row. `docs/divisions/README.md` or the
   database's page: one line.
4. Starter rows added, each Assumed with its source, only where a
   published rule or a maker's sheet gives the height and you have
   read it (search; give the source in the row): a receptacle, a
   switch, a thermostat, a wall cabinet's bottom over a counter, a
   vanity light. Where you find no published height, add no row.
   A thing set down in the plain sample must not move: the sample is
   4ef18e97639121c1 and stays; if a new row would move a thing of the
   sample, leave the row out and say which.

**Files:** `crates/world/src/tables/mounting.rs`, `tables.rs`,
`database.rs`, `file.rs` (the one key), `crates/cli/src/tables_cmd.rs`
only if the verb lists tabs by hand, `library/mounting-heights.csv`,
`docs/SPEC.md`, tests beside crew rates' (`grep -rln crew_rates
crates/*/tests`), `demos/database.sh` and `.md`, a new
`demos/mounting.md`/`.sh` written first with its figures by hand.

**Checks:** tests red first: out and back whole; an old job; a job
that changed one height saves the key and one that did not does not;
a thing set after a change hangs at the new height and one set before
keeps its own; a row with no source refused. `cargo test -p
buildos-world -p buildos -p buildos-files -p buildos-sheets`;
`tools/check.sh`; call 430's list if a starter row is added (it is a
table's row, not an assembly's: say what you ran).

**Does not move:** the plain sample, any estimate, clash list or
verify list; the six tabs and crew rates' tab.

**Hand back** `493H.diff`, `493H.md` (`Hand-back, not applied: contract
493H`): what you ran; each starter row with its source; then ten lines
to the lead.
