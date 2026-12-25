# Contract 462W: a workbook comes to what was written in it (2026-12-25)

Call 462 part F; `record/research/judgment-money-1225.md` F11 a and b.

Read `record/handoff/cloud-builder.md` first. Each point: a check that fails on the base, then the mend. No sample checksum moves unless the notes below say it may; if one would, stop and say which thing in the sample caused it.

- `crates/sheets`, the workbook's writers in `crates/world/src/export.rs`,
  `tools/workbook.py` (it is a check: it is never made easier).
- Each recipe is a check: the workbook is written, recalculated in
  LibreOffice headless, and `tools/workbook.py` passes on it. Then every
  other cell that sums a column which can hold words is looked for and
  mended the same way, and listed.
