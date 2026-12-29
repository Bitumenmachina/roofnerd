# Posts, beams and pad footings in the takeoff; a size written "5/4 x 6" (demos/structure-takeoff.sh; DECISIONS.md calls 291 and 319)

Written before the piece is built. Every job here is made up.

## What is wrong today (the lead's run, 2026-12-11, on the programs of f0224a4)

A job with a beam, a post and a pad footing on its ground level, and a strip
footing round it: `buildos takeoff` lists the walls, "footings 4  80.00
LF" and "~ footing concrete  4.12 CY", and says nothing of the beam, the
post or the pad. `buildos show` gives the pad its form area and its
volume, so the model has them; the takeoff does not carry them. A framer
and a concrete man each take off from that list.

A trim line named "Corner boards, 5/4 x 6 cedar" is drawn 3 1/2 in by 3/4
in and says "the line names no size", where "5/4x6" (no spaces) is read as 1
in by 5 1/2 in. The sample whole house's own trim lines are written with
the spaces.

## The job, made with the command line from empty

"Post and beam (not a real job)". A ground level at 0 ft, 9 ft high. Four
walls of a 24 ft by 16 ft box, 6 in thick, Known. A strip footing under
them, type "Footing 20 x 10" (20 in wide, Assumed), 10 in deep, on the same
four lines. A beam type "LVL 3 1/2 x 11 7/8" (Assumed), one beam from 12,0
to 12,16, its top at 9 ft. A post type "6x6 post" (5 1/2 in by 5 1/2 in,
Assumed), two posts 8 ft high at 12,4 and 12,12. A pad type "Pad 36 x 36"
(3 ft by 3 ft, Assumed), two pads 12 in thick at 12,4 and 12,12, their tops
1 ft below the floor.

## By hand

| | |
|---|---|
| strip footings | 4, 24 + 16 + 24 + 16 = **80.00 LF** (as today) |
| strip footing concrete | 80 ft x 20/12 ft x 10/12 ft = 111.11 CF = **4.12 CY**, Assumed (as today) |
| pad footings | **2**, Assumed as their type's size is: `~2` (call 542) |
| one pad's concrete | 3 ft x 3 ft x 1 ft = 9 CF = 0.3333 CY |
| pad footing concrete | each pad's figure is held to 4 places as every quantity is, 0.3333 CY; the two are 0.6666 CY, shown **0.67 CY**, Assumed (the type's width and depth are Assumed) |
| posts | **2**, Assumed the same way: `~2` |
| beams | 1, **16.00 LF** |

The strip footing's concrete and the pads' are two lines and are not added
together: one is formed in a trench and one in a box, and they are priced
apart (the starter assemblies "Footing" and "Pad footing, formed").

## What is shown

1. `buildos takeoff` on the job, under its ground level, after the
   footings' two lines and before the floors:

       footings 4         80.00 LF
     ~ footing concrete   4.12 CY
       pad footings ~2
     ~ pad footing concrete 0.67 CY
       posts ~2
       beams 1            16.00 LF

   (the columns as the takeoff already sets them; the first two lines as
   they are today, to the character).
2. A level with no pad, post or beam prints none of the four lines: the
   sample whole house's takeoff (`buildos sixteen`, then `takeoff`) is
   byte for byte what it is today, and its file is ea720735ebadb007 (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before call 505, 945f47204b9a39b0 before call 464).
3. One pad marked to demolish and one existing to remain: the lines say so
   the way the walls' and the strip footings' do (call 158), and nothing is
   counted twice.
