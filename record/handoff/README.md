# Handoff: how this branch is worked, for whoever picks it up

In the papers of this folder, `plumbline/` is the folder the program stood in until call 395: it is the repository's root now, with its documents in `docs/` and this record in `record/`.

Written by the lead on 2026-11-24 because Patrick asked that another agent, or Opus
5.5, be able to carry on when this session's context runs out. Read `../../CLAUDE.md`
first (the rules, who holds what, where each thing is changed), then the last section
of `../../STATUS.md`, "Where it stopped, and how it is carried on" (where the work stands
and what is owed, in order). This folder is the working method and its papers, which
until then lived only in a session's scratch area and were lost with it.

What the program has and lacks today is not written here: `../../STATUS.md` says what is
so, and `../../README.md` says what the program does.

## What is in this folder
- `contracts/`: 52 contracts, each a piece of work handed out, kept as patterns and as
  the record of what was asked.
- `judge-brief-command-line.md`, `judge-brief-window.md`: how a judge is briefed.
- `cloud-judge.md`: the whole brief of a judge that is a cloud session, at the
  command line; it hands back one file of notes (calls 459, 476).
- `design-review-prompt.md`: the prompt Patrick gives an outside designer (call 239).
- `briefs/`: the three briefs of 2026-11-11 the first work was done from (the re-base
  on BIMCraft, drawing in the window, fittings and clashes), kept as they were written.
  They describe the tree of that day.

## The seats, as they were run
- **The lead** (one session): writes each decision in `DECISIONS.md` and each
  demonstration, with figures worked by hand, in `demos/<name>.md` BEFORE anything is
  built; hands work out under a written contract; accepts it by reading the diff
  and the pictures and by its own runs; rules on every expectation that moves;
  commits, merges and pushes. It does not build what a worker can.
- **Workers and builders** (Sonnet agents): one contract each. A few patterns in
  `contracts/`: a command-line worker's (`contract-192M.md`, `contract-190P.md`), a
  fix job from a judge's findings (`contract-191.md`), and a window builder's
  (`contract-192W.md`, `contract-193W.md`). Every one says: the files it may touch;
  tests first, run red, quoted; no existing expectation edited (stop and report, the
  lead rules); notes written as it goes; commit nothing.
- **Before a worker's work is committed**, the lead reads its diff for tests removed
  or renamed and for a check, a gate or an expectation made easier, and each is
  written down with its reason or taken back (`../../CLAUDE.md`).
- **Judges** (Sonnet agents, never the mind that built it): `judge-brief-command-line.md`
  and `judge-brief-window.md`. A judge gets a frozen copy of the program and a
  folder of its own, starts from an empty job, works figures by hand, and writes as
  it goes. Then a second judge goes round the fixes. Their notes are kept in
  `../research/judgment-*.md`.

## The mechanics that cost time to learn
- **One builder at a time works on the window**, in the main checkout, and runs the
  timed window demonstrations on a frozen copy of the two programs
  (`BUILDOS_BIN=<folder>`). No build runs beside a timed window run: it costs
  clicks and gives false failures (it did, three times).
- **Command-line work goes beside it** in a second working copy:
  `git worktree add --detach <scratch>/wtX <commit>`. The worker writes a patch
  (`git add -N . && git diff --binary > call.patch`; the program stands at the root
  since call 397).
- **The lead verifies in the worker's own copy** (its build is there: saves disk):
  the seven command-line crates' tests one crate at a time, deleting test programs
  between crates; every command-line demonstration with `BUILDOS_BIN`; the three
  root gates, `tools/licenses.sh`, `BIMCRAFT=<where it is> tools/portmap.sh`. Then
  `git apply --3way` on an integration copy, checks the code files are byte for
  byte the verified ones, commits there and pushes that commit to the branch.
- **When the window builder is done**: commit locally, merge the pushed head,
  build, every crate's tests, then EVERY window demonstration whose house uses
  something the merge touched (one was missed for three merges: see DECISIONS.md
  call 193, its "as built" paragraph), `tools/committed.sh`, push.
- **The disk is about 39 GB.** `tools/committed.sh` needs about 12 GB free (8.9 GB
  was not enough on 2026-11-25 and it failed at linking, with only "linking with
  cc failed" to show for it; 13.7 GB passed): `cargo clean -p` each workspace
  crate first and delete a worker's `target`, keeping a frozen
  copy of the two programs elsewhere. A worker's `target` is deleted the moment its
  patch is verified.
- **A restart stops every agent and keeps the disk.** Resume the agent with a
  message; do not start a new one. A check-in every 40 minutes catches a lost
  done-signal. Tell every agent to write its notes after every run.
- **Hand figures are sometimes wrong, and that is what they are for.** Four of the
  lead's were caught in one week by a worker or a judge who was told not to bend the
  program to them. Keep telling them that.

- **A join that touches any source file runs `call409`** (`cargo test -p buildos
  --test call409`): it reads every source file for the name written in a string,
  and it is the command line's test, so a run of only the crate that changed does
  not reach it (call 500: it was red on the tip for five joins).

- **Four lists a change is run against before the whole check**, and a worker's
  hand-back names each demonstration on them and what it showed. A change that
  moves words on the printed estimate: every demonstration that holds a checksum,
  `grep -l sha256 demos/*.sh` (call 426). A starter row or assembly added or
  removed: every one that counts them, `grep -ln "line items\|assemblies =="
  demos/*.sh` (call 430). A change to how a row is bought: every one that reads an
  order off a line, `grep -l "to order" demos/*.sh` (call 439). A change that
  moves a figure or a message: the old figure and the old words themselves,
  searched over `demos/*.sh`, `demos/*.md`, `demos/*/*.py` and `crates/*/tests`,
  each hit moved in that commit or said in it (call 495: four window scripts
  held figures of before call 464F, and eight runners met them). Each rule was
  paid for by a whole check that failed on a demonstration nobody had run.
- **A join is staged on the branch's own tip, and says every file it changed
  that no hand-back named** (call 544). The side copy a join is staged in is
  first put on the branch's tip (`git reset --hard <tip>`); a folder taken whole
  from a staged tree carries whatever that copy stood on. Before the checkpoint,
  the files the join changes are set against the files its hand-backs name, and
  each one outside them is explained or put back (the join of dd061aa7 put one
  demonstration back to before a correction, and a runner found it).
- **The whole check and the commit's check are run with nothing building on the
  machine**, a worker's build included, and not beside the window demonstrations
  (call 415). Every other cargo command and demonstration goes through
  `tools/quiet.sh`.

- **Read a run's words, not only how it ended.** One demonstration printed FAILED
  and ended as a pass for weeks (`../DECISIONS.md` call 201). After running the
  demonstrations, search their output for FAILED and FAIL as well as counting
  the ones that ended badly.

## Where real files are, and are not
Real job, client and supplier data never enters the repository. The real phone
scans and city plan sheets the finders were tried on were public but not openly
licensed: they lived in the session's scratch area, are not here, and no test or
demonstration reads one. `../research/real-files-first-run.md` says what they were
and where they came from, so they can be fetched again.
