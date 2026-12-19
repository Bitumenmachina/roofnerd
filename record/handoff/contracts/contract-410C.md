# Contract 410C: the roof's members and ice barrier, waste where an estimator puts it, and what a finisher buys beside the board (2026-12-19)

Call 410 point 5 (c) and call 414 (findings F2, R3, E4 of
`record/research/judgment-sample-seats-1219.md`; B4, B6, B7 of
`record/research/judgment-finish-1219.md`). The sources are in
`record/research/survey-roof-finish-1219.md`: read it first; every rate below is
from it, and a row's "where from" says the page in a few words and says
"extract" where the survey says extract only.

**What is built** (`library/sixteen-divisions.csv`, then
`crates/world/src/sample/assembled.rs`). Rows only: no row needs a figure the
model does not already work out.

1. **A ridge of wood.** New assembly "Ridge, board and cap" (goes on a
   ridge): "Ridge board, 2x10", Material, `true_length`, LF, made of "Ridge
   board, 2x10", Division 6; and "Ridge cap and vent" as "Ridge, steel beam
   and cap" has it. The steel assembly stays in the starter. **The sample's
   ridge is priced as the new one** (a 12 ft ridge on a hip roof of 2x8
   rafters carries no steel beam). The size is Assumed: the code's sentence
   (IRC R802.3, an extract) asks a ridge board not less in depth than the cut
   end of the rafter.
2. **Hips framed.** New assembly "Hip, rafter and cap" (goes on a hip): "Hip
   rafter, 2x10", Material, `true_length`, LF, made of "Hip rafter, 2x10",
   Division 6, the same sentence of the code; and "Hip cap" as the assembly
   "Hip cap" has it. "Hip cap" stays. The sample's four hips are priced as the
   new one.
3. **Ice barrier at the eave.** The assembly "Gutter" (goes on an eave) gains
   "Ice barrier at the eave", Material, `true_length * ice_width` with the
   figure `ice_width = 3 ft`, Assumed (IRC R905.1.2 as Fine Homebuilding
   quotes it: to not less than 24 in inside the exterior wall line; one 36 in
   course where the overhang is 12 in), ordered by the roll at 174.69
   SF/roll, whole ones only no, Assumed (TAMKO Moisture Guard Plus data
   sheet: "Roll Coverage 174.69 sq. ft."), made of "Ice barrier", Division 7.
