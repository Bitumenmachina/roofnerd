# Contract 545N: the window says the figure the sheet says (2026-12-28)

Call 545. Found by the window runners of rounds 28f (a0682a87) and
28g (dd061aa7); the rows are in
`record/research/window-sort-1228.md`, table "New", by their N
numbers, each with its demonstration and picture. **Not issued until
the mends of calls 542 to 544 are joined: it is built on that tip,**
and a row the join has already mended is said so and left. Read
`record/handoff/cloud-builder.md` first. Reproduce each row by its
demonstration (`tools/window-run.sh <name>`, nothing else building)
and read the picture before changing anything.

**The rule.** One arithmetic for one number: the window works nothing
out. Every figure, count and mark below is asked of the core where
the sheet and the command line ask it, and shown as they show it.
No figure of the core, no saved job and no file written out changes.

**Ruled.**
1. **One price, to the cent, in both windows at every width** (N1).
   "$468,910" in one window and "$468,909.98" in the other is two
   prices to a homeowner. Where the box is narrow the label gives
   way, not the cents.
2. **A figure carries the same mark wherever it shows** (N2, N3,
   N4). The price in the second window's plan views and beside "VIF,
   the whole price"; a wall's cost in its panel and on the sheet; a
   roof plane's area on its chip and on the sheet: Known, Assumed or
   Unknown as the core holds it, by the mark, never by colour alone.
3. **What carries an allowance does not read "Not priced"** (N5). A
   roof plane, a wall or a floor the price carries an allowance on
   reads the allowance and its amount where its price is read.
4. **A count on the screen is the count of what it heads** (N8, N20,
   N21, N22, N23, N27). "2 line items added" where twelve went on
   six planes says the planes and the lines; "Line items: 20" over
   "18 lines, no price" accounts for the other two or is one figure;
   "19 drawn, no line" and "2 drawn, no line" are the count of what
   a person can list, and a press on it lists them by name and side
   of the house (N43, N44); "Open items N" is the number of its
   rows, the ones under "and 12 more" counted; a countertop is not
   a furnishing.
5. **The field's money is one figure** (N10). The dollars beside
   "VIF" on the price and the total of the VIF list are the same
   figure from the same place (after contract 543V: the list's own
   total).
6. **A message that sets a rate says its unit** (N26): "allowance
   set to $28.00/SF", with the amount it comes to.
7. **What was drawn is on the Takeoff view** (N14, N15). A roof just
   added shows its SF, SQ and its eave, hip and ridge LF as `takeoff`
   prints them; drawn ducts and pipes show their LF by size. Nothing
   the command line's takeoff lists is left off the window's.

**Files.** `crates/app/src/panels.rs`, `sheet.rs`, `clusters.rs`,
`second.rs`, `theme.rs` (a word only). Not `crates/world` (where a
figure is not to be had from the core without a new public item,
stop and report: the lead adds it). Every control keeps its name.

**Checks, red first.** A new window demonstration `demos/agreew.sh`
with `demos/agreew.md`, on the sample house and on a small drawn
house: for each point it reads the figure and its mark off both
windows' maps and messages (`$T/map.txt`, `map.txt.said`) and sets
them against what `estimate`, `takeoff` and `vif` print for the same
saved job. The demonstrations named in the rows pass as they stand,
or each moved expectation is listed with the old words and the new.
`cargo test -p buildos-app`; the four gates. Look at every picture.
