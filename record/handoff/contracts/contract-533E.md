# Contract 533E: what each party is sent is true and is theirs (2026-12-28)

Call 533. Found by the homeowner's, the subcontractor's and the
builder's judges on b3975d51 (`record/research/judgment-homeowner-1228.md`
findings 1, 2, 3, 4, 7, 8; `judgment-subcontractor-1228.md` 1, 2, 5;
`judgment-builder-1228.md` 7). Reproduce each first. Read
`record/handoff/cloud-builder.md` first. If the whole is more than you
can finish well, the order below is the order.

**Ruled.**
1. **A copy sent with the price shows the builder's price.** `copy
   --with price` to a homeowner showed $389,334.51 where the builder's
   file says $422,152.46: costs that were another yard's were held
   back and the copy's sums then left them out. One job has one price.
   The copy states the price the builder's file had when it was sent,
   as a figure with its date and "as sent by <builder>", and every
   page, proposal and export made from the copy reads that figure as
   the price. What the copy cannot rework for want of what was held
   back is said apart, never as another price. There is a way to send
   the price alone: `--with price` sends the price and each part's
   price as the homeowner's page has them and no unit cost, labor rate,
   overhead or profit; `--with costs` is what sends those (rule the
   words with the verb's usage as it stands; say what you chose).
2. **A subcontractor's copy carries none of the builder's hours or
   production rates** unless the builder says so in the command. The
   reply's own promise ("no costs, no markup, no other party's
   prices") is then true of hours too, and says hours.
3. **The homeowner's page says what a thing is made of now.** A room
   whose floor line is `made_of` tile is under Tile, with its area, on
   the page, the PDF and the proposal; the line's own title follows
   what it is made of.
4. **Over an allowance is said to the homeowner**: the allowance, what
   it is for in a few words (floor, base and ceiling of the room; its
   rate and area where it has them), what was chosen, and the dollars
   over or under it as they reach the price (with overhead and profit).
   When the allowance is taken off for lines, the page says what it
   was and what took its place.
5. **The page's head says what the price leaves out**: a door drawn
   and not priced is at the head in one line ("Leaves out: 1 door,
   not priced"), not under "Yours to decide".
6. **"What you are buying" names every part paid for**: interior
   doors with exterior, and each part of "The work, by part" that is a
   thing (an elevator, a sauna, cabinets, fixtures) by its own name.
   The builder's judge's cottage: three doors, three on the page.
7. **A bid request counts what the trade has drawn that it does not
   list.** A pipe, a cable or a fixture added and not priced is on the
   fill-in sheet as a row with its quantity and "no price of ours", so
   a second request after 6 LF is added is not the first's twin.
   `compare` and `take` say the added work has no price, not that the
   job cost "is as it was" alone.
8. **`export subcontractor --system` takes the trade's own words** as
   the page does ("Plumbing" for its systems), and a fixture on two of
   a trade's systems is on the sheet once.

**Files.** `crates/world/src/owner.rs`, `page.rs` and `page/` (not
`view.js`'s drawing), `copyback.rs` and `copyback/`, `editing/copies.rs`,
`export/request.rs`, `export/on_systems.rs`, `bids.rs`;
`crates/cli/src/copyback.rs`. Not `lines.rs`, `vif.rs`, `pricelist.rs`,
`export/by_size.rs`, `crates/ifc`.

**Checks, red first.** `crates/cli/tests/call533e.rs`, a test a point
from the samples by the verbs: the copy's price is the builder's to
the cent; a grep of the subcontractor's copy and its written files
finds no hours; the page names Tile; the over-allowance dollars by
hand (the judge's: $10,211.36 over, x 1.10 x 1.08). Demonstration
`demos/partiestrue.md` and `.sh`.

**Does not move.** The builder's own price, estimate and files. What a
copy holds back (never another party's price; costs only by the
builder's word): tighter, never looser. `demos/copyback.sh`, `bids.sh`,
`page.sh` and the tests of calls 482, 499 and 501 hold the old words
and files: each expectation that moves is listed before and after.
The saved job's form: if point 1 needs a field for the price as sent,
it is one optional field, old jobs open, and you say its name and form
in your notes for `docs/SPEC.md` (write its line there).

**Hand back** as `record/handoff/diffs/533E.diff` and `.md`.