4. **Waste.** "Hardwood flooring" rows: 5 %, Assumed (AHF/Bruce solid strip
   installation instructions: "5% must be added ... for cutting and grading
   allowance"). "Tile flooring" rows: 10 %, Assumed, and its "where from"
   says it is a maker's guidance read from a search extract, not opened.
   "Concrete, 4 in slab": 5 %, Assumed (NRMCA CIP 31: "4% to 10% more than an
   estimate calculated from the plan dimensions"; the starter's "Slab on
   grade, by its thickness" already carries 5). Subfloor and roof sheathing
   stay as they are (whole sheets a floor or a plane; the survey found no
   published allowance) .
5. **What a finisher buys beside the board.** On every row of board (the four
   outside walls' "Gypsum board, inside face", the two partitions' "Gypsum
   board, both sides", the four rooms' "Ceiling board"), on the same
   quantity as that row, three Material rows, Division 9, each Assumed and
   sourced to USG's fastener, compound and tape table (per 1,000 SF of
   board: 9.4 gal of lightweight ready-mixed compound, 370 ft of tape, 2.7 lb
   of screws):
   - "Joint compound", ordered by the gal at `0.0094 gal/SF`, whole ones
     only no, made of "Joint compound";
   - "Joint tape", ordered by the LF at `0.37 LF/SF`, made of "Joint tape";
   - "Board screws", ordered by the lb at `0.0027 lb/SF`, made of "Board
     screws".
   (The order column takes a rate that multiplies, as `1.25 lb/SF` does on
   the footing's bars: follow that row's form.) Where a wall's or ceiling's
   name needs it to tell the rows apart, the partition's say "both sides".
6. **Primer.** Beside every paint row (the walls', the partitions', the
   ceilings'), on the same quantity: "Primer, one coat", Material, ordered by
   the gal at 350 SF/gal, whole ones only no, Assumed (Benjamin Moore Ultra
   Spec 500 Interior Latex Primer N534 technical data sheet: "Spread Rate Per
   Gallon 350 - 400 Sq. Ft."; the low end), made of "Primer", Division 9. The
   paint rows keep their names and their 200 SF/gal: two finish coats.
7. **Tile's setting materials.** Beside each "Tile flooring" row, on
   `floor_area`: "Thinset mortar", ordered by the bag at 85 SF/bag (Custom
   Building Products VersaBond sell sheet: 85 to 95 SF a 50 lb bag at a 1/4
   in square notch; the low end; the tile's size decides), and "Grout",
   ordered by the bag at 177 SF/bag (the same maker's grout card: 12 by 12
   tile at a 1/4 in joint, 25 lb bag; the tile and the joint decide), each
   whole ones only no, Assumed, Division 9.
8. **Paper under nailed hardwood.** Beside each "Hardwood flooring" row:
   "Underlayment paper", Material, `floor_area`, by the SF (the NWFA's guide
   asks #15 or #30 felt or kraft paper lapped; the survey found no roll size:
   the row is by the SF and says so), Assumed, Division 9.
9. **The sample house** prices each new material from a made-up price in its
   own price book, round, Assumed, as it does the others, and uses the new
   ridge and hip assemblies. No labor row is added by this contract.
10. `docs/divisions/README.md` and `docs/using.md`: the lists and counts of
    the starter's rows brought to the library, **each note of a call or a
    code section that the page's rows carry today kept**.

**The worker may touch**: `library/sixteen-divisions.csv`,
`crates/world/src/sample/assembled.rs`, the two pages, and the tests and
demonstrations whose expectations move by points 1 to 9. Nothing under
`crates/world/src/building*`, `editing*`, `lines.rs`, `derive.rs`, `view.rs`,
`export.rs`, `tables*`. If a row cannot be written without such a change
(for example if the order column will not take a rate this small), stop and
say so with the row.

**Must not change**: how any quantity is worked; any existing row but the
waste of the rows named in point 4 and the ridge and hips the sample is
priced as; the plain `sixteen` house (880d9fd3c364b5f7) and its printed
estimate; the house and sample checksums 142cf01e4b86939d and
6b0eb1955d4381e6; any file format; any gate. No test is removed, renamed or
made easier. An expectation moves only where it holds a count of the
starter's rows or assemblies or materials, a line or a total of the sample
that points 1 to 9 move, or a checksum of a job that carries the starter:
each is listed, file and line, before and after, with the point that moves
it.

**Order.** First `demos/samplejob.md` gains a round, by hand from the
program's own figures before the change: the ridge and the four hips (their
lengths, the lines before and after); the eaves' ice barrier (each eave's
length, the SF, the share of a roll); the three waste rows on one room of
each floor kind and on the slab, and their totals; compound, tape, screws
and primer for one outside wall, one partition and one ceiling, and their
totals on the yard's sheet; thinset, grout and paper for the rooms that have
them; the recap's Material, job cost, overhead, profit and price before and
after, to the cent, the price as its three printed rows added. Then the
points in `demos/samplejob.sh` and `demos/starterrows.sh` and a test
`crates/world/tests/call410c.rs`, red on the program as it is. Then the rows.
Then, through `tools/quiet.sh` only: `cargo test -p buildos-world -p buildos`
with `--no-fail-fast`, and the demonstrations contract 410B's hand-back
lists as passing after it (its notes are in
`/tmp/claude-0/s/966883648747/scratchpad/w410b-notes/notes.md`), with
`unitprice.sh` and `drywall.sh`, each run and read.

**The machine is shared.** No cargo command but through `tools/quiet.sh`; no
window demonstration is run by the worker (list what `demos/pricew.sh` and
any other window demonstration must move to; the lead runs them); the window
lock and the files beside it are not touched by hand; the worker's own build
folder only, rebuilt before anything is called red or green.

**Hand back**: the diff, the hand figures beside what the program said, each
run and its result, the list of moved expectations, what is not right. Notes
written as the work goes, in the notes folder named when the contract is
issued. No commit, no push.
