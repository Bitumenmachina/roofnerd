# Contract 287M: the manual shows each trade its own work, and its figures are checked

Issued under `DECISIONS.md` call 287 (which rests on call 286: pictures are read from
the seats of the people who will use the program). A worker's piece. It builds no
program and changes no source, no demonstration, no test, no number and no word on a
screen. It is issued after the card of the tool in hand (call 283, piece C) is
accepted, and its pictures are of the programs of that acceptance.

## What is wrong

Read from five seats (`research/seats-manual-1207.md`), the manual's seventeen
pictures show the engineer, the electrician, the plumber, the roofer and the finish
carpenter nothing of their own work, and the same sample house stands on different
pictures with different figures ("85 to verify", "87", "89"; "$17,060.62 riding",
"$27,058.62"; "3 not priced", "2 not priced", none; "Clashes 11", "Clashes 12") with
nothing to say what each demonstration had done to the house before its picture.

## Part 1: the figures (first; write as you go)

For each picture of the manual that shows the sample house (`manual/pictures.tsv`
says which demonstration and which shot each comes from), find in that
demonstration's script what it did to the job before the shot, and work the figures
on the picture at the command line from the job that demonstration saves (the
frozen programs the lead names; `plumbline vif`, `plumbline estimate`,
`plumbline clashes`). Write to `SCRATCH/287M/figures.md` a table: picture, the job
and what had been done to it, each figure on the picture, the same figure from the
command line, and **follows** or **does not follow**. A figure that does not follow
is reported to the lead at once and nothing is written over it.

## Part 2: the pictures and their sections

`manual/manual.md` gains one section each, in the manual's own manner (how the thing
is done in the program, in a builder's words, then its one picture), and
`manual/pictures.tsv` one row each, for:

| Section | Whose seat | Picture, from a demonstration that already takes it |
|---|---|---|
| The foundation | the engineer, the mason | `tradesw`: the foundation alone |
| The structure: joists, rafters, beam and posts; what a wall carries and stands on | the engineer, the framer | `tradesw`: framing; `carryw` where the window says what a wall carries |
| Electrical, with sizes on | the electrician | `tradesw`: electrical |
| Plumbing, pipes tagged | the plumber | `tradesw`: plumbing |
| The roof's planes, each with its area and pitch | the roofer | `pricew`: as opened |
| Outside trim, doors and windows | the finish carpenter | `tradesw`: outside |

and the section of the traced house (`house-3d`) takes its picture from the shot of
its demonstration where the tracing has its openings and its roof, if there is one;
if there is none, say so in the report and leave the picture.

Under every picture of the sample house, one line: the job it is of and what had
been done to it before the picture (from Part 1), so that two pictures with
different figures say why.

Rules of the manual (call 237): one current picture a thing, replaced in place,
never one beside another; `tools/manual.py take` copies them and notes the commit;
`tools/manual.py build` writes the page (the commit hook refuses a page that does
not match). No section without its picture and no picture without its section.
Words in the manual are a builder's words (`tools/gate-language.sh` reads it).

## Files that may be touched

`manual/manual.md`, `manual/pictures.tsv`, `manual/taken.tsv`, `manual/pictures/*`,
`manual/index.html` (by the tool only). Nothing else. If `tools/manual.py` cannot
take a picture as it stands, stop and report; do not change the tool.

## Runs

Window demonstrations only through `tools/window-run.sh`, at most three names a
call, with `PLUMBLINE_BIN` and `WINDOW_RUN_OUT` as the lead gives them; no cargo
command at all. Pictures are read only after a run has ended. The window lock is
never touched by hand.

## Accepted when

The lead has read Part 1's table and every new picture; a judge on another model
has read the new pictures from the seats each is for; the hook's checks pass; the
manual is published again at its one address.

## Added by call 289 (the card of the tool in hand is accepted)

The programs are those of that acceptance, built from `4e59eab` and frozen in
`SCRATCH/283CL/bin` (`PLUMBLINE_BIN` names that folder for `tools/window-run.sh`;
the command line there is `SCRATCH/283CL/bin/plumbline`).

**Part 3: a picture that shows a tool in hand.** The card of the tool in hand
changed in that piece. Look at each of the manual's seventeen pictures; any that
shows a tool in hand (its card stands over the dock, with its fields) is retaken
from its demonstration on these programs with `tools/manual.py take`, and the
list of which were retaken, and which were looked at and left, is written in the
hand-back. The other pictures are not retaken here: all of them are after the
wording pass.