4. A pad whose thickness is not known: the concrete line is no total and
   says what it leaves out, by the pad's name; it is never 0 CY and never
   the sum of the others without a word. (Call 324: the program has no
   entry yet that says a drawn thing's size is not known, so the script
   writes it into a copy of the job file, which is the builder's own to
   edit, and the program says of that copy that its figures do not agree
   with what is drawn. The model's rule is held by the model's own test.
   The takeoff's older lines say how many are missing and not yet which.)
5. The figures are the model's: `takeoff`'s 0.67 CY is the sum of the two
   `volume` figures `show` gives the pads (0.3333 CY each), and a line
   "Concrete" by `volume` priced on each pad comes to the same CY on the
   estimate, pad by pad. One arithmetic.
6. A trim line "Corner boards, 5/4 x 6 cedar" on a wall: its pieces read
   "1 in by 5 1/2 in" and say the size is the line's own ("5/4x6", the
   one way a lumber size is written back), not "the line names no size". "Exterior casing, 5/4 x 4 cedar": 1 in by 3 1/2 in. "1 x
   8": 3/4 in by 7 1/4 in. A line that names no size ("Corner boards,
   cedar") still says so and is still drawn 3 1/2 in by 3/4 in. "24 x 36
   window casing" names no lumber size and reads none.
7. No quantity and no price of any job moves with point 6: the pieces'
   lengths, the line's LF and its dollars are what they were
   (`demos/sixteen-trim.sh` passes untouched).

## What the judge found (call 326): three points more

A cold judge (`research/judgment-takeoff-1212.md`) found no wrong money and
three things in how a size is read. By hand, each on a corner-board line of
a wall:

8. "Corner boards, 2 x 4 ft panel", "2 x 4' panel" and "2x4 ft panel": a
   size with feet after it is a sheet's, not lumber's. Each is drawn 3 1/2
   in by 3/4 in and says "the line names no size". Today the first two are
   drawn as a 2x4 (new with this piece) and the third was already.
9. "Corner boards, 1 x 4 over 5/4 x 6": drawn 3/4 in by 3 1/2 in from "1x4",
   and the piece's source ends "; the line also names 5/4x6". Today the
   second size is passed over without a word.
10. "Corner boards, 1 x 2 cedar" and "6/4 x 6": a size the trade writes
    that is not one of the sizes drawn. Drawn 3 1/2 in by 3/4 in, saying
    "1x2 is not a size this draws" ("6/4x6 is not a size this draws") in
    place of "the line names no size". This is said where the first figure
    is 4 or less and the second 12 or less; "24 x 36 window casing" and "6
    x 5/4" still name no size.

No quantity and no price moves with any of the three.

## What the second judge found (call 330): four points more (piece T2)

A second cold judge (`research/judgment-takeoff-1212b.md`) found points 8 to
10 as written and no dollar, length or saved byte moved, and four things
more in how a size is read. By hand, each on a corner-board line of a wall:

11. **Every size the words name is said.** "Corner boards, 1x6 over 1x2":
    drawn 3/4 in by 5 1/2 in from "1x6", and the source ends "; the line
    also names 1x2". "1x2 over 1x6": the first size that is drawn is drawn
    (1x6, 3/4 in by 5 1/2 in) and the source ends "; the line also names
    1x2". "1x6 1x2 1x8": "; the line also names 1x2 and 1x8". "1x2 over
    3x6" (neither drawn): 3 1/2 in by 3/4 in, "1x2 is not a size this
    draws", and the source ends "; the line also names 3x6". Today a size
    not drawn is passed over wherever another size is drawn.
12. **A figure with more written on it is not a lumber size.** "1 x 6.5",
    "1 x 6 1/2", "1 x 6-1/2", "1 x 6/4", "1 x 5/4", "3/4 x 6 3/4", "1.2 x
    4" and "0.2 x 6": each is drawn 3 1/2 in by 3/4 in and says "the line
    names no size". The rule: the second figure is not followed by a point
    and a digit, by a slash and a digit, or by a space or a hyphen and a
    fraction; the first figure has no digit and point before it. "Use 1 x
    6. Paint." is still 1x6 (a full stop is not a decimal). Today the first
    six draw a 1x6 or a 1x5 and quote it as the line's own words, the
    seventh says "3/4x6 is not a size this draws", and the last two draw a
    2x4 and a 2x6.
