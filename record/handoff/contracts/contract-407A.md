# Contract 407A: the sample house has two south bedrooms and a hall, and a door is 6 ft 8 in (2026-12-19)

Calls 402 and 407. Behind `buildos sixteen <file> --assembled` only. It is issued
after contract 402L is accepted, and before any trade's contract (407E, 407P, 407H).

## What changes

1. **The second floor's south room (40 ft by 16 ft) is three rooms**: bedroom 1
   (201, 14 ft by 16 ft), a hall and stair landing (206, 10 ft by 16 ft) and
   bedroom 2 (207, 16 ft by 16 ft). Two partitions at x = 14 ft and x = 24 ft,
   from y = 0 to y = 16 ft, each priced as "Interior partition, 2x4", each with
   one interior door into the hall, priced as the other interior doors are. The
   three rooms are priced by the rule the other rooms are. What was placed in
   the one room (registers, devices, alarms) keeps its place and is now found in
   the room it stands in; a thing that would stand in a partition is moved one
   foot and listed.
2. **Every door 6 ft 8 in high is 80 in exactly**, not 6.67 ft.

Nothing else of the house moves. No trade's layout is changed here.

## Order

`demos/samplerooms.md` first, by hand: the three rooms' areas and perimeters
(they sum to the one room's area less nothing: a partition has no area on a
floor here, say so if the model takes its thickness out); the two partitions'
lines (studs, plates, board, paint) and the two doors; the change to the recap,
line by line, from the recap at the commit the work starts on. Then
`demos/samplerooms.sh` and a test `crates/world/tests/call407a.rs`, red. Then
the house. Then `demos/samplejob.md` and its script and `call399.rs`,
`call402.rs` moved to the new figures, each listed (file, line, before, after).

## The worker may touch

`crates/world/src/sample/assembled.rs` (or a new file beside it under
`crates/world/src/sample/`), the tests and demonstrations named above,
`demos/README.md` (one row). Nothing of `crates/app`, no rule of the model, no
saved form, no library row.

## Must not change

`buildos sixteen` without the flag (880d9fd3c364b5f7), `house`, `sample`. No
test deleted, skipped or renamed; no gate or check made easier. A test that
fails for a reason other than the two points is reported, not changed.

## Runs, and the hand-back

`cargo test -p buildos-world`, `cargo test -p buildos`, the touched
demonstrations and `samplejob`, `starterrows`, `yard`; the four gates;
`tools/index.sh --check`. Every cargo command through `tools/quiet.sh`. Notes
written as the work goes. Hand back: the list of what moved, the recap before
and after, the clash and VIF counts before and after, what is not right. Not
committed.
