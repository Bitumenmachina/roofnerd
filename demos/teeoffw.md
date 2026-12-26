# A tee taken off in the window (call 484, contract 484W)

A tee cuts the run it is set on. Picked and deleted in the window, the run is one piece
again, as it is on the command line (`demos/fittingkeeps.md`), and nothing is said to have
left the job cost, since nothing did. What was picked goes; what was not picked stays.

`demos/teeoffw.sh` makes the job on the command line and does the rest in the window, on the
plan, with the pointer, Delete and Undo. The job is made up.

A tee as wide as its run lies wholly inside it on the screen and a click there picks the run, so
such a tee is picked by its row on the VIF list. A's branch is 8 in, so A's tee stands 1 in out
past its 6 in run: for step 2 the piece is clicked first and the tee last, with Shift, which is the
order that took the whole run before.

## The figures, by hand

One level at 0 ft. Every duct 8 ft up, supply air, 6 in round but A's branch, 8 in. Each run has a line "Duct", its true length,
at $10.00/LF. The tees are Assumed ("made-up eye"), the ducts Known.

| Run | Line | Branch | Tee | Pieces | Lines |
| A | (0, 5) to (54, 5), 54 LF | (12, 5) to (12, 14) | (12, 5) | 12 and 42 LF | $120.00 and $420.00, $540.00 |
| B | (0, 20) to (30, 20), 30 LF | (10, 20) to (10, 28) | (10, 20) | 10 and 20 LF, the 20 LF moved 1 ft north | $100.00 and $200.00, $300.00 |
| C | (0, 34) to (30, 34), 30 LF | (10, 34) to (10, 41) | (10, 34) | 10 and 20 LF, the 20 LF made 8 in round | $100.00 and $200.00, $300.00 |

No verb gives a drawn duct another size, so the script writes C's second size in the saved job.
The branches carry no line. The job cost is 540 + 300 + 300 = $1,140.00.

| | picked and deleted | what holds |
| 1 | A's tee | A is one duct, 54 LF, Known, one line, $540.00; its second piece is gone; job cost $1,140.00; the window says the two "are one run again", and does not say a cost line went nor that anything is out of the job cost |
| 2 | A's tee and A's 12 LF piece, together | the 42 LF piece stays, 42 LF, $420.00; the tee and the 12 LF go, and are the "2 things" named; "1 cost line went with it: $120.00 is out of the job cost"; job cost $1,020.00 |
| 3 | B's tee | the pieces stay, 10 and 20 LF; "not joined: they no longer meet end to end in line"; job cost $1,140.00 |
| 3b | C's tee | the pieces stay, 10 and 20 LF; "not joined: they are no longer one size, type and system"; job cost $1,140.00 |
| 4 | Undo, once, after each | the saved job is the one before the delete, whole |
