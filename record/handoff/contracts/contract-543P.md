# Contract 543P: a maker's sheet read as it is written (2026-12-28)

Call 543. Found on dd061aa7 by the imports judge
(`record/research/judgment-imports-1228d.md` findings 17 to 22 and
24; it gives the reportlab lines that make each sheet). Reproduce
each first. Read `record/handoff/cloud-builder.md` first.

**Ruled.** The fixed rule: a maker's sheet is made into an item, "its
sizes Assumed and sourced to the line of the sheet, what the sheet
does not say Unknown". A size read wrong and said to be the sheet's
is worse than a size not read.
1. **A line of three sizes is read whole, each to its own letter.**
   "Dimensions (W x D x H): 17-1/2 x 28 x 33 in" gives "height 17 1/2
   in" and calls the other two "not on the sheet". The same for (H x
   W x D), (W x H x D), "Width x Depth x Height: 36 x 21 x 34 in" and
   millimetres. Ruled: the order named in the line (letters or words,
   in any order, with or without brackets) gives each figure its
   name; a line of three figures with no order named is read as it is
   today and said as read by position. Where the figures and the
   names do not pair up one to one, none is taken and the line is
   quoted as not read.
2. **A sheet with more than one model says so and takes none by
   itself.** Two "Model" blocks, or a table of models: today one
   model's sizes under the other's name, or the column's heading as
   the model. Ruled: the reply lists the models found and takes the
   one named with `--model`; with none named and more than one found,
   nothing is made and the reply says how to choose.
3. **A size is the unit's own.** "Duct collar width", "Shipping
   width", "Rough opening width", "Clearance" are not the item's
   width: a size word with a qualifier before it is read under that
   name where the program has a place for it, else said as not read,
   and never taken as the plain size. "Cabinet", "Unit", "Overall",
   "Product", "Net" and the plain word are the item's own. Two plain
   "Width" lines that differ: neither is taken, both quoted.
4. **A range is not a size.** "Width: 33 to 35 in", "14-16 in", "28
   in - 32 in": today the low end of one. Ruled: the value is
   Unknown, with the range quoted as its source, on the reply and on
   the item ("33 to 35 in on the sheet: say which").
5. **What is on the sheet is not said to be "not on the sheet".**
   "Diameter: 22 in" is the width and the depth of a round thing and
   says so; "Height: 0.75 m" and "Width (in): 21" are read. A value
   the reader found no line for is "not found on the sheet", and the
   lines with a figure that were not used are counted and the first
   few quoted, so openings, gas, vent, electrical and clearances are
   said as not read by name.
6. **The sheet's own word says the kind.** A sheet whose lines say
   "Gas Furnace", "Water Heater", "Heat Pump", "Vanity" is asked
   `--as` only where no line names a kind the program has; the first
   line is not taken as the item's name where a "Model" line is
   there: the item is named by maker and model, the maker in its own
   field, so a second model of one maker is taken.
7. **An item with a price is in the price when it is placed.** A
   placed sheet-made item takes no price from `price-item`, `set ...
   price`, a price list row or the item table; only `line <thing>
   "<name>" 1 --of-material` and then a price works, and no reply
   says so. Ruled: `price-item` (and a price that reaches the item
   by a list or the item table) puts the line that buys the item on
   each placed one that has none, as an item of the library gets,
   and says how many it priced; an item priced before it is placed
   carries its line when placed.

**Files.** `crates/world/src/spec.rs`, `crates/plans/src/lib.rs`
(`words`, read only), `crates/files/src/bring.rs` only where a
sheet's reply is printed, `crates/world/src/editing/items.rs` and
`tables/items.rs` for point 7, `crates/cli/src/` for `--model` and
its usage line. Not `tables/prices.rs` beyond the call that reaches
an item, `vif.rs`, `bids.rs`, `library/`.

**Checks, red first.** `crates/world/tests/call543p.rs` and
`demos/sheetread.sh` with `demos/sheetread.md`: each of the judge's
sheets made by the script with reportlab if it is on the machine (if
not, from text the test hands `words`' caller: say which): the five
orders of point 1, each to its letter; two models (listed, none
taken; with `--model`, that one); the ventilator (24 x 16 x 14, the
collar and shipping sizes not the unit's); the three ranges
(Unknown, quoted); the diameter, the metre and "Width (in)"; the
furnace named by maker and model with its kind from the sheet, and a
second model of the maker taken; the furnace placed in the sample
and priced by `price-item` (the job cost moves by the price, worked
by hand). Every value read is still Assumed with its line quoted.
The two samples save byte for byte as before.
