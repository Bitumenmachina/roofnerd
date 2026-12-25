# Contract 464W: the window's tools, what a person met and could not do (2026-12-25)

Calls 464 (part E), 472 (point 8) and 483 (point 2). Three pieces, issued
one at a time, each to one builder; a piece is accepted before the next
goes out. Read `record/handoff/cloud-builder.md` first. For every point:
**look first whether the tip already does it** (several window pieces have
landed since these were written down) and, if it does, say so with the
test or the demonstration that shows it and build nothing. Words are the
lead's: a label is a word or two, a message one short line (call 297). A
control keeps its name on the map; a new one is given one. No number, no
meaning, no file format moves unless a point says so.

## W1. Tools on the model (`crates/app/src/tools.rs`, its tests, one new
window demonstration `demos/toolsw.md`/`.sh`, written first)

1. A door or a window is picked up and moved **along its wall**: the Move
   tool on an opening slides it on the wall it is in, shows its distance
   from the nearer end as it moves, takes a typed distance, and refuses
   (one line) a place where it would leave the wall or meet another
   opening. The change is the model's own (`editing`: find it; do not write
   a second one).
2. Move, with nothing typed and nothing dragged, says a distance can be
   typed; it never says a thing "moved by nothing".
3. A room takes a name when it is drawn and afterwards on its panel; the
   name is on the plan and on the verify list where the room is named.
4. The message for a room that is not closed names the line that is open
   ("Room line" is the word) and where.

**Added by call 490.** A picked window or door shows its width, its
height and, a window, its sill ("3 ft 0 in x 5 ft 0 in, sill 2 ft 6 in"),
above its area, each Known, Assumed or Unknown as the model holds it. The
tag of a picked wall stands on the wall it names, inside its outline.

## W2. Plans and the recovery card (`crates/app/src/plans.rs`, `bring.rs`,
`screen.rs`, their tests; `demos/pagesw.md`/`.sh`, written first; any PDF
you use is drawn by the script, never a real sheet)

5. A plan set of several sheets: the list of pages shows each sheet with a
   small picture of it and the title read from it (what the plans crate
   already reads; Unknown said as "no title read"), and a sheet is picked
   from that list.
6. The recovery card (a copy kept when the program was closed without a
   save) says in one line what it holds and when, and its two buttons say
   what each does to the job on screen.

## W3. Money on a thing (`crates/app/src/panels.rs`, `bench.rs`, `sheet.rs`
only where named; `demos/ratesw.md`/`.sh`, written first)

7. An item's price is typed on its own panel: the field says per what, the
   value arrives Assumed with "typed" as its source unless marked Known,
   and every line that follows the item moves (the model's own follow).
8. Crew rates in the window: the database's crew table (464L) is a list in
   the estimate window where the other tables are; a trade's rate is typed
   there, per one worker's hour, said on the row; every labor line of that
   trade follows it and the price moves in sight.

## Checks, each piece

Red first: each point has a test in the window crate that fails on the
tip, or the note "already so" with its proof. `cargo test -p buildos-app`
with none red; the piece's demonstration and `quietw`, `waysw`, `thingsw`
by `tools/window-run.sh`, three names a call, nothing building beside
them; the four gates. Read every picture as the framer, the estimator and
the homeowner, and write what each could not find under its name.

**Hand back** `record/handoff/diffs/464W<n>.diff` and `.md`, first line
`Hand-back, not applied: contract 464W<n>`, then ten lines to the lead.
