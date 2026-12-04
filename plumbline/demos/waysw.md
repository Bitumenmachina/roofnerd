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
