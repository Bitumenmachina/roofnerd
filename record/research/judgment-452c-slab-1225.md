# Judgment: the slab's edge, and a house traced from walls (2026-12-25)

A judge in a cloud session of its own (Opus), on 72105b06, command line
only; it did not build what it judged. Calls 455 and 457. The lead's
rulings on it are call 460. Filed as it came, cut only of its start-up
commands' repeats.

## The short of it

The outline worked at the moment a slab is laid is right: 60 of 60 random
houses with mixed wall thicknesses matched an independent calculation.
What fails is around it: a wall measured in the field leaves the slab
wrong and Known; a courtyard with a partition running to it is poured
over without a word; a concrete floor thicker than 6 in is taken as
framed without a word; and nothing at the command line says which line a
slab was measured to.

## The README

- Step 1 (apt) ran as written. Step 2: rustup and cargo were already on
  the machine, so the rustup line was not run. Step 3: the clone line was
  not run (the checkout was already there). So "a clean clone installs"
  is not proven by this judge. `tools/quiet.sh cargo build -p buildos`
  took 4 min 24 s.
- "every verb, one line each": the list is 31 KB and many of its lines
  run to several hundred characters.
- `tools/ifc-check.py` needs ifcopenshell, which the README does not list.

## The start every case shares

B = target/debug/buildos; K = --status Known --source plan

    $B new j.json "Made up"
    $B level j.json ground --elevation "0 ft" --height "9 ft" $K     (level-0002)
    $B type j.json wall "2x6 wall" --thickness "6 in" $K             (type-0003)
    $B type j.json floor "House slab, 4 in" --thickness "4 in" $K    (type-0004)
    $B wall j.json level-0002 type-0003 --points "0,0 32,0 32,24 0,24" --closed --height "9 ft" $K   (wall-0005 to 0008)
    $B floor j.json level-0002 type-0004 --walls $K                  (floor-0009, 796.25 SF, 114 LF)

## Findings, worst first

1. **Wrong figure, silent. A wall's thickness measured in the field does
   not move the slab, which stays Known.** The start, then `measure
   j.json type-0003 "wall thickness" "10 in" --source tape`. Hand:
   32'-10" x 24'-10" = 815.3611 SF, edge 115.3333 LF, concrete with 5%
   10.5695 CY. Program: nothing about the slab; it stays 796.25 SF, 114
   LF, Known; `check` says its figures agree with what is drawn; its
   source still reads "the outside face of the walls on ground"; the BIM
   file's slab is still 32.5 x 24.5. With the wall Assumed and taped at 8
   in the verify list still asks for the slab's boundary with no hint the
   wall just measured is why; answering "same" makes 796.25 Known. Laying
   it again is refused ("cover the same ground"); the way out (remove and
   lay again) is not said.
2. **The same fault by two more roads.** (a) An outside wall replaced by
   a thicker one: hand 802.375 SF, 114.5 LF; program 796.25, 114, Known.
   (b) An addition drawn after the slab (walls "32,0 44,0 44,24 32,24"):
   hand for the whole house 1,090.25 SF; program 796.25, Known, nothing
   said; `floor --walls` refused. No verb changes a drawn wall's type.
3. **Wrong figure, silent. A courtyard joined to the house by a
   partition is poured over.** Walls "0,0 40,0 40,40 0,40" closed;
   "15,15 25,15 25,25 15,25" closed; partition "0,20 15,20". Hand
   1,550.00 SF, edge 200 LF. Program 1,640.25 SF, 162 LF, Known, no note.
   Without the partition the same house is refused with a clear message.
   The refusal's advice (give it by its corners, round the courtyard) is
   itself refused for an outline that goes in and back along one line.
4. **Wrong figure, silent. A concrete floor over 6 in thick, or on any
   level but the lowest, is measured as framed.** Same walls, hand 796.25
   / 114; program 768 / 112 for: "Concrete, 8 in"; "Garage floor, 6 1/2
   in concrete"; "Mat foundation, 12 in"; "Garage floor, 4 in" and
   "Concrete, 4 in" with a basement below; "Slab, no framing"; "Slab with
   truss-pattern mesh". Applying a slab-on-grade assembly after the floor
   is laid does not move the outline or say it was laid to center lines:
   "Concrete, 8 in" at a made-up $160/CY is $117.17 short on concrete.
   The order of two steps changes the concrete.
5. **Wrong figure, silent. A thin wood floor on the lowest level is
   measured as a slab.** 796.25 / 114, Known, for "Subfloor, 3/4 in T&G",
   "Hardwood over crawlspace", "Floor, 2x6 at 16 in" (5 1/2 in), "Wood
   floor" (6 in).
