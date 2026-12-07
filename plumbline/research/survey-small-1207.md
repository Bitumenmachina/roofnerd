# Survey: the smallest windows at the largest lettering (contract 283V, 2026-12-07)

A worker on another model than the builder's, changing nothing and building nothing,
ran the frozen programs of `e2da58d` on the virtual display at 720 by 520 (the least
window) and at 1024 by 768 (the window there is 1024 by 696), at the third and fourth
steps of lettering (x1.30, x1.50), and read the window's map and its pictures. Its
script, maps and 38 pictures were kept outside the repository. Figures are in dots;
a unit is a dot divided by the step. What was decided from this is call 283.

## What it found

| Case | Size | Step | What is wrong |
|---|---|---|---|
| At rest, Plan, job's menu shut | 720x520 | 3 | The view's cluster (x216, y448, 483x52) lies over the dock (x21, y416, 316x83) by 121x52. Delete is hidden, Move half hidden. |
| At rest | 720x520 | 4 | The same, 251x60. Delete hidden, the opener's word cut. The Next chip lies over the price's card by 32x23 and the job's pill by 8x60. A message and the pointer's strip stand over the plan. |
| At rest | 1024x768 | 3, 4 | Nothing. Dock and cluster side by side. |
| The dock's list open | 720x520 | 3 | The list is 163x1089 at y -683..406: one tool to a line. Wall (y -641) to Duct are above the window, Pipe cut at its top edge. Only Conduit, Cable, Fitting, Connect and All items (y380) are on the screen. |
| The dock's list open | 720x520 | 4 | The list is 78x1256 at y -868..388. Wall (y -820) to Pipe are above the window. Rows are cut at the list's side. |
| The dock's list open | 1024x768 | 3, 4 | Whole inside the window (y237..582; y88..564). At step 4 it covers the Next chip (347x48), as an open list does. |
| Wall in hand | 720x520 | 3, 4 | Could not be done: Wall is off the window. A press where it should be took Duct (step 3) and Pipe (step 4). |
| Wall in hand | 1024x768 | 3 | The card is 455x221, the dock 465 wide. Thickness and Height whole. "Set by" and Centerline run to the card's edge (box x372, w185); Face is gone. No hint. The card is empty below its one line of fields. |
| Wall in hand | 1024x768 | 4 | The card is 367x255, the dock 365 wide. Height is cut at the card's edge. "Set by", Centerline and the hint are gone. |
| Door in hand | 720x520 | 3, 4 | Not reachable. |
| Door in hand | 1024x768 | 3 | Sill height is outside the card (x377, w125). |
| Door in hand | 1024x768 | 4 | Width and Height only; Height cut; Sill height gone. |
| Fixture in hand ("What it is") | 720x520 | 3, 4 | Not reachable. |
| Fixture in hand | 1024x768 | 3 | The size field is cut at the card's edge. |
| Fixture in hand | 1024x768 | 4 | Only "What it is". The size's label and field are gone. |
| View list open | 720x520 | 3, 4 | Whole in the window; it covers part of the dock (80x21; 203x24). |
| View list open | 1024x768 | 3, 4 | Nothing. |
| Levels list open | 720x520 | 3, 4 | Whole in the window; at step 4 it covers the dock by 203x24. |
| Levels list open | 1024x768 | 3, 4 | Nothing. |
| Layers list open | 720x520 | 3, 4 | Whole in the window; covers the dock by 80x21 and 203x24; its body ends in "more below". |
| Layers list open | 1024x768 | 3, 4 | Whole (at step 4, 510x467 at y133..600). |
| Job's menu open | 720x520 | 3, 4 | About four rows show; Larger lettering, Smaller lettering and Help are below ("more below"). |
| Job's menu open | 1024x768 | 3, 4 | Whole. |

## Its three worst, in its order

1. At 720 by 520 no building tool can be taken in hand at either step: the dock's
   open list is 1089 to 1256 dots tall and begins 683 to 868 dots above the window.
2. At 1024 by 768 the card of the tool in hand is no wider than the short dock: at
   the fourth step Wall loses "Set by", Centerline and its hint and Height is cut,
   Door loses Sill height, Fixture loses its size; at the third the cards are still
   cut at their right edge. The hint shows in no case at either size.
3. At 720 by 520 the view's cluster lies over the dock (121x52; 251x60), the lists
   of View, Levels and Layers cover part of the dock, and the Next chip lies over
   the price's card and the job's pill.

## What it could not do, and one thing it saw beside its brief

- No card of Wall, Door or Fixture was ever on the screen at 720 by 520.
- It did not confirm that pressing "All items" there opened the list of items.
- At 1024 by 768 at the fourth step, after Wall was pressed in the list, the map's
  `tool` row named no tool in hand while the picture showed Wall's card. The lead
  read its maps: a `tool` row says which controls on the screen are tools and in
  which group, not which is in hand, and Wall was then a row of the shut list (a
  `way` row). Nothing is wrong there. The tool in hand is read from the card's own
  lettering: its name at 13, in the accent colour (`type model 13 1A44C2 ... Wall`).
- Its first run at 720 by 520 left the job's menu open (its own check looked for a
  row scrolled away inside that menu); it mended its check and ran that size again.
  Every figure above is from the second run.
