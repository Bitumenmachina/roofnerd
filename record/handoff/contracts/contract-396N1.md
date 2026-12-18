# Contract 396N1: the rename script made ready (2026-12-18)

Call 396 held the name through the code (N1) for Patrick's answer to Q44 and
ruled that it is done by one script that takes the name as its one argument.
This contract makes that script ready on the tree as it stands after call 397.
Nothing is run on the real tree; the lead runs it once the name is said.

**The worker may write**: its own clone, and its out folder (`rename.sh`,
`gate-name.sh`, `report-n1.md`, notes). No commit, no push.

**What is made.** `rename.sh <Name>`: the shown form as given, the lower form for
crates, commands, Rust paths and file names, the upper form for environment
names. Refuses to run from inside the tree it changes (call 397). Leaves the
record (`record/`) as written and leaves what a written file says of the program
that wrote it (call 246 point 5, a later call), listing each such place. The
bodies crate, its command and `PLUMBLINE_OLD` follow call 396's rulings; the
window kit stops, in one line, when a name of the old spelling is set. The same
tree when run twice. `gate-name.sh` reworked to match, with its self-test,
proved red before and green after.

**Proof asked.** A dry run with `BuildOS` and one with a made-up other name:
files written, the tree's hash twice, the index and manual checks, the language
and client-data gates, and one `cargo check --workspace --all-targets` through
`tools/quiet.sh`. The sentences that tell the story of the working name are
listed for the lead to rewrite by hand.

**Not changed**: any test, gate, check or expectation; any number; any saved
form.
