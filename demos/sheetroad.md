# sheetroad: one road for the walls found on a drawn sheet (calls 357 M3, 366)

Written before the move. Finding the walls a drawn sheet shows and laying them is done
inside the command line today (`crates/cli/src/found.rs`, `sheet_run`), where the window
cannot call it. It moves to `crates/files`, which both can call. Nothing a person sees
changes: this demonstration holds the command line to what it said and wrote before,
to the letter.

    demos/sheetroad.sh        # BUILDOS_OLD=<a folder holding the program as it was>

## The sheets (all made up, drawn by scripts already in `demos/`)

- A: the sheet of `demos/bandwalls.py` (walls as filled bands: ten new walls and four openings,
  the standing house's two walls, and two more found in doubt).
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
  same reply and the same job file. On sheet A, by hand (`demos/bandwalls.md`): the ten new walls and
  the standing house's two are laid, twelve; the two in doubt are not; openings of 4 ft,
  3 ft, 3 ft and 2 ft 6 in.
- **s6** `find-walls ... --lay --take <a wall in doubt>` (sheet A: the shelf): the same.
- **s7** the refusals: `--take 99`, `--plan 9`, a box wholly off the sheet: the same
  words and exit, and the job file untouched.
- **s8** the road itself, called without the command line (a test beside the command
  line's, so the command it is held against is the one just built): on sheet A it finds
  the ten new walls, lays twelve and leaves two in doubt, and the job it lays is, byte for byte, the
  job `find-walls --lay` writes.

## Call 464: the job file's sums re-taken

A wall now keeps the measures of its faces (`outside_length`, `outside_area`,
`outside_net_area`, `inside_length`, `inside_area`, `inside_net_area`,
`both_faces_net_area`). Eighteen lines that lay walls leave a job file with those in it, so
their job-file sums in `demos/sheetroad-was.txt` are the program's of today. The replies and
exits are the kept ones, unchanged, and against the program as it was the job files differ
by those seven measures and nothing else. `BUILDOS_OLD` naming a program from before call
464 fails those lines and `record`, for that reason.

## Call 515, contract 488F2a: seventeen records re-taken

Sheets A and B leave walls that enclose nothing: out of doors is now the side away from
the turn their chain makes, so the outside and inside lengths and areas of one wall on A
and of four on B differ. The replies are the kept ones, unchanged. Sheet C is a plan set the
program writes itself, whose strings are to the outside faces since call 511 (36 ft 6 in
where it was 36 ft): it is another sheet, and the program before this piece says and leaves the
same of it, byte for byte.
