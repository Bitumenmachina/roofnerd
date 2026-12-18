# The reasons under the Recap, cut to a line (piece V5a, call 329)

`demos/words5a.sh` drives the command line from an empty job. The model writes
one reason wherever a figure is missing or a total excludes something; the
Estimate tab, the command line, the workbook and the CSV all show that reason
word for word. Each was a sentence that explained itself, and several said one
thing twice ("the line has no price (no price entered)"). After this piece each
is a few of an estimator's words. **No quantity, no dollar, no status and no
formula moves**: only the words of a reason.

Written before the piece is built. Every figure and every line below is worked
by hand from the rules of call 329; the "today" column was read off the program
of c9e9435.

## The rules (call 329)

1. A reason is said in the fewest words that name what is missing: "no price",
   "no production rate", "quantity Unknown", "no cost type", "job cost
   Unknown", "overhead not entered". It does not say "the line has", does not say what to do, and does
   not say what follows from it.
2. Where a value's source says only that nothing was entered ("no price
   entered", "no production rate entered", "not entered"), the reason does not
   repeat it. Any other source is kept, in brackets: "no price (asked for, not
   received)". The sources themselves are data and are not changed.
3. A labor rate of work is a **production rate** where no unit stands beside
   it (`VOCABULARY.md`, call 332: with $60/hr entered, "no rate" read as
   false to the builder, whose rate is his dollars an hour).
4. What a total does not hold is **not in** it ("not in the price"; call
   332: "excluded" on a bid is work the bidder will not do), and a line of
   the estimate is a **line item**.
5. A job saved before this piece opens as it did: a figure read from the file
   is the same as the one worked again when its number, unit, status, formula
   and inputs are the same. The words of its reason are not part of that.

## The job

    new   "Words (not a real job)"
    level Ground, 0 ft, 9 ft high                     (Known, made-up)
    type  wall w6, 6 in thick
    wall  A: 0,0 to 20,0, 9 ft high
    import assemblies starter
    apply  wall A  "Interior partition, 2x4"
    line   the job   "Dumpster"   2   general conditions
    line   wall A    "Hand line"  3   (no cost type)

Nothing is priced, and no overhead or profit is entered.

## Step 1: nothing priced, no markup

| where | today | after |
|---|---|---|
| under "Dumpster" | `? the line has no price (no price entered)` | `? no price` |
| under "Frame the partition" | `? the line has no production rate (no production rate entered) and no price (no price entered)` | `? no production rate, no price` |
| under "Hand line", its second line | `? no cost type: it is in no column and no row of the recap` | `? no cost type` |
| Overhead | `Overhead no figure ? overhead has not been entered; enter a percentage, 0 if there is none` | `Overhead no figure ? overhead not entered` |
| Profit | `Profit no figure ? profit has not been entered; enter a percentage, 0 if there is none` | `Profit no figure ? profit not entered` |
| Price | `PRICE no figure ? there is no job cost: no line with a cost type and no allowance comes to a figure` | `PRICE no figure ? job cost Unknown` |
| excluded from the job cost | `? job-0001: "Dumpster": the line has no price (no price entered)` | `? job-0001: "Dumpster": no price` |
| the same | `? wall-0004: "Frame the partition": the line has no production rate (no production rate entered) and no price (no price entered)` | `? wall-0004: "Frame the partition": no production rate, no price` |
| the same | `? wall-0004: "Hand line": the line has no cost type, so it is in no row of the recap` | `? wall-0004: "Hand line": no cost type` |

And nowhere in what `estimate` prints: "the line has", "has not been entered",
"enter a percentage", "there is no job cost", "production rate entered".

## Step 2: the labor line is given $60/hr (Assumed) and still has no production rate

| today | after |
|---|---|
| `"Frame the partition": the line has no production rate (no production rate entered), so no hours to price` | `"Frame the partition": no production rate` |

## Step 3: the dumpsters are priced at $650 each

2 × 650.00 = 1,300.00. The job cost is $1,300.00 on 1 line item (Assumed: a
quantity typed with no source is). Neither percentage is entered.

| where | today | after |
|---|---|---|
| Overhead | `? overhead has not been entered; enter a percentage, 0 if there is none` | `? overhead not entered` |
| Price | `PRICE no figure ? overhead has not been entered; enter a percentage, 0 if there is none` | `PRICE no figure ? overhead and profit not entered` |

Today the price names the first of the two and not the second; after, it names
both where both are missing.

## Step 4: overhead 10 %

1,300.00 × 10 % = 130.00.

| where | today | after |
|---|---|---|
| Profit | `Profit no figure ? profit is not known (not entered)` | `Profit no figure ? profit not entered` |
| Price | `PRICE no figure ? profit is not known (not entered)` | `PRICE no figure ? profit not entered` |

