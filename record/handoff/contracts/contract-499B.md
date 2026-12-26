# Contract 499B: a bid comes back, the sixth judgment's mends (2026-12-26)

Read `record/handoff/cloud-builder.md` first, then
`record/research/judgment-bid6-1226.md` whole (its setup is the job to
try each point on), calls 449, 481 and 499 in `record/DECISIONS.md`,
and `demos/bids.md`. Your files: `crates/world/src/bids.rs`, its tests
in files of their own (`crates/world/tests/call499b.rs`,
`crates/cli/tests/call499b.rs`), `demos/bids.sh` and `demos/bids.md`.
The request's own columns and rows (`crates/world/src/export.rs`,
`BID_HEADINGS`) are another builder's this round: change nothing there.

Each point is a test first, red on the tip, with the judge's own
sheet as the case. No figure of the sample moves; every message that
changes is searched for over `demos/*.sh`, `demos/*.md`,
`demos/*/*.py` and `crates/*/tests` (call 495's list) and the places
found are named in your notes.

1. **"w/ above" with nothing priced above it is Not priced.** The
   first row, a row under a row left out (NIC, blank, Not priced), or
   every row: the row is Not priced and his words are said. It is "at
   no charge, in the row above" only where the nearest row above it is
   priced.

2. **A sum of his own rows is not a row of his.** A row whose first
   words are Subtotal or Sub-total (with or without more words), and a
   row with no words whose Amount is the sum of the priced rows above
   it (to the cent, or since the last such sum), is read as his own
   arithmetic: it is not priced, it does not stop the sheet, it does
   not make the bid "not like for like". Where its figure is not the
   sum of the rows above, that is said once, with both figures. A word
   in the Unit price column on such a row is not "not a figure".

3. **A row is named with its level wherever it is named.** The request
   carries Level since 469Y; every message that names a row (Not
   priced, not on his sheet, next to nothing, `show`, `bids`) says the
   level where two rows of the list would otherwise have one name, and
   only there.

4. **"Nothing is filled in" is said only of a sheet with nothing
   filled in.** (a) A single row priced per another unit is said as it
   is said when other rows are priced. (b) Prices typed under a heading
   he renamed (Price, Rate, Unit cost, and Total, Extended or Price for
   Amount): the heading is read where it stands in the place of ours
   and nothing else claims it; where it cannot be read, the message
   says the heading is the trouble and names it. (c) Where his own
   extended figures differ from quantity times unit price, "his bid"
   is never a figure he did not write: both are said and the bid is
   not like for like.

5. **Money prints as money.** `$1.20 per SF`, never fourteen places:
   one place in the code turns a price to words, and every message
   uses it.

6. **One price per unit, taken one way.** `1200/SQ`, `$1,200/sq`,
   `1200 per square`, `1200 a square`, `10.80/SY`, `10.80 SY` in a row
   priced per SF are carried exactly as the same price with the Unit
   column changed is carried, and said the same way. `1.20 USD`,
   `US$1.20` are 1.20. `(1.20)` is a deduction and is said. `see
   note`, `TBD`, `furnished by owner`, `OFCI`, `by others`, `excl`,
   `excluded` leave that row Not priced with his words said; none
   stops the sheet.

7. **Beside the name, anything but a company's ending marks the bid.**
   Call 481 point 2 as ruled: the list of words 440S1g made is the
   wrong way round. What may follow the name unmarked is a company's
   ending (Inc, LLC, Co, Corp, Ltd, and Sons, and the like, with their
   stops) and nothing else; anything else is said: "Bid by holds more
   than a name".

8. **Smaller.** `Total Bid Price`, `Total (materials and labor)`,
   `Quote`, `Our bid`, `Contract price` beside one figure are his lump.
   An emptied Unit cell is said as an emptied unit, not as a quantity.
   A Total within a dollar of his rows, rounded to the dollar, is said
   once, not twice. `216 SF` in Quantity is read as 216 where the unit
   is the row's. "next to nothing" prints one row a line. A Ref whose
   quotes were curled by his spreadsheet is the same Ref. A line at 0
   reads as English. A priced sheet whose title rows are gone is
   brought in where its heading row and Refs can still be read.

9. **The estimator records what was decided.** A bid is marked
   Accepted or Declined at the command line with a status and a
   source, and `bids` shows it (call 481 point 8 owed it). The verb's
   words are the trade's: search `record/research/` for the surveys of
   bid words before choosing; `set <bid> status` must not answer in
   program words whatever is chosen.

Not yours: the split of a request by system (finding 8), the builder's
notes and roll decimals on the request (finding 9), the Macintosh
letters (finding 10). They are written in call 499 and go to others.

Hand back by `record/handoff/cloud-builder.md`: the diff, your notes,
what you ran and what it printed, what you did not do.
