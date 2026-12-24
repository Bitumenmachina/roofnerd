# Contract 452A: four mends to what the price says (2026-12-24)

Call 452 (read it whole: it is the decision; this is the work), on four
findings of `record/research/review-378cd42e-1224.md`: W1, W5, W7, W9.
Read each finding there for where it was seen. Every figure you use is
made up.

## The four

1. **An allowance stands until its thing's detail is whole (W1).** A
   thing with an allowance and cost lines, one or more of whose live
   lines has no extension, is priced by its allowance: the allowance is
   in the job cost and the price as today's allowance alone is; its cost
   lines are shown with what each comes to and are in no total (no cost
   type's row, no division), and each says so; the estimate says, by the
   thing's name, the allowance that stands, how many lines are still to
   price and what is priced so far. When every live line extends, the
   detail takes the allowance's place as it does today, and the sentence
   said as an allowance is dropped (`allowance_dropped_said`) is said
   then and not before. A thing with an allowance and every line switched
   off is as it is today. One rule, in the place `Pricing` and `estimate`
   already share; the budget view, the recap, the workbook, the CSV, the
   PM's sheet and the window's sheet follow it and none works it again.
2. **A roof priced whole is not asked for again (W5).** A plane, eave,
   rake, hip, valley or ridge of a roof that is priced whole is not
   counted among things with nothing priced on them. A cost line put on
   one of them that buys a material the whole roof's own lines buy is
   said, in the sentence a plane priced under a whole roof has today
   (its things named), wherever that sentence is said today.
3. **The PM's budget says what the recap says (W7).** A cost type with
   lines and no figure reads "no figure, N lines to price", from the one
   function the recap and the divisions use; no second place decides
   "none". The window's PM report follows.
4. **A markup under 1 is answered (W9).** Overhead or profit typed over
   nothing and under 1 is taken and answered: "0.10 % is a tenth of one
   percent. If 10 % was meant, enter 10." (the figures as typed), in the
   places a markup over 100 is answered today.

## Checks, written first, figures by hand, each shown red first

- `demos/allowance.md` then `demos/allowance.sh`, driving `buildos` from
  an empty job: a wall with an allowance per SF (the job cost by hand);
  given an assembly with no prices (the allowance still stands: the same
  job cost, the lines in no total, the sentence); some lines priced (the
  same job cost; "priced so far" by hand); the last line priced (the
  detail's figure by hand; the allowance said as dropped, and the
  difference); two things, one whole and one not; the workbook, the CSV
  and the PM's sheet each to the same job cost.
- `demos/roofwhole.md` then `demos/roofwhole.sh`: a hip roof priced
  whole; nothing is said to be unpriced on its planes, eaves, hips and
  ridge; a hip cap line put on a hip is said; a line on a hip that buys
  what the roof does not is not.
- Points added to the demonstration that already reads the PM's sheet,
  and to the one that already answers a markup over 100.
- Tests beside the nearest existing ones, as new functions.

## Does not move

A job with no allowance beside unfinished detail: every figure and every
printed word. So the plain sample's checksums (880d9fd3c364b5f7; the
plain printed estimate f4e624b8646cd803) and the assembled sample's
figures hold; if one moves, stop and say which thing in it has an
allowance beside unfinished detail. An existing expectation may move
only where it held the old reading of an allowance (calls 114, 126: `d4`
and its window script among them), the old count of things with nothing
priced on a roof priced whole, or "none" on the PM's sheet; list each,
before and after, with the hand figure. No test is removed, renamed or
switched off.

## May touch

`crates/world/src/view.rs`, `lines.rs`, `export.rs`, `derive.rs` only if
the allowance's rule lives there; `crates/cli/src` for a reply's words;
`crates/app/src/model.rs` and `sheet.rs` only to say what the model
already works out; the tests and demonstrations named, and the scripts
of an expectation listed as moved; `docs/SPEC.md` and `docs/using.md`
where they describe an allowance; `demos/README.md`. Not the saved job's
keys, not `bids.rs`, not the starter's tables.

## Runs, and the hand-back

Through `tools/quiet.sh`, in your copy: the tests of the model, the
command line and the window's crate; the two new demonstrations, `d4`,
and every demonstration holding a checksum (`grep -l sha256 demos/*.sh`,
the ones with no window); the four gates. Window demonstrations are the
lead's to run: name the ones whose expectation you moved. Under 40
lines: what changed by file; each point with the hand figure beside the
program's; the red run; moved expectations; what is not right. The diff
against the commit named in the brief, new files included.
