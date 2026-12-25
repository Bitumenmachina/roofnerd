# Contract 485D: a door has a hand (the model, the command line, the files) (2026-12-25)

Call 485 points 1 to 3. Base: the branch's tip. Read
`record/handoff/cloud-builder.md`, call 485,
`record/research/survey-door-hand-1225.md`, calls 461 and 479 (an
opening with no door is its own kind), `docs/SPEC.md` on openings and
the saved job's table, `crates/world/src/building/model.rs`
(`Opening`), `docs/PORTMAP.md` (BIMCraft's `flip_facing` and
`flip_hand` are listed as not taken: say there that ours is `hinge`
and `swing`, and why; `tools/portmap.sh` if a public item is added in
`building*` or `editing*`).

**May touch:** `crates/world/src` (the opening, its checks, `show`,
the rows a door's size is printed on, the verify list), `crates/cli/src`,
`crates/ifc` (a door out and in), `crates/files` only if a reader
breaks, `docs/SPEC.md`, `docs/PORTMAP.md`, `docs/using.md`, `demos/`,
tests. Not the window's code (485O). The form is fixed by call 485
point 1; both fields are left out when not said, so every saved job
kept in the tree and both samples read and write back byte for byte:
prove it; neither sample's checksum moves (their doors' hands are
Unknown until the samples' one move).

**Checks first, red first**, `demos/doorhand.md` and `.sh`, from an
empty job on the command line, every hand worked on paper first from
the survey's two rules, with a sketch in the `.md`:
1. One outside wall drawn clockwise (outdoors on its left) and one
   partition; a door in each for each of the four pairs of `hinge` and
   `swing`: eight doors. For each, `show` says hardware's hand and the
   yard's with the two facts, equal to the paper's. Among them: an
   outswing outside door reads LHR or RHR for hardware and the other
   hand for the yard.
2. A door with neither said: "hand not said", Unknown; it is on the
   list to verify with its dollars; the yard's row says so.
3. `set` one fact with a status and a source: the hand follows, no
   surer than the less sure of the two facts.
4. An opening and a window refuse `--hinge` and `--swing` in words.
5. The yard's list and the finish carpenter's request carry each
   door's hand on its row; the architect's page too.
6. The BIM file: written and checked by `tools/ifc-check.py`; read
   back by the program, each door's two facts as written (or the loss
   reported, by name); a door from another program with an operation
   this one cannot carry (double, sliding, folding) is reported.
   Quote in `doorhand.md` the sentence of buildingSMART's page that
   your mapping of left and right rests on, with its address.
7. A job saved before: reads, prices the same, written back byte for
   byte.
8. (Call 485 point 5, added on the builder's question.) A door type
   given each `operation`: `swing` is left out of the saved job; a
   door of any other refuses `--hinge` and `--swing` in words, says
   how it opens on its row, and is not on the list to verify for a
   hand; `type ... --operation` and `set <type> operation` change it,
   and going from `swing` to another with doors already handed is
   refused until their hands are taken off, or takes them off and
   says so (choose one, say which). The BIM file carries each out and
   in; a revolving door from another program is reported.

Then the tests of world, cli, ifc, files and sheets; every
demonstration that holds a checksum; `demos/page.sh`, `yard.sh`,
`bids.sh`, `ifc-whole.sh`; the four gates.

**Expectations that move:** words of a door's row where a hand is now
said or said missing; list each old and new. No dollar or quantity.
Name the window scripts that read a door's row for the lead to run.

Hand back as `cloud-builder.md` says: `record/handoff/diffs/485D.diff`
and `485D.md`, first line `Hand-back, not applied: contract 485D`,
then ten lines to the lead. Say plainly what is not done.
