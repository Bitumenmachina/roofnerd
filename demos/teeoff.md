# A tee taken off at the command line, and a run's size changed (call 484, contract 496T)

What `demos/teeoffw.md` has in the window, at the command line: a tee cuts the run it is set on, and
removed, the run is one piece again. Nothing leaves the job cost, so nothing is said to have left it,
whether the run is priced by a line or by an allowance. And a run drawn at one size is given another.

`demos/teeoff.sh`, from an empty job. The job is made up.

## The figures, by hand: a tee removed

One level at 0 ft. Every duct 8 ft up, supply air, 6 in round, Known ("made-up plan"); the tees are
Assumed ("made-up eye"). Each run is $10.00/LF, in one job by a line "Duct", its true length, and in a second
job, the same but for this, by an allowance.

| Run | Line | Branch | Tee | Pieces | At $10.00/LF |
| A | (0, 5) to (54, 5), 54 LF | (12, 5) to (12, 14) | (12, 5) | 12 and 42 LF | $120.00 and $420.00, $540.00 |
| B | (0, 20) to (30, 20), 30 LF | (10, 20) to (10, 28) | (10, 20) | 10 and 20 LF, the 20 LF moved 1 ft north | $100.00 and $200.00, $300.00 |
| C | (0, 34) to (30, 34), 30 LF | (10, 34) to (10, 41) | (10, 34) | 10 and 20 LF, the 20 LF made 8 in round | $100.00 and $200.00, $300.00 |

The branches are not priced. The job cost is 540 + 300 + 300 = $1,140.00.

| | removed | what holds, by a line and by an allowance alike |
| 1 | A's tee | A is one duct, 54 LF, Known, $540.00; "are one run again"; nothing "went with it", nothing "is out of the job cost", no "was ... and is ..."; job cost $1,140.00 |
| 2 | A's 12 LF piece, then its tee | the piece: $120.00 is out of the job cost; the tee: nothing more; the 42 LF stays, $420.00; job cost $1,020.00 |
| 3 | B's tee | the pieces stay, 10 and 20 LF; "not joined: they no longer meet end to end in line"; job cost $1,140.00 |
| 3b | C's tee | the pieces stay, 10 and 20 LF; "not joined: they are no longer one size, type and system"; job cost $1,140.00 |

## The figures, by hand: a size changed

A duct's size is said round, by its diameter ("8 in round"), or rectangular, width by height ("16 x 8 in", both in
inches); a pipe's by its nominal size ("1 in"). The size is as sure as it is said to be, and says who said so.

Duct E, (0, 50) to (30, 50), 30 LF, 6 in round, Known, in a job of its own: a line "Duct", its true length, at $10.00/LF, and a line
"Wrap", its surface, at $4.00/SF.

| E's size | round it | its surface over 30 LF | "Wrap" | "Duct" | job cost |
| 6 in round | 3.14159 x 0.5 = 1.570796 ft | 47.1239 SF | $188.50 | $300.00 | $488.50 |
| 8 in round | 3.14159 x 0.666667 = 2.094395 ft | 62.8319 SF | $251.33 | $300.00 | $551.33 |
| 16 x 8 in | 2 x (16 + 8) / 12 = 4 ft | 120.00 SF | $480.00 | $300.00 | $780.00 |

| | what is done | what holds |
| 4 | E made 8 in round, Assumed, "made-up sketch" | its size is 8 in round, Assumed, from "made-up sketch"; $551.33; the job cost was $488.50 and is now $551.33; its length is Known still |
| 5 | E made 16 x 8 in, Known, "made-up plan" | 16 in × 8 in, Known; $780.00 |
| 6 | E made 6 in round, Known, "made-up plan" | $488.50 again |
| 7 | a tee on E at (10, 50); the 20 LF piece made 8 in round | the tee is said to be on it and to keep the size it was made; the 10 LF piece is 6 in still. In two pieces the wrap is two lines, each to the cent: 15.7080 SF, $62.83, and 31.4159 SF, $125.66, so $488.49, a cent under one duct's $488.50; the 20 LF at 8 in round is 41.8879 SF, $167.55, so $530.38 |
| 8 | the 20 LF piece made 6 in round again | nothing is said of the tee, which fits; the tee removed, E is one duct, 30 LF, $488.50 |
| 9 | a pipe, 3/4 in, 20 LF at $2.00/LF, made 1 in | its size is 1 in, said without "round"; $40.00 before and after, and it is said that the job cost is as it was |
| 10 | asked for and refused, the job left as it was byte for byte | "8" and "16 x 8" (no unit), a pipe "3 x 2 in", a cable, a tee, "8 in" with no status |
| 11 | a duct type of 8 in whose size is Assumed, and E made 8 in, Known | the size reads Known: what is entered is as sure as it is said to be |
