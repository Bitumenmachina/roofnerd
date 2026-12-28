# Contract 543V: the field's list holds every dollar in doubt, and can be walked (2026-12-28)

Call 543. Found on dd061aa7 by the superintendent's judge
(`record/research/judgment-field-1228d.md` findings 4, 5, 10, 11 and
12), the builder's (`judgment-builder-1228c.md` finding 7) and the
imports judge (`judgment-imports-1228d.md` finding 25). Reproduce
each first. Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **Every line the estimate marks `~` or `?` rides on a row of the
   list.** On the sample 21 "Ductwork, installed" and 15 "Cable,
   pulled" lines, $3,779.31, are marked Assumed in `estimate` and are
   on no row of `vif`; their types' rows read "no cost impact" and the
   field's sheet "no dollars". An unpriced furnace the estimate says
   is left out of every total reads "no cost impact" too. Ruled: the
   list's dollars are the estimate's dollars in doubt. A line whose
   quantity or price rests on an Assumed or Unknown value is on the
   row of that value (a duct's line on its type's size where the size
   is what is Assumed; on its own length where that is); a thing with
   no price is a row that says "no price yet", never "no cost
   impact". The list's foot says the total and that it is the
   estimate's Assumed and Unknown money, and one test holds the two
   equal on both samples, or the list says by name what it leaves out
   and why. The sample's 90 questions and $26,766.89 move by this
   ruling: work the new figures by hand in the demonstration's page
   and list every other expectation that moves (call 495's list;
   search `26,766.89` and `90 questions`).
2. **A door's hand in doubt carries the door's unit, not the door.**
   "check: ?hand" carries all five lines of a door ($2,505.01), so
   nine doors' hands top the list when everything else is measured.
   What a wrong hand costs is the unit ordered wrong: the row carries
   the line that buys the door's unit and says so.
3. **Each row says where, in the words `clashes` uses.** "door
   [door-0038], on first floor" among five doors of two names; a
   clash "at (16.1438, 25.95, 2.5)". Every row of `vif` and of the
   field's sheet gives the level, the room or wall, and the distance
   from a named corner, as `clashes` and some sheet rows already do
   ("first floor, utility, 1 ft 11 in E, 3 ft 8 in N of the SW
   corner"); a row that stands for several things names them or says
   where each is.
4. **Unknown is not called Assumed, and Known money is not.** The
   recap's "$89.30 of it Assumed" over three `?` lines; the field
   sheet's foot "$26,766.89 (Assumed) rides on them" where the doors'
   lines are Known in `estimate`. Each says what is so: Assumed and
   Unknown apart where both are there, and the foot of the sheet in
   the list's own words.
5. **`show` marks money as `estimate` does.** `show duct-0102`:
   "extension: Ductwork, installed 306 $", no mark, where `estimate`
   has `~$306.00`. One mark for one line, everywhere it prints.

**Files.** `crates/world/src/vif.rs`, `riding.rs`, `fieldsheet.rs`
only for a row's place and the foot (contracts 542E and 543M are in
this file at what a reading does: keep to what a row says),
`crates/cli/src/look.rs` and `show.rs` for points 3 to 5. Not
`measured.rs`, `editing/`, `bids.rs`, `tables/`.

**Checks, red first.** `crates/world/tests/call543v.rs` and
`demos/listwhole.sh` with `demos/listwhole.md` worked by hand: the
sample's list foots to the estimate's money in doubt (both figures
printed and equal); the 36 lines each on a row; the unpriced furnace
of the imports judge ("no price yet"); a door's hand row at its
unit's dollars; five doors each with a place a man can walk to; the
recap and the sheet's foot; `show` and `estimate` with one mark. The
two samples' job files save byte for byte as before; their printed
`vif` moves by point 1: say the old and the new totals.
