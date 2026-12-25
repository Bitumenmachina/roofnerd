# Contract 396P: the job as one page any party opens (2026-12-25)

`record/PROPOSALS.md` 52 (call 396, the review's B4; in scope by call
395: the mark is a demo to five parties, and four of them have no way
in). The working assumption of Q46 is taken: it is built now.

## What is written out

`buildos export page <job> <file.html> --for owner|architect|supplier|
subcontractor|pm [--division N]`: ONE file that opens in any browser, on
a phone, with nothing installed and no connection: everything it shows
is in the file. In it:

1. **The house, to turn and look into.** The 3D file the program already
   writes (`export` of the .glb), carried inside the page, drawn by a
   small viewer written here (WebGL, no outside library, or one whose
   licence is permissive and whose code is carried whole in the page
   with its licence; say which and why): one finger or a drag turns it,
   two fingers or the wheel zoom, a double tap brings it back; **a
   switch for each trade** the 3D file names (as the window's Show
   does), each reading on or off at a glance. If the device cannot draw
   it, the page says so in one line and the rest still reads.
2. **What that party is given today, and no more**: for the supplier,
   the rows of the yard's sheet; for the subcontractor, the rows of the
   bid request of that division; for the PM, the budget; for the
   architect, the list of what was drawn with how sure each is and the
   list to verify; for the owner, the price and the list to verify (the
   owner's own page, contract 461H, is joined when it lands: leave one
   clearly named place for it). Each is read from the function that
   writes that party's sheet today, not worked again. **No figure of the
   builder's (a cost, an hour, a markup) is in the file for a party
   whose sheet has none today**: not on the page and not hidden in its
   source.
3. **The list to verify in the field**, by dollars where that party is
   shown dollars, by place otherwise; a tap on a row turns the house to
   the thing, if the viewer can.
4. The job's name, who it is for, the day, and one line: "A copy for
   reading. Changes go back to the builder."

It reads; it does not change the job. The program opens no connection
to write it, and the page asks for nothing from anywhere
(`tools/gate-egress.sh` must pass, and a check of the written page finds
no address in it).

## Checks, written first, red first

`demos/page.md` then `.sh`: the made-up house written for each party;
for each: the page's figures against that party's sheet (by hand for a
small job, row for row for the sample); a search of the supplier's and
the subcontractor's page for every cost, hour and markup figure of the
job, finding none; no address in the file. Where a browser is on the
machine (Chromium with Playwright is, in these sessions), the page is
opened from the file at a phone's size and at a desk's, a picture is
taken of each, the house is seen drawn (not a blank square: count the
colours), a trade is switched off and the picture differs. Read the
pictures yourself as each party and say what you saw.

## Does not move

Any existing file written out; any sample or checksum.

## May touch

A new `crates/world/src/page.rs` (what is in the page) and a folder
beside it for the page's own markup, style and viewer (kept as files a
person can read, built into the program with `include_str!`);
`crates/cli/src/main.rs` and one of its files for the verb; the checks
named; `docs/using.md`, `demos/README.md`. The window's Export row is a
later piece.
