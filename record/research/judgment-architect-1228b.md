# Judgment, not ruled: architect (with the structural engineer), the model as a designer exchanges it

Commit judged: `a0682a8`. Date 2026-12-28. A judge finds; it does not decide.

## Setup

- `cargo build -p buildos` (the `--offline` build failed for want of a crate; built with the network).
  `B=$PWD/target/debug/buildos`. Work done in a `mktemp -d` folder. The window was not started.
- `pip install ifcopenshell` (0.9.0.post1), used only as an outside checker and editor.
- `$B sixteen h.json`; `$B export ifc h.json h.ifc`; `tools/ifc-check.py h.ifc` (no fault, both samples);
  `tools/fetch-plans.sh` (the public USDA 7213 set).

## Findings, worst first

### 1. A door or window read from a model is put in the wrong place, and a moved one is not seen (wrong quantity and position; silent). Architect.

The reader takes a door's or window's centre as *placement origin + half its width* and does not
read where the solid's profile actually sits.

Reproduce (python with ifcopenshell on `h.ifc`): for the first-floor "west door" and its opening,
(a) move `ObjectPlacement` to the door's centre (x 8.0 to 9.333333) and set the profile's centre to
(0, 0). The solid is unchanged (8.0 to 10.667 both before and after, measured with `ifcopenshell.geom`).
(b) leave the placement and move only the profile 3 ft east (solid now 11.0 to 13.667).

    cp h.json t.json
    $B import ifc t.json a.ifc --status Known --source rev    # (a)
      "west door, first floor: moved 1 ft 4 in east"         # it did not move
    $B import ifc t.json b.ifc --status Known --source rev    # (b)
      "this model is already in the job: nothing was brought in ... in the same place"  # it moved 3 ft

Into an empty job (`$B new n.json X; $B import ifc n.json a.ifc --status Assumed --source rev; $B show n.json door-0045`):
(a) reads "center, along the wall 10.6667 ft" where the right figure is 9.3333; (b) reads 9.3333
where the right figure is 12.3333. The same with the "west window": (a) "moved 2 ft 6 in east"; (b) nothing.

Placing a door's origin at its centre with a centred profile is an ordinary way for a design program
to write one, so every door and window of such a model would arrive shifted by half its width, with
no note. It also shows in the plain revision case: widening the west door's profile about its own
centre to 3 ft was reported as "moved 2 in east".

### 2. The BIM file's standard quantities are not the program's quantities (two figures for one thing). Architect, engineer.

