# Contract 542F: a device moved off its circuit says so; what has no price is counted (2026-12-28)

Call 542. Found on dd061aa7 by the subcontractor's judge
(`record/research/judgment-subcontractor-1228c.md` findings 1, 2, 5's
last sentence and 6). Reproduce each first, by its commands. Read
`record/handoff/cloud-builder.md` first.

**Ruled.**
1. **Every change of a placed thing's place or height says the
   connections it left, whatever verb made it.** A lavatory raised by
   `measure` says "no longer meets ... they are where they were and
   did not move with it" and `compare` carries "connections stayed
   behind: 3 open ends". A receptacle raised 3 1/2 in by the same
   verb comes off its cable and nothing says so: not `measure`, not
   `compare`, not `take`; the takeoff then says, two lines apart, that
   the cable's end is open and that it is joined to the receptacle
   with no fitting. Ruled: the one test and the one sentence for every
   kind of placed thing and every system (power, lighting, low
   voltage, air, water, waste, gas), from `measure`, `set`, `move`,
   the field's sheet and a copy taken; `compare` and `take` carry the
   count of open ends; and the takeoff never says of one end that it
   is open and that it is joined: where a run passes a connection it
   no longer ends on, it says which is so.
2. **A run removed says what it leaves open.** `remove "cold to water
   closet 1"` in a copy: `compare` and `take` say the water closet's
   cold connection is open now, as the bid request already does.
3. **"Drawn and priced" counts what is priced.** With a third
   receptacle copied in at no price the estimate and the bid request
   read "Receptacles: 3 drawn and priced; the rooms' rule counts 50".
   Ruled: the line counts both and says both where they differ
   ("Receptacles: 3 drawn, 2 priced; the rooms' rule counts 50"), and
   reads as today where every drawn one is priced. The request's row
   for the unpriced one says "no price of ours" as the other new rows
   do.
4. **Added work with no price is counted whole and always said.**
   With a new cable, a new switch and a copied receptacle, `compare`
   says "added work with no price: 2 things" and `take` "2 things
   added have no price yet": there are three. With the copied
   receptacle alone the line is not printed at all. Ruled: every
   added thing with a line that has no price is counted, however it
   was added (placed, run, copied), and the line prints for one.
5. **A system is taken by the name the program prints for it.** `run
   ... --system "Domestic Cold Water"` is refused ("is not a system
   in this job") though the takeoff heads the system "Cold water
   (Domestic Cold Water; ...)" and the usage line offers those words.
   Ruled: where exactly one system of the job is of that kind, the
   kind's name is taken as that system and the reply says which
   ("in Cold water"); where there are two or none, the refusal lists
   the job's systems by name.

**Files.** `crates/world/src/joints.rs`, `editing/connections.rs`,
`building/network.rs` and `building/takeoffs.rs` (the open and the
joined end), `crates/world/src/copyback.rs` (the counts in `compare`
and `take`; another contract changes one sentence about the job cost
in this file: leave that sentence alone),
`crates/world/src/export/not_carried.rs` (the receptacles' line),
`crates/world/src/building/faults.rs` only the system's refusal (two
other contracts are in this file, at the roofs and the floors).
Not `bids.rs`, `tables/`, `trim.rs`, `solve.rs`, `measured.rs`.

**Checks, red first.** `crates/world/tests/call542f.rs` and
`demos/offcircuit.sh` with `demos/offcircuit.md`: the judge's
receptacle at 18 in (said by `measure`, by `compare`, by `take`; one
open end; the takeoff says open and does not say joined); the same
by `set`, by `move` and through a field's sheet; a supply register
moved off its duct and a lavatory raised (as today, same sentence);
the removed cold pipe (the water closet's connection said open by
`compare`); the copied receptacle ("3 drawn, 2 priced", the
request's row, "added work with no price: 1 thing"); the three added
things (3); `--system "Domestic Cold Water"` taken on the sample and
refused with the list on a job with two cold systems. The sample's
printed estimate does not move (its two receptacles are priced). The
two samples save byte for byte as before.
