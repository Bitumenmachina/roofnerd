# Contract 472T: a placed thing looks like the thing (2026-12-25)

Call 472 point 2; `record/research/window-group3-1225.md` (cabinetsw,
benchw, itemlibw, itemneww, turnw, clashw). Read
`record/handoff/cloud-builder.md` first, then calls 102, 203 and 233
(how a thing is drawn by a word in its name, and a shape as rows).

May touch: `crates/world/src/building/forms.rs`, `crates/world/src/solids.rs`,
`library/shapes.csv`, the part of `crates/app/src/scene.rs` that draws
a form, their tests, `docs/PORTMAP.md` rows for new public items (say
where you could and could not look), and one new demonstration.

Shapes only. No size of a thing, no quantity, no price, no saved value
and no clash moves: a thing's box (what clashes are worked from) stays
its sizes. Both samples' checksums hold. If a shape is added as a row
of `library/shapes.csv`, every demonstration that counts starter rows
is run and named (`record/handoff/README.md`, the list of call 430).

1. **A run of cabinets** (cabinet installer; cabinetsw 09): each box
   has its doors or drawer fronts with a gap between, a toe kick, and a
   countertop in its own colour over the run; a sink base has a bowl
   and a tap; a dishwasher has a front and a handle.
2. **A vanity** has doors, a bowl and a tap (itemlibw 02, benchw 02).
3. **A wall oven** reads as an oven: a door, a handle, a window
   (itemneww 03).
4. **A water heater** has its flue or its relief line and its two
   connections on top (benchw 07). **An air handler** has collars where
   duct joins (clashw 07). **An electrical panel** has a door (turnw).
5. A thing whose name says none of these is drawn as today.

Checks: a test per form of the parts it makes, inside the thing's own
sizes, red first; `tools/window-run.sh` for cabinetsw, benchw,
itemlibw, itemneww, turnw, each to its end, and the pictures read from
the seats of the cabinet installer, the plumber, the electrician, the
HVAC man and the homeowner: does each know the thing at a glance.
