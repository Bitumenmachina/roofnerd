# Contract 499P: the plumber's and the architect's page; a type by its name (2026-12-26)

Read `record/handoff/cloud-builder.md` first, then
`record/research/judgment-parties-1226.md` findings 10, 11 and 12,
`record/research/judgment-bid6-1226.md` finding 8, the last line of
`record/research/judgment-four-1226.md` ("Noticed outside the four"),
calls 482 and 499 in `record/DECISIONS.md`, and `demos/page.md`. Your
files: the subcontractor's and the architect's parts of
`crates/world/src/page.rs` and `crates/world/src/page/` (the owner's
and the PM's parts are another builder's: keep to your functions),
where the command line reads a type for `window`, `door`, `run`,
`wall` and `set` (`crates/cli/src/drawing.rs`: those arms' reading of
a type only; `remove` and `roof` are others'), tests in files of their
own (`call499p.rs` in world and cli), `demos/page.sh` and `.md` for
your two pages only.

Each point is a test first, red on the tip. No figure of the sample
house moves; a page's words move and each demonstration that holds
them is found by call 495's search and named.

1. **A trade's page opens on that trade.** `export page --for
   subcontractor` takes `--system` as the bid request does (`export
   subcontractor --system`), and a page for plumbing holds plumbing:
   no duct, no equipment, no conduit. With `--division 15` and no
   system the page is in two parts, Plumbing and HVAC, each under its
   own head, the first being the one with more of the job's dollars,
   and nothing electrical is on it (the judge found a conduit elbow
   under "15 Mechanical").

2. **A fixture is on the systems it is piped to.** Every fixture reads
   "Cold water" today. A fixture's row names what serves it as the job
   has it (cold, hot, sanitary, vent), from its connections, and a
   request or a page for Sanitary or Hot water carries the fixtures on
   that system. Where the job does not say, the row says Unknown, not
   Cold water.

3. **A run is written the trade's way.** `1/2" pipe`, `3" pipe`, with
   its material where the job's type or line names one and "material
   not said" where it does not; an elbow or a tee with its size; a
   length to the hundredth at most (`1.02 LF`), never four places. A
   cable's row gives what its type holds (conductors, gauge, kind) and
   says what is not said; a device its amperage and whether GFCI where
   the item holds it. The words are confirmed from
   `record/research/survey-words-*.md` for the trade; nothing is
   coined. "Pipe 3 in round" and "Cable 0.4 in round" go.

4. **The architect's page tells things apart and writes sizes as a
   drawing does.** Feet and inches (`6'-8"`), never `6.67 ft`; an area
   to the whole SF or one place, a length to the quarter inch or the
   hundredth of a foot, by one rule said in your notes. Two windows of
   one name on a level are told apart by size and by a mark the page
   gives them in order along the wall (the drafting room's window
   mark: search the survey before choosing letters or numbers). Each
   opening's sill and head height where the job holds them; each
   level's elevation. A pipe whose size is Unknown says the size is
   what is unknown.

5. **A type is taken by its name.** `type` answers with the name just
   given, and `window`, `door`, `run` and `wall` then refuse that name
   and take only the tag. Each takes the name (exact, any case; the
   tag still works; two types of one name are refused with both tags
   named). "Is not a door or window type in this job" is said only of
   a name that is not one.

6. **An architect can change one window.** `set <window> width "3
   ft"` and `height` either change that one opening where the model
   lets an opening hold its own size, or, where a size is its type's,
   say so in one line with the two ways that work: make a type of that
   size and `set <window> type <name>`, or `measure` the type, which
   changes every opening of it. `set <window> type <name>` works on
   the opening and never asks for `--line`. No refusal on this path
   says "already means something on a line" or lists program fields.
   Read `docs/SPEC.md` for what an opening holds before choosing; if
   the model cannot hold a size on one opening, do not add it: the
   second way is the contract.

Hand back by `record/handoff/cloud-builder.md`.
