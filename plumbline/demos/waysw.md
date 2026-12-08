# The way to a control in a menu that is shut: a demonstration, written before it is built

Call 242, point 3; contract 240B1, "before any code". A control that moves into a menu
or a sheet keeps its name, and the program says how it is reached. It is
`demos/waysw.sh`, by `tools/window-run.sh`.

## What is checked, with the figures

The sample whole house opened cold at 1600 by 960 (`plumbline sixteen`).

1. With the job's menu shut the map carries `way<TAB>Larger lettering<TAB>Job menu` and
   `way<TAB>Smaller lettering<TAB>Job menu` (2 rows at least), and "Larger lettering" is
   not among the controls in view.
2. `on "Larger lettering"` presses "Job menu", waits for a drawn frame, then presses
   "Larger lettering": the map's `lettering` line then reads step 1. `on "Smaller
   lettering"` brings it back to step 0.
3. **Red proof.** `on "No such control"` (no way, not in view) stops the session and
   writes the kit's own message, "not on screen in the model window: No such control",
   with the list of what is on screen.

## What call 278 added: the folded cluster's three, by the way a person takes

The view's cluster folded (call 278), Walk, Whole job and the north arrow are rows of
the View list. The quiet check (N8) proves where they stand; this proves they still
do what they did, pressed as a person presses them.

4. **Session c: 1366 by 768, the sample house.** First, at the lettering it opens
   with, the key F is pressed and what the window says is kept (the line "Whole job"
   gives). Then "Larger lettering" three times: the window is 1366 / 1.5 = 910.67
   units, under the 1258 at which six tools stand beside the full cluster, so the
   cluster is folded. Wanted, exact:
   - the map has `way<TAB>Walk<TAB>View`, `way<TAB>Whole job<TAB>View` and
     `way<TAB>North arrow<TAB>View` (3 of 3), and none of the three is among the
     controls in view;
   - `on "View"` opens the list: a picture, read as a person: the rows from the top
     are Walk, Whole job, the north disc with the words **North up** beside it, then
     Sun and Tilt as I zoom in; the list stands whole on the screen;
   - the list shut again, `on "Walk"` puts the view on foot (the map says so), and
     `on "3D"` brings it back;
   - `turn_to 40` (it was written `turn_by 40`; the view opens turned about 43 degrees the other way, so a turn by 40 lands near north and proves nothing: call 280), then `on "North arrow"`: the view's bearing reads north-up (0, as
     `turn_to` reads it) where it read 40 before;
   - `on "Whole job"`: the window says the same line the key F gave at the start.
5. **Session d: 1024 by 768 at the largest lettering.** The window is 1024 / 1.5 =
   682.67 units. Beside the folded cluster (370 and its 20 of slack) the dock's room
   is 682.67 - 32 - 390 - 12 = 248.67; one building tool by name asks 56 + 102 + 118
   + 34 + 18 + 6 = 334: none stands, and the opener reads **Tools**. Wanted: the map
   has `way<TAB>Wall<TAB>More tools`; a picture in which the opener reads "Tools";
   `on "Wall"` puts the Wall tool in hand (the map's tool line says Wall).
   What else is seen at this size (anything over anything, anything cut) is written
   down as found; it is not this piece's to mend.

**Red proof for 4:** on the frozen programs of before call 278 (`bin-276`) the three
have no way row at 1366 at the largest lettering (they stand on the cluster): the
first line of session c fails there, 0 of 3.
