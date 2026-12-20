# Contract 410Y5: a yard's own way of writing a list is read (2026-12-20)

Call 425 point 5 (findings P3 and P4 of
`record/research/judgment-unitprice3-1219.md`, steps 2, 4, 6 and 8). Read
those, calls 390 (Y6), 418 (W4) and 425, and `demos/unitprice.md` first.
This is issued after contract 410Y4 is merged and is built on it. No price
is read differently by this contract and no rule of what is taken, held or
refused for its money changes: it is the units, the separators, and what
the reply says.

**What is built** (`crates/world/src/tables/prices.rs`, `tables.rs`,
`pricelist.rs`, `export.rs`; the reader of a CSV in `crates/sheets`; the
reply in `crates/files/src/bring.rs` and `crates/app/src/bring.rs`; the
command line's words in `crates/cli`).

1. **One table of the spellings of a unit.** Today the price list's reader
   knows a counter's count and the pound's plural (`tables/prices.rs`:
   `unit_as_written`, `list_unit`, `same_unit`), and the yard's sheet knows
   what is sold whole by a second list (`export.rs`: `SOLD_WHOLE`). They
   become one table, in one place, read by both: each row is a unit as the
   program writes it and the spellings a yard writes for it. Any case; a
   full stop after a letter or at the end; a plural. At least:
   - a count: EA, each, pc, pcs, piece, pieces;
   - SF: S.F., sq ft, sq. ft., sqft, square foot, square feet;
   - LF: L.F., lin ft, lin. ft., linear foot, linear feet, lineal foot,
     lineal feet;
   - SY: S.Y., sq yd; CY: C.Y., cu yd, cubic yard, cubic yards;
   - sheet: sht, shts, sheets; roll: rl, rls, rolls;
   - gal: gl, gallon, gallons; qt: quart, quarts;
   - lb: lbs, #, pound, pounds;
   - box: bx, boxes; carton: ctn; bag: bags; bundle: bdl, bdls; pail:
     pails; tube: tubes.
   Each spelling is confirmed from a published list of units of measure (a
   lumber dealer's or a distributor's price book, an estimating program's
   unit list, a standard's abbreviations) opened by web fetch, and the
   table's comment names the page for each row. A spelling no page shows is
   left off and named in the hand-back. `SOLD_WHOLE` stays as the list of
   units sold whole and reads its spellings from the table.
2. **A count is a count on both sides.** Today "PC" is taken for a stud
   (bought by the EA) and refused for a plate (bought by the piece), and
   "EA" is refused for the plate (call 390 as built: "a plate bought by the
   piece stays the piece"). That is changed by call 425: EA, each, pc and
   piece are one unit wherever a row's unit is matched to the unit a thing
   is bought by. Nothing is converted: a row in another unit (LF for a
   plate) is refused with both units, as today.
3. **What is not a spelling stays refused, and says why.** M, C, MBF, MSF
   and CWT are not the unit for one; "yd" alone is not read (a square yard
   or a cubic one). The refusal for these says so in a few words after the
   two units: `; a price by the thousand is not read` / `; yd is not said
   to be square or cubic`. The echo of a unit keeps its last full stop as
   written ("L.F." is not echoed "L.F").
4. **Semicolons and tabs.** A text file whose rows part on semicolons or on
   tabs is read as one parted on commas is. The separator is found once
   from the file's first rows (the one that gives the row of headings); a
   file is never read with two. A figure's comma rule is as it is today.
   The refusal for a file with no row of headings lists the headings by
   the rule of contract 410Y3, not three of them.
5. **A refusal says what the person bringing the sheet in can do.** "write
   the sheet again (export supplier) and send that one" is the
   estimator's to do and stays where the sheet is the program's own. Where
   the sheet is a yard's own list, the refusal says what the list needs
   (`a column headed Price`), in one short line.
6. **A note that counts rows names them.** Each note of the reply that
   says a count (`N prices had none before them`, `N rows have a price
   under … only`, and those of contract 410Y4) names up to three of them
   after the count, as the notes of the yard's sheet do (call 419), and
   `and N more`.
7. **Rows that did not come back.** Where the sheet brought in is the
   program's own sheet to quote for this job and has fewer of its rows
   than were sent, the reply says once `N rows of the sheet did not come
   back` and names up to three. A yard's own list says nothing of this.
8. **A quantity as the sheet wrote it.** The note that the yard changed a
   quantity compares to the places the sheet wrote (four): a quantity the
   yard rounded to two places, within half of the last place it wrote, is
   not said to be changed.

9. **Words the judge of 410Y4 found** (call 437, point 7; each small, each
   with a point of the demonstration, u39):
   - "ea." and "Price ea." head a price for one, as "Each" and "Price
     each" do (a full stop after a heading's word is dropped);
   - `moved most:` names three and then what the rest come to (`; 2 more
     -$9.00`), and a tie at third place is broken by the name;
   - `(66 x $14.11)` is said only where the product is the held price to
     the cent; otherwise `(66 x about $14.11)`;
   - `the yard's $X` where one yard's quote is what it is compared with,
     `the yards'` where it is the middle of two or more, and a middle is
     shown to the cent;
   - the comma's message gives the figure it read with a point in place of
     the comma (`3,05`: `write a point (3.05)`), not a fixed example;
   - a price cell that holds a unit with no stroke ("150.00 EA") is read as
     "$150.00/EA" is;
   - the note on a far price taken with `--take-far` keeps `it reads like
     the row's total` where the held reply had it;
   - a ratio of a thousand or more is written with its comma.

**The check, written first.** `demos/unitprice.md` gains points u31 to u39,
one for each number above, figures by hand, on the assembled sample and
made-up prices; `demos/unitprice.sh` its checks; tests
`crates/world/tests/call410y5.rs` w1 to w9. Each is shown red on the
program as it is before the change. u31 brings in a list whose every unit
is written a yard's way (S.F., L.F., SHT, RL, GL, PCS, lbs) with the
job's own prices, and nothing is refused and no price moves. u32 is the
plate priced "EA" and "PC". u34 is the same list three times, parted by
commas, semicolons and tabs, with the same reply.

**Does not change.** A price read, held or refused for its money; the
headings' rule but for point 9's full stop; any figure of the sample; the saved job; the yard's sheet
as written out, but for what point 1's one table reads in (a sheet that
reads "shts" as sold whole today does so after). A test or a
demonstration's point that holds a refusal's words moves only where this
contract names the words, and each is listed in the hand-back.

**Stop and hand back** if a spelling of the list above cannot be confirmed
from a page; if making a count one unit moves any figure of the sample or
its yard's sheet; if a file can be parted two ways and both give headings;
or if a point needs a file outside the list above.
