# Contract 299V4d: the Estimate tab in the trade's words

The fourth piece of V4 (call 306; `research/words-sheet-1211.md` parts A8, A9,
A10 and C). A row of the estimate is a **Line item**, the estimate summed by
cost type and division is the **Recap**, a thing not in a total is
**Excluded**, and an empty value is one of "None", "Unknown", "Not entered",
"Not priced", "No quote", "Off" (`VOCABULARY.md` rule 5 and the rows "A row of
the estimate", "The estimate's columns", "Not in a total", "A supplier's
price", "A labor rate of work"). The piece changes words inside quotation
marks in the window's crate and nothing else: no number, no meaning, no file
that is written or read back, no arithmetic, and no test's expectation other
than the words named here.

Read first: `CLAUDE.md` ("Speak construction"), `VOCABULARY.md`,
`demos/vocab4w.md` (piece d is the demonstration), the survey's parts A8 to
A10, C and D, and `handoff/contracts/contract-299V1b.md` (its rules and its
machine's rules hold here, word for word).

## What is built

In `crates/app/src/sheet.rs` (and wherever else in `crates/app/src` the same
words stand: grep each old word through the crate, and say every place).

1. **Titles.** "The recap" → "Recap". "The estimate, by item" → "By item".
   "The sheet" (the table of lines) → "Line items". "Suppliers, side by side"
   → "Quotes". "Column totals" → "Totals".
2. **Columns.** "Line" → "Item", in the table of line items and in Quotes.
   "Lines in the total" → "Line items in total".
3. **Counts.** Wherever the Estimate and Budget tabs count rows of the
   estimate with "line" or "lines" (`view::so_many(n, "line")`, `lines_of`,
   `lines`): "1 line item", "{n} line items". "{n} lines made of a material" →
   "{n} line items with material". "{n} item(s), added up from the {m}
   line(s) below" → "{n} item(s) from {m} line item(s)". "; 1 line of the job
   cost is in no division" → "; 1 line item in no division"; "; {n} lines of
   the job cost are in no division" → "; {n} line items in no division".
   "{things}, no cost lines yet" → "{things}, no line items yet". "{n lines}
   and allowances" follows the count.
4. **Not priced.** "{n lines} to price" → "{n line items} not priced";
   "{n lines}, {w} to price" → "{n line items}, {w} not priced". The unit
   cost field's "no price" → "Not priced".
5. **Empty values** (rule 5), on every tab of the estimate window and on the
   roof's cards: "no figure" → "Unknown"; "no lines" → "None"; "none entered"
   → "Not entered"; "no quantity" → "Unknown"; "no quote" → "No quote"; "off
   ({$})" → "Off ({$})"; "not set" and "not entered" (a field's own text) →
   "Not entered"; "no division" (the field) → "Not entered"; "no production
   rate" → "Rate not entered"; "material not said" → "Material not entered";
   "no cost type" (the short line under a line) → "Cost type not entered".
   **`sheet.rs` near line 943 compares a cell's text with "none" and "no
   figure" to choose its ink: the comparison follows the words** (say what you
   did there; the ink a person sees does not change).
6. **Excluded.** "Left out of the job cost: " → "Excluded from job cost: ".
   "and {n} more left out of the job cost, each marked on its line below" →
   "and {n} more excluded, each marked below". "switched off, out of every
   total: ..." → "Off, excluded from every total: ...". "{who} leaves out
   {what}: {why}" (under Quotes) → "{who} excludes {what}: {why}". "no cost
   type: it is in no column and no row of the recap" (and its " (it comes to
   {$})") → "Cost type not entered: not in the recap" (and " ({$})").
7. **Lines cut to their words.** "Nothing in this job has a cost line or an
   allowance." → "No line items or allowances in this job." "In no division:
   in the job cost, and in none of the sixteen" → "No division".
   "Allowances: carried in the job cost as allowances, in none of the
   sixteen" → "Allowances, no division". "{n} of 16 with work in them" → "{n}
   of 16 with work". "${x} of it rests on something assumed" → "${x} of it
   Assumed" (both places). "no line with a cost type comes to a figure" → "no
   line item with a cost type is priced". "nothing has an allowance that
   comes to a figure" → "no allowance is priced".
8. **A field's example** (rule 2): "like 10" → "e.g. 10"; "like 40 SF/hr" →
   "e.g. 40 SF/hr"; "like 2.10" → "e.g. 2.10"; "like 24 in" → "e.g. 24 in".
9. **Names on the map follow the words on the screen** where a name is the
   words on the screen (a table's heading row, a count row). A name a script
   clicks a control by ("Overhead percent", "Production rate of {} on {}",
   "Unit cost of {} on {}", "Quantity of {} on {}", "Labor of {} on {}",
   "Division of {} on {}", "Stretch-out of {} on {}") stays as it is.
10. **`tools/words-retired.txt`** gains one line: `app`, a tab, `cost
    line|no figure|no lines|none entered|left out of|leaves out|rests on
    something|suppliers, side by side|no production rate`. Seen red once on a
    temporary file holding an old word.
11. **The demonstration**: `demos/vocab4w.sh` gains piece d's lines d1 to d9
    as `demos/vocab4w.md` has them, each red on the programs of before your
    change (say which were).
12. **Everything that reads the old words follows, and is listed**: tests in
    `crates/app` (an expectation's words move with the screen's; nothing else
    about a test moves), `demos/*.sh` and `demos/*.md` (grep each old word),
    `manual/manual.md` (then `python3 tools/manual.py build`), `README.md`.

13. **A figure is shown whole** (call 313, the seats' W40): today the Recap's
    "$518.40 of it rests on something assumed" loses its "$" at the left edge
    of its cell. After point 7 the line is shorter. Take a picture of the
    Recap at the window's opening size and at the smallest window
    (`demos/smallw.sh` has how) and read both: the "$" of "${x} of it
    Assumed" is on the screen in both places it stands. If it is still cut
    with the shorter words, do not move the layout: say so in the report with
    the picture's path, and the lead rules it. **The window's map now says
    what is cut at its side** (call 318, point 7): a row `cut<TAB>sheet<TAB>the
    words<TAB>x<TAB>y` for each piece of text whose left or right end is out
    of sight. `vocab4w` gains a line for each of the two sizes: no `cut` row
    of the sheet on the Estimate tab begins with "$" or holds a figure; and
    your report lists every `cut` row of the sheet you saw on the Estimate
    and Budget tabs, whatever its words.

## What is not this piece's

"needs overhead", "needs profit", "needs both", "needs overhead and profit"
(call 292: the price says what it waits on; left). "Sub, general", "Generic",
"{n} places", "stretch-out", "its quantity: ...", "made of ...", the line that
says how the three columns fold, the line said when a line is switched: later
pieces. The words the model writes (`no_one_price_said`, `twice_said`,
`hours_unpriced_said`, a division's title, a cost type's name, a price's
note): piece V5. The Clashes tab: piece V4e. Not `crates/world`,
`crates/cli`, `crates/files`; not `DECISIONS.md`, `STATUS.md`,
`VOCABULARY.md`, the gates, the tools. No test is removed, renamed, skipped
or given an easier expectation.

## Done when

`cargo test -p plumbline-app` passes (say the count); the three gates pass;
`vocab4w` passes with every line green, d1 to d9 among them, and those were
red before; the window demonstrations the lead names for your smoke run pass.
Report: files changed; every word was → is with file and line; every test or
expectation moved; each demonstration's result and run number; every
`demos/*.sh` changed; anything you saw that is not right and did not touch.
