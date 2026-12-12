# Worker's report: contract 319T (posts, beams and pad footings in the takeoff; "5/4 x 6" read)

Handed back 2026-12-12 as text by the worker (Opus) and written here by the
lead the turn it was ruled. The worker's results are its own; the lead's run
is in `DECISIONS.md` call 324.

## What it changed

Six files, in its own copy of the branch at 2249871:
`crates/world/src/building/takeoffs.rs` (a level's sums gain the pads'
concrete, the count of posts, the beams' length, and each three ways where
work is marked), `crates/cli/src/money.rs` (the takeoff's four lines),
`crates/world/src/trim/lay.rs` (a lumber size written with spaces round the
x), new `crates/world/tests/call319.rs` (5 tests), new
`demos/structure-takeoff.sh`, and its line in `README.md`.

## What it ran, by its own account

- `cargo test --no-fail-fast -p plumbline-world -p plumbline`: 903 passed, 0
  failed, 90 suites (call319 5 of 5, call184t 12 of 12).
- `cargo build -p plumbline-app`: built.
- Demonstrations `structure-takeoff`, `structure`, `found`, `foundation`,
  `lists`, `trim`, `gable`, `sixteen-trim`: each passed.
- The three gates passed; `tools/portmap.sh` passed at 477 public items (no
  new public item: fields only).
- Seen red first on the programs of before, at points 1 and 6 of the page.
- No expectation that was there moved. The sample house's job
  (880d9fd3c364b5f7), its takeoff, estimate and CSV are byte for byte.
  `trim --pieces` changed as meant: 68 casing pieces "5/4x4" and 16
  corner-board pieces "5/4x6" now carry their size.

One run of its tests failed five of `makerdwg.rs` before it rebuilt: its
copy and the lead's were building into one folder (the rule now in
`CLAUDE.md`). After touching its crate roots and rebuilding, all passed.

## Its five points for the lead

1. No entry at the command line says a pad's thickness is not known: the
   script's point 4 writes it into a copy of the job file, and the program
   says of that copy "figures in the file do not agree with what is drawn".
2. The page's point 4 says the pads' line names what it leaves out "as the
   strip footing's line does"; the strip footing's line says how many are
   missing and names none. The worker named the pad on the new line only.
3. The page's 0.6667 CY at point 5 is not the model's figure: each pad's
   volume is held at 0.3333 CY, the two are 0.6666, shown 0.67. Its two new
   tests compared within 0.001 and checked the shown "0.67".
4. A size written "5/4 x 6" is quoted back in the short form "5/4x6".
5. The script holds three checksum beginnings (the job, its takeoff, its
   estimate), the last two taken with the programs of before.
