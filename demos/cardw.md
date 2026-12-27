# The card of the tool in hand, whole at every window (call 283, piece C): written before it is built

The card stands on a line of its own above the dock and the view's cluster, as wide
as its parts ask, never wider than the window less its margins (16 units a side) and
never wider than 980 units. A part (the tool's name, a field with its label, "Set
by" with its buttons, the entry field, a button) is never cut or squeezed and goes
down a line whole. The hint may break its words, is never narrower than 240 units,
and where less is left for it goes down a line and takes the card's width.

## By hand

Units are dots divided by the step. From the survey's maps (`research/survey-small-1207.md`)
a line of fields is 40 units high (a label of 11 over a field), a line of the hint
16.2, the card's padding 6 above and below, 14 at each side, 12 between parts.

The parts on one line, with the card's sides, as the map has them in a window of
1600 by 960 (the card less the hint and one gap; call 289 put these right: the
first hand figures were about 483 for Wall and 557 for Fixture, and were too
many): Wall's **427 units**, Door's **384**, Fixture's **495** (call 290: its size field 120 units, 24 more than the 471 of before). The hint is held
to 354 units at most.

| Window | Step | Units inside the margins | Left for the hint (the units less the parts less 12) | So |
|---|---|---|---|---|
| 1024 x 696 | x1.50 | 650.7 | Wall 211.7, Door 254.7, Fixture 143.7 | beside for Door; on a line of its own for Wall and Fixture (under 240) |
| 1024 x 696 | x1.30 | 755.4 | Wall 316.4, Door 359.4 (held to 354), Fixture 248.4 | beside for all three |
| 720 x 520 | x1.00 | 688 | Wall 249, Door 292, Fixture 181 | beside for Wall and Door; on a line of its own for Fixture |
| 1600 x 960 | x1.00 | 1568 | 354 for each | beside; the card 794, 751 and 862 wide |

The card's height: one line of parts and the hint beside them is 6 + 40 + 6 = 52;
with the hint below on one or two lines, 52 + 6 + 16.2 or 32.4 = 74.2 or 90.4.
**No card here is taller than 100 units** (150 dots at x1.50, 130 at x1.30, 100 at
x1.00). Today it is 170 units (255 dots at x1.50, 221 at x1.30).

### Wall and Door with "Priced as" (call 378 put it on the card; call 406)

"Priced as" with what it reads is a part like the others: its label (11) over a box
230 units wide that does not shrink, 42 units high with its label (the map at 1600 by
960: the box 26, its label 14, 2 between). It is never cut or squeezed and goes down a
line whole where the line has no room. With it and one gap of 12 the parts of a line are
Wall's **427 + 12 + 230 = 669 units** and Door's **384 + 12 + 230 = 626**.

| Window | Step | Units inside the margins | Wall (669) | Door (626) |
|---|---|---|---|---|
| 1024 x 696 | x1.50 | 650.7 | more than the room: "Priced as" goes down a line; the first line is 427, the second "Priced as" with 28 of sides, 258, and beside it 650.7 - 258 - 12 = 380.7 for the hint (more than 240: beside); the card 650.7 wide (976 dots) | one line; 650.7 - 626 - 12 = 12.7 left for the hint (under 240): on a line of its own; the card 650.7 wide |
| 1024 x 696 | x1.30 | 755.4 | one line; 74.4 left: the hint on a line of its own; the card 755.4 | one line; 117.4 left: on a line of its own; the card 755.4 |
| 720 x 520 | x1.00 | 688 | one line; 7 left: on a line of its own; the card 688 | one line; 50 left: on a line of its own; the card 688 |
| 1600 x 960 | x1.00 | 1568 | the card held to 980; 980 - 669 - 12 = 299 for the hint, beside, on two lines (32.4, under the 42 of the line) | held to 980; 342 for the hint, beside |

The card's height with "Priced as": a line of parts is 42 (the line that holds "Set by"
or "Priced as"), so one line with the hint beside is 6 + 42 + 6 = 54 (56 dots with the
card's edge at x1.00); with the hint below, 6 + 42 + 6 + 16.2 + 6 = 76.2; Wall at x1.50,
"Priced as" down a line and the hint beside it, 6 + 42 + 6 + 42 + 6 = 102 (156 dots with
the edge; the map of the mended card has 153 dots, 102 units with the edge: its first
line, without "Priced as", is 2 units lower than the hand's 42). At most, a line of parts, a line for "Priced as" and two lines of hint below,
6 + 40 + 6 + 40 + 6 + 32.4 + 6 = 136.4 (call 406's figure): **a card that says "Priced
as" is no taller than 140 units**; a card without it stays at 100.

Before the mend, at 1024 by 696 at x1.50, the Wall card did not go down a line: it was
1,020 dots wide in 976 of room, its parts on one line (call 406). The card's least width
was the width of its parts on one line, and it was not let be narrower than its line.

At 1600 by 960 both cards are 980 wide (the most a card is) and 56 dots high: Wall 16,
816, 980 by 56; Door 16, 816, 980 by 56. These are K7's boxes for Wall and Door from
call 406; before "Priced as" they were 794 by 56 and 785 by 54 (Door's line was 40 high
with no part of 42 on it).

## In the window (`demos/cardw.sh`), the made-up whole house, Plan, the job's menu shut

Three windows: a screen of 1024 by 768 at the third step and at the fourth (Larger
pressed twice, three times), and a screen of 720 by 520 at the first step. In each,
Wall, then Door, then Fixture (the tool whose first field is "What it is") is taken
in hand with `on`, and Esc puts it down. For each of the nine, from the map:

- **K1** the card's box (`float`) is whole inside the window less 16 units a side;
- **K2** every piece of the card's lettering (`type` rows) is whole inside the card's
  box: the name (13, the accent colour); each label (Wall: Thickness, Height, Set by;
  Door: Width, Height, Sill height; Fixture: What it is, Size L x W x H, ft, Height
  AFF); Wall's buttons Centerline and Face; the hint;
- **K3** the hint is there, in a box at least 240 units wide, or as wide as its words
  on one line where that is less;
- **K4** the card is no taller than 100 units; a card that says "Priced as" (Wall, Door)
  no taller than 140 (call 406);
- **K9** (call 406; Wall and Door) "Priced as" is whole: its label and its box are whole
  inside the card's box, the box is 230 units wide (not squeezed), and what it reads
  stands in its box;
- **K5** the dock's box has the left, the top and the height it had before the tool
  was taken in hand;
- **K6** no `float` box lies over another.
- **K8** (call 290; Fixture, in each of the four windows) the example in the field
  "Size L x W x H, ft" is whole: its lettering (the `type` row of the example) is no
  wider than the field's room, 106 units. On the programs of before the room is 82
  and the line is red.

And once, a screen of 2560 by 1440 (the window is 1600 by 960), the first step:
- **K7** the card's box for Wall, for Door and for Fixture has its left, its top
  and its height within 2 dots of the box on the programs of before (taken in the
  red run); its width is within 2 dots of before, or it is narrower and the card
  ends 15 dots (14 units of padding and its edge) after its last piece of
  lettering, within 2 dots (call 288: before, Door's card was stretched to the
  width of the column it shared with the dock, 785 where its parts ask 751).
  For Wall and Door the boxes "of before" are the mended card's at 1600 by 960,
  16, 816, 980 by 56 each (call 406: the card is wider by the part call 378 put on
  it); Fixture's is as it was.

**Red proof**, on the programs of before (`SCRATCH/278L/bin`), kept in
`SCRATCH/283C/`: at 1024 by 768 at the fourth step Wall fails K2 (Height's label
ends at 411, the card at 391), K3 (no hint) and K4 (255 dots); at the third step
Wall fails K2 ("Set by" ends at 557, the card at 476), K3 and K4 (221 dots). What
720 by 520 at the first step shows today is not known: by arithmetic the card
has 304 units and is cut; the red run says.

**Pictures to read as a person:** each of the nine, and the three of K7.

## K8. The card is off the house (call 473 point 3, contract 472S)

On the plan, at every window and with each tool in hand, the card of the tool stands
on no part of the house: the sample house is 40 ft by 28 ft from the job's zero, so
with 0.4 ft over for the walls' faces its box is (-0.4, -0.4) to (40.4, 28.4) ft, at
the dots the map's `plan x0 y0 k` line gives. By hand on the run without the change:
at 1024 by 768, fourth step, the Wall card was 153 dots (102 units) tall from dot 411
and the house ran to 458; at 720 by 520 it was 78 tall from 354 and the house to 357.

## What contract 498S added

**The Door card keeps to its line.** The two buttons that turn a door (contract 485O) put 186 units on its line, "Flip hinge" 83, "Flip swing" 85, 4 between
them, 2 over and the gap of 12: 626 + 184 = 810 at the map, so 980 - 810 - 14 - 1 = 155 were left for the hint, under its 240, and it went down a line: K7
found the card 78 high from 794 where it is 56 from 816. "Flip" is now said once over the two and the buttons read "Hinge" and "Swing" (about 56 and 59, 119
with the 4 between), and a door's fields are 84 wide in place of 96. The line's parts are then 31 (the name) + 3 x 84 + 119 + 230 and four gaps of 12 and two
between the fields, 31 + 252 + 119 + 230 + 5 x 12 = 692; inside 980 less 30 of sides and edge that leaves 950 - 692 - 12 = 246 for the hint: beside, on two lines.
The table's Door is 692 in place of 626: at 1024 x 696 and x1.50 (650.7) and at 720 x 520 (688 less 30 of sides, 658) "Priced as" goes down a line whole, as Wall's does.

**The dock stands by itself at the foot.** K5 found it one dot lower with Door in hand at the third step (592, then 593): the card and the dock were laid in one
column from its top, and a card whose height is not whole dots rounded the dock onto the next. The dock's row now hangs from the foot alone.

**The panel in hand folds before it covers the model** (point 2). Two more sessions: **c**, a screen of 1024 by 792 (the window 1024 by 720), and **d**, 720 by
520 (the least window), the first step, the sample house with the program's own items in it, so that the Cabinets tool has its lists. A third of 720 is 240, of 520 173.
Cabinets is taken in hand on the plan. Its panel is its own card and the card of lists over it, from the top of the one to the foot of the other.

- **P1** the panel as it is taken in hand is no taller than a third of the window's height (240 and 173);
- **P2** its name and its hint stand whole in its card;
- **P3** where all it has is taller than the third, it is folded: the map has `way<TAB>Countertop<TAB>Tool more`, Countertop is not in view, "More" opens the
  lists and the Countertop switch, and pressed again (it reads "Less") folds them; where all it has is a third or less it stands open and has no "More";
  Today: 167 tall at 1024 by 720 and 206 at 720 by 720, each under its 240, so both are so already and stand open; at 720 by 520 the same 206 is over 173;
- **P4** the dock has the left, the top and the height it had before.

No other tool's panel is over a third at any window here: the tallest, Wall's on three lines, is 104 units, at x1.50 156 dots of the 173 a third of 520 is.
