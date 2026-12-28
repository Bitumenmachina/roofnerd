# proposal: the homeowner's page (contract 461H, call 461 point 8)

Written before it was built. A made-up shed drawn from an empty job at the command line,
then the sample whole house; every price is made up.

    demos/proposal.sh

One page a homeowner can read: the Price, the work by part, the allowances, what
is not included, what is still to be checked on site, and a blank for how long the price
is good. It is a fourth reading of the one estimate: it adds nothing to the estimate's
arithmetic, and shows no cost, quantity, unit cost, overhead or profit.

## By hand

Wall 1 is 20 ft by 9 ft with two windows 4 ft by 3 ft: 180 - 24 = 156 SF. Wall 2 is 10 ft
by 9 ft, 90 SF, and is drawn Assumed (its line, its height and its type). Floor 1 is 20 ft by 10 ft, 200 SF, at an
allowance of $7.50/SF: $1,500.00. The windows are drawn and nothing is priced on them.

    Concrete                 1 EA at $1,000.00       1,000.00
    Framing and carpentry    156 SF at $3.00           468.00
    Finishes                 90 SF at $2.35            211.50
    Electrical               1 EA at $437.25           437.25
    the four parts                                   2,116.75
    Allowances               200 SF at $7.50         1,500.00
    job cost                                         3,616.75
    overhead 8 %                                       289.34
    profit 10 % on 3,906.09                            390.61
    Price                                            4,296.70

**Overhead and profit go into the parts, in proportion to their cost.** An allowance stays
at the figure the estimate carries, so that the row, the list of allowances and what the
homeowner has to spend are one figure (and the two cannot be set against each other to
read the markup). The parts then come to 4,296.70 - 1,500.00 = 2,796.70, and each is
2,796.70 x its cost / 2,116.75. Every part is cut to the cent below, and the cents left
over go one each to the parts with the largest remainders:

    part         worked          cut        left    cent    on the page
    Concrete     1,321.223574    1,321.22   .3574            1,321.22
    Framing        618.332633      618.33   .2633              618.33
    Finishes       279.438786      279.43   .8786    + 1       279.44
    Electrical     577.705008      577.70   .5008    + 1       577.71
                                 2,796.68            2       2,796.70

    1,321.22 + 618.33 + 279.44 + 577.71 + 1,500.00 = 4,296.70

**Still to be checked:** wall 2 is the one thing not measured or checked. The verify list has $211.50
riding on it. That is a cost, so it is given as its share of the price, as the parts are:
211.50 x 2,796.70 / 2,116.75 = $279.44, the whole Finishes row.

## The points

- **p1** before overhead and profit are entered: the Price and each part say "no
  price yet"; no part's cost and no $0.00 is on the page; the allowance is $1,500.00.
- **p2** both entered: every figure above, the four parts and the allowances in the
  sixteen's order, "Leaves out: 2 windows, not priced" under the price (contract 533E), 1 thing to check with $279.44
  resting on it, no "Price good until" line with no date given, and the price said not to be
  firm. The allowance is under "Yours to decide" as "Allowance: Wood floor".
- **p3** none of the job's costs, quantities, unit costs, its overhead or its profit is on
  the page, nor any of those words.
- **p4** a line in Finishes with no price: the Price stays $4,296.70 and says it
  leaves out 1 item of work with no price yet, in Finishes.
- **p5** that line taken off, the windows taken out, wall 2 measured, and the floor priced
  by a line of $1,501.00 in Finishes: 1,000.00 + 540.00 + 1,712.50 + 437.25 = 3,689.75;
  overhead 295.18, profit 398.49, Price $4,383.42. The parts, 4,383.42 x cost /
  3,689.75: 1,187.999187, 641.519561, 2,034.448608, 519.452645; cut to the cent they are 3
  cents short, which go to Framing, Concrete and Finishes: 1,188.00 + 641.52 + 2,034.45 +
  519.45 = 4,383.42. "The price covers everything drawn."
  No allowances, nothing to check, and the price is firm. What the allowance was is still said
  (contract 533E): $1,500.00, and the oak over it by 1.00, with overhead 0.08 and profit 0.11: $1.19.
- **p6** the PDF: one page, letter size, the dollar sign lettered; a name that
  is not a PDF's, the job itself and a file that is not a PDF are refused.
- **p7** the sample whole house: the parts add up to its price to the cent, and its PDF is
  one page.
- **p8** an allowance on a thing not measured. Two walls 10 ft by 9 ft, both Assumed: wall 1
  at an allowance of $20.00/SF, 1,800.00; wall 2 with a line of 90 SF at $2.00, 180.00;
  and 1 EA of concrete at 1,000.00. Job cost 2,980.00, overhead 10 % 298.00, profit 10 %
  327.80, Price $3,605.80. The parts carry 3,605.80 - 1,800.00 = 1,805.80 over
  1,180.00. The verify list has 1,980.00 riding, in cost; in the price that is the
  allowance as it stands and wall 2's share, 1,800.00 + 180.00 x 1,805.80 / 1,180.00 =
  1,800.00 + 275.46 = $2,075.46.

## Call 469 points 3, 4 and 5 (contract 469H), written before it was built

- **The words.** "Price", not "Contract price" (there is no contract yet). The roof is "the
  roof": none of its slopes, edges or ridges is counted to a homeowner. An allowance says what
  it buys, by the type of the thing ("Allowance: Wood floor"; "Allowance: Floor, Tile" where
  the type's name does not say what it is). Under "Yours to decide": each allowance. What is drawn
  and not priced is one line under the Price (contract 533E). No row of the builder's list to verify: how many things are still
  to be checked on site and the dollars of the price on them.
- **Allowances.** AIA Document A201-2017, General Conditions, section 3.8.2.2: unless the
  contract documents say otherwise, the contractor's costs for unloading and handling,
  labor, installation, overhead, profit and other expenses are in the Contract Sum and not in
  the allowances. The page says of overhead and profit only, since what labor an allowance
  holds is the builder's to say: "Overhead and profit are in the price, not in the
  allowances". Said where there is a price and an allowance.
- **p9** the printed page, the PDF's words (`pdftotext -raw`) and the body of the web page
  (`export page --for owner`) are the same words in the same order, for the shed with a date
  given and for the sample house.
- **p10** with no date the "Price good until" line is left out and the reply says so;
  2027-02-30, "soon" and 31/01/2027 are refused with the way a date is written.
- **p11** a floor 10 ft by 10 ft, 100 SF at an allowance of $7.50: $750.00; overhead 10 %
  75.00; profit 8 % of 825.00 = 66.00; Price $891.00. 891 / 750 is the markup, and nothing
  on the page says otherwise.
- **p12** the made-up house with no price on its roof says "Drawn, not priced: " and, in it, "the roof".
- **Call 482 point 8 (contract 482P).** The things to check that are counted are those with dollars; those with
  none are said as what they are ("25 more to check; no cost is tied to them": call 499). A thing not priced is in the
  line under the Price, whatever it is, and never under "Yours to decide" (contract 533E). The page does not say who the price is from: the job holds no name of a firm. Checked in `demos/page.sh`.
- **The PDF** is lettering in Helvetica and Helvetica-Bold, two of the fourteen faces every PDF
  reader has: it can be searched, copied and read aloud. "Not firm yet" is bold and full black.