`h.ifc`, each wall carries both `Qto_WallBaseQuantities` (what a BIM program's schedule reads) and
`BuildOS_Quantities`, and they disagree inside one element:

| first floor wall | Qto Length / Gross / Net | BuildOS, takeoff and estimate |
|---|---|---|
| east | 28.0 / 280 / 248 | 28.5 / 285 / 253 |
| north | 40.0 / 400 / 370 | 40.5 / 405 / 375 |
| west | 27.5 / 275 / 243 | 28.5 / 285 / 253 |
| sum of four | 136.0 LF, net 1,196 SF | `takeoff`: 138.00 LF, net 1,216.00 SF |

Second floor: Qto net 1,057.5 SF against takeoff 1,075.50. Foundation: Qto 136.0 LF, takeoff 138.67 LF.
(Qto measures the butted solid; the program measures the outside face round the corner. An architect
scheduling walls from the file gets less siding than the estimate prices.)

Footings, same file: footing 1 `Qto` length 42.0, volume 84 CF; `BuildOS_Quantities` 40.0 and 80 CF.
Footing 4: 26.0 / 52 against 28.0 / 56. Totals agree (272 CF); no footing but 2 and 3 does.

### 3. One short wall past a corner takes the corner boards off all four walls (wrong money; flagged, not explained). Architect, builder.

    $B sixteen h.json; cp h.json c.json
    $B wall c.json "first floor" "Outside wall, 6 in" --points "40,0 46,0" --height "10 ft" --status Known --source mine
    $B estimate c.json

The 18 LF second-floor lines stay; all four first-floor outside walls read
`Corner boards, 5/4 x 6 cedar   Unknown`, "the line has no quantity to price: a figure it is worked
out from is not known". The north and west corners have not changed. The message does not name the
figure (it is "outside corners", seen only by `show c.json wall-0012`) or say what to do. The job cost
goes from 394,705.37 to 394,175.00. The same happens when a designer's model comes back with the
south wall 6 ft longer and is taken with `--take`. `vif c.json` still says "1 line item with no price
yet" and names no corner board, so the four dropped lines are not on the list of things to go and find
out. Right: 14 LF at each corner that still stands.

The new stub itself is reported only as "nothing is priced on 1 thing that could be (1 wall)", with
no name or id.

### 4. The BIM file sent out carries the sender's folder path (private data leaves the machine). Architect, builder.

Trace anything over a drawing, then export:

    $B drawing g.json main floor --file <plans>/usda-7213-two-bedroom-farmhouse.pdf --page 4 --status Known --source plan
    $B calibrate g.json floor --from "186,204" --to "555.3,204" --distance "41'-3\"" --status Known --source plan
    $B wall g.json main ext --points "186.1,252 555.3,252 555.3,468 186.1,468" --closed --face outside --height "8 ft" --on floor
    $B export ifc g.json g.ifc ; grep -c "home/user" g.ifc        # 21 lines

"traced from floor (../../home/user/roofnerd/plans/usda-...pdf, page 4)". On a builder's machine
that is their user name and their client folders, handed to whoever gets the model. The HTML pages
do not carry it. `show` prints it on every traced value too.

### 5. What a designer looks for in the BIM file and does not find (misleading / loss). Architect.

- `IfcSpace.Name` is empty on all 10 rooms; the room name is in `LongName` and the number (101)
  only in a custom set. A design program shows rooms with no number.
- First-floor spaces are extruded 10 ft, through the 12 in framed floor above (ceiling is at 9 ft).
  Living room solid 6,147 CF; clear is 614.7 x 9 = 5,532 CF.
- The door and window marks the architect's page prints (D1 to D9, W1 to W17) are not in `IfcDoor.Tag`
  or `IfcWindow.Tag`; no types (`IfcDoorType`) and no materials (the last two are said in the export's notes).

### 6. The architect's page leaves out the heights a section is drawn from (untidy / missing). Architect.

`$B export page h.json a.html --for architect`:
- Roof: areas, pitch and edge lengths only. No eave height (the job holds 18.625 ft), no overhang,
  no ridge height, no plate height.
- Rooms: area only. No room number, no clear sizes (`takeoff` has them), no ceiling height, no total.
- Pitch is written "6 in/12". A drawing says 6:12 or 6/12.
- Footings read "length 40'-0\"" beside foundation walls of "outside length 40'-8\"", with nothing to say
  one is on the centre line. It reads as a footing shorter than the wall it carries.
- A finding says "Kitchen sink, double bowl and door". The page's own schedule calls that door D5;
  two doors on two floors are called "door".

### 7. A roof check nobody can read (a word). Architect, engineer.

A 40 x 24 house, walls 8 ft, `roof ... --pitch 3.5:12 --eave-height "8 ft" --overhang "2'6\""
--height-above-plate "4 in"`, all Known. `vif` and the page say:

    "Roof 4 3/4 in above the walls' top plus 4 in above plate: 8 ft 8 3/4 in at the outside face, top at 8 ft."

The arithmetic holds (8 ft + 30 in x 3.5/12 = 8'-8 3/4"), but the sentence does not say what is wrong
or which figure to change. The geometry itself checks: ridge 12.229 ft, ridge 16 ft long, hips
20'-11 1/4", 1,359.4 SF.

### 8. Clash list: the header says 2 in or less is not a clash, and a 5/16 in overlap is a confirmed one (misleading). Architect.

`clashes h.json`: "Within tolerance (2 in or less, not a clash): 8" holds a sink 1 13/16 in into a wall.
Above it, "water service ... and waste from the kitchen sink ...: overlap 5/16 in" is a hard clash, and the
page says "Clash confirmed ... One has to move." There may be a rule (pipe against pipe has no
tolerance), but neither the list nor the page says it. The other four hard clashes read as real, and
each names two things and a place.

### 9. A room line drawn through a room's own point leaves half the space in no room (silent loss; edge). Architect.

A 20 x 12 house (outside face), partitions at x = 8 and from (8, 6) east; `room "west room" --at "3,6"`,
then `room-line --points "0.5,6 7.8125,6"`, then `room "nook" --at "3,9"`:
"west room is already in this space. Part it with a wall or a room line first". `takeoff` shows the west
room as the south half only (5 ft 6 in deep), rooms 160.42 SF where there were 200.64, and `check` says
the job checks out. The north half (about 40 SF) belongs to nothing and cannot be named. Reproduced twice.

### 10. Small ones (untidy / a word).

- One quantity, two printings on the estimate: "599.8056 SF" gypsum and "599.81 SF" paint on the same
  partition; "179.9414 SF" flooring and "179.94 SF" ceiling. No estimator carries four decimals of a SF.
- Dimensions mix forms: "24 ft 1.52 in", "1 ft 4.95 in" beside "41 ft 2 7/8 in".
- `calibrate` usage ends "points are x,y in feet", but `--from` and `--to` are places on the page.

## What held

- Sample slab 40.5 x 28.5 = 1,154.25 SF to the outside face, the same in `takeoff`, the estimate, the
  page and the BIM file; perimeter 138.
- Outside walls in `takeoff` and the page: 40'-6" and 28'-6". Door and window sizes agree between the
  job, the page and `OverallWidth` / `OverallHeight`.
- Rooms are clear sizes and add up: 39.5 x 15.5625 and so on, total 1,057.96 SF.
- My own house with a partition ending on a partition and two rooms: every length, face area and room
  area matched by hand (floor 240, outside face 576, inside faces 928.125, rooms 200.64).
- A wall run 4 ft past its corner: floor 256.25 SF and lengths right, and the floor command says so.
- A hand-changed model (south wall 46 ft, door removed, L-shaped slab, a wider door): the slab (+162 SF),
  the wall and the removal were each reported rightly, nothing changed without `--take`, and what was
  taken arrived Assumed with what was left out of the money named. Bringing the unchanged model into
  its own job brought in nothing. A new job said `--status Known` was lowered to Assumed, and why.
- The plan: a scan is said to be a scan, with no lines to snap to and no scale; calibrated on 41'-3" it
  reported 1" = 8' 0 1/2" (printed 1/8" = 1'-0"). Traced outside length 41'-2 7/8".
- A size with no unit ("4") was refused and said why. A second thing by a name in use was refused clearly.

## Not run

The window; `tools/check.sh`; any demonstration script; the workbook and CSV writers; BCF and glTF; a
model from another program (the changed models above were my own edits of the program's file, so
finding 1 is proven on those, not on a file from a named product); `find-walls`; maker's sheets and models.
