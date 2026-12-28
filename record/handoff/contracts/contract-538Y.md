# Contract 538Y: a yard can fill the sheet it is sent (2026-12-28)

Call 538. Contract 538C is joined (call 541); this is held, with every
other new piece, until the joined commit is accepted (call 512). Found
by the supplier's judge on a0682a87
(`record/research/judgment-supplier-1228b.md` F4, F7 and F9).
Reproduce each first on `sixteen --assembled`. Read
`record/handoff/cloud-builder.md` first. Contracts 533D and 538C stand.

**Ruled.**
1. **A thing bought by the roll, the pail, the bag or the box says
   its size on the sheet**, from the row the program already has
   (`library/sixteen-divisions.csv`: a 900 SF roll, a 4.5 gal pail, a
   250 ft roll): "Weather barrier, 9 ft x 100 ft roll (900 SF), 3".
   Where the program has no size it says "size not said" and the row
   is Assumed, never a bare count.
2. **Lumber is asked in sticks of a length.** Headers, sills, rim
   joists, hips and joists are rows by nominal length with a count
   ("Joist, 2x10, 16 ft, 32"), from the cut list the program has; a
   piece longer than stock is its own row and says so. A stud row
   says the stud's own length (a precut for the wall's height, or the
   stock length to cut), not the wall's height.
3. **Counts are whole things a yard sells**: screws by the box (the
   box's weight said), bar by the 20 ft stick, with the weight beside
   as a note; no fractional pound or sheet is asked. The waste said on
   a row is the waste in its count (66 plates of 16 ft are not "10 %"
   over 888 LF: say what it is, or count it on the whole).
4. **A sheet made from installed work says it is not a material
   list** and does not go to a yard as one: `export supplier` on a job
   with no material lines says which lines are installed work and
   that an assembled job gives a list.
5. **A price per MBF is read for every stick** that has a size and a
   length (studs and joists as plates and rafters are); `MSF` typed
   as the unit, or "$20/MSF" as the price, is read as the Per column
   is.
6. **The low price on a line is marked** in the side by side and in
   the workbook's Suppliers tab (a word in the text, a fill in the
   workbook), with each yard's unit price beside its extension, and
   the count of lines each yard quoted stands at the head of its
   column.
7. `export supplier ... --division` writes a yard's sheet for that
   division alone (the lumber, the roofing), as the usage line says.

8. **Material inside an awarded bid is not asked of a yard as ours
   to buy** (call 541): a line a carried bid stands for is in no total
   of the price (`SheetLine.under_bid`), and the yard's sheet says of
   its rows which are the subcontractor's to buy, or leaves them off
   and says how many.

**Files.** `crates/world/src/export.rs` and `export/by_size.rs` (the
yard's sheet and the Suppliers tab), `crates/world/src/finish/
bought.rs`, `crates/world/src/tables/prices.rs` and `pricelist.rs`
for point 5, `view.rs` only for the side by side's mark. Not
`lines.rs`, `derive.rs`, `components.rs`.

**Checks, red first.** `crates/world/tests/call538y.rs` and
`demos/yardfills.sh` with its `.md` by hand on `sixteen --assembled`:
every roll, pail, bag and box row carries a size; the 32 joists as
rows by length adding to 32; no row with a fractional count; the stud
rows' lengths; $900.00 per MBF on a 2x4 x 92-5/8 in stud worked by
hand; the low yard marked on three lines of three yards; the sheet
for division 6 alone holding only its rows. The counts of 533D and
538C still add to the rows sent.

**Call 542** (the supplier's third judge, on dd061aa7): the size of a
roll, a pail, a bag and a piece on the row went out as contract 542S
point 3 and is no longer this contract's. Still here, found again:
quantities a yard cannot fill (LF of 8 ft stock, lb of bar by the 20 ft
bar, SF of siding, batts and flooring, joists "over 20 ft" with no
lengths); the plain sample asking a yard for installed work and SF of
framing; no low price marked side by side; a list row by length
("Rafter, 2x8 8 ft"), `#` for lb, MSF, MBF, the stick, the 5 gal, the
bag. Added: the stud to send (104-5/8 in precut or 9 footers), not the
wall's height.

