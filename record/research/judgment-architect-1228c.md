# Judgment, not ruled: the architect's seat (drawing and model exchanged)

Commit judged: `dd061aa7`. A fresh judge at the command line. Seat: the
architect, the structural engineer looking over the shoulder.

Setup: `cargo build -p buildos` (the `--offline` build would not resolve
here). IfcOpenShell 0.9.0 and openpyxl in a scratch venv; pytest added so
the schema's rules ran. `tools/fetch-plans.sh` fetched the public plan.
All work in a scratch folder. Not run: the window, the gates, the tests,
any demonstration, DXF, BCF, glTF.

`B=target/debug/buildos`; `S='--status Known --source t'`.

## Findings of the cold walk (worst first)

### 1. A slab's reach past its walls is measured from the wall line, not the outside face. Wrong quantity in a sentence.

    $B new f.json F
    $B level f.json first --elevation "0 ft" --height "9 ft" $S
    $B type f.json wall W --thickness "6 in" $S
    $B type f.json floor S --thickness "4 in" $S
    $B wall f.json first W --points "0,0 40,0 40,28 0,28" --closed --face center --height "9 ft" $S
    $B floor f.json first S --points "-0.25,-0.25 10,-0.25 10,-6.25 20,-6.25 20,-0.25 40.25,-0.25 40.25,28.25 -0.25,28.25" $S
    $B check f.json

Said: `floor 1 reaches 6 ft 3 in past its walls from 10,-6.25 to 20,-6.25`.
By hand: the outside face is at y -0.25, the edge at -6.25: **6 ft**. The
area (1,214.25 SF) and edge (150 LF) are right. The same "6 ft 3 in" comes
after taking a designer's revised slab in from IFC. Seat: architect,
engineer. Patrick's rule is the outside of the wall.

### 2. A wall that runs on past a corner drops the corner boards of all four walls, and says a wall that butts another "ends free". Money left out (named).

Sample: in the IFC the first floor's south wall was lengthened from 40 to
44 ft by hand, then `$B import ifc h-copy.json mod.ifc --take --take-out
--status Assumed --source rev`. Said:
`left out of it now: north wall, Corner boards...: outside corners not known
(south wall ends free)` and the same for west, south and
`east wall ... (east wall ends free)`.
The east wall does not end free: its end is on the south wall's side. The
corners NW, NE and SW are plain outside corners and are not touched by the
change. From an empty job: four walls `"0,0 44,0"`, `"40,0 40,28"`,
`"40,28 0,28"`, `"0,28 0,0"`, a line `corner_board_length` on each: all
four `unknown (its ring of walls is not closed: wall-0004 ends free)`, and
wall 2 is told it "ends free". It is said, not silent. Seat: architect,
estimator.

### 3. Counts of things that are all Assumed are printed with no mark, which the page says means Known. Reads surer than it is.

    $B import ifc r.json h.ifc --status Assumed --source "designer model"
    $B takeoff r.json

Every door and window is `~` in `show`, yet the takeoff says
`    doors 5, windows 8` with no mark, under the heading
`(no mark) Known`; the same for `5 pieces of equipment, 13 fixtures placed`.
Every other line on that floor is marked `~`. Also on a traced plan with all
values Assumed (`doors 1, windows 1`). Seat: every one.

### 4. A second roof drawn over the first is taken without a word. Counted and priced twice.

    $B sixteen aq.json --assembled
    $B roof aq.json again --points "0,0 40,0 40,28 0,28" --pitch 6:12 --eave-height "18.625 ft" $S
    $B check aq.json          # "job checks out"
    $B takeoff aq.json        # two roofs: 14.09 SQ and 12.52 SQ
    $B estimate aq.json       # the sixteen: 355,347.19 -> 357,155.49

The new roof's eaves, hips and ridge are priced by themselves. Neither
`roof` nor `check` says it lies over another roof. A door or window laid
over another is refused; a roof is not. Seat: architect, roofer.

### 5. "Within tolerance (2 in or less, not a clash)" beside hard clashes of 5/16 in. Two rules, one said.

    $B clashes h.json

Hard: water service / kitchen waste `overlap 5/16 in`, grille / cold main
`1 1/4 in`, waste / lighting cable `1 3/16 in`. Then the heading
`Within tolerance (2 in or less, not a clash)` over overlaps up to
1 13/16 in. A designer reads that anything under 2 in is not a clash. The
heading does not say it applies only to things set against walls and
fixtures. Also: a lighting cable bends; a designer would call that one a
note. The other four are real, and each names two things, a place, a level
and a room. Seat: architect, MEP.

### 6. The architect's page leaves out what an architect looks for first. Misleading by omission.

`$B export page h.json pg.html --for architect`: rooms have a name and an
area only (no room number, no clear size, no ceiling height), though
`takeoff` has the clear sizes, and the IFC the number and the height. The roof has area and pitch: **no
eave height, no overhang, no plate height**. Seat: architect.

### 7. The sample's own roof overhangs 9 in past the wall, not 1 ft as a roof drawn by the verb does.

The sample's footprint is -1,-1 to 41,29 over wall LINES 0,0 to 40,28: eave
144 LF. The verb with `--overhang "1 ft"` on the same walls measures from the
outside face: eave 146 LF. No screen claims an overhang for the sample, so
nothing is said wrong; it is the sample not following the program's own
rule. Seat: architect.

### 8. A roof pitch is written three ways. A word.

