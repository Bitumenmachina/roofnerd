# Work handed back from a cloud session (call 459)

A builder working in a cloud session of its own cannot hand the lead a
file any other way, so its work comes back here as **one difference and
one page of notes**, and nothing else of the repository is changed by it:

    record/handoff/diffs/<contract>.diff     git diff <base>, new files in
    record/handoff/diffs/<contract>.md       the hand-back, under 40 lines

The session commits those two files alone, on the branch, with the first
line `Hand-back, not applied: contract <contract>`, after `git fetch` and
`git merge` of the branch as it then stands (never a rebase, never a
forced push, never `--no-verify`), and pushes. The program in the commit
is the program of its base: the difference is not applied.

The lead reads the difference for what it takes away, applies it, runs
its checks, commits it as a checkpoint and removes the two files in that
same commit. A difference still here has not been applied.
