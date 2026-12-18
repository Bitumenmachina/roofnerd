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


## Second part: contract 319T-fix (call 326, points 8 to 10), handed back 2026-12-12

In the worker's copy, at 835c8a6 plus its files; every crate's root touched
before its first build into the lent build folder.

**Changed.** `crates/world/src/trim/lay.rs`: `named_size` gives way to
`written_sizes`, every size in the line's words in the order written, each
with its drawn size where it has one. A size with feet after its second
figure ("ft", "feet", "foot", or the mark ' and not '') is not listed. A
size not drawn is listed only where its first figure is more than 0 and at
most 4 (a fraction counts) and its second a whole number from 1 to 12. The
first drawn size is drawn as before; any other drawn size is said at the
end, "; the line also names 5/4x6"; where none is drawn the first written
says "1x2 is not a size this draws" in place of "the line names no size".
The table of drawn sizes is not added to. `crates/world/tests/call319.rs`:
three tests appended (55 lines added, none removed).
`demos/structure-takeoff.sh`: points 8 to 10 appended (49 lines added, none
removed), each a corner-board line that also holds its price at 18.00 LF
and $72.00.

**Red, then green.** On the program of 835c8a6: point 8 drew "2 x 4 ft
panel" as 2x4; point 9 said nothing of the second size; point 10 said "the
line names no size". With the mend the script passes whole, points 1 to 7
as they were.

**Its checks.** Tests of the model and the command line: 907 passed, 1
failed (the "3 x 6" line, left for the lead: call 328). `sixteen-trim.sh`
and `trim.sh` pass. The sample house's takeoff, estimate and trim pieces
are the same to the byte as from the program of before.

**Seen and not touched.** A fraction after the x is read by its whole part
("1 x 5/4" draws as 1x5, "2 x 3/4" as 2x3), as the program of before did.
"1 x 6 in" is read as 1x6, as ruled. A size already drawn is not repeated
in "also names".

## Third part: contract 319T2 (call 330, the page's points 11 to 14), handed back 2026-12-12

All four points red on the programs of before (c9e9435) and green after;
no expectation moved, the one the contract allowed included (no test held
"1 x 5/4" as a drawn size).

**Changed**: `crates/world/src/trim/lay.rs` (`written_sizes`: "by" with a
space each side is the sign between two figures; a figure with more written
on it is no size (a point or a slash and a digit after the second figure, a
space or a hyphen and a fraction after it, a digit and a point straight
before the first); the prime and the curled single mark are feet, as `'`
is, and two of one mark together are not. `size_for` with a new
`also_names`: every other size written is said after "; the line also
names", drawn or not, in the order written, each once; where none is drawn
the first is "... is not a size this draws" and the others end the
source). `crates/world/tests/call319.rs`: four tests added, none changed.
`demos/structure-takeoff.sh`: points 11 to 14 added, points 1 to 10 as they
were.

**The worker's run**: the model's and the command line's tests, 915 passed,
none failed; `structure-takeoff.sh`, `sixteen-trim.sh`, `trim.sh` pass;
every line of points 11 to 14 also holds 18.00 LF and $72.00; the sample
house's `takeoff`, `estimate` and `trim --pieces` the same to the byte.

**Seen and not touched**: "1by6" with no spaces is not read (the ruling
asks for spaces); the curled mark is also an apostrophe, so "1x6’s" reads
as feet and names no size.
