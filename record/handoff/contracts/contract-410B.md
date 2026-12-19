# Contract 410B: the finish trades' labor, and ceilings as rows a trade can read (2026-12-19)

Call 410 point 5 (b); findings P1, P3, E1 and part of Y3 of
`record/research/judgment-sample-seats-1219.md`. The sample house has board,
paint, insulation and flooring as material with nobody to put them up: the
recap's labor is the framer's, the carpenter's and the siding man's only. A
room's ceiling is one line, "Ceiling, gypsum board and paint", by the SF, so
the painter's gallons and the yard's sheets leave every ceiling out. One
material row is named for work ("Gypsum board, hung and finished").

**What is built** (`library/sixteen-divisions.csv`, then
`crates/world/src/sample/assembled.rs`).

1. **Walls.** In each of the four outside walls of the starter (lap siding;
   lap siding over a stone wainscot; brick veneer; stucco):
   - the Material row "Gypsum board, hung and finished" is named "Gypsum
     board, inside face"; nothing else of the row moves;
   - three Labor rows are added, each by the hour at `unknown SF/hr`, Unknown,
     "no production rate entered", `$?/hr`, as the starter's other labor rows
     are: "Insulate the wall" on `net_area` (Division 7), "Hang and finish the
     board" on `net_area` (Division 9), "Paint the inside face" on `net_area`
     (Division 9).
   In each of the two partitions (2x4, 2x6): "Hang and finish the board" and
   "Paint both sides", each on `2 * net_area` (Division 9).
2. **Rooms.** In each room assembly that has the row "Ceiling, gypsum board
   and paint" (find them all; say how many), that row is replaced by:
   - "Ceiling board", Material, `floor_area`, waste 10 %, ordered by the sheet
     at 32 SF/sheet, whole ones only as the walls' board is, made of "Gypsum
     board", Division 9;
   - "Ceiling paint, two coats", Material, `floor_area`, ordered by the gal at
     200 SF/gal, whole ones only no, Assumed, the same source words as the
     walls' paint rows, made of "Paint", Division 9;
   - "Hang and finish the ceiling", Labor, `floor_area`, `unknown SF/hr`;
   - "Paint the ceiling", Labor, `floor_area`, `unknown SF/hr`.
   A room's ceiling is taken as flat and as large as its floor: the two
   material rows say so where a row says what its quantity rests on, if the
   table has a place for it (if it has none, say so in the hand-back; do not
   add a column).
3. **Floors of rooms.** Each room assembly with a flooring Material row
   (hardwood, tile, and any other the starter has) gains a Labor row "Lay the
   flooring" on `floor_area`, `unknown SF/hr`, in the flooring's Division.
   "Kitchen" gains "Set the cabinets and tops", Labor, quantity 1,
   `unknown hr/EA`, Division 6.
4. **The sample house** (`buildos sixteen <file> --assembled`) gives each new
   labor row a made-up production rate and wage the way it gives the others
   (round numbers, marked as the sample's own, Assumed), and prices the
   ceilings from the prices it already has for "Gypsum board" and "Paint". The
   made-up price by the SF for the old ceiling line comes out.
5. `docs/divisions/README.md`: its lists of the starter's rows are brought to
   the library as it then is (they are behind it today: 119 rows on the page,
   208 in the library). `docs/using.md` where it counts the starter's rows.

**The worker may touch**: `library/sixteen-divisions.csv`,
`crates/world/src/sample/assembled.rs`, the two pages named, the tests and
demonstrations whose expectations move by points 1 to 4. No change under
`crates/world/src/building*`, `editing*`, `lines.rs`, `derive.rs`, `view.rs`
or `export.rs`: this contract adds rows, it does not change how a row is
worked. If a row cannot be written without such a change, stop and say so.

**Must not change**: how any quantity is worked, any existing row but the
ones named, the plain `sixteen` house and its checksum 880d9fd3c364b5f7, the
house and sample checksums 142cf01e4b86939d and 6b0eb1955d4381e6, any file
format, any gate. No test is removed, renamed or made easier. An expectation
moves only where it holds a count of the starter's rows or assemblies, the
name of the board row, a ceiling line, a labor figure of the sample, or a
total those move: each is listed, file and line, before and after, with the
point of this contract that moves it.

**Order.** First `demos/samplejob.md` gains a round, figures by hand: for one
outside wall, one partition, one room with hardwood and the bath, each new
line's quantity, hours and dollars; the ceilings' sheets and gallons room by
room and their totals; the yard's sheet's paint and board totals before and
after; the recap's Material, Labor, hours, job cost, overhead, profit and
price before and after, to the cent, the price as its three printed rows
added. Then the points in `demos/samplejob.sh` and `demos/starterrows.sh` and
a test `crates/world/tests/call410b.rs`, red on the program as it is. Then the
rows. Then, through `tools/quiet.sh` only: `cargo test -p buildos-world -p
buildos`, and `demos/samplejob.sh`, `starterrows.sh`, `yard.sh`, `library.sh`,
`madeof.sh`, `gable.sh`, `pricedas.sh`, `pricedas2.sh`, `database.sh`,
`trim.sh`, `itemcost.sh`, `framing.sh`, `joists.sh`, `shingle.sh`,
`foundation.sh`, `judged-1125.sh`, `mends1.sh` each run and read (the last
several hold counts and ids that shift when rows are added).

**The machine is shared.** No cargo command but through `tools/quiet.sh`; no
window demonstration is run by the worker (`demos/pricew.sh` holds the count
of assemblies and a line's name: list what it must move to and the lead runs
it); the window lock and the files beside it are not touched by hand; the
worker's own build folder only.

**Hand back**: the diff, the hand figures beside what the program said, each
run and its result, the list of moved expectations, what is not right. Notes
written as the work goes, in the notes folder named when the contract is
issued. No commit, no push.
