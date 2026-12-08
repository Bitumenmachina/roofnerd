# Lettering no larger than the window has room for (call 283, piece L): written before it is built

The window is never laid out in fewer than 680 by 424 units (a unit is a dot divided
by the lettering's step: 1.00, 1.15, 1.30, 1.50). The step shown is the step chosen
or the largest under it that leaves the model window that many units each way.

## By hand: the step shown, for a step chosen and a window in dots

| Window | Chosen | x1.15 | x1.30 | x1.50 | Shown |
|---|---|---|---|---|---|
| 720 x 520 | 4th | 626.1 wide: no | | | **1st** |
| 800 x 520 | 4th | 695.7 x 452.2: room | 615.4 wide: no | | **2nd** |
| 900 x 520 | 4th | 782.6 x 452.2: room | 692.3 x 400.0: not high enough | | **2nd** |
| 884 x 552 | 4th | room | 680.0 x 424.6: room | 589.3 wide: no | **3rd** |
| 1019 x 636 | 4th | room | 783.8 x 489.2: room | 679.3 wide: no | **3rd** |
| 1020 x 635 | 4th | room | room | 680.0 x 423.3: not high enough | **3rd** |
| 1020 x 636 | 4th | room | room | 680.0 x 424.0: room | **4th** |
| 1024 x 696 | 4th | room | room | 682.7 x 464.0: room | **4th** |
| 1024 x 696 | 2nd | room | | | **2nd** (never larger than chosen) |
| 720 x 520 | 1st | | | | **1st** (always let) |

These ten are a test of the window's crate (`screen.rs`), exact.

## In the window (`demos/lettersw.sh`), the job the made-up whole house

**Session a, a screen of 720 by 520 (the window is 720 by 520).**
1. As opened: the map's row `lettering<TAB>0<TAB>1.00<TAB>0`.
2. `on "Larger lettering"`: the row is still `lettering 0 1.00 0`; the messages
   (`map.said`) hold, once, **"No room for larger lettering in a window this size.
   Make the window larger first."**, and no "Lettering set one step larger."
3. The job's menu shut (Esc), at rest in Plan: the dock's box and the view's
   cluster's box (`float` rows) do not lie over each other; no `float` box lies
   over another; every `float` box is whole inside 720 by 520.
4. `on "Wall"`: Wall is in hand: the card's name is on the map
   (`type model 13 1A44C2 ... Wall`). Esc.
5. `on "Smaller lettering"`: the row is still `0 1.00 0`; said: "The lettering is
   as small as it goes."

**Session b, a screen of 1020 by 708 (the window is 1020 by 636: 708 less the 72
the desktop keeps).**
1. `on "Larger lettering"` three times: after each the row reads `1 1.15 1`, then
   `2 1.30 2`, then `3 1.50 3`; "No room" is never said. A fourth press: still
   `3 1.50 3`, said "The lettering is as large as it goes."
2. The menu shut, at rest in Plan on the level "foundation" (the longest name the
   sample house has): the dock and the view's cluster stand side by side, the
   cluster's left edge at least 12 units (18 dots) right of the dock's right edge
   (by hand: 680 - 16 - 243.3 - 382 - 16 = 22.7 units); no `float` box over another;
   each whole inside 1020 by 636.
3. The dock's opener pressed: the list's box is whole inside the window, its top at
   24 dots or lower (by hand: 636 - 132 - 476 = 28). Wall's row is on the map inside
   the list's box. `on "Wall"`: Wall is in hand (as a4). Esc. `on "All items"`:
   the list of items stands (its heading is on the map).

**Session c, a screen of 1019 by 708 (the window is 1019 by 636).**
1. `on "Larger lettering"` twice: `2 1.30 2`. A third press: still `2 1.30 2`, and
   "No room for larger lettering…" is said.

**Session d, the window made smaller under its lettering.** A screen of 1366 by
768 (the window is 1366 by 696). `on "Larger lettering"` three times: `3 1.50 3`
(910.7 by 464 units). The menu shut. Then the window is made 900 by 600
(`xdotool windowsize`).
1. The row reads **`lettering 2 1.30 3`** (by hand: 900 / 1.50 = 600 wide, no room;
   900 / 1.30 = 692.3 wide and 600 / 1.30 = 461.5 high, room). Said, once:
   **"Lettering shown smaller to fit this window. It comes back when the window is larger."**
2. The window made 1366 by 696 again: `3 1.50 3`; nothing more is said.
3. What is kept between runs is the step chosen: a test of the window's crate
   (a window with room for the third step only, the fourth chosen: the settings'
   text holds the fourth).

**Red proof**, on the programs of before (`SCRATCH/278L/bin`): a2 reads
`lettering 1 1.15`; a3 after three presses has the cluster over the dock (the
survey's figures: 251 by 60 dots); c1 reads `3 1.50`; d1 reads `3 1.50`. Kept in
`SCRATCH/283L/`.

**Pictures to read as a person:** a3; b2; b3 with the list open; d1.
