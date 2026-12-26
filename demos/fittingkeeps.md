# A fitting set on a run changes nothing known of its line (call 472 point 7)

A fitting cuts a run; it does not move it. Each piece keeps, for its line, the status and
the source the run had. What is Assumed is the fitting: its place along the run, its size,
and a branch drawn from it. A clash is as sure as what is in it.

`demos/fittingkeeps.sh`, on the command line from an empty job. The job is made up.

## The figures, by hand

A level at 0 ft. Every run 8 ft up unless said. Ducts 6 in round (3 in radius), pipes 1 in
round (1/2 in radius). A pipe crossing a duct at one height is in it by 3 + 1/2 = 3.50 in.

| Thing | Line | Status |
| duct A | (0, 5) to (20, 5) | Known |
| pipe 1 | (5, 2) to (5, 8), across A | Known |
| branch | (12, 5) to (12, 14) | Assumed |
| pipe 2 | (9, 10) to (15, 10), across the branch | Known |
| pipe 3 | (11.5, 4.78) to (12.5, 4.78), 8.22 ft up | Known |
| duct B | (0, 25) to (20, 25) | Assumed |
| pipe 4 | (5, 22) to (5, 28), across B | Known |
| branch of B | (12, 25) to (12, 30) | Known |

Pipe 3 passes the corner of the tee's 6 in box, clear of both round ducts: its middle is
0.22 ft north and 0.22 ft up from each duct's, 0.311 ft, and 3 in + 1/2 in is 0.292 ft.

1. Before any tee: pipe 1 in A, a finding; pipe 2 in the branch, a field question (the
   branch is Assumed); pipe 4 in B, a question. 3 clashes, 2 to verify. Pipe 3 is in nothing.
2. A tee put at (12, 5), `--status Assumed`. A is cut into (0 to 12) and (12 to 20). Each
   piece's line is Known, from "made-up plan"; its length is Assumed, as the tee's place is (call 484). The tee is Assumed. Pipe 1 stays a finding,
   pipe 2 a question. Pipe 3 is now in the tee's box: a question. 4 clashes, 3 to verify.
3. A tee put at (12, 25), `--status Known`: B's pieces stay Assumed, from "made-up eye", and
   pipe 4 stays a question. The tee rests on B and is Assumed. 4 clashes, 3 to verify.
4. The duct is 20 + 9 + 20 + 5 = 54.00 LF before and after.

## A cut run is recorded, and comes back when its fitting goes (call 484)

Each case starts from an empty job: one level, a 6 in round duct type, supply air. Unless said,
a Known duct from (0, 5) to (54, 5), 54 LF, at 8 ft, and a branch (12, 5) to (12, 14), 9 LF.
The duct carries a line "Duct", its true length, at $10.00/LF: 54 x 10 = $540.00.

| | what is done | what holds |
| 1 | a tee at (12, 5), `--status Assumed` | the job's tee names the pair [duct, piece]; the pieces are 12 LF and 42 LF, together 54, each Assumed, "cut at 6 in round tee"; lines $120.00 and $420.00, job cost ~$540.00 (marked: it rests on something Assumed); the list to verify has one question, under the tee, with $540.00 on it, saying the pieces add to the run's length wherever the cut is; a pipe across the duct at x = 5 is a finding still |
| 2 | the tee's place measured "same" | both pieces Known |
| 3 | the tee removed | one duct, 54 LF, Known, from "made-up plan", one line, $540.00; the saved job is the one before the tee but for the next number to be given out (no number is given twice) |
| 4 | a tee; a line "Damper", 1 at $25.00, put on the 42 LF piece; tee removed | not joined: "carry different cost lines"; 12 LF and 42 LF and both lines still there, $540.00 + $25.00 = $565.00 |
| 5 | a tee; the 42 LF piece moved 1 ft north; tee removed | not joined: "no longer meet end to end in line" |
| 6 | a duct (0, 0) to (20, 0), a branch up and a branch down at (10, 0), a cross | one pair; removed: the duct is 20 LF again |
| 6b | a duct of 30 LF, branches of 5 LF at 10 and 20, two tees; removed in the order put, both ways round | each time both join: the duct 30 LF, with its branches 3 pieces, 40 LF (two runs that only cross do not meet, so no one fitting cuts two runs) |
| 7 | `demos/fittingkeeps-before.json`: case 1's job (no pipe) as the program before call 484 saved it | it opens, checks, and prices $540.00; tee removed: the pieces stay, "the job does not say they were one run" |
| 8 | the job of case 1 given to the program before call 484 (`OLD_BUILDOS=<that program>`) | refused, naming `cut` |
