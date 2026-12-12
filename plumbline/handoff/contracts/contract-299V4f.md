# Contract 299V4f: what eight seats found on the Estimate tab (call 332)

A small window piece after V4d's judgment
(`research/judgment-estimate-words-1212.md`). One state is said one way on
every table of the tab. Words and counts the model already holds, in the
window's crate and nothing else: no number, no meaning, no file, no
arithmetic, and no test's expectation other than the words named here.

Read first: `CLAUDE.md` ("Speak construction"), `VOCABULARY.md` (rows 75
and 77 are changed by call 332), `demos/vocab4w.md` (piece f), the
judgment's Part 2, and `handoff/contracts/contract-299V1b.md` (its rules
and its machine's rules hold here, word for word).

## What you may touch

`crates/app/src/sheet.rs`; `crates/app/src/panels.rs` (points 8 and 11
only); tests in `crates/app`; `demos/vocab4w.sh` (piece f's lines added;
d8 moves, below); any `demos/*.sh` or `demos/*.md`, `manual/manual.md` and
`README.md` where they read a word this piece changes (list each);
`tools/words-retired.txt` (one line). Nothing in `crates/world`: if a
point cannot be done without it, stop on that point and say why.

## What is built

1. **The Recap's row of a cost type** (near `sheet.rs` 1035) and **a
   division's heading over Line items**: where some of its line items are
   priced and some not, the count reads "N priced, M not", by the function
   By division's row uses, and the dollars are shown as that row shows
   them. All priced: as today. None priced: "M not priced", as today.
2. **By division counts a line item in no division whether it is priced or
   not** (near `sheet.rs` 1160 and 1190): a row "No division" stands
   wherever a line item has none, with the same count words.
3. **The mark "Not entered" under a line item names what is not entered**:
   "Division not entered". Wherever else the mark stands alone under a
   line item, it names its thing the same way; list each.
4. **By item has heads**: "Item", "Places", "Quantity", "Unit cost",
   "Total", by `header_row`, over the columns they name.
5. **An empty value's word starts with a capital** on the estimate window:
   "unknown" → "Unknown" (`sheet.rs` 383 and any other on that window;
   list each). The model window's panels are piece V3's and stay.
6. **The Roof tab's "none priced yet" → "Not priced"**; "none with a
   figure" (`sheet.rs` 1061) → "none priced".
7. **Two furnishings said once**: where the model's line under the Recap
   names the things placed and not priced, the window's own line of the
   same things ("2 furnishings placed, not priced.") is not shown above
   it. Say which of the two lines is whose before you take one away.
8. **"Remove line" → "Remove line item"** (`panels.rs` 4113; its name on
   the map follows, and every script that clicks it: list each). **"1
   items" → "1 item"** on the Budget tab (`view::so_many`).
9. **"Excluded" → "Not in"**, with the total's name: "Excluded from job
   cost: " → "Not in job cost: "; "Excluded: " under a line → "Not in job
   cost: " or what the line is not in (say which); "and N more excluded"
   → "and N more". No "excluded" in any letter case on either window.
10. **Quotes**: a supplier's cell with no quote reads "No quote" (near
    `sheet.rs` 1503), and "Unknown" only where a quote is given and its
    total cannot be worked.
11. **A reason under a line item in a thing's panel wraps** and is not cut
    at the panel's right edge (picture u/07 of the judgment).
12. **`tools/words-retired.txt`** gains one line: `app`, the tab,
    `excluded|none priced yet|none with a figure|remove line"`. Seen red
    once on a temporary file holding an old word.
13. **The demonstration**: `demos/vocab4w.sh` gains piece f's lines f1 to
    f12, each red on the programs of before your change (say which were),
    and a picture of Quotes with three suppliers.

**Expectations that move, written in call 332**: d8's "Excluded from job
cost: " → "Not in job cost: "; a line of any demonstration or test that
holds a word changed by points 5, 6, 8, 9 or 10 moves to the new word.
Nothing else moves. If f1's count for job u is not "1 priced, 2 not"
because d11's line items are not both Material, say what they are and stop
on that line; the page is the lead's.

## What is not this piece's

The words the model writes into a row or under the Recap (piece V5a);
"needs both" (call 318); the Clashes tab (V4e); the VIF list, the top bar
and the Budget tab's "line" for "line item"; the Budget tab's cut names; a
thing's panel's "unknown" (V3). `VOCABULARY.md` is the lead's.

## How it is handed back

As text: each place changed (file and line, before and after); every
script, test and page that followed, by name; f1 to f12 red and green; the
window demonstrations you ran, each alone through `tools/window-run.sh`,
with their results file; the count of the crate's tests; what you saw that
is not right and did not touch. No git commit or push.
