# The base quantities in the BIM file are the body's (call 533, contract 533F point 1)

An architect opens the file, measures a wall and reads its base quantities beside it: the two
are the same figure, or the file is not trusted. The program wrote an outside wall's length to
its outside face, which is what the estimate is worked from, under the standard's name.

## What the standard says (buildingSMART, IFC4 ADD2 TC1, read 2026-12-28)

* `Qto_WallBaseQuantities`, Length: "Total nominal length of the wall along the wall center line
  (even if different to the wall path)."
  standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/HTML/schema/ifcsharedbldgelements/qset/qto_wallbasequantities.htm
* `IfcWall`: "The profile is given with all wall connections already resolved."
  .../ifcsharedbldgelements/lexical/ifcwall.htm
* `Qto_SlabBaseQuantities`, Width: "Nominal width (or thickness) of the slab. Only given, if the
  slab is prismatic (constant thickess)." (their spelling); the gross area leaves openings in, the
  net area takes them out.
  .../ifcsharedbldgelements/qset/qto_slabbasequantities.htm
* `Qto_FootingBaseQuantities`, Length: of a strip footing, along its path, and only where it is
  constant; the net volume takes openings and recesses out.
  .../ifcstructuralelementsdomain/qset/qto_footingbasequantities.htm

So a wall's length is its body's, corners resolved, and not its drawn line's.

## Figures, by hand

A shell 40 ft by 28 ft on its center lines, walls 6 in thick and 10 ft high, no doors.

| Wall | Body, long | Body, one side | To the outside face |
|---|---|---|---|
| south | 40.5 | 405 SF | 40.5 LF, 405 SF |
| east | 28.0 | 280 SF | 28.5 LF, 285 SF |
| north | 40.0 | 400 SF | 40.5 LF, 405 SF |
| west | 27.5 | 275 SF | 28.5 LF, 285 SF |

Each corner's 6 in by 6 in is in one wall and not two: 40.5 + 28 + 40 + 27.5 = 136 =
2 x (40 + 28), the center lines all round. To the outside: 2 x (40.5 + 28.5) = 138 LF, and it
is in the file under the program's own name, `BuildOS_Quantities`, "Length, outside face".

Then the made-up whole house (`buildos sixteen`): every wall, footing and floor, the standard's
figure against what IfcOpenShell measures of the solid it makes (openings left in). IfcOpenShell
is an outside checker and is never linked; where it is not on the machine that step is skipped
and says so.
