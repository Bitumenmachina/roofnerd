# Contract 392T: a price typed on a line prices its material

Read first: `CLAUDE.md`; `DECISIONS.md` calls 385, 387 (N5) and 392 only;
`demos/typed.md`; `demos/madeof.md` for the job.

You may touch: `crates/world/src/job.rs` (`set_line_value`, where a typed
price makes a made-of line its own), `crates/world/src/pricelist.rs` and
`view.rs` (only what the one road and its words need),
`crates/cli/src/main.rs` (what `set ... unit_cost --line` says),
`crates/app/src/main.rs` (what the window says after a typed unit cost; the
carry to a roof's other planes), new `crates/world/tests/call392.rs`, new
`crates/cli/tests/call392.rs`, new `demos/typed.sh`, `README.md` (one row).
No saved-job change. No change to any table written out.

Round 1 changes NO existing test and NO existing demonstration. Where one
goes red, write it to your notes: the file, the test or step, the line, what
it expected and what it got, and whether it is this rule (a unit cost typed
on a made-of line whose material had no price) or something else. Do not
move it. The lead rules the list; round 2 moves what is ruled.

What does not change: any quantity; any job nobody types a price into;
`plumbline house` byte for byte; `export prices`, `export assemblies` and
`export database` of a job, byte for byte, save where a material is now
priced that was not.

The rules are call 392's six; build exactly those. The rule lives in the
model, once: `Job::set_on_line` with `unit_cost` takes it whoever calls. The
words come from `PriceSet::said()` or one function beside it; the command
line and the window print the same.

Order: `call392.rs` (both) and `typed.sh` first, red on the frozen program
your brief names at t1; then the rule; then the window's words and the carry.

Every cargo command through `tools/quiet.sh` with the lean settings in your
brief. No commit, no push. No window demonstration (the lead runs them).
Notes as you go in the notes file your brief names. Hand back: files changed;
tests added; the list of existing tests and demonstrations that went red,
unchanged; each run's result line or "not run"; every sentence a person
reads that is new, word for word; what is not right.
