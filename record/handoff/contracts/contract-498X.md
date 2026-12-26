# Contract 498X: out of the window and into it, everything the command line has (2026-12-26)

The fixed rule: "Everything that can be written out can be written out
from the window", and call 220's second test: "is every table of the
program theirs, in the open, written out and brought back whole".
Today the window's Export has ten rows and its Import ten
(`demos/vocab1w.sh`, `IMPORT` and `EXPORT`), and the command line
writes and reads more: the whole database as one workbook, each table
alone, the field's sheet, a bid request and a bid back, a party's page
and a party's copy back, an order, the plan set. Deliverable item 8
stands at "not all from the window".

Read `record/handoff/cloud-builder.md` first, then calls 220, 223,
234, 242, 247, 449, 474 and 497 in `record/DECISIONS.md`,
`crates/files/src/write.rs` (`Out`, `write`), `bring.rs` (`bring`),
`kind.rs` (`Kind`, `answers`), and in the window `crates/app/src/
bring.rs` (the `Handed` rows and how one is written out; how a file
picked from the list is brought in and said).

**What is built.**

1. *A table of every kind, one place.* For each thing the command
   line writes out (`buildos` alone lists the verbs; `export`, `bid`,
   `page`, `order`, `plan-set`, `field-sheet` and what `usage` names
   beside them) and each kind it brings in (`Kind`), the page of the
   demonstration has a row: the command line's word, whether the
   window has it today, and the row it gets. Nothing is left without
   a row; a kind that stays out of the window says why in the page
   and in your notes (the lead rules it).

2. *Export.* Each kind missing from the window gets a row that calls
   the same function the command line calls, through `crates/files`,
   never a second writer. A kind `crates/files` does not write yet
   (the bid request, a party's page, an order, the plan set) is moved
   behind it first, the command line then calling that, with its
   output byte for byte what it was (a test holds each). Where the
   command line asks for something more (which sub, which party,
   which level), the window asks for it by a pick from a list of what
   the job has, never by typing a path or a key.

3. *Import.* The same for what comes in: the whole database, each
   table alone, the field's sheet filled in, measured marks, a bid
   back, a party's copy back. A file is picked from the list; what it
   is said to be is `kind::answers`' answer, and where a file can be
   two things the window asks which, in the words `said.rs` has. What
   was brought in, what was left out and why is said as the command
   line says it, cut to the window's one line with the rest under
   More.

4. *The two sheets stay quiet* (`docs/VISUAL.md` section G). Export
   and Import each open on the few rows a person needs first and the
   rest one step away, under heads a builder would use. The lead's
   choice of heads, to be confirmed against `docs/VOCABULARY.md` and
   the word surveys in `record/research/` before use and changed
   where they say otherwise: **Estimate**, **Reports**, **Model**,
   **Field**, **Bids**, **Database**. Every row that is there today
   keeps its name on the map (scripts click them); a head that is
   shut has a `way` row so the kit's `on` opens it (`clusters::ways`).

**Decided by the lead (call 498), so the scripts may move:**
`demos/vocab1w.sh`'s `IMPORT` and `EXPORT` lists grow by the rows this
contract adds, in the order the sheets show them, and gain the heads;
no row there today is renamed or removed. Any other expectation that
would move is not moved: say it in your notes.

Files: `crates/files/src/` (the kinds moved behind it), `crates/cli/
src/` (only to call them there), `crates/app/src/bring.rs`,
`crates/app/src/model.rs` (the `Bring` kinds), `crates/app/src/
clusters.rs` (the two sheets and their ways only), tests beside each,
`demos/vocab1w.sh` as above, and a new window demonstration
`demos/outinw.md` and `.sh`, its page first: from the sample job,
every Export row written to a file and each file checked as the
command line's own demonstration checks it (the same bytes as the
command line writes, by `cmp`, where the output has no date in it);
then, on an empty job, every Import row brought in from those files
and the job compared with the one they came from (`buildos check`,
the estimate's and the database's checksums).

Rules: no quantity, price, total or file format moves; no test is
removed, renamed or eased; nothing typed where a file lies; no word a
builder would not say. Other builders are in `panels.rs`, `tools.rs`,
`sheet.rs`: keep out of them; `clusters.rs` is shared, so keep to the
two sheets and say which lines.

Checks before the hand-back: the tests of the crates touched; every
command-line demonstration that holds a checksum of a written file
(`grep -l sha256 demos/*.sh`); `tools/window-run.sh outinw vocab1w
bringw`, then `waysw quietw screensw`, nothing built beside them; the
pictures of both sheets read from the builder's, the supplier's and
the subcontractor's seats; the four gates.
