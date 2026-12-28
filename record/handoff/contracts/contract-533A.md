# Contract 533A: a typed line and a chosen assembly say what they do to the price (2026-12-28)

Call 533. Found by the builder's and the homeowner's judges on b3975d51
(`record/research/judgment-builder-1228.md` findings 1, 2, 10, 11;
`judgment-homeowner-1228.md` findings 4 and 10): reproduce each from the
commands written there before changing anything. Read
`record/handoff/cloud-builder.md` first. Command line and model only; no
window file.

**Ruled.**
1. **A line with a price and no cost type is said at once and at the
   head.** `line` typed with no `--cost-type` says in one more short
   line that it is in no price until it has a cost type, and how to give
   one. `set ... unit_cost` on such a line says the same. The estimate's
   PRICE and Job cost rows say, on their own line, how many priced lines
   are left out for want of a cost type and their dollars (quantity x
   unit cost, with their sureness), not only far down under "left out".
   The proposal and the workbook say it where they say what the price
   leaves out. The program does not guess a cost type and does not
   refuse the line.
2. **A type priced as an assembly that names another size is said.**
   Where a type's own thickness (a floor's, a wall's) is not the size
   the assembly it is `priced_as` names in its own name or lines
   ("Slab on grade, 4 in" on an 8 in floor), `set ... priced_as` says
   so in one line and names the starter's assembly that goes by the
   thickness where there is one; the estimate marks the type's lines
   with `!` and the reason; `check` does not say the job checks out
   without naming it. The same when a later `measure` or `set` moves
   the thickness away from the assembly. The quantity is not changed
   for the estimator: the choice is theirs; the silence was the fault.
3. **An allowance of 0** draws the same `!` a unit price of 0 draws.
4. **"May be counted twice"** is said of a floor's lines and a room's
   allowance only where both price the same kind of work (the same
   division and the same finish: finish flooring against a flooring
   allowance), never of a slab or its base under a room's finish
   allowance. Where it is said, it names the two lines, not "take one
   of the two off".
5. **A thing drawn and not priced lowers nothing unsaid.** When a door
   or a window is added or made larger and the price falls because
   wall is cut out and the new thing has no price (or keeps its old
   one), the reply to that command says so in one line with the
   dollars cut out, and the estimate's head counts it with what the
   price leaves out.
6. Smaller, same files: one line described twice is not called two
   lines; a negative quantity says it is refused, or is a credit, in
   words that are true (rule which with published estimating practice
   in a line of your notes; do not ask).

**Files.** `crates/world/src/lines.rs`, `carries.rs`, `editing/priced.rs`,
`tables/assemblies.rs`, `check.rs` (one fault added), `view.rs` and
`owner.rs` only for the head's one line; `crates/cli/src/money.rs`,
`show.rs`. Not `vif.rs`, `pricelist.rs`, `page*`, `copyback*`,
`building/one_wall.rs`, `rooms.rs`: other builders are there.

**Checks, red first.** A test file `crates/cli/tests/call533a.rs`, one
test a point, each from an empty job by the verbs; a demonstration
`demos/typedline.md` and `.sh` with the figures by hand: a $1,500.00
permit typed with no cost type on a job whose other lines come to a
figure; the head says 1 line, $1,500.00 left out; given a cost type the
price moves by exactly 1,500.00 x (1 + overhead) x (1 + profit).

**Does not move.** No quantity, no amount, no saved job, no file
written out but for the new words. The samples' checksums of their job
files. A printed estimate's checksum moves only if the sample has such
a line; say each that moves, before and after. Call 495's list: search
the old words of every message you change over `demos/*.sh`,
`demos/*.md`, `demos/*/*.py` and `crates/*/tests` and bring each
script with it, listed.

**Hand back** as `record/handoff/diffs/533A.diff` and `.md`.
