# Contract 283V: a survey of the smallest windows at the largest lettering

For one worker, on a model that is not the lead's. Issued 2026-12-07, while the dock
piece's commit check ran: it changes nothing and builds nothing. What is mended from
it is a call of its own.

You are a worker on BuildOS (code folder `/home/user/roofnerd/plumbline`). You change
**nothing in the repository**: no source, no script, no document, no commit. You run
the program's window on its virtual display with the kit the demonstrations use, take
pictures and the window's own map, read them as a person, and write what is there.
The lead decides what is mended from your notes; you find, you do not decide.

SCRATCH is `/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad`.
Everything you write goes under `SCRATCH/small/` (your script, logs, pictures, and
your notes `SCRATCH/small/notes.md`, **written as you go**, one case at a time: a
limit can cut you off mid-run).

## Why

A judge found (finding D14) that at 1024 by 768 at the largest lettering the card of
the tool in hand is no wider than the short dock: Wall's Height field is cut, its
"Set by" buttons and its hint are gone, and the card is about 250 dots tall with one
line of fields in it (picture: `SCRATCH/278E/pics/1024x768-wall-in-hand.png`). And
the lead knows the dock's open list of tools is cut at its head in a window under
about 406 units high (a unit is a dot divided by the lettering's step: 1.00, 1.15,
1.30, 1.50). Nobody has yet looked at the least window (720 by 520) at the larger
steps. Before a mend is designed the lead needs to know what is so there.

## How to run

- Read first: `demos/window.sh` (the kit: `open_window`, `on "Name"`, `shot`, `park`,
  `found`), `demos/waysw.sh` sessions c and d (how a session is opened at a size:
  `session_at NAME WxH`; how Larger is pressed three times; how the map's lines are
  read), and `crates/app/src/map.rs` lines 1 to 130 (what the map's rows mean:
  `float` is a box floating over the model; `type` is a piece of lettering with its
  box and words; a control's row is its place).
- Write one script, `SCRATCH/small/smallprobe.sh`, on the pattern of `demos/waysw.sh`
  (it may `source` the kit from `demos/window.sh`). It is yours and stays in SCRATCH.
- The programs: the frozen pair in `SCRATCH/278L/bin` (`PLUMBLINE_BIN`). **Build
  nothing.** No cargo command at all.
- The window lock: a window run must have the machine to itself, so your script is
  run by the runner, which takes its turn and holds the lock. From `plumbline/`:
  `WINDOW_RUN_FROM=SCRATCH/small WINDOW_RUN_OUT=target/window-run-small PLUMBLINE_BIN=SCRATCH/278L/bin tools/window-run.sh smallprobe`
  (with SCRATCH written out in full). Its log is
  `target/window-run-small/smallprobe.1.log`. The runner runs a script that fails a
  second time: yours ends with `exit 0` whatever it found, and writes what it found
  to its log and to files. Another worker is building and running window
  demonstrations on this machine; the runner makes you take turns, so your call may
  wait a long time before it starts. Wait with a background command, not by asking.
  Never create, remove or touch `/tmp/buildos-window.lock` or its queue by hand, and
  never start the window outside the runner.
- A run of more than about forty minutes holds everyone else up: cut the cases into
  two or three scripts (`smallprobe`, `smallprobe2`, ...) and call the runner once
  for each.
- The renderer is slow (about a frame a second at worst). Pictures are read only
  after the run has ended.
- If something you need is refused or not allowed here, stop and report it; do not
  work around it and do not ask anyone to do it for you.

## The cases

The job is the made-up whole house: `SCRATCH/278L/bin/plumbline sixteen <file>`.
Sizes: **720 by 520** (the least window), **1024 by 768**. Lettering: the third and
fourth steps (x1.30: Larger pressed twice; x1.50: three times). Eight cases a size
and step pair where it makes sense; for each, a picture and the map kept beside it:

1. At rest, in Plan, the job's menu shut (press Esc or click the model to shut it
   after pressing Larger; say how you shut it).
2. The dock's opener pressed, its list open.
3. Wall in hand (through the list if that is where Wall is).
4. Door in hand.
5. The tool whose first field is "What it is" in hand (the dock's name for it:
   find it on the map or in `crates/app/src/tools.rs` `fields`).
6. The View list open.
7. The level's list open; the Layers list open (one picture each).
8. The job's menu open.

## What to write, for each case

From the map (figures in dots, and in units = dots divided by the step):

- every `float` box: x, y, w, h; is it whole inside the window; does it lie over
  another `float` box (say which, and by how many dots each way);
- for the card of the tool in hand: each `type` row that is its lettering (the
  tool's name, each field's label, "Set by", "Centerline", "Face", the hint): is its
  box whole inside the card's box and inside the window;
- for an open list: is every row's lettering inside the list's box and the window;
  which rows are cut or off the window; can the first tool ("Wall") and the last
  row ("All items") be pressed (try: `on "Wall"`, then say what the map's `tool`
  line says is in hand);
- the dock's line and the view's cluster: do they stand side by side or one over
  the other; what words each shows.

From the picture, as a person opening it for the first time: what is cut, what is
over what, what cannot be read, what cannot be reached. One or two lines a case.

Copy the pictures to `SCRATCH/small/pics/` under names that say the case
(`720x520-l4-wall.png`: size, step 1 to 4, case).

## Report (your final message, short)

A table: case, size, step, what is wrong (or "nothing"), the figures that show it.
Then the three worst things in order. Then what you could not do and why. Do not
propose mends.
