# Contract 461F: the field's sheet takes what the field writes (2026-12-25)

Call 461 point 4; `record/research/judgment-files-1225.md` P1.

1. **One row does not refuse the sheet.** Rows that read are taken; each
   row that does not is named with what was written and why, in one
   line; the reply ends with how many were taken and how many were not.
   Nothing is taken from a row that does not read.
2. **A count without its unit reads** where the row asks for a count
   ("2" for 2 EA).
3. **The field can say it is not as drawn.** Words in As found that are
   not a measurement ("24 x 30", "Different unit, 4 ton", "not as
   drawn") are kept as the field's note on that value: the value keeps
   its figure and stays Assumed, its source says the field's words and
   the day's sheet, and the verify list keeps asking for it with the
   note beside it. Two sizes ("24 x 30") where the row asks two are
   read as the two.
4. The sheet's own instruction line says, in a few words, what to write
   when it is not as drawn.

Checks first, by hand, red first: `demos/fieldnotes.md` and `.sh` on a
small made-up job: a sheet with eight rows, five good, three of the
kinds above; the five are taken (their dollars by hand), the three are
said, the price moves by the five only. `demos/` field checks that exist
still pass.

Does not move: a sheet that reads today; any sample. No test removed,
renamed or switched off.

May touch: `crates/world/src/fieldsheet.rs`, `vif.rs` for the note
beside a question, the command line's reply; the checks named.
