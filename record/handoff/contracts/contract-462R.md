# Contract 462R: the roof's allowance and what is counted twice (2026-12-25)

Call 462 part B; `record/research/judgment-money-1225.md` F3, F9, F10,
F13, F15. Read call 456 (the roof priced whole) first.

Read `record/handoff/cloud-builder.md` first. Each point: a check that fails on the base, then the mend. No sample checksum moves unless the notes below say it may; if one would, stop and say which thing in the sample caused it.

- Another builder is changing which of an allowance and its lines is
  carried (contract 462A, in `view.rs`): build on `allowance_stands` and
  `SheetLine::counts` as they are, and keep your hunks in `view.rs`
  small and apart.
- Each recipe is a check with its hand figure in `demos/rooftwice.md`
  and `demos/rooftwice.sh`; `demos/roofwhole.sh` still passes, or the
  expectation that moved is listed with B3 as its reason.
