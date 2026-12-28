# Judgment (architect's seat, engineer looking on): the drawing and model as a designer exchanges them

Commit b3975d5. `cargo build -p buildos` (`--offline` failed: not every crate was on the machine).
`B=target/debug/buildos`; work in a `mktemp -d` folder. ifcopenshell 0.9.0 installed with pip,
used only as an outside reader. Plan: `tools/fetch-plans.sh` (USDA 7213, public). Window not
started. Findings are worst first. Below, `S` is `--status Known --source test`.

## Findings

**1. A wall that runs past its corner is measured longer than it is.** (wrong quantity and money,
read as Known; architect, engineer, sider)
`$B new p.json P; $B level p.json L1 --elevation "0 ft" --height "9 ft" S;
$B type p.json wall ext --thickness "6 in" S`, then four `$B wall p.json level-0002 ext --height
"9 ft" S --points` "0,0 44,0", "40,0 40,28", "40,28 0,28", "0,28 0,0".
South wall: "outside length 48 LF", "outside area 432 SF". It is 44 ft (about 44 1/4 to the outside
face, about 398 SF). The error is twice the overshoot: at 41 it says 42; at 60 it says 80 LF and
720 SF (right: about 60 1/4 and 542). A line priced on `outside_net_area` takes 720 SF.
At 60 the takeoff says walls 157.00 LF while the four outside lengths add to 80+28+40.5+28.5 = 177,
and "outside face, net 1,593.00 SF" is MORE than "wall face, gross 1,413.00 SF". The IFC from the
same job says 60.0. `check` says "job checks out". Seen twice from empty and once from a changed
IFC. A wing wall or porch return is everyday work.

**2. A revised model cannot come back into the job, and doing what the refusal says loses the
revision without saying what changed.** (silent loss; architect)
mod.ifc = the sample's h.ifc with (a) the first-floor south wall 4 ft longer, (b) the first-floor
bath door and its opening removed, (c) the second-floor slab cut back 6 ft (34.5 x 28.5).
`cp h.json again.json; $B import ifc again.json mod.ifc --status Known --source "rev B"`: nothing
in; "two floors in one place would be counted twice ... take out of the job what is already there on
that ground (here, the floor)". Done as told (`remove` floor-0009 and floor-0044, import again):
exit 0, "2 floors" brought in, "not brought in: 232 things". All 20 walls "lie along" the old ones
and are left out, the lengthened one among them ("lies along wall-0010 for 40 ft": the other 4 ft
are not mentioned). The removed door is not mentioned and the job still has 5. The job now holds the
new slab under the old walls. Removing the floors also took $19,737.68 of priced lines, which the
new floors do not get ($394,705.37 to $374,967.69). Nothing says "south wall is longer" or "bath
door is gone". (The same mod.ifc into an empty job does show the longer wall and the smaller slab,
and `check` then warns that rooms reach past the floor. That held.)

**3. Outside walls are drywalled and painted through the floor above.** (wrong quantity and money;
architect, drywall sub)
`$B sixteen h.json; $B show h.json wall-0010`: inside area 395 SF = 39.5 x 10. The first floor level
is 10 ft, the floor above is "Framed floor, 12 in", the partitions beside it are 9 ft. The ceiling
is at 9: the inside face is 39.5 x 9. Over the four outside walls about 134 SF of board and paint too
much on the first floor (about $470 at $2.40 + $1.10). The IFC agrees with the error: every
first-floor IfcSpace is 10 ft tall and runs 1 ft into the second-floor slab (z 9 to 10).

**4. In the BIM file a wall's quantity does not match its own solid.** (quantity in the BIM file
that does not match; architect)
`$B export ifc h.json h.ifc`, read with ifcopenshell geometry. East wall: solid 28'-0",
Qto_WallBaseQuantities.Length 28.5, GrossSideArea 285. North: solid 40'-0", Qto 40.5. West: solid
27'-6", Qto 28.5. Foundation wall 4: solid 27'-4", Qto 28'-8". The solids butt at the corners; the
Qto gives every wall the whole outside face. Dimension the west wall in CAD and it reads 27'-6"
where the schedule says 28'-6".

**5. Footings, the same.** (engineer) Footing 1 solid is 42 x 2 x 1 ft (84 CF); Qto Length 40,
NetVolume 80. Footing 4 solid 26 ft (52 CF); Qto 28, 56. All four add to 272 CF either way.

**6. Door and window marks move when one is removed.** (misleading; architect, supplier)
The page calls the front door D1 and the west door D2. `$B remove u.json door-0019` (a copy of the
sample), `export page ... --for architect`: the west door is now D1 and every later door moves up
one. An order or an RFI written against "D2" now names another door. The marks are only on the page:
`show` has none, IfcDoor.Tag is empty, and the printed plan has no marks at all.

