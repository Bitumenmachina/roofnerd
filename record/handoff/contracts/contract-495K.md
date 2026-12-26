# Contract 495K: every colour and mark has its word one step away (2026-12-26)

Call 495; `record/research/window-read-1226.md` (cardw, bringw, buildw,
trimw, renow, allowancew2, cabinetsw, lettersw, navw, moneyw, pricedw,
roofw, twoplansw, fieldw). **Issue after 472F and 473M are on the
branch** (it adds one small thing to the layout). Read
`record/handoff/cloud-builder.md` first, then `docs/VISUAL.md` section
G and call 239.

What was seen, from every trade's seat: runs in red, purple, lavender,
cyan and blue with no key; Power and Lighting two near purples, Return
air and Refrigerant near one pink; a roof's eave, hip, ridge and rake
in green, orange and magenta with the key only on the Roof tab; a wall
to demolish red and dashed, the walls that stay turned dark, never
said; half-moon marks on rows; a blue crosshair on a window; black
squares on roof planes. The colours mean something and nothing on the
drawing says what.

**Survey first** (a file in `record/research/survey-legend.md`, from
the makers' own pages and published standards, never from memory): what
a drawing calls it (LEGEND, KEY, SYMBOLS) and where it stands on a
sheet; the colours coordination programs and published standards give
piping, duct and electrical systems (for piping, ANSI/ASME A13.1 is
one; find what MEP coordination uses on screen); how estimating and
takeoff programs key a roof's edges and work to demolish. Then:

1. **A legend of what is drawn now.** One small control, "Legend",
   stands with the view's controls only while something on the drawing
   is coloured by meaning (systems, a roof's edges, work to demolish or
   existing, Known/Assumed/Unknown). Pressed, it opens to one row for
   each colour and mark **on screen at that moment**, with the
   construction word for it and how many there are, and nothing that
   is not drawn. It can be put away; it is shut on a first screen. It
   is in the map under its name, with a `way`.
2. **Systems can be told apart.** No two systems shown together are
   nearer in colour than the survey's standard keeps them; where a
   published colour exists for a system it is used. `docs/VISUAL.md`
   gets the table and its source. The Layers panel's swatches are the
   same colours.
3. **A roof's edges** wear their key on the model and the plan as on
   the Roof tab: the same words, the same colours.
4. **Work**: New, Existing to remain, Demolish, each with its line type
   and colour in the legend the moment one thing of the job is marked;
   a wall to demolish that shows through a wall in front of it is drawn
   so that the front wall does not read as marked (renow 10, 11).
5. **A mark says its word when pointed at**: the Known, Assumed and
   Unknown marks on a row or a figure, the cross on a clashing thing,
   the crosshair, a plane's square: the pointer resting on one gives
   its word ("Assumed", "In a clash", "Pinned view") as the name of a
   thing is given (`crates/app/src/pointed.rs`). A mark with no meaning
   a person needs comes off the drawing: say which you took off.

**Files:** `crates/app/src/panels.rs` (the layout: one control, one
panel), `clusters.rs` (its way), `trades.rs` and `theme.rs` (the
systems' colours), `pointed.rs`, `second.rs` (the same legend on a
plan in the second window), `docs/VISUAL.md`, tests, a new
`demos/legendw.md`/`.sh` written first. Every control keeps its name.

**Does not move:** any number, the saved job, any file written out.
A colour moves: each old > new in your notes, and the demonstrations
that read a colour from a picture (`grep -l "red\b\|blue\b" demos/*.sh`
is a start; read each) are run.

**Checks:** tests red first (the legend's rows equal what is drawn, on
the sample with Systems on, on a roof, on a job with one wall to
demolish, on an empty job: no control); the least distance between two
systems' colours as a test; `tools/window-run.sh legendw tradesw
cardw`, `renow roofw quietw`; `demos/quietw.md`'s counts still hold
(section G). Pictures read from the electrician's, the plumber's, the
HVAC man's, the roofer's and the homeowner's seats. The four gates.

**Hand back** `495K.diff`, `495K.md` (`Hand-back, not applied: contract
495K`), then ten lines to the lead.
