# The reference set walked whole in the window (counts and plain words)

Call 355, 2026-12-15. A worker opened the head's programs cold with a real five-sheet
set (one floor plan of an addition, four sheets of outside elevations) and took the
whole addition from an empty job toward a priced job through the window, with the
real pointer and keyboard on the virtual display. Nothing of the set is in this note.
The worker's notes, jobs, scripts and pictures stay outside the repository. **These
are a worker's findings; call 357 rules what is so and the order of mends.**

Five window runs were started of fourteen allowed. Two died on the worker's own
script mistakes, one laid nothing (the same), two gave results. The machine was then
started again under a run, which left the window's lock behind with nobody holding
it, and no later run could start (call 356 mends the lock). Steps 4 to 7 were
finished at the command line, and are counted as the window's faults only where the
window has no way to do them.

## The walk

1. **The shell on the plan sheet.**
   - Level, sheet in, scale from one dimension: worked. The scale came out 0.3 % off
     both times (once long, once short), zoomed in on the dimension: the two clicks do
     not both hold the ticks, and nothing marks that a tick was held.
   - **Face does nothing on a drawn sheet.** 15 of 15 walls said "Face is chosen, and
     no scan lies under this point: the wall is laid on its centerline". Every wall
     traced on its outside face stands half its thickness out; inside walls up to as
     much. Lengths within 1 in of the sheet's dimensions.
   - What the pointer held before 24 corner clicks, by its line of words: 17 an end,
     6 a middle, 1 a crossing, 0 nothing. 24 of 24 held something, **but nothing at
     the pointer on the plan shows what it holds.**
   - 15 walls laid in 11 chains against about 17 new walls on the sheet; two piers, a
     stub and a jog not traced. Two existing walls traced and marked existing
     through Work: 2 of 2. Walls drawn hatched cannot be traced as walls.
2. **The found walls.** The window has no control for them. At the command line, in
   a box round the addition: 19 found, 4 in doubt. Against the 15 traced pieces: 9
   covered whole, 2 in part, **4 not found** (three pieces of a bay and a shower
   wall). About 7 of the 19 are counters or shelves read as thin walls. Over the whole
   page: 53 (37 in doubt), because it reads the page and not the plan.
3. **Openings.** Door and Window take a typed width, height and sill. There is no
   kind (swing, pocket, pair, cased opening), and neither width nor place is read off
   the sheet. 4 doors and 2 windows placed of about 12 openings on the sheet. The
   Door tool places once for each pick of the tool; later clicks only pick a wall.
4. **Floor, rooms, roof.**
   - **The Floor tool refused this shell** ("points 4 and 5 are the same point"), in
     the window and at the command line from the walls; a floor was made from typed
     points.
   - 4 rooms named; 1 got an area (8 % above the sheet's figure, the wall's thickness
     in it); **3 said "no loop of walls closes round its point"**.
   - The roof in the window is a hip of four planes only. Pitch and eave height are
     typed.
   - **Whole job** frames the addition and not the page, in plan and in 3D: the first
     trial's second fault is mended (call 354). The button shows only once a wall
     exists.
   - An elevation sheet is only another plan laid under the level. Nothing reads a
     height or a pitch off it.
5. **The trades.** At the command line: 21 starter items set down (receptacles,
   switches, lights, registers, fixtures), 4 runs, 8 strip footings, and starter
   assemblies applied by hand to every thing: 285 cost lines. The starter's items
   need Import, Sample catalog first. **Not in the window at all**: a footing, beam,
   post or pad; a gable roof; waterproofing; crown. Base and trim is one line a room.
   Framing is a switch only.
6. **The money.**
   - The starter has no prices, and a price list brought in reached 0 of the
     assemblies' lines (it matches materials; the lines are not made of materials).
     Before any price the estimate said "none" and listed what it left out.
   - Made-up prices typed on 213 lines. **72 stayed unpriced**: every labor line ("no
     production rate"), and the footing's bars (refused over the letter case of a
     unit).
   - Divisions with lines: 2, 3, 6, 7, 8, 9, 10, 12, 15, 16. Division 11 reads "no
     figure". 1, 4, 5, 13, 14 have none.
   - Clashes: 5, then 7 with a pipe and a duct in; 4 were the worker's own
     placements. Wall against wall, roof, footings and openings are not tested, and
     the program says so.
   - VIF list: 89 questions, sorted by dollars. The top rows are the sheet's scale,
     the roof's footprint, the door type, the floor and wall heights: true, but they
     are everything Assumed rather than questions for the field.
   - A typed height on one wall made it Known and the material figure moved.
7. **Out.** At the command line: the workbook (333 formulas), CSV, IFC (no fault
   under IfcOpenShell's checker), glTF, BCF, DXF, the field's sheet, the three lenses,
   the database workbook. **The window's Export menu has only** IFC, the estimate
   (Excel and CSV), the catalog, the three reports and the VIF list: no field's sheet,
   database, DXF, glTF, BCF or plan set.

## Each seat

- **Electrician**: no panel, circuits or home runs; devices one at a time; one line.
- **Plumber**: runs are straight pieces at one height, no vent or waste logic; a
  starter fixture's sizes read "as its sheet says" where no sheet gave them.
- **HVAC man**: no loads, no sizing; registers and one duct, a line a run.
- **Framer**: walls half a thickness off the drawn wall; heights assumed; no framing
  hours, since no labor line has a rate.
- **Roofer**: hip only; nothing from the elevation.
- **Mason**: stucco in Division 9 with the wall; footings only at the command line;
  no stem wall or slab edge as a drawn thing.
- **Finish carpenter**: base and trim one line a room; no crown; casing not counted
  off the sheet.
- **Builder**: labor missing in every division; prices cannot be brought onto the
  lines.
- **Engineer**: no beam, post or header tool in the window; bearing not marked.
- **Architect**: three rooms without an area, the floor refused, walls off the drawn
  line, doors without a kind.
- **Homeowner**: a plain cream box and roof; a price only after assemblies applied
  by hand, one thing at a time.

## The ten faults, worst first (the worker's order)

1. The window's lock stays behind when its holder is killed; every later window run
   waits for good.
2. Nothing is priced out of the box; a price list cannot reach the assemblies' lines;
   no labor line has a rate.
3. The Floor tool refuses this shell.
4. No footing, beam, post or foundation tool in the window.
5. The found walls have no control in the window; at the command line 9 of 15 whole,
   4 missed, counters read as walls.
6. Face does nothing on a drawn sheet.
7. Doors and windows have no kind and take nothing from the sheet; the Door tool
   places once a pick.
8. Elevations give no pitch, height or gable; the roof is a hip typed by hand.
9. 3 of 4 rooms have no area because the partitions do not close.
10. The Export menu lacks six of the files; the scale's clicks land 0.3 % off with no
    mark that a tick was held.

## What worked without a fault

A sheet in by the list or a typed path. Scale from one dimension. 24 of 24 corner
clicks held something. Wall lengths and messages in plain words. Marking a wall
existing. Whole job on the addition. Rooms by a click, with an honest "no loop
closes". The estimate refusing a total it cannot stand behind, and the recap by
division. VIF sorted by dollars. A Known measurement moving the price. The workbook's
live formulas. IFC4 clean under the checker. The three lenses.
