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
   piece's line is Known, from "made-up plan". The tee is Assumed. Pipe 1 stays a finding,
   pipe 2 a question. Pipe 3 is now in the tee's box: a question. 4 clashes, 3 to verify.
3. A tee put at (12, 25), `--status Known`: B's pieces stay Assumed, from "made-up eye", and
   pipe 4 stays a question. The tee rests on B and is Assumed. 4 clashes, 3 to verify.
4. The duct is 20 + 9 + 20 + 5 = 54.00 LF before and after.
