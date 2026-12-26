# Contract 499O: the homeowner's page and the recap's allowances (2026-12-26)

Read `record/handoff/cloud-builder.md` first, then
`record/research/judgment-parties-1226.md` findings 5, 14 and 15,
`record/research/judgment-four-1226.md` Piece 1 whole, calls 464, 482
and 499 in `record/DECISIONS.md`, `demos/page.md` and `demos/carry.md`.
Your files: `crates/world/src/owner.rs`, the owner's and the PM's part
of `crates/world/src/page.rs` and `crates/world/src/page/` (the
subcontractor's and the architect's parts are another builder's), the
allowance lines of the recap in `crates/world/src/view.rs` (search
"priced by an allowance and no cost line"), the words of `set <file>
walls carry` where the command line prints them, tests in files of
their own (`call499o.rs` in world and cli), `demos/page.sh`,
`demos/carry.sh` and their pages.

Each point is a test first, red on the tip. The printed estimate of
the sample house is held by a sum in many demonstrations (call 426's
list: `grep -l sha256 demos/*.sh`): **the sample's printed estimate
does not move**. Points 4 to 6 change words only where a job has an
allowance with no figure or a wall that cannot carry; the sample has
neither. If a point would move the sample's estimate, stop on it and
say so.

1. **"35 items not priced yet" is not what they are.** They are the
   things still to check on site that carry no dollars. Under "Still
   to be checked on site" the page and `proposal` say the dollars and
   the count that carry them, as now, and then the rest as what they
   are: "35 more to check; no cost is tied to them". Nothing on the
   page says or suggests they will be billed. Call 482 point 8 chose
   the old words; call 499 replaces them. The words appear in tests
   and demonstrations: search for them (call 495's list) and name each
   place moved.

2. **What they are buying is named.** Under the price, before the
   sixteen sums: the roofing, the siding or masonry, the windows (how
   many, of what), the exterior doors, the floors' finishes by room
   where the job has rooms, and the rooms with their sizes; each from
   the job's own lines and finishes (`crates/world/src/finish.rs`),
   each with its status as the page already marks status, nothing
   invented where the job does not say ("not chosen yet"). A homeowner
   reads this first; it is short: a line a thing.

3. **Whose price, and until when.** The builder's name where the job
   has one, and "good until" only where a date was given, as now; with
   no builder's name the page does not print an empty place for one.

4. **A room's allowance with no figure is not counted as carried.**
   Two rooms with allowances, one with no floor area: the recap says
   one thing is priced by an allowance and carried, and names the
   other as left out, by the room's name, as an allowance (not "1
   line"), with the reason in a builder's words ("no walls close round
   it, so it has no floor area"). No `room-0012`, no `floor_area`.
   The count and the dollars agree on every line of the page that
   says them.

5. **The words of carrying.** `no wall changed; 1 left as it was: 1
   with no line on` says what the one-wall verb says ("wall 1 has no
   line that is on"). A refusal for several walls says its sentence
   once and then the walls, a line each. "has no figure" where the
   trouble is a price says "has no price". "1 not worked: no price on
   a line" names the wall and says "not counted", not "not worked".

6. **Smaller.** `set <file> walls allowance 24` answers in a builder's
   words that an allowance is put on a wall at a time and how. `set
   <file> walls carry` with nothing after it says what is missing, not
   the whole usage. The PM's page lists "Every line" by division in
   order, 1 to 16. "Nothing in these: Fabrication, 5 Metals." says the
   kinds of cost and the divisions apart.

Not yours: a way for the homeowner to choose a finish on the page
(finding 14's last line) is a proposal and is written in
`record/PROPOSALS.md` by the lead.

Hand back by `record/handoff/cloud-builder.md`.