`3.5:12` (takeoff), `3.5 in/12` (architect's page, `show`), and the plan
says 3 1/2 : 12. `pitch 6 in/12` on the page is not how a drawing says it.

### 9. Lengths in hundredths of an inch. A word.

Traced walls: `41 ft 2.33 in on its outside face`; room `40 ft 6.33 in ×
23 ft 0.57 in clear`. The page says the same wall `41'-2 1/4"`. A drawing
says fractions, and elsewhere the program does (`15 ft 6 3/4 in`).

### 10. Small ones.

- A new type from an IFC take is named `door 42 in by 80 in`; the same
  message calls the size `3 ft 6 in by 6 ft 8 in`.
- Calibrate says `41'-3" is 370.5 on its page` with no unit (points).
- `drawings` prints the plan as
  `../../../../../../home/user/roofnerd/plans/usda-...pdf`.
- A returned IFC loses that a floor was laid to the outside face: the
  takeoff's `floor: ... to the outside face of the walls` line is gone and
  the notes do not name it among what was not read (area is unchanged).
- The floor's difference reads `8 corners where the job has 40 ft 6 in by
  28 ft 6 in`, which does not say the new overall size.

## What held

- Both sample IFCs: no fault against schema and rules. 20 walls, 9 doors, 17
  windows, 2 floor slabs, 4 footings, 10 spaces, openings and fills 26/26.
- Slab 1,154.25 SF, 138 LF, -0.25 to 40.25 by -0.25 to 28.25: the same in
  IFC, takeoff and the page. Door and window sizes, sills and marks the same
  in IFC and page. Room areas add to 1,057.96 SF and are clear sizes.
  Footing concrete 10.07 CY = 272 CF. Outside wall quantities in the IFC
  carry the estimate's 40.5/28.5 beside the body's 40/28/40/27.5.
- The same IFC back into its own job is refused with the counts and what to
  do. Into a new job: everything came, all Assumed, with plain notes; 5 hard
  and 8 small clashes again.
- A hand-changed IFC (south wall +4 ft, a door removed, a slab with a bump,
  a door widened): all four named rightly, nothing changed until `--take`,
  `--take-out` named the $945 that went.
- Plan: cover pages and scans are said to have no lines; `41.25` with no
  unit is refused with why; `1/8" = 1'-0"` worked out rightly; window past a
  wall's end, over another, or taller than the wall is refused with the
  limit; a roof clear of its walls is warned.

## Not run

The window; a vector plan PDF; DXF; BCF; glTF; the workbook's cells; the
`--with` copies; a maker's model.

## The earlier findings, tried again

Read `judgment-architect-1228b.md` only after the above was written.

**1. A door or window from a model put in the wrong place: held (mended).**
Edited `h.ifc` by python as that judge did: (a) placement moved to the
centre, profile centre 0, solid unmoved; (b) profile alone moved 3 ft east.
`import ifc` into the job: (a) "already in the job" (nothing moved); (b)
`west door, first floor: moved 3 ft east`, and the same for the window. Into
an empty job: (a) centre 9.3333 and 7.5 ft; (b) 12.3333 and 10.5 ft, all
right. Door widened about its own centre to 3 ft: `3 ft by 6 ft 8 in where
the job has 2 ft 8 in ...`, no false move.

**2. Two sets of quantities in the BIM file: as ruled (call 534/538D).**
The file now says on each set `the base quantities are the body's; these are
the estimate's, an outside wall's read at its outside face round the corner`.
The two still differ (136 and 138 LF); ruled, not a break.

**3. A wall past a corner takes the corner boards: changed; held for the
stub, not held for a wall lengthened in a model.**
The stub `--points "40,0 46,0"` on the sample: corners now 1, 1, 2, 2 and the
boards stay (south and east lose the one corner that is gone). Mended.
The south wall itself made 46 ft in `h.ifc` and taken with `--take`: all four
first-floor walls `Corner boards ... Unknown`; `south wall ends free`, `east
wall ends free` (it does not). That was the last sentence of the old finding
and is finding 2 above. Changed for the better: `vif` now lists the walls and
the message says to type the LF.

**4. The sender's folder in the BIM file: held (mended).**
A job traced over the USDA plan, `export ifc p.json p.ifc`: `grep -c
"home/user" p.ifc` 0, no `../`; sources read `traced from A4
(usda-7213-two-bedroom-farmhouse.pdf, page 4)`.

**5. What a designer looks for in the BIM file: held (mended), but for the
types and materials, which the export says are not written.**
`IfcSpace.Name` `101` with LongName `living room`; first-floor rooms stop at
9 ft; `IfcDoor.Tag` D1 to D9.

**6. Heights missing from the architect's page: seen, still so** (held for
533Z). Finding 6 above.

**7. The roof check nobody can read: seen, still so** (533Z). `check: roof 4
3/4 in above the walls' top plus 4 in above plate: 8 ft 8 3/4 in at the
outside face, top at 8 ft`, and `check` says the job checks out.

**8. The clash header: seen, still so** (533Z). Finding 5 above.

**9. A room line through a room's own point: held (mended).** `room-line`
now answers `room line 1 goes through west room's own point: west room is now
the 40.22 SF on one side of it` and `... is in no room ... add a room there`,
and `check` says it again. (In my run west room kept the other side from the
one that judge saw; it is said either way.)

**10. Four decimals of a SF, mixed dimension forms: seen, still so** (533Z).
`599.8056 SF` beside `599.81 SF`; `179.9414 SF`.
