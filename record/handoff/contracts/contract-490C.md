# Contract 490C: a clash is seen where it is (2026-12-25)

Call 490; the runners' findings under tradesw 2 and 3 and saidw 4. Read
`record/handoff/cloud-builder.md` first, then calls 63 and 69 to 74 and
`crates/world/src/building/clash.rs`, `crates/app/src/trades.rs` and
where `scene.rs` draws a clash's mark.

Today a clash's mark is drawn over the finished siding and roof for a
thing inside, marks lie on one another, a mark says "two pipes", and the
list says "outside any room" and a place as three bare figures.

1. **With Clashes on, the house is see-through** (the model's own See
   through, switched with it and put back as it was when Clashes goes
   off; said once, one line). A mark stands at its place inside.
2. **Marks that fall on one another are one mark with a count** ("3
   clashes") that opens to its rows when clicked; the count's mark flies
   to them on a double-click as any thing does.
3. **A mark and its row say where in a builder's words**: level and room
   first ("first floor, Bath"). A thing in a wall, a floor or a chase is
   said by the room it serves or the nearer room ("in the wall of Bath",
   "under Bath"), never "outside any room". This is the model's sentence,
   worked once in the core and shown by both windows and the command
   line's `clashes`.
4. **The place** follows the room: "12 ft E, 8 ft N of the SW corner, 3
   ft up", in feet and inches as the plan writes them.
5. A mark's words name both things by what they are and their size where
   known ("3 in sanitary and 6 in supply duct"), and the dollars riding
   on it where the VIF list has them.

Certainty does not change: a clash between Assumed things is a field
question and reads so. No clash is added, dropped or re-counted; the
count of 11 on the sample stands, and a test says so.

**Checks, first:** tests in the model for the sentence of point 3 on the
sample's eleven (each by hand from the rooms' outlines); in the window
crate for marks merged and opened; `demos/clashw.md` gains the parts,
then `tools/window-run.sh clashw tradesw saidw` (tradesw's check 16
asserts a mark does not say its room: it moves by this call, said in your
notes old > new; its stale comment at line 181 goes). Command-line
demonstrations that print a clash: run them and give each line that
moves. Read the pictures as the plumber, the HVAC man and the
electrician.

**May touch** `clash.rs` and `vif.rs` for the sentence only; `trades.rs`,
`scene.rs` where marks are drawn, `sheet.rs`' Clashes list; `cli` where
`clashes` prints; their tests; `demos/clashw.*`, `tradesw.sh` check 16.
**Hand back** `490C.diff`, `490C.md` (`Hand-back, not applied: contract
490C`), then ten lines to the lead.
