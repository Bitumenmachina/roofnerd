# Working in this repository

`CLAUDE.md` has the rules of the work and `plumbline/STATUS.md` where it stands. This
page is only how a change is put into git.

## Once, after cloning

    git config core.hooksPath .githooks

The hooks then run on every commit. `pre-commit` runs the three gates (no word a builder
would not use, no connection opened by the program, no real job's figures), the licence
check, and the lists kept by tools. `commit-msg` checks the first line of the message.
A hook is never skipped; if one fires on honest work, the work or the hook is fixed.

## A commit

- **One thing a commit.** A change to the program, its test and its record go together;
  two unrelated changes are two commits.
- **The first line says what the commit does, in 72 characters or fewer.** A blank line
  follows, then why, and what was run and what it showed.
- **Work that is not accepted** says so in its first words: `Checkpoint, not accepted: ...`.
- **It builds and its tests pass** before it is committed. Before a push,
  `plumbline/tools/committed.sh` checks the commit from a clean copy of itself.

## What is never committed

- A real job's, client's or supplier's data, in any file or message (`CLAUDE.md`,
  "Patrick's fixed rules"). `refs/`, `fixtures/`, `evidence/` and `plumbline/plans/` are
  ignored for that reason.
- What a build or a run writes: `target/`, `plumbline/demos/captured/`, logs, scratch
  files. The only pictures kept are the manual's, one fixed name each.
- Code under GPL, AGPL or LGPL.

## Branches and history

- Work is pushed to `claude/hopeful-cannon-kng8eo` and `claude/nifty-tesla-qmn44n`, which
  hold the same commits. `main` holds the earlier program.
- **Pushed history is not rewritten**: no force push, no rebase of what is on the remote.
  A mistake is put right by a new commit.
- A pull request, a merge to `main`, deleting a branch and a tag are the owner's to ask for.