13. **The marks a phone types.** "2 x 4 ′" and "2 x 4’ panel" (the prime
    and the curled single mark) are feet: no size named. "1 x 6 ″" and
    "1 x 6”" (the double prime and the curled double mark) are inches: 3/4
    in by 5 1/2 in from "1x6". Today "2 x 4 ′" draws a 2x4.
14. **"1 by 6" is 1x6.** "Corner boards, 1 by 6": 3/4 in by 5 1/2 in from
    "1x6". "5/4 by 6": 1 in by 5 1/2 in from "5/4x6". "2 by 4 ft panel"
    names no size (point 8). "stand by 6 boards" and "paint by 2 coats"
    name no size: "by" is read only between two figures. Today "1 by 6"
    names no size.

No quantity and no price moves with any of the four.

## What the third judge found (call 333): three writings more (piece T3)

`research/judgment-takeoff-1212c.md`. Each is a size drawn, or named, that
the words do not say. By hand, on a corner-board line of a one-wall job
(`trim --pieces`):

15. **Of three figures in a row the first two are the size.** "Corner
    boards, 2 x 2 x 8" is a 2x2 eight feet long: its line says "2x2 is not
    a size this draws" and holds "2x8" nowhere. "1 x 2 x 8": "1x2 is not a
    size this draws", and no "2x8". "2 by 2 by 8" reads as "2 x 2 x 8"
    does. "2 x 4 x 8": 1 1/2 in by 3 1/2 in from "2x4", and it does not
    also name 4x8. "1 x 6 x 8": 3/4 in by 5 1/2 in from "1x6", as today.
    "1x6 over 1x8" still also names 1x8: two sizes, not three figures in a
    row. Today "2 x 2 x 8" is drawn 7 1/4 in wide from "2x8".
16. **More written on a figure, the other ways it is written.** "1 x 6,5",
    "1 x 6 - 1/2", "1 x 6 -1/2", "1 x 6 1 / 2" and "1 x 6 / 4" name no
    size ("the line names no size"). "1x6, 5.5 in", "1x6 - 2 pieces" and
    "1x6 / painted" are still 1x6. Today the five are drawn as 1x6.
17. **A whole number written before the first figure.** "1-1/4 x 6" and
    "1 1/4 x 6" name no size. "5/4 x 6" is still 1 in by 5 1/2 in. Today
    "1-1/4 x 6" says "1/4x6 is not a size this draws", which the words
    never say.

No quantity and no price moves with any of the three.

## What the fourth judge found (call 337): the mend of point 17

`research/judgment-takeoff-1212d.md`. Point 17 took a size away that the
words do say, and left one writing of its own fault standing. By hand, on
the same corner-board line:

18. **A number before a thickness by the quarter is a count.** Lumber's
    thickness by the quarter is written as a fraction of one or more: 4/4,
    5/4, 6/4, 8/4. A whole number before it is no mixed number. "2 5/4x6
    boards", "12 5/4x6" and "3-5/4 x 6" are 5/4x6: 1 in by 5 1/2 in, "from
    the line's own words". A whole number before a fraction less than one
    ("1-1/4 x 6", "1 1/4 x 6", "2-1/2 x 6") is still a mixed number and no
    size. With T3 as handed back, "2 5/4x6 boards" is drawn 3 1/2 in by
    3/4 in and says "the line names no size"; before T3 it was 5/4x6.
19. **A hyphen with a space on each side.** "1 - 1/4 x 6" names no size,
    as "1-1/4 x 6" does, and holds "1/4x6" nowhere. "2 - 1x6" is still
    1x6, and "2 - 5/4x6" is 5/4x6. Today "1 - 1/4 x 6" says "1/4x6 is not
    a size this draws".

No quantity and no price moves with either.

## Not this piece's

The window's Takeoff tab and the left panel's list gain the four rows in a
later window piece (the level's sums are the model's, and both windows read
them). The post that stops a foot above its pad and says nothing (call 291,
point 2). Joists and rafters.
