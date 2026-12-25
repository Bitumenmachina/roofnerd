# Contract 490D: what is drawn reads as what it is (2026-12-25)

Call 490; the runners' findings under thingsw, dressw, builtw, movew and
tradesw. Two pieces, one builder each. Read
`record/handoff/cloud-builder.md` first, and calls 102, 203, 233 and 472.
Nothing here changes a quantity, a price or the saved job: these are
pictures. A shape is a table's rows where it can be (`library/shapes.csv`);
a new form is listed in `docs/PORTMAP.md`.

## D1. Things (`crates/world/src/building/forms.rs`, `solids.rs`,
`crates/app/src/scene.rs` where a placed thing and its tag are drawn)

1. The thing under the pointer, and the picked thing, carry their name
   on the model ("Water heater, 50 gal"), as a roof plane's tag does.
   With nothing pointed at, no names: the window stays quiet.
2. A wall oven stands in a tall cabinet at its height, not on the floor;
   a kitchen sink's faucet stands upright; a panelboard hangs on the
   wall with its top at 6 ft, not on the floor; a receptacle keeps its
   size beside something that gives scale when it is looked at alone
   (the wall's face behind it).
3. A roof penetration is drawn as what it is: a pipe with its boot, a
   vent with its hood, each named under the pointer.

## D2. The house (`crates/app/src/dress.rs`, `scene.rs`, `trades.rs`)

4. The hip cap runs to the corner; no tab of rake fascia hangs under the
   eave's fascia at a gable's corner.
5. Casing white on a white wall has an edge (a reveal's shadow line), as
   the sash has.
6. A stone wainscot has its cap; at an outside corner no end of the next
   wall's brick or stone shows past it.
7. A wall to demolish says "Demolish" on its tag when picked or pointed
   at, with its ghost.
8. **Two faults to find first, each with a failing test:** a wide grey
   band inside all four walls right after a wall is moved (`movew`'s
   picture 04, gone by 08); and, with one level in, risers standing in
   the air above the walls: cut them at the level's top with a cut mark.
9. Seen through the house, a duct casts no shadow on the ground.

**Checks, first:** a test for each point that can be measured (a part's
place and size; a tag's words); `demos/thingsw.md` and `dressw.md` gain
the parts before the program changes; then `tools/window-run.sh thingsw
shapebenchw benchw` (D1) or `dressw builtw trimw movew` (D2), three names
a call. No picture's measure is loosened; where a picture moves, say
which and why. Read every picture from the seat of the trade on it.

**Hand back** `490D1.diff`/`490D2.diff` and `.md` (`Hand-back, not
applied: contract 490D<n>`), then ten lines to the lead.
