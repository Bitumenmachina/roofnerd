# Contract 518W: one word for a thing put in the house, "placed" (2026-12-27)

Calls 516 and 297. Found by two runners (`shapebenchw`, `fixes209w`,
`record/research/window-read-1227a.md`): the command line and the
takeoff say a thing is **placed** ("Placed on Ground", "2 things
placed from them": calls 465 and 510) and the window's and the
model's messages still say it is **set down** ("Set one down on
Ground.", "2 things set down from it follow"). One thing has one
word on every screen. A mechanical piece: it changes no number, no
meaning, no file format. Read `record/handoff/cloud-builder.md`
first. Issued when contract 488F piece 2a is joined.

**The rule.** In every string a person reads (a message, a label, a
hint, a line the command line prints, a page of `docs/manual/`, the
README), "set down" as what is done with an item becomes "placed",
in the tense the sentence has:

| Was | Is |
| --- | --- |
| Set one down on Ground. | Placed on Ground. |
| set it down / to set down | place it / to place |
| N things set down from it follow | N things placed from it follow |
| the one set down / the N set down | the one placed / the N placed |
| nothing is set down (the bench) | nothing is placed |

A sentence that reads wrong after the swap is rewritten shorter,
never longer, and listed. Comments in the code may keep their words.

**What does not move.**
- No figure, no order of lines, no file's form.
- **A string that is written into a job** (the source of a value,
  such as "set down by hand in the model") is not changed: a saved
  job says where its values came from in the words of the day. List
  each such string you find and leave it.
- The samples' checksums (`demos/trim-before.sha256`, `tools/check.sh`
  HOUSE). If one moves, stop: a string of the kind above was changed.
- A control's name on the window's map (`Named { name: .. }`) only
  where the words on the control change with it; then every script
  that clicks it by name is changed with it and listed.

**Checks, first.** Before changing anything:
`grep -rn -i "set down\|set one down\|set it down" crates/*/src crates/*/tests demos docs README.md --include=*.rs --include=*.sh --include=*.md --include=*.py`
is the list; keep it in your notes with each line marked changed,
a comment (left), or written into a job (left). After: the same
search finds only the lines marked left. Every test and every
demonstration that asserted the old words asserts the new ones, each
listed old and new; none is removed, renamed or made to ask for less.

**Run before handing back:** the tests of every crate (the model's
whole suite: it holds most of these words); `cargo test -p buildos
--test call409`; every command-line demonstration that the search
named and every one holding a checksum; the four gates;
`python3 tools/manual.py build` if a page of the manual changed. The
window demonstrations the search named are listed for the lead's
runners and not run by you.

Hand back as `518W`.
