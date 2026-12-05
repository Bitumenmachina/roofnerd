# Every sheet opens whole: a demonstration, written before it is built

Call 264, piece 3d. The sheets that open over the model (the job's menu, Bring in, Write out, the tool chest, Keys,
What was said, the first job's steps, Layers, View, Levels) were each judged by eye, one at a time. This demonstration
opens each by the word on its control, reads what the program says of itself (the map) and takes one picture of it.
It is `demos/sheetsw.sh`, on the sample whole house (`plumbline sixteen`), driven through `demos/window.sh`'s kit only.

## The two views

- **1600 by 960 at the default lettering** (a 2560 by 1440 screen, the model window at its own size).
- **1366 by 696 at the largest lettering** (a 1366 by 768 screen, "Larger lettering" pressed three times, as `demos/quietw.sh`
  does it: x1.50).

## What each sheet is checked for, exactly

For each of the ten sheets, in each view: its control is pressed by name; then, on the map,

1. the sheet's title is drawn: a piece of lettering with the sheet's title lies inside the sheet's box (the job's menu has no
   title; its last row, "Lettering", stands for it);
2. every control the map lists inside the sheet (a control whose middle lies in the sheet's box) has its box whole inside
   the window: left and top at 0 or more, right and bottom at the window's width and height or less;
3. at 1600 by 960 no "more below" strip stands in it (it is not looked for at 1366 by 696, where a long sheet may scroll).

A picture is taken (`F12`); the sheet is put away the way a person does it (Escape); and the map is read again: the sheet's
box is gone.

Then, in each view: a wall of the house is picked, Move is taken, the pointer is pressed on the wall and drawn part way
along a move with the button still down; one picture; and the map says a move is in hand: the words of the Move tool's card,
"Click a point on it, then where that point goes; or press on it and drag.", are drawn.

## Worked by hand

Ten sheets and one move, two views: 11 lines in each, 22 lines. A sheet whose title were not drawn would print `FAIL
<sheet> (<view>): title`; a control 0.5 dot past the foot of the window would print the control's name and its bottom
against the window's height. A sheet that did not open by the name given prints `FAIL <sheet>: not opened`. The script's
status is 0 only when all 22 lines are PASS.

Pictures: `demos/captured/sheets/<view>/NN-model.png` (view `1600` or `1366`), numbered in the order of the list above:
01 job menu, 02 Bring in, 03 Write out, 04 tool chest, 05 Keys, 06 What was said, 07 the first job, 08 Layers, 09 View,
10 Levels, 11 a move part way along. (`NN-sheet.png`, the estimate window, comes with each and is not looked at here.)

## Findings

A line that fails on the program as it stands is a finding and is reported as printed. It is not weakened, and the
program is not mended in the piece that wrote this.

## What call 267 point 5 added

Line "tool chest (1600 and 1366): no button named Close stands in it; its put-away mark does". From the map taken with the tool chest open: the sheet is the rect
"Tool chest sheet"; a control stands in it when the middle of its rect is inside the sheet's. By hand: before the mend the list opens with a flat button "Close"
(named "Close tool chest"), so a control named Close tool chest stands in the sheet and "Put the tool chest away" does not exist: the line reads FAIL with
"a button named Close stands in it; its put-away mark does not stand in it". After: no Close, and the round-less mark "×" at the title's right is named
"Put the tool chest away" and stands inside the sheet: PASS. (The map's name for the old button was "Close tool chest"; the sheet's own name is the sheet.)
