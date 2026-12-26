# Contract 498S: the window at a small size (2026-12-26)

Call 495; `record/research/window-read-1226.md` (cardw at 1024 and
720 wide; saidw; waysw; vocab1w s/01). **Issue after 472F, 473M and
490E are on the branch**: they are in the same panels, and 473M's one
card and 472F's tips settle two of what was seen here.

Read `record/handoff/cloud-builder.md` first, then calls 222, 239, 240
and 242 in `record/DECISIONS.md`, `docs/VISUAL.md` section G, and
`demos/quietw.md`, `demos/cardw.md`.

What was seen. At 1600 wide the window has room. At 1024 and 720 the
tool's panel stands over the lower third, the house is small in the
upper left with the right half of the window empty, the price is a
bare figure with the word "Price" gone, and at large text the second
window shows the recap only down to Overhead with the Price off the
first screen. A laptop on a tailgate is the small size: it is the
field's size, not an edge case.

1. **The house is fitted to the room the panels leave.** A fit (the
   first view of a job, a double-click on the ground, the view's
   Fit) frames the house in the rectangle no panel covers, at every
   size, as the layout already knows it (`panels.rs` `layout`,
   `glass_edges`; `nav.rs`). No view jumps: a fit eases as it does
   today. By hand in the page: at 1024 by 720 and at 720 by 720, the
   free rectangle from the map's panel boxes, and the house's box on
   screen centered in it within 5 % of its width and height.

2. **A tool's panel folds before it covers the model.** Where the
   panel in hand would cover more than a third of the window's
   height, it shows its head and the fields a person types first, and
   the rest is one step away under the panel's own "More" (the word
   the dock already uses), shut by default at that size and open by
   default where there is room. Every control keeps its name; one
   inside the shut part has a `way` row, so the kit's `on` opens it.

3. **The price keeps its word.** The price's cluster never drops
   "Price". Where it is short of room the figure gives way first:
   whole dollars, then thousands as the estimate's recap writes them,
   never a bare figure with no word.

4. **The Price is on the second window's first screen at every text
   size.** The recap's Price line stays in view at the foot of the
   recap while the lines above it scroll, at the four text sizes and
   at the smallest second window the program allows.

Not this contract: several messages over the plan at once (473M's one
card); a tip cut by the window's edge (472F); Roof under "More tools"
at a small size, which is the dock folding as designed.

Files: `crates/app/src/panels.rs` (`layout`, `glass_edges`, the tool
panel's fold only), `nav.rs` (what a fit frames), `clusters.rs` (the
price's cluster only), `sheet.rs` (the recap's foot only),
`screen.rs` if a size is kept between runs, tests in files of their
own, `demos/cardw.*` and `demos/quietw.*` gaining the parts (their
pages first, figures by hand from the map's boxes), `demos/waysw.*`
for the ways.

Rules: no quantity, price or total moves; no test is removed, renamed
or eased; `demos/quietw.md`'s sixteen lines still hold at 1600 and
are now also held at 1024 and 720 where they can be (say which
cannot, and why, in your notes: the lead rules it).

Checks before the hand-back: the window crate's tests;
`tools/window-run.sh cardw quietw waysw`, then `screensw layoutsw
saidw`, then `startw firstw pricew`, nothing built beside them; every
picture at 1024 and 720 read from the builder's, the framer's and the
homeowner's seats; the four gates.
