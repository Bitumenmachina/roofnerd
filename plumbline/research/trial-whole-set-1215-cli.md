# The reference set priced whole at the command line (counts and plain words)

Call 355, 2026-12-15. A worker briefed as a veteran residential estimator took a real
five-sheet set (one floor plan of an addition, four sheets of outside elevations) through
the command line of the head's programs: its own takeoff by hand first as the yardstick,
then the addition built by the verbs with every trade the program can hold, priced,
clashed, and every file written out and brought back. Nothing of the set is in this
note: no name, no dimension, no quantity of the job. The worker's notes, its job and
its files stay outside the repository. **These are a worker's findings; what is so, and
the order of mends, is ruled in a call after the window's half reports.**

The job as built by the verbs: walls marked new, existing and to take down, doors, a
window, floors, rooms, a gable roof, strip footings, posts and pads, headers, fixtures,
equipment, pipes, ducts, cables, conduit and cabinets. It reached 387 priced lines; the
recap said it leaves out 20 lines and named them. The second roof of the set was built
as a second job and the two set side by side with `options`.

## The sixteen divisions

| Division | State | What this job needs that the program cannot carry |
|---|---|---|
| 1 General Requirements | has lines | no superintendent line in the starter; four dust-barrier lines have no figure, and say so |
| 2 Site | has lines | demolition of floors, ceilings and finishes; the opening cut in the old wall; backfill; erosion control; terrace paving |
| 3 Concrete | has lines | the set leaves the foundation Unknown and nothing holds a raised floor, a crawl wall or a pier line; no anchor bolts or hold-downs |
| 4 Masonry | none | block piers on the plan were priced as wood posts in Division 6 |
| 5 Metals | none | steel headers, straps, anchors, a railing (the only metal assembly is a steel ridge beam) |
| 6 Wood and Plastics | has lines | gable-end framing (left out; only a note on the supplier list says so), a dormer, bay framing, ceiling joists, ridge board, blocking, closet shelving |
| 7 Thermal and Moisture | has lines | flashing where the new roof meets the old wall is priced as 0 LF; shower and floor waterproofing; roof insulation; sealants; gutters and rake trim only by applying them edge by edge |
| 8 Doors and Windows | has lines | a door pair under an arched transom, dormer windows, a shower door, side lights |
| 9 Finishes | has lines | shower wall tile, cement board, tile base, stucco on the gable, stucco accessories |
| 10 Specialties | has lines (thin) | gable vents, closet rods, mirrors |
| 11 Equipment | none (right) | the job needs none |
| 12 Furnishings | lines it cannot price | cabinet and countertop lines with no price and no road to one |
| 13 Special Construction | none (right) | |
| 14 Conveying | none (right) | |
| 15 Mechanical | has lines, thin | registers and the return grille unpriced (no assembly takes one, and it says so); rough-in, water heater, shower valve, a free-standing tub, exhaust fans, duct insulation, condensate, refrigerant lines |
| 16 Electrical | has lines, thin | every device at one flat line; circuits, breakers, GFCI, wire counts, interconnected alarms, a feeder, low voltage |

11 of the 16 have lines; 5 have none, 3 of them rightly. Every division that has lines
also lacks something this job needs.

## The wall finder against the hand takeoff (the plan sheet)

- Scale set from one dimension: the program answered with the sheet's true scale.
- In a box round the addition it gave 20 walls, 5 in doubt; on the whole page 53, 37 in
  doubt. The hand takeoff has about 19 new walls and 3 or 4 existing in the box.
- Sound and real: 12 (one with a wrong thickness from shelf lines beside it; one a new
  wall merged with an existing one). In doubt and real: 3. In doubt and not walls: 2
  (rightly doubted). Found twice: 1 (the second refused). Real but existing: 3.
  **Missed: 5** (the three walls of a bay, a shower wall, a pier).
- Openings: 3 real doors found, 4 false; about seven doors, the window and a door pair
  missed. Existing windows were read as doors in one existing wall.
- **It does not say which walls are new, existing or to come down**; dashed walls to be
  removed are not read at all.
- A box given in page points, where plan feet are wanted, answers "0 straight lines"
  and does not say the box lies off the page.

## Quantities against the hand takeoff

- Outside walls within a few percent; partitions within about 15 percent; roof surface
  within 2 percent (the pitch read off an elevation and typed, shown Assumed); the
  rooms' total equal to the sheet's room tags.
- **Rake about double the true run**: the end against the old wall counts as a rake,
  and the flashing at that wall is 0. A gable over an open terrace gets part of its
  width because no wall stands under it. Existing, inside and to-be-removed walls near
  a rake are given gable areas.

## Clashes, the VIF list, a field measurement

- Clashes found, all Assumed: real kinds (a pipe through a footing, things in walls
  that come down, holes to cut, a shower base larger than its stall) and false ones
  from the layout (a duct against its own register, a lavatory against its own
  counter, a cable against its conduit).
- **Not found at all**: a waste line through a joist (joists are not solid to the
  clash), a vanity against a door's swing (a door has no swing), the new roof against
  the old wall, a tub against a window.
- The VIF list is sorted by dollars (183 priced lines checked in order). Its questions
  read the same for every wall ("check type, wall line; measure height"): nothing
  ranks what the set leaves unsaid.
- A typed laser reading made a value Known, the price moved, and the program said what
  it had been. A metric reading and a bare number are refused with a reason. The
  field's sheet went out, two rows were filled, and came back: two values measured, the
  blank rows left alone; the questions that are not rows each say why.

## Files out and back

