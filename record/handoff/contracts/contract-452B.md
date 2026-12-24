# Contract 452B: the starter's rows carry the waste the books carry (2026-12-24)

Call 452, findings W4 and W10 of `record/research/review-378cd42e-1224.md`.
The figures and their sources are section 3 of
`record/research/survey-practice-1224.md`. A table job: the starter
(`library/sixteen-divisions.csv`) and what follows from it. Every price
and quantity you use is made up.

## The rows

In every assembly of the starter, a Material row of the kinds below that
has no Waste % takes this one, `Assumed`, its "where from" naming the
published source as the survey gives it, in a few words:

| Row | Waste | Where from |
|---|---|---|
| Lap siding | 10 | Craftsman, National Construction Estimator: siding, 10% for waste and fasteners |
| Weather barrier (house wrap) | 10 | Craftsman, National Construction Estimator: building wrap, including 10% waste |
| Wall sheathing | 5 | Craftsman, National Construction Estimator: wall sheathing, 5% waste |
| Subfloor | 5 | Craftsman, National Construction Estimator: plywood subfloor, 5% waste |
| Roof sheathing | 10 | Craftsman, National Construction Estimator: roof sheathing, 10% waste |
| Roofing underlayment | 10 | GAF, planning worksheet: add 10% waste |
| Asphalt shingles, by the plane | the whole roof's own figure and source | as the whole roof's row |

A row of these kinds that already has a waste keeps it. Asphalt shingles
by the plane also take the whole roof's "Ordered by", "Ordered at" and
"Whole ones only", and that assembly's shingle row carries a note, once:
"field shingles only: starter, cap, drip edge and ice barrier are on the
whole roof". The assembly's name does not change.

Then list, for the lead and untouched: every other Material row of the
starter bought by area or by length that has no waste (its assembly, its
row, its quantity), so the lead can rule each.

## What follows, and is moved by this contract

Every figure that rests on one of those rows: the assembled sample's
lines and totals, a new job's lines, the tests and demonstrations that
hold one. Work each moved figure by hand (the quantity, times one plus
the waste, at its price) and list it before and after. Run the three
standing lists of `record/handoff/README.md` (calls 426, 430, 439),
window scripts included: for a window script, name it and the line and
the figure it must hold, and leave the run to the lead. The plain
sample's checksums (880d9fd3c364b5f7; f4e624b8646cd803) rest on no
starter row and may not move; if one does, stop.

No row is added or removed. No test is removed, renamed or switched off.
"A line with no waste says so" is not in this contract.

## May touch

`library/sixteen-divisions.csv`; a test's or a demonstration's figure
that rests on a row above (each listed); `docs/divisions/README.md`
where it says what waste the starter carries. No source file of the
program: if a row cannot say what is asked without one, stop on that row.

## Runs, and the hand-back

Through `tools/quiet.sh`: the tests of the model and the command line;
every command-line demonstration whose figure moved, and those holding a
checksum; the four gates. Under 40 lines: the rows changed (how many, by
kind); the assembled sample before and after (lines, material, job cost,
price, by hand for three lines of different kinds); each moved
expectation; the window scripts for the lead; the list of rows left with
no waste. The diff against the commit named in the brief.
