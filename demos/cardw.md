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
- **K4** the card is no taller than 100 units;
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

**Red proof**, on the programs of before (`SCRATCH/278L/bin`), kept in
`SCRATCH/283C/`: at 1024 by 768 at the fourth step Wall fails K2 (Height's label
ends at 411, the card at 391), K3 (no hint) and K4 (255 dots); at the third step
Wall fails K2 ("Set by" ends at 557, the card at 476), K3 and K4 (221 dots). What
720 by 520 at the first step shows today is not known: by arithmetic the card
has 304 units and is cut; the red run says.

**Pictures to read as a person:** each of the nine, and the three of K7.
