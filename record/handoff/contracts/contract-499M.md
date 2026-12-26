# Contract 499M: mounting heights, what the electrician and the builder met (2026-12-26)

Read `record/handoff/cloud-builder.md` first, then
`record/research/judgment-four-1226.md` Piece 3 whole, calls 497 and
499 in `record/DECISIONS.md`, `demos/mounting.md`, and
`crates/world/src/tables/mounting.rs` as 493H left it. Your files:
`tables/mounting.rs`, where a placed thing takes its height from the
table (`crates/world/src/editing/items.rs`, the height only), tests
in files of their own
(`call499m.rs` in world and cli), `demos/mounting.sh` and `.md`.

Each point is a test first, red on the tip. No figure of the sample
house moves. The starter's four rows and their words stay.

1. **A height changed is not sourced to the standard it left.** A row
   whose Hangs cell comes back changed and whose Source cell comes back
   as it went out takes the status Assumed and a source that says so
   in a builder's words: that it was typed in the table, and what the
   row was before and by whose figure. A row whose Source cell was
   changed too keeps what was typed. Nothing cites a published
   standard for a figure it does not give.

2. **A thing too tall for its row is said, and is not Known on
   nobody's word.** A panel 30 in high under a row "top 2 ft up"
   cannot hang there. It is set on the floor, its height Assumed, the
   source naming the row and why it could not be used, whatever status
   the placement was given for its place; `place` says so in one line,
   and `import database` says, for each row brought in, how many
   things already in the job are too tall for it. Nothing about a
   height reads Known unless a height was given.

3. (Not yours: what `compare` says of a changed row of the table is
   contract 499C's, in `copyback.rs`.)

4. **A row may name an item.** The key is a form today, so every
   receptacle in a house hangs at one height. A row whose name is an
   item's name in the job (exact, any case) is that item's; an item
   with a row of its own uses it before its form's row. "Counter
   receptacle" at 3 ft 6 in to center and the general one at 1 ft 6 in
   are then two rows. A name that is neither an item nor a form is
   refused with both lists named in a line each, not with every form
   run together.

5. **The trade's writing is read.** `48 in AFF`, `top 4 ft AFF`,
   `center 18 in`, `centre 18 in up`, `18 in to center`, `48" to top`
   are read; the table is written out one way, the way it is written
   now. AFF with no top or center is the center for a device and the
   top for a switch only if the surveys in `record/research/` say the
   trade means that; if they do not settle it, it is refused with the
   two ways to write it.

6. **Smaller.** A builder's own row can be taken out (a row emptied of
   its Hangs is removed; the program's four cannot be, and that is
   said only of those four). A table that holds one row does not
   report the program's rows as "in the job and not in the table". A
   height above the level's own height is taken and cautioned in one
   line. `set <thing> offset` answers with the way that works
   (`measure <thing> "height above its level" ...`) in a builder's
   words, with no list of program fields.

Hand back by `record/handoff/cloud-builder.md`.