6. **Silent. Nothing at the command line says which line the slab is
   measured to.** The words are in the saved job and the BIM file, and
   not in what `floor` prints, `show`, `takeoff`, `estimate`, the CSV,
   the workbook, or the supplier's, subcontractor's and PM's sheets. The
   estimate's lines say how sure they are and their waste; not that the
   quantity came from the slab's area or edge, or to which line.
7. **Silent. Outside dimensions typed as they read come out 3 in too big
   all round.** A plan 40 x 28 outside to outside, 6 in walls, typed
   "0,0 40,0 40,28 0,28": slab 1,154.25 SF, 138 LF; hand 1,120, 136. To
   get it right he must type "0.25,0.25 39.75,0.25 ...". Nothing says
   `--points` on a wall are its center line; there is no option for the
   outside face; the wall verb prints only the walls' names.
8. **Wrong figure. Moving part of a front wall moves the slab only
   partly, and the warning names the wrong wall.** 6 in walls "16,0 32,0
   32,24 0,24 0,0" and a 12 in wall "0,0 16,0"; slab laid 800.3125,
   right. Move the 12 in wall by "0,-2": the next wall follows and turns.
   Hand, and the program's own fresh slab: 848.84 SF, 116.57 LF. The slab
   that followed: 832.8125 SF, 118.5 LF, Known. `check` says "floor 1
   reaches 24 ft 3 in past wall 3: more than 2 ft"; wall 3 is the back
   wall and is not at fault.
9. **Silent. A wall forgotten: the partition becomes the outside of the
   house.** Walls "0,0 32,0 32,24 0,24" not closed, partition "12,0
   12,24". Meant 796.25 / 114; program 502.25 SF, 90 LF, Known, no note
   that two walls run 12 ft on past the slab.
10. **Wrong figure by following the program's advice. A second building
    on the level.** `floor --walls` lays the house and says the other "is
    a floor of its own, given by its corners"; a second `--walls` is
    refused; the corners he has are his walls' center lines: 400 SF, 80
    LF, Known, against 420.25 SF, 82 LF.
11. **The sample.** Walls on lines 40 x 28, 6 in thick; slab corners 40 x
    28, Known. To the outside of the walls 1,154.25 SF, 138 LF. "Half of
    every outside plate hangs off the slab ... It is the first house
    anyone opens and it breaks the owner's rule."
12. **Hard to find.** "No walls enclose an area" does not say where the
    gap is: a 6 in gap, a 3 in gap and walls 1 in short at a corner give
    the same line.
13. **Hard to find.** Brick drawn as its own wall round the house is
    called a courtyard.
14. **Hard to find.** A floor type named "Slab on grade, 4 in" shuts out
    the starter library ("there is already something called ..."); none
    of the 47 assemblies comes in; it does not say to rename the type.
15. **Silent.** The starter's "Slab on grade, 4 in" has no edge form
    line, and stays 4 in on a 6 in slab (10.32 CY against 15.48).
16. **Hard to find.** Rooms and walls reconcile with the slab exactly
    (731.44 + 56.00 + 8.81 = 796.25), but no screen gives the area the
    walls stand on. A room's "gross area" is to the center lines and
    `show` does not say so.
17. **Small.** The BIM file's slab on grade is written as type FLOOR;
    IFC4 has BASESLAB.
18. **Record.** STATUS.md still listed the slab to the middle of the
    walls as not right (the lead's rewrite was not yet committed).

## What held (hand = program)

Rectangle 796.25 / 114; one wall 12 in 804.375 / 114.5; half the front
wall 12 in 800.3125 / 114.5; L 848.25 / 130; T 787.25 / 142; bump-out
813.25 / 118; angled bay 808.6644 / 115.6569; cut corner; attached garage
with 4 in walls. 60 random right-angled houses, walls 4 1/2 to 12 in,
drawn in any order and direction: 60 of 60 within 0.02 SF and 0.02 LF.
Walls run past corners, a garden wall, a partition run outside, the house
turned 30 degrees, corners clockwise: all 796.25 / 114. Whole walls
moved: the slab follows and the move says so with both figures. An
Assumed wall makes the slab and its lines Assumed. Money on 796.25 SF at
made-up prices, seven lines, to the cent. The BIM file's slab measured by
IfcOpenShell for 7 houses matched the estimate. Each saved job reads and
saves back the same.

Not done: the window (Face, the Floor tool, the Job panel's note); the
README's clone and rustup; the whole build and tests.