| File | Out and back | Lost | Said? |
|---|---|---|---|
| Job file | writes back the same file | nothing | yes |
| Estimate workbook | 407 formulas; recalculated in a spreadsheet program, job cost, price and all 16 divisions agree to the cent | waste, order units, stretch-out, production rates; a quantity is a value, not its formula | partly |
| Estimate CSV | comes back only as a prior estimate to compare | the lines are not rebuilt | yes |
| Supplier, subcontractor, PM lists | written | the PM list says "no price" and carries dollar amounts | the words contradict the content |
| Items, assemblies, connections, shapes, cabinet rules | into a fresh job and out again: 5 of 5 the same | nothing | yes |
| Database workbook | **refused whole into an empty job, and again into a job with the starter loaded**; goes in only after the assemblies are brought in first, or into the same job | nothing once in | says what, not the order |
| Price list | a made-up supplier's list of 6 rows: 0 used | starter lines are not made of materials | yes |
| Field sheet | out and back | questions that are not rows | yes, each |
| IFC4 | IfcOpenShell's checker finds no fault; same counts read back | cost lines, assemblies, the drawing, types, notes | yes, each |
| glTF, BCF, DXF, plan set | written | the DXF leaves out the walls to be taken down; the plan set's lettering overlaps in 47 places, and says so | yes |

## Each seat

- **Electrician**: no circuits, breakers, GFCI, wire counts or panel schedule; every
  device at one price; would not trust it.
- **Plumber**: no rough-in, water heater, shower valve or drain, free-standing tub;
  reads only "fixture set and connected"; a shower base's shape does not fit its stall.
- **HVAC man**: registers, return grille and thermostat unpriced (said); no exhaust
  fan, duct insulation, line set, condensate or pad; nothing sizes the equipment.
- **Framer**: no gable framing, dormer, bay framing, ceiling joists, ridge board or
  blocking; would not trust one rafter size on a long run.
- **Roofer**: no wall flashing (0 LF shown as a figure), valley or headwall, dormer or
  vents; the rake at double the true run.
- **Mason (stucco and foundation)**: no foundation to hold what the set leaves
  Unknown; block piers priced as wood posts; no lath or accessories; no stucco on a
  gable.
- **Finish carpenter**: outside corners and corner boards give "no figure" on every
  outside wall where a wall meets another mid-run; cabinets are unpriced boxes; no
  crown, shelving or bench top; nothing says how a door swings.
- **Builder**: an honest "leaves out 20 lines"; cannot get a supplier's list onto the
  lines; applies an assembly by hand to about a hundred things.
- **Engineer**: every member sized by a stand-in "to be sized by an engineer"; no
  loads, no foundation, no lintels; bearing "not said" on every wall.
- **Architect**: cannot trace an elevation for heights, roof or openings (a page under
  a level is read as a plan); pitch, plate and overhang are typed from reading.
- **Homeowner**: the two roofs can be compared only through `options` at the command
  line (it worked); allowances cannot be seen; every number is Assumed.

## The ten faults that would stop a builder pricing this job, worst first

1. Nothing prices until each wall, floor, room, door, roof, footing and fixture has an
   assembly applied by hand, one at a time (over a hundred calls); the worker found no
   way to apply to all of a kind. The estimate stands at zero until then, and says so.
2. A supplier's price list prices nothing: the starter's lines are not made of
   materials, an assembly already in the job cannot be re-priced by bringing one in,
   and an item's price finds no line of its name. Three suppliers side by side has
   nothing to sit beside. The job had to be rebuilt with a priced library brought in
   first.
3. The new roof meeting the existing wall is not carried: flashing 0 LF, a false rake,
   gable areas on inside, existing and removed walls, the gable over an open terrace
   short, the gable's frame left out, no dormer.
4. The wall finder misses a bay and a shower wall, reads existing windows as doors,
   merges new with existing, and marks nothing new, existing or to come down.
5. The bath is not a wet room: no shower membrane, cement board, wall tile or tile
   base.
6. Electrical and HVAC are thin: one flat device line, no circuits, registers
   unpriced, no exhaust fan, no plumbing rough-in.
7. Masonry and foundation: piers as wood posts, no raised-floor, crawl or pier
   foundation, nothing in Divisions 4 and 5, and no way to hold an allowance for what
   the set leaves Unknown.
8. The clashes miss the three this job needs and flag fixtures against their own
   counters; the field questions are generic.
9. A saved database workbook will not come into a new job in one step; the estimate
   CSV returns only as a comparison; the estimate workbook has no waste, order unit or
   hours.
10. Names: one thing has two numberings; ids move with the order things are made; a
    casement pair reads as "one sash, one light"; a pitch with a half prints oddly.
    Each call re-reads the whole job file (about 300 calls took 130 s of processor).

## What worked without a fault

Scale from one dimension and lining a sheet up. Every refusal met was exact and left
the file as it was. Walls, openings, floors, rooms, a gable roof from a footprint,
footings with their concrete, items, cabinets by code, runs and systems. The recap, the
divisions, the supplier list, the field's sheet, the BIM file, glTF and DXF each said
what they leave out. New, existing and to-demolish split the takeoff and the demolition
lines followed. A typed measurement made a value Known and moved the price. The
finishes list caught the worker's own mistake of stucco on an inside wall. The estimate
workbook recalculated to the cent. Labor off per line, and gutters and rake trim by
edge.

The worker ran two finder runs and one long rebuild outside `tools/quiet.sh`, beside the
window worker's runs; that is said here because a timed window run may have lost time
to it.
