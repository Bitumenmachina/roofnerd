# Contract 464M2: an allowance at the command line, a kind at once (2026-12-25)

Calls 462, 480 and 481, what contract 464M leaves to the command line.
Read `record/handoff/cloud-builder.md` first. A small piece: two verbs'
words and one line of the recap. Every figure is made up.

1. **A whole kind at once.** Today a thing's lines carry it one thing at a
   time (`set <file> <thing> carry lines`; search `carry` in
   `crates/cli/src/main.rs`, and `view::carry_states`, `carry_changed`,
   `carry_said` in the model). Add the same for a kind: `set <file> walls
   carry lines`, and `floors`, `roofs`, `rooms` (the kinds that can hold an
   allowance: take the list from the model, do not write one). It is all or
   nothing as one thing's is; it says each thing it changed in the words
   the one-thing verb says, then one line: how many now carry their lines,
   how many were left as they were and why (no lines; already so). `carry
   allowance` the same, back the other way. The change is the model's own,
   called once per thing; no second arithmetic.
2. **The recap totals the differences.** Where the estimate's recap lists
   each thing whose lines carry it against its allowance (search
   `difference` in `crates/world/src/view.rs`), it ends with one line: the
   allowances' total, the lines' total and the difference, with its sign
   said in words ("over", "under"), and "in no total" where the estimate
   already says so of an allowance not carried. A thing whose difference is
   Unknown is counted and said ("1 not worked: no price on a line"), never
   added as zero. The printed estimate, the page and the workbook take the
   line from that one place.

**Checks.** Tests written first and red: a kind carried at once equals each
thing carried one at a time (the saved job the same, byte for byte); the
total line by hand on the assembled sample with two allowances; an Unknown
difference is said and left out. `demos/carry.sh` gains the kind and the
total (its `.md` first, figures worked by hand). The printed estimate's
words move: run call 426's list (`grep -l sha256 demos/*.sh`) and give
each checksum old > new. `cargo test` of world, cli, sheets, files; every
command-line demonstration; the four gates.

**May touch** `crates/cli/src/main.rs`, `money.rs`; `crates/world/src/view.rs`
and where the recap is printed and written out (`export.rs`, the page);
their tests; `demos/carry.*`, `allowsaid.*`; `docs/using.md`. No file
format, no meaning.

**Hand back** `record/handoff/diffs/464M2.diff` and `464M2.md`, first line
`Hand-back, not applied: contract 464M2`, then ten lines to the lead.
