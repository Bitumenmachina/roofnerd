# typedunit: a typed quantity keeps its unit, and a price list keeps its own word (call 538)

Written before it was built. The job, the names and the prices are made up.

    demos/typedunit.sh

## By hand

A closed house 36 ft by 28 ft to the outside face, its walls 9 ft high: 2 x (36 + 28) = 128 LF and
128 x 9 = 1,152 SF of outside face. Its assembly buys lap siding with 10 % waste: 1,267.2 SF at
$2.85 = $3,611.52. Nothing else is priced, and overhead and profit are 0. Wall 1 is 36 ft of it:
36 x 9 = 324 SF, 356.4 with waste, $1,015.74; the other three are $2,595.78.

500 typed as the siding's quantity on wall 1 is 500 SF. With the 10 %: 550 SF x $2.85 = $1,567.50.
The price was $3,611.52 and is 2,595.78 + 1,567.50 = $4,163.28. 250 + 250 is the same 500 SF. Typed
as "5 SQ" on that line it is 500 SF too, for a square is 100 SF.

A permit, 1 LS at $450.00, on the job, under General conditions: $450.00. A crane, 8 hr at $60.00:
$480.00. Two sheets at $31.00: $62.00. The batts, priced at $1.10 for the price list of u2, are the
walls' 1,152 SF: $1,267.20. The job cost is 4,163.28 + 1,267.20 + 450.00 + 480.00 + 62.00 =
$6,422.48.

## The points

- **u1** 500, and 250 + 250, typed on the siding line stay in SF, and the reply says the price was
  $3,611.52 and is $4,163.28. "5 SQ" is 500 SF. A unit that is typed is taken: "40 LF" says the line
  now comes out in LF, and that the
  price was $3,611.52 and is $2,595.78.
- **u2** The program's own price list, one row Known from "yard quote 114" and one Assumed, written
  out, brought back (with `--status` and `--source`, and with neither) and written out again is the
  same file, byte for byte. A row with no word of its own takes the one given.
- **u3** "the job", "job" and the job's title are the job.
- **u4** 1 LS, 8 hr and 2 sheets are lines at $450.00, $480.00 and $62.00; the job cost is
  $6,422.48. Every other unit the estimate prints is taken. "3 furlongs" is refused with the units a
  line takes, and so is "5 m": a meter is no thousand.
- **u5** `labor ... off` on the permit says only a Labor line is switched off. The estimate says how
  many lines have a quantity of 0.
