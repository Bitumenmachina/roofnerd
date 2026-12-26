# Contract 490E: the estimate window says figures a reader can trust (2026-12-25)

Call 490 points 4 to 11; the runners' findings under startw, foundw,
moneyw, bringw, pricew and thingsw. **Issue after 473L2 (five tabs) is on
the branch.** Read `record/handoff/cloud-builder.md` first. Every
sentence below is worked once in the model (`crates/world/src/view.rs`,
`vif.rs`, `pricelist.rs`) and shown by both windows and the command
line; no window works a figure out. No quantity and no price moves.

4. The price bar: where the dollars riding on the VIF list are the job's
   whole cost, it reads "15 VIF, the whole price"; otherwise as now.
5. The VIF list: a question whose dollars are already another row's (a
   roof and its plane) says "with Main roof" in the dollars' place; the
   list's total and its order do not change.
6. A price list brought in says its count in one unit, with the reason
   where they differ ("128 prices read; 130 materials priced: 2 prices
   each price two"); "4 lines read, 1 set" says what the other three
   were.
7. "Bought whole": the dollars' column is headed "Rounding up" and a
   count over one is plural ("31 sheets", "7 sheets"); the unit's plural
   comes from one table in the model (units as trades write them).
8. Takeoff: each kind of thing has its own heading row; a footing's CY
   never stands under a wall's "NET, ONE SIDE".
9. "7 things not priced 5 lines not priced" reads "7 drawn, no line" and
   "5 lines, no price".
10. After a price list is brought in, the estimate window is on Estimate
    with a line it priced in view; the model window's price bar is up
    whenever the job has a line.
11. "Nothing drawn on this level." is never said above a list of placed
    things. The recap does not repeat the By division table as a
    paragraph: it says the count ("12 divisions with no line") and the
    table says which.

**Added 2026-12-26, sent to its builder** (runners on dd192515, call
495):

11. **A box on a line never cuts a figure.** On `gablew`'s sheet
    pictures the Quantity and Unit cost boxes cut off the left of what
    they hold: ".9374 bundle" for 4.9374 bundle, "33.3333/bundle" with
    the $ and the first digits gone. The four places stay
    (`crates/world/src/view.rs` says why). The box holds its figure, or
    the figure is laid so its first characters show and the unit gives
    way. No figure is rounded to fit.
12. **A total's label and figure are never clipped.** On `roomlinew`
    06 "Rooms, total" reads "tal, 1 of 3 missing" and its figure is
    gone.

    Checks for both: a test, red first, of each box's and row's
    laid-out width against its text's for the longest figure the
    starter gives; `gablew` and `roomlinew` run and their sheet
    pictures read.

**Checks, first:** a test for each sentence, by hand, on the sample and
on a first job of four walls; the demonstrations that hold the old words
are found by `grep -l` of each old phrase over `demos/*.sh` and each is
run, its line given old > new; the printed estimate moves only if a
phrase is printed there: then run call 426's list. `tools/window-run.sh
startw moneyw bringw`, `foundw pricew sheetsw`. The four gates.

**Hand back** `490E.diff`, `490E.md` (`Hand-back, not applied: contract
490E`), then ten lines to the lead.
