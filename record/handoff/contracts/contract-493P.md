# Contract 493P: the port map brought true (2026-12-26)

`tools/portmap.sh` on the tip, with BIMCraft's source beside it, finds
65 faults: 37 rows that say "BIMCraft's source is not on this machine:
not searched", 25 public items with no row, and 3 names listed twice.
They came in with pieces built where the source was not. Read
`record/handoff/cloud-builder.md` first, then the head of
`docs/PORTMAP.md` and `tools/portmap.py` (what a row must say).

The source: `git clone https://github.com/IPedrax/bimcraft` beside the
repository, at the commit `tools/portmap.py` names as `PIN`, and
`BIMCRAFT` set to it. It is public and read only.

1. **Every "not searched" row is searched.** For each: `grep -rln`
   over all of BIMCraft's `crates` for the words a builder there would
   have used (not our name only: the thing, two or three ways), and the
   whole list read, never cut by `head`. The row then says what was
   searched for and where, and what was found: nothing, or the file and
   item that does the same, in which case the row is no longer "ours"
   alone and says so as the other rows of that kind do.
2. **Every public item with no row gets one**, the same way, beside
   its neighbours of the same file.
3. **The three listed twice** (`follows`, `Opening`, `dressed`): one
   row each, unless they are two items of one name in two files, in
   which case each row says which.
4. Where BIMCraft has the thing and ours differs, say how in the row.
   **Change no code**: a finding that ours should have been a port is
   written in the notes for the lead.

**Files:** `docs/PORTMAP.md` only.

**Check:** `tools/portmap.sh` passes with `BIMCRAFT` set, shown failing
first with its count. `tools/gate-language.sh` passes.

**Does not move:** any code, test, figure or checksum.

**Hand back** `493P.diff`, `493P.md` (`Hand-back, not applied: contract
493P`): the count before and after; each thing BIMCraft turned out to
have; then ten lines to the lead.