One thing, one wording: a percentage never typed reads "not entered" whether
the other has been typed or not.

## Step 5: profit 8 %

(1,300.00 + 130.00) × 8 % = 114.40. Price 1,300.00 + 130.00 + 114.40 =
**$1,544.40** (Assumed), as today. Eight line items are not in the job cost
(the seven of the partition and "Hand line").

| today | after |
|---|---|
| `! it leaves out 8 lines, named below: it is the price of the lines in the job cost, not of the job` | `! 8 line items not in the price, named below` |

## Step 6: a second wall, B: 0,10 to 20,10, with nothing priced on it

| today | after |
|---|---|
| `! nothing is priced on 1 thing that could be (1 wall): it is in no line and no total above` | `! not priced: 1 wall` |

The price is $1,544.40 still.

## Step 7: a job saved before this piece opens as it did

`demos/words5a/before-329.json` is this job as the program of c9e9435 saved it
after step 6 (made-up, 10 of the old sentences in it). Read by the program of
this piece: **nothing in it is reported as not matching** (the model's test
holds `report.stale` empty; before rule 5 is built the same test names
wall-0004 and job-0001). `estimate` on it prints step 6's lines in the new
words and the same $1,544.40. Saved again and read again: the same.

## The other reasons of the same family

They are changed in the same piece, each held by a test of the model or a line
of a demonstration that already exists (the survey
`research/survey-recap-sentences-1212.md` names each holder):

| today | after |
|---|---|
| `its material, "Copper, 20 oz", has no price (asked for, not received)` | `no price for "Copper, 20 oz" (asked for, not received)` |
| `the line is made of the element's material, and the element does not say what it is made of` | `material not entered` |
| `what the element is made of is not known (SOURCE)` | `material Unknown (SOURCE)` |
| `the element is made of "Zinc, 0.7 mm", and the job has no material of that name` | `no material named "Zinc, 0.7 mm" in the job` |
| `it is priced from the price list under "NAME", and the price list has no price for that item yet` | `no price for "NAME" in the price list` |
| `the element's assembly is not known (SOURCE), so what its lines come to is not` | `assembly Unknown (SOURCE)` |
| `the line has no quantity to price: a figure it is worked out from is not known` | `quantity Unknown` |
| `the line has no quantity to price: REASON` | `quantity Unknown: REASON` |
| `OVERHEAD-OR-PROFIT is not known (SOURCE)` (a source other than rule 2's) | `overhead Unknown (SOURCE)`, `profit Unknown (SOURCE)` |
| `profit is taken on the job cost and the overhead together, and the overhead has no figure: REASON` | `REASON` (the overhead's own) |
| `the detail is not whole: its one line cannot be extended. "NAME": REASON` | `detail incomplete: "NAME": REASON` (and what follows it for more lines keeps its form, in rule 4's words) |
| `its price is $0.00 as entered: nothing is charged for it` | `priced at $0.00` |
| `the line's quantity is 0, so it comes to nothing` | `quantity is 0` |
| `it comes to less than half a cent and would be written as $0.00` | `under half a cent` |
| `the line has no figure at any price: REASON` | `REASON` |
| the command line's `not priced at all: 2 things that could be (2 pieces of equipment)` | `not priced: 2 pieces of equipment` |

## Read from the seats before it was built (call 332)

The judge of the Estimate tab's words read this page's "after" column from
eight seats (`research/judgment-estimate-words-1212.md`, part 3). Four
reasons were changed for it: "no rate" (false to a builder once $60/hr is
entered) is "no production rate"; "no job cost" (a homeowner read "costs
nothing") is "job cost Unknown"; "no quantity" is "quantity Unknown", the
word the window's own cell has; "excludes" is "not in the price".

## Read from nine seats after the Estimate tab's second piece (call 345)

`research/judgment-estimate-words-1214.md`. Four things of the Recap's
note are this piece's, and its "after" column is checked against each
before it is issued:

- "Not in job cost: " heads only the first of its lines; each line of the
  note says what it is a line of.
- "Nothing is priced on N things that could be" stands over "Not in job
  cost" and says nearly the same; one of the two says it.
- "Not in job cost" is not said of a line item that is only not priced,
  nor over a Job cost that reads "Unknown".
- The furnishings sentence is one a homeowner can read.

## What is not this piece's

"no price" and "no figure" in a cell of the command line's tables and "no
one price" in the By item table (the cells: V5b; where no place of an item
is priced the window says "Not priced" since call 345); "left out:" and "leaves out 7
lines, named above" at the command line (V5); a supplier "has not quoted"; the
words of a source held as data ("no price entered", "no production rate
entered" in the starter library's rows); the window's own lines on the Estimate
tab, and a reason shown under a row whose own cells already say it (after V4e).
