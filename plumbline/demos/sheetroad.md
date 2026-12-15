# sheetroad: one road for the walls found on a drawn sheet (calls 357 M3, 366)

Written before the move. Finding the walls a drawn sheet shows and laying them is done
inside the command line today (`crates/cli/src/found.rs`, `sheet_run`), where the window
cannot call it. It moves to `crates/files`, which both can call. Nothing a person sees
changes: this demonstration holds the command line to what it said and wrote before,
to the letter.

    demos/sheetroad.sh        # PLUMBLINE_OLD=<a folder holding the program as it was>

## The sheets (all made up, drawn by scripts already in `demos/`)

- A: the sheet of `demos/bandwalls.py` (walls as filled bands; ten walls, four openings,
  a shelf and a counter's back in doubt).
- B: the sheet of `demos/wallruns.py` (walls as pairs of lines).
- C: the plan set the program writes itself (`plan-set`, as `demos/planwalls.sh` makes it).

## The lines

For each sheet, brought into an empty job and scaled as its own demonstration does, the
old program and the new are given the same commands, and each reply and each job file
written is compared byte for byte:

- **s1** `find-walls <job> <sheet>`: the same reply.
- **s2** `find-walls ... --within` a box round the house, and (sheet A) a box half off
  the sheet: the same reply.
- **s3** `find-walls ... --dimensions`: the same reply.
- **s4** `find-walls ... --lay`: the same reply and the same job file.
- **s5** `find-walls ... --lay --doors "6 ft 8 in" --windows "3 ft" "6 ft 8 in"`: the
  same reply and the same job file. On sheet A, by hand: ten walls, and openings of 4 ft,
  3 ft, 3 ft and 2 ft 6 in.
- **s6** `find-walls ... --lay --take <a wall in doubt>` (sheet A: the shelf): the same.
- **s7** the refusals: `--take 99`, `--plan 9`, a box wholly off the sheet: the same
  words and exit, and the job file untouched.
- **s8** the road itself, called without the command line (a test in `crates/files`):
  on sheet A the walls it finds are the ten, and the job it lays is, byte for byte, the
  job `find-walls --lay` writes.
