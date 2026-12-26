# Contract 499C: a copy comes back and says what it changed (2026-12-26)

The job's file is sent, worked on and brought back (call 379). A judge
in five seats found that what comes back is not said: a material
swapped reads as an "order factor", a line taken off reads as a
"wainscot" changed, nobody is named, and a plumber's run comes back
unpriced and clashing with no word. This is the piece of the program
another trade has to trust, so it is exact.

Read `record/handoff/cloud-builder.md` first, then
`record/research/judgment-parties-1226.md` findings 1, 2, 3, 4, 6, 12
(last line) and 15 whole, with its setup; `record/research/
judgment-four-1226.md` 3.3 and 1.5 (last line); calls 469, 470, 474,
482 and 499 in `record/DECISIONS.md`; `demos/copyback.md`. Your files:
`crates/world/src/copyback.rs`, the `compare` and `take` arms of
`crates/cli/src/main.rs` and whatever file of `crates/cli/src` they
print from, tests in files of their own (`call499c.rs` in world and
cli), `demos/copyback.sh` and `.md`.

Each point is a test first, red on the tip, on the judge's own case.
The arithmetic held in every run the judge made and must still hold:
after `take --all` the job's cost is the copy's, a second `compare`
has nothing to take, and an untouched copy compares as nothing
changed. No figure of the sample house moves.

1. **A line is a thing that is added, taken off, or changed.** Today a
   line's change is listed by whichever of its values happens to come
   first (wainscot, unit cost, order factor, waste, made of). A line
   that is in the job and not in the copy is said as taken off, with
   its name, its thing and its dollars; one in the copy and not in the
   job as added, with its quantity, unit and dollars, or "not priced"
   where it has no price. A line in both is changed, and every value
   of it that differs is said under it, "made of" first. The counts
   ("0 added, 0 removed, 1 changed") count lines and things each by
   their own name and agree with the rows.

2. **A material swapped is said as swapped.** `made_of` changed on a
   line that carries an ordering figure: the row says the old material
   and the new, both by name, before anything else of the line. The
   judge's case (gypsum board to tile on one wall) names Tile.

3. **Who.** The copy knows whom it was made for. Every row says that
   party, once per group of rows if the list is grouped by party, and
   a value's source is the source the copy gives that value, never the
   old value's source printed under "in the copy". A row for something
   taken off names the party too.

4. **Where both changed a line, both changes are listed.** The job
   took a line off and the copy changed its waste, or the other way
   round: every difference is a row, marked both changed, and the row
   says what each side did ("taken off in the job; in the copy its
   waste is 15 %"). Nothing is settled silently, as now.

5. **An added thing is said so a man knows it.** A pipe: its system,
   size, length and level. A window or a door: its wall, width, height
   and type. A thing set: its item and its room or level. And whether
   it is priced: "not priced" where it carries no line. The sentence
   "goes only with the copy's other changes" is replaced by one that
   names the change it needs, or removed where it says nothing.

6. **Clashes are part of what a copy changes.** `compare` works the
   clash list of the job as it stands and as it would be with the
   copy's changes taken, by the model's own clash function, and says
   in a few lines the clashes that would go and the ones that would
   come, each by its two things; none, said as none. `take` says the
   same of what it took. This is the core's arithmetic, called once:
   no second way to find a clash.

7. **Money said where it moves.** A row for overhead or profit says
   the price with it and without it, not the job cost twice. `set
   <job> profit` and `overhead` answer with the old and new figure and
   the price, not "no measure changed".

8. **The builder's table of mounting heights.** A changed row of it is
   one row of the list: the thing, the old height, the new, the party.
   `take` takes it by row. No "job-0001 (job-0001)" and no "as the
   copy has it" (judgment-four 3.3).

9. **Smaller.** Two things of one name on different levels are named
   with their level. `changed wall 1 (wall-0004), carry: allowance; in
   the copy lines` reads as a sentence. `copy` with `--for` forgotten
   asks for `--for`. `take --only` on a thing both changed says what
   can be done: take the copy's side with a word it names (build that
   word: the estimator must be able to choose the copy's side of a
   both-changed row, one row at a time, and it is said and sourced to
   the party), or make it by hand.

**Not yours, ruled in call 499 and issued after you:** what a copy
carries of the builder's costs and of other parties' prices (finding
8). Do not change what `copy` writes.

Words: a program tag such as `wall-0017` stays where the estimator at
the command line needs it to name the row to `take`; the sentence
around it is a builder's. Search `record/research/` for the survey of
change-order and revision words before coining one ("added",
"deleted", "revised" are the drafting room's; decide and say which
you used and from where).

Hand back by `record/handoff/cloud-builder.md`.
