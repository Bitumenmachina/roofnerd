# A floor by its walls stays by its walls (contract 452C2, call 460)

`demos/slabfollows.sh`, at the command line, from an empty job. The houses, the walls and the
prices are made up. `record/research/judgment-452c-slab-1225.md` has the findings it answers.

The start, unless said: 6 in walls on center lines 32 ft by 24 ft, a 4 in "House slab, 4 in"
laid by its walls: 32.5 by 24.5, **796.25 SF**, 2 x (32.5 + 24.5) = **114 LF**.

## 1. It follows its walls

| the change | by hand | |
|---|---|---|
| the wall type measured, 10 in | 32'-10" by 24'-10": 32.8333 x 24.8333; 2 x 57.6667 | **815.3611 SF, 115.3333 LF** |
| its concrete, 4 in, with 5% | 815.3611 / 81 = 10.0662; x 1.05 | **10.5695 CY** |
| the east wall taken out | nothing encloses it: the last outline is kept, Assumed | 796.25 SF |
| the east wall drawn again, 12 in | 3 in more on 24.5: 796.25 + 6.125; 114 + 2 x 0.25 | **802.375 SF, 114.5 LF** |
| an addition 12 ft long drawn on the east | 44.5 x 24.5; 2 x 69 | **1,090.25 SF, 138 LF** |

**The slanted move.** The front is a 12 in wall 0,0 to 16,0 and a 6 in wall 16,0 to 32,0. As laid:
796.25 + 0.25 x 16.25 = 800.3125 SF. The 12 in wall goes 2 ft south and the next turns with it:
the center lines are 0,-2 16,-2 32,0 32,24 0,24, area 768 + 32 + 16 = 816. The slant is
sqrt(16^2 + 2^2) = 16.1245 long, 7.125 degrees off. Outside the lines: 0.5 x 16 + 0.25 x (16.1245
+ 24 + 32 + 26) = 32.5311. Corners: 0.125 + 0.0625 + 0.0625, at the slant's end 0.0625 x
tan(41.4375) = 0.0552, and the step at 16,-2 one half x 0.5 x 0.25 x sin(7.125) = 0.0078. In all
**848.84 SF**. The edge: 16.25 + 0.2538 + 16.3452 + 24.4707 + 32.5 + 26.75 = **116.57 LF**.

It is as sure as the least sure of its walls, and the field list asks for the walls, not for the
floor's boundary: with traced walls and a line of 796.25 SF at a made-up $2.00, $1,592.50 rides on
each wall and $1,592.50 on the list. A boundary found as drawn on site is by its corners from then
on: the wall type measured 10 in after that leaves it 796.25.

## 2. The line is a value

By the words of the type's name and its pricing alone. To the outside face, 796.25 SF and 114 LF:
"Concrete, 8 in"; "Garage floor, 6 1/2 in concrete"; "Mat foundation, 12 in"; "Garage floor, 4 in"
and "Concrete, 4 in" over a basement; "Slab, no framing"; "Slab with truss-pattern mesh". Framed, to
the same line since call 488 ruling 1 (the center lines, 768 SF and 112 LF, before), on the lowest level: "Subfloor, 3/4 in T&G"; "Hardwood
over crawlspace"; "Floor, 2x6 at 16 in" (5 1/2 in); "Wood floor" (6 in).

Said by a person it is Known: `--edge center` lays the house slab at 768, and set to the outside
after, it is 796.25. "Floor, 8 in", with a level under it (on the lowest level a floor that
says neither is a slab, call 470), is laid at 796.25, Assumed (768 before call 488); priced as "Slab on grade, 4 in" it is
Known, and the reply says so. One a person said stays where he said.

## 3. A closed space with no room in it

Walls 0,0 40,0 40,40 0,40 closed; 15,15 25,15 25,25 15,25 closed; a partition 0,20 to 15,20. The
floor is 40.5 x 40.5 = **1,640.25 SF, 162 LF**; the inner space is 9.5 x 9.5 = **90.25 SF** inside
its walls, and has no room. Left open: 1,640.25 - 90.25 = **1,550 SF**; 162 + 4 x 9.5 = **200 LF**.
Its walls moved 2 ft east with it left open: the hole goes with them, 1,550 SF and 200 LF still. The
BIM file's outline less its opening is 1,550 SF. Standing free, with no partition, the space is not
laid over: the refusal gives 90.25 SF and the way to leave it open, which lays the same 1,550.

## 4. The outline round a point

A second building on center lines 20 by 20, 18 ft east: 20.5 x 20.5 = **420.25 SF, 82 LF**, laid
`--at` a point in it, beside the first. A house with its addition, laid `--at` a point in the
addition: **1,090.25 SF**. The first floor's outline again is refused.

## 5. Three messages

* The west wall forgotten, a partition at 12 ft: the floor is 20.5 x 24.5 = 502.25 SF, 90 LF, and
  walls 1 and 3 run on 12 ft past it.
* The last wall stopped 6 in short of the first: the two ends are named, and the 6 in.
* A floor by its corners 4 ft out on the south for 16 ft, 0,-4 to 16,-4: the walls'
  outside face is y = -0.25, so the reply of `check` says 3 ft 9 in (4 ft, from the line, before
  contract 542A; call 455) and the place, and does not name the back wall. For the slanted move, nothing.

## 6. The BIM file

The slab is a BASESLAB. "Floor, 12 in" is a FLOOR.
