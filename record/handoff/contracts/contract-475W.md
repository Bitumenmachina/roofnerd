# Contract 475W: a wall drawn inside the house is a partition (2026-12-25)

Call 475 point 4. Base: the branch's tip once 452E and 452C4 are on it
(both work in `crates/app/src/tools.rs`). Read
`record/handoff/cloud-builder.md`, and how 452E's Door tool tells a
partition from an outside wall and keeps a hand's pick: this is the
same thing for the Wall tool, by the same test, written once.

**What is wrong** (`record/research/window-452e-1225.md`,
`doorpickw/05-sheet`): a wall drawn across the inside of a house is
taken off as "Exterior wall, 2x6, lap siding": studs at the outside
wall's size, sheathing, weather barrier, siding and corner boards on
a wall with a room on each side.

**The rule.** The Wall tool offers a type by where the wall is:
- a wall that starts and ends on or inside the outside walls of its
  level is offered the job's partition type (the starter's interior
  partition; if the job has none, the type it would have offered, and
  the message says the job has no partition type);
- any other wall is offered as today.
The card shows the offer before the first click. A type picked by
hand is kept for the next walls until the tool is put away. The
message says which it drew, in the words 452E's Door tool uses. A
wall already drawn is not changed. Where a wall is, is asked of the
model (one function in `crates/world`, used by both tools); the
window does not work it out.

**Checks first, red first**, `demos/partitionw.md` and `.sh`, figures
by hand: four outside walls and one wall across; the fifth is of the
partition type, its lines are the partition's (no sheathing, barrier,
siding or corner boards), and the estimate's total is the hand's; a
hand's pick of the outside type for an inside wall is kept and said;
a wall drawn outside the ring is offered as today. Run `doorpickw`,
`startw`, `firstw`, `buildw`, `tracew`, `facew` after it.

**Expectations.** A window script that draws an inside wall by
accepting the offer now gets a partition. For each whose figures
move: old, new, and the lines that left; set it and list it. Nothing
else moves; neither sample moves (they are not drawn with the tool).

**Added by call 476: a wall drawn by a face records its face.** The
model keeps the face a wall was typed by (`Wall.face`, contract
452C4), and holds that face when the wall's thickness changes. The
command line records it; the window's Wall tool does not. A wall
drawn in the window by its outside or inside face records that face,
through the same function the command line calls. Check, in
`partitionw`: a wall drawn by its outside face, its type then changed
to a thicker one, keeps its outside face where it was drawn and grows
inward; the floor that follows it does not move.
