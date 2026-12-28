# Contract 542D: a count says how sure it is (2026-12-28)

Call 542. Found on dd061aa7 by the builder's judge
(`record/research/judgment-builder-1228c.md` finding 3) and the
architect's (`judgment-architect-1228c.md` finding 3). Reproduce each
first. Read `record/handoff/cloud-builder.md` first.

**Ruled.**
1. **A count typed on a line is an entered value, as "60 SF" is.**
   `line <job> <thing> "Survey stakes" 4` is taken today with no
   `--status` and no `--source` and reads Known for good: `"4 EA"`
   without them is refused ("--status: Known or Assumed?"), and a bare
   `4` WITH them is refused too ("is a formula or a count"), so a
   guessed count can never read Assumed. Ruled: a quantity that is a
   plain number, with no unit and naming no figure of the thing (`4`,
   `12.5`), is a count in EA typed by hand. With `--status` and
   `--source` it is taken and keeps them. Without them it is refused
   in the words "60 SF" gets, one line, saying what to add. A formula
   that names a figure of the thing (`area*1.1`, `length/16+1`) is
   worked out as today and takes how sure it is from its figures; it
   takes no `--status`.
2. **Every script and test that types a bare count says how sure it
   is.** About seventy lines in thirty demonstrations and ten in five
   test files type one (`grep -nE '\bline\b.*" +"?[0-9][0-9.]*"?( +--|
   *$)' demos/*.sh` finds most; search the tests for `"line"` the same
   way). Each gains `--status Known --source` and a made-up source
   that suits the script. This is the only change to them: no figure,
   no other word and no expectation moves but where a printed source
   is checked, and each of those is listed in your hand-back with the
   old words and the new (the lists of calls 426 and 495). A check
   that a bare count is TAKEN becomes a check that it is refused with
   the words above, under this ruling. If more than a handful of
   expectations move for any other reason, stop and report.
3. **A count of things is as sure as the least sure of them.**
   `takeoff` prints `doors 5, windows 8` and `5 pieces of equipment,
   13 fixtures placed` with no mark, under a legend where no mark is
   Known, when every door and window is Assumed. Each count carries
   the mark of the least sure thing it counts (`~` if any is Assumed,
   `?` if any is Unknown), on `takeoff`, on the pages
   (`export page`), and wherever the same count is printed. The
   sample's printed takeoff moves by those marks; say which lines.

**Files.** `crates/cli/src/main.rs` (the `line` verb only),
`crates/cli/src/usage.rs` (its line), `crates/cli/src/money.rs` and
`crates/world/src/components.rs` only where the counts are printed,
`crates/world/src/page/` for the page's counts, and the scripts and
tests of point 2. Not `lines.rs`, `formula.rs`, `bids.rs`, `tables/`,
`editing/`.

**Checks, red first.** `crates/cli/tests/call542d.rs` and
`demos/countsure.sh` with `demos/countsure.md`: the builder's three
commands (a bare `4` refused with what to add; with `--status Assumed
--source "a guess"` taken, `export estimate` reads Assumed and the
source, `vif` lists it with its $400.00); `4 EA` as today; a formula
`area*1.1` on a wall with `--status` refused as today and without it
taken; a job read from the sample's BIM file as Assumed prints `~`
on its counts of doors, windows, equipment and fixtures, and the
plain sample (all drawn Known or Assumed as it is) prints each count
with the mark worked from its things by hand. The two samples' job
files save byte for byte as before.
