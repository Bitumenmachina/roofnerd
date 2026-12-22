# Contract 440S1b: a bid read back is not trusted further than it can be checked (2026-12-22)

Call 449 (read it whole; it is the decision, this is the work), over contract
440S1 as built (call 448). The judge's sheets are named in
`record/research/judgment-440s1-1222.md`; make your own, made up.

## The mends

1. **Refused, the job unchanged, each in one line of plain words:**
   a sheet none of whose `Ref` rows is a line of this job; a scope row
   naming a division or a system the job has no line in; a scope row that
   one or more of its own rows are not in (say how many, name three).
2. **The bid holds the whole request.** At reading, the request is laid
   out again from the job for the bid's scope (the function the request
   is written by; one rule) and his rows are set against it by `Ref`. A
   row of the request his sheet does not have is kept on the bid as a row
   with no price and reads Not priced. Rows may come in any order.
3. **What the reading says, the bid keeps and `bids` says.** For each
   bid the list gives, where there is any: rows Not priced; rows whose
   quantity or unit is not the job's ("the job has 11.3434 sheet; his
   sheet says 1": never the other way round); dollars on rows of his own
   (kept on the bid: his words and his amount; left out of the saved form
   when there are none); a Total that is not the sum of his rows, with
   both; rows at no charge; rows he excludes. A bid with any of these, or
   with anything written under Excludes, is **not like for like**: the
   list says those words with the reasons, gives no "under" or "over" for
   the whole, and gives instead his priced rows against the Estimate for
   those same rows. A bid with none of them reads as it does today.
4. **Read as subs write.** In a price cell, whatever the letter case and
   with or without full stops: `incl`, `included`, `inc`, `NC`, `N/C`,
   `no charge`, and a typed 0, are a row at no charge (counted apart from
   rows priced, said); `NIC`, `not included`, `excluded`, `by others` are
   a row he excludes (Not priced, named with his Excludes); `N/A`, `NA`,
   `-`, `$-` are a row Not priced. A row whose first filled cell is `Lump
   sum`, `Base bid` or `Total bid` with one figure is his Total; with the
   Total row also filled and different, refused with both figures. The
   sheet's heading row and its scope row are found in whatever column
   they stand (a column added at the left must not lose them).
5. A Total within one cent for each priced row of the sum of his rows is
   not a mismatch.
6. `export subcontractor` cut to what has no line writes no file and says
   so in one line.

## Checks, written first, figures by hand

`demos/bids.md` then `demos/bids.sh`, new points m1 to m12 after b11, on
the small job of the page and on the assembled sample: m1 another job's
sheet; m2 a scope its rows are not in, and a scope the job has not; m3
half the rows deleted (the count Not priced by hand); m4 ten rows priced
of the sample's Division 9 (the list's words; his rows against the
Estimate for those rows, by hand); m5 every quantity changed; m6 a row of
his own with dollars; m7 a Total that is not his rows, and one within the
cents of point 5; m8 `incl.`, `NC` and 0; m9 `NIC` and `N/A`; m10 `Lump
sum` alone, and against a different Total; m11 a column added at the
left; m12 the empty request. Each of m1 to m12 is shown red on the
program as it is before the change. Tests beside the existing ones in
`crates/world/tests/call440.rs` and `crates/cli/tests/call440.rs`, as new
functions.

## Does not move

Every figure and printed word of every estimate; the saved job with no
bid; a bid with none of point 3's marks (its saved form and its line in
the list are as today). An expectation of `demos/bids.sh` b1 to b11 or of
the two test files may move only where it is the list's words for a bid
that point 3 now marks, or a reply that point 4 now reads instead of
refusing; list each, before and after.

## May touch

`crates/world/src/bids.rs`, `export.rs` (the subcontractor's lens only),
`components.rs` (the bid's own types), `check.rs` (a bid's own checks),
`crates/cli/src/main.rs`, `tables_cmd.rs`, `show.rs`; the two test files;
`demos/bids.md`, `demos/bids.sh`; `docs/SPEC.md` and `docs/using.md`
where they describe a bid. Not `crates/app`, `view.rs`, `lines.rs`,
`derive.rs`, `file.rs`' keys.

## Runs, and the hand-back

Through `tools/quiet.sh`: the tests of the model and the command line;
`bids`, `export`, `lists`; every demonstration holding a checksum (call
426's list); the four gates. Under 40 lines: what changed by file, each
of m1 to m12 with the hand figure beside the program's, the red run, the
moved expectations, what is not right. The diff against the commit named
in the brief, new files included.