**7. The printed floor plan cannot be built from.** (unreadable, missing; architect)
`$B plan-set h.json level-0007 set.pdf`. In the bath the dimensions print on top of each other
("3'-10 3/16"-54 5/8"-10 3/16"" as read). The program says so itself, twelve times ("the lettering
... lies over ..."), and writes the sheet anyway. No door marks, no window marks, no sizes of any
opening, no schedule, no clear room sizes. A door reads as a thin line in a gap, the same as a plain
opening would. Strings such as "0'-3"", "0'-1 13/16"", "0'-8 3/8"" locate fixtures and are noise
beside missing door sizes.

**8. The architect's page leaves out what an architect asks first.** (missing; architect)
`export page h.json a.html --for architect`: the roof is area and pitch only: no overhang, no eave
or plate height. No ceiling height anywhere. Rooms have no total and no number. (The two-storey
sample also has no stair and no stair opening in the second floor: nobody gets upstairs.)

**9. Out and back through the program's own IFC, the slab on grade stops being one.** (silent loss;
architect, engineer) h.ifc first-floor IfcSlab PredefinedType is BASESLAB; `$B new b.json Back;
$B import ifc b.json h.ifc S; $B export ifc b.json b.ifc` gives FLOOR. Types return as "floor 4 in"
and "floor 12 in" for "Slab on grade, 4 in" and "Framed floor, 12 in"; doors as "Door 2.5 ft × 6 ft
8 in". The page of b.json then labels ducts "16" x 8" duct, 16 in by 8 in". That the notes are "not
read" and Known comes back Assumed IS said; the slab is not.

**10. "Within tolerance (2 in or less, not a clash)" contradicts the list above it.** (misleading;
architect, coordinator) In `$B clashes h.json` three of the five hard clashes are 2 in or less:
5/16 in (water service and kitchen waste), 1 3/16 in, 1 1/4 in. The 2 in is only for things set
against a wall (SPEC, call 175) and the heading does not say so. The page calls the 5/16 in one
"Clash confirmed ... One has to move."

**11. What a designer finds missing in the IFC.** (missing; architect) No IfcWallType or other type
objects, no materials or layers, no Pset_WallCommon / Pset_DoorCommon (so no IsExternal,
LoadBearing, fire rating), IfcSpace.Name empty (the number 101 sits in a BuildOS set), door
OperationType NOTDEFINED. The export says types are not written; the rest it does not say.

**12. A name is refused where a number is wanted.** (refusal; architect) `level ... "first floor"`
then `wall t.json "first floor" ...`: "Not in this job: first floor" with no hint (with the name L1
it does say "type level-0002"). After `type t.json floor "4in slab" ...`, `floor t.json level-0002
"4in slab" --walls`: "4in slab is not a floor type" (it is one; the id works). `calibrate q.json
"sheet 1"`: "Not in this job". Wall and door types are taken by name.

**13. Words and figures.** (a word)
- Lengths as decimal inches where feet-inch-sixteenths are wanted: "24 ft 0.64 in" (tracing),
  "1 ft 4.95 in", "4.8 in", "20.00 in by 10.00 in", "0.88 in round" (clashes). The import report
  says "3.50 in", "0.30 in", "5.80 in" for what `clashes` says as 3 1/2, 5/16, 5 13/16.
- Clash points also printed as decimal feet: "(16.1438, 25.95, 2.5)".
- Pitch "6 in/12" on the page and in `show`; written 6:12 (the takeoff does).
- Calibrate, US feet: "the nearest are 1:75 and 1/8" = 1'-0"" (a metric ratio), and "30'-0" is 300
  on its page" (300 what: points).
- Printed plan: "THE WRITER OF THE SET HAS THEIR LIST", "17 THINGS ARE DRAWN WITH NO NAME IN IT".
- Takeoff's room total 1,057.96 SF is the sum of rounded rooms; the rooms are 1,057.95.

## What held

- Both sample IFC files pass IfcOpenShell's schema and rule check. Sizes of doors, windows, slab
  outline (40.5 x 28.5, 1,154.25 SF, 138 LF), room net areas and roof plane areas (by hand: 452.8,
  251.6, hips 22'-6", ridge 12') agree between IFC, takeoff and page.
- The rooms and the partitions add up to the inside of the outside walls.
- The five hard clashes each name two things, a level, a room and a point; they are believable, the
  two duct-and-vent ones in the bath wall certainly.
- The scan is said to be a scan, with no scale and nothing to snap to; nothing was guessed from it.
  A far-off calibration is warned about. Tracing the 41'-3" outline gave 41'-3".
- Pitch typed as 3 1/2:12, 3.5:12, "3 1/2 in 12" all taken; a 3 1/2:12 hip roof checked by hand
  (1,359.38 SF, ridge 16 ft, eave 148 LF).
- A level height typed 9'-1 1/8" gave the right wall face.

## Not run

The window; `tools/check.sh` and the other barred scripts. The `--assembled` sample beyond export and
the check. DXF, glTF, BCF, workbooks. Scans and maker's models. Whole tracing of the USDA plan's
partitions, doors and windows. Finding 1 was not tried with walls drawn in the window.
