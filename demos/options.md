# Alternates compared: each one's price

The script is `demos/options.sh`; its window half is `demos/layoutsw.sh`. The
compare of two or three jobs (call 154) gives each one's job cost. An owner
is quoted the price, not the job cost, and the seats' reading of the
Alternates tab said so (call 313: "the price is not on the compare"). This
page is written before the row is built.

The jobs are the script's own, made up: **A**, "Addition 12 ft", job cost
~$5,777.00; **B**, "Addition 16 ft", job cost ~$7,137.00; **C**, "Nothing
drawn yet", with nothing in it.

## By hand

The model takes overhead on the job cost and profit on the job cost and the
overhead together, each to the cent (`view::estimate`).

With overhead 10 and profit 8 entered on A and on B:

| | A | B |
|---|---|---|
| job cost | 5,777.00 | 7,137.00 |
| overhead, 10% | 577.70 | 713.70 |
| job cost and overhead | 6,354.70 | 7,850.70 |
| profit, 8% | 508.376 → 508.38 | 628.056 → 628.06 |
| **price** | **6,863.08** | **8,478.76** |

B less A: 8,478.76 − 6,863.08 = **+1,615.68**. The job costs are Assumed,
so each price is Assumed and is written with its mark: ~$6,863.08.

A job like A with its Kitchen's flooring not priced (the script's job D)
leaves that line out of its job cost: 5,777.00 − 1,457.00 = 4,320.00. With
overhead 10 and profit 8: 4,320.00 + 432.00 = 4,752.00; profit 380.16;
price **5,132.16**, the price of the lines in it and not of the job. D less
A: 5,132.16 − 6,863.08 = **−1,730.92**.

## What is shown

The row "price" stands in the cost group, under "job cost", in `plumbline
options` and in the Alternates tab's Compare. Under it is the count of
lines the estimate has no figure for, named for what it is out of: "left
out of job cost and price" (it stood above the price and named the job
cost only; a judge read a price over it as the price of the job).

1. Overhead and profit entered on neither job (as the script leaves them
   today): the row reads "needs overhead and profit" under each job, and the
   difference "not worked". The price is never $0.00 and never the job cost.
2. Overhead 10 and profit 8 entered on A and on B: "price ~$6,863.08
   ~$8,478.76 +$1,615.68".
3. Entered on A only: "~$6,863.08" under A, "needs overhead and profit"
   under B, the difference "not worked".
4. Overhead entered on B and profit not: "needs profit" under B.
5. Three jobs, C among them: under C the row reads as the job cost's row
   does for a job with nothing in it ("no figure" at the command line), and
   the difference "not worked".
6. Every other row of the compare is as it was, figure for figure, and each
   job's file is byte for byte as it was.
7. In the window (`layoutsw`): the Compare table's rows are the command
   line's rows, the price among them, read from the screen against
   `plumbline options` on the same files. A cell of the table is narrower
   than "needs overhead and profit": where both are missing it reads "needs
   markup" (the trade's word for the two together, `VOCABULARY.md`), with
   two jobs and with three, and no word or figure of the table is cut at
   the side of its cell.
8. A against D, markup on both: "price ~$6,863.08 ~$5,132.16 -$1,730.92",
   and the row under it "left out of job cost and price none 1 line
   +1 line". `plumbline estimate` on D gives the same ~$5,132.16 and says
   under it that it leaves out 1 line.
9. In the window, with a figure in the row (`layoutsw`, its last step):
   overhead 10 and profit 8 typed on the Estimate tab of A, open in the
   window, and Compare against Addition 16 ft, which has neither: the price
   row reads ~$6,863.08 under A, "needs markup" under the other, and the
   difference "not worked"; no other row has moved, and A's file is as it
   was (the markup was typed and not saved).

What a price waits on is said in one place for every screen that shows a
price: the model says it, and the Estimate tab, the top bar and this row ask
the model.

Red before the piece: 1 to 5 and 7 (there is no such row). 6 is green before
and after.
