# Contract 461C: the command line says what is missing (2026-12-25)

Call 461 point 7; `record/research/judgment-files-1225.md` (the README
section) and `judgment-452c-slab-1225.md` (the README section).

1. A verb given too little or something it does not take answers in one
   or two lines: what is missing or not taken, and that verb's own line
   of use. The whole list of verbs is printed only for `buildos` alone
   and `buildos help`.
2. `buildos help <verb>` prints that verb's line.
3. The list itself (`buildos` alone) is the verbs by group (drawing,
   pricing, lists, files in, files out, the job), a few words each, and
   fits a screen or two; each verb's full line is under `help <verb>`.
   Every verb there today is still there, with the words it has today.
4. An option given before or after the file is taken either way where
   it cannot be mistaken (`sixteen --assembled <file>`).

Checks first, red first: a test that every verb in the list answers
`help <verb>`, that a verb with nothing after it answers in under five
lines naming what is missing, and that the list is under 120 lines.
The demonstrations that read `usage` still pass; an expectation on the
list's words moves only by this contract, each listed.

Does not move: what any verb does or prints when used rightly.

May touch: `crates/cli/src/main.rs` (`run`, `usage`), a new file beside
it for the verbs' lines if that makes one place of them; the checks
named; `README.md` and `docs/using.md` where they say how to list the
verbs.
