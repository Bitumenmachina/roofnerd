# Survey: the model's sentences under the Estimate tab, where each is written and held (2026-12-12)

Made by a worker that read and built nothing, for the piece that cuts these
sentences to a line (`handoff/words-owed.md`, V5). Its line numbers are of
e1f37b3 and were not checked a second time. What it found that the lead
must rule first: the line's sentences are saved in the job file and written
into the exports (its "Surprises").

Root: `plumbline/`. Greps covered crates/, demos/ (sh and md), tools/, README.md, manual/. `demos/captured` and `target` excluded.
Paths below are relative to plumbline/ unless shown.

## How the sentences travel (read this first)

* A reason is the `note` of a `Derived` (crates/world/src/value.rs:125). A total (`MoneyTotal`, view.rs:679) holds `left_out: Vec<(who, note)>`, filled by `total_of` (view.rs:1363) and `money_total` (view.rs:928) from the notes of the parts that have no value. So a line's sentence (D, E, F) is repeated word for word in every total that leaves the line out (job cost, cost type, division, supplier, detail).
* The window shows them in `crates/app/src/sheet.rs`:
  * Price/Overhead/Profit note, under the row: 1102-1103 (`d.note`).
  * "Excluded from job cost: {who}: {why}": 1139-1144 (the prefix is the window's own; `{why}` is the model's note). More than 4: "and N more excluded, each marked below" (1146-1150).
  * Under a line item: 1429-1431 `l.amount.note`, unless the line's own cells already say it (`said_on_it`, 1428).
  * Not-priced sentence: 1122-1127 (capitalised first letter, "." added). Window-only variant: 1622 "Not priced at all: {n} that could be (...)".
  * "Job cost" row when none: 1066 "no line item with a cost type is priced" (the window's own, not B).
* The command line shows them in `crates/cli/src/money.rs`: 506 (`? {d.note}` for Overhead/Profit/Price), 540-541 (price note), 546 (not-priced), 564-567 (left out of the job cost: `? {who}: {why}`), 589 (division), 611, 652; 463-465 (line note, `?` or `!`).
* Exports write the same notes: `crates/world/src/export.rs` 145-146 (line note in the sheet), 297 (recap rows Overhead/Profit/Price: `text(d.note.clone())`), 308-309 (each left-out line: `why`), 328 (division note collapses to "no cost type" / "no figure", so those are NOT the model's sentence), 548 (`l.priced.note`), 616 (`leaves out N with no figure: who (why)`). The xlsx/CSV/lens files therefore carry these sentences. `crates/sheets` and `crates/ifc` do not hold them.
* **Saved job file** (see Surprises): `Derived` is `Serialize`; line figures (`LineFigures.extension.note`), `Measure` and `Priced` (detail) are written into the job file (file.rs:128-139; components.rs:780-803, 916). Estimate-level sentences (A, B, C) are computed per call and not saved. The line-level ones (D, E, F, and the detail "not whole") are.

---

## A. "overhead has not been entered; enter a percentage, 0 if there is none" (and profit)

* Source: crates/world/src/view.rs:1555, closure `percent_of` inside `estimate()` (opens at 1552):
  `(None, _) => Derived::refused("$", formula, &inputs, &format!("{what} has not been entered; enter a percentage, 0 if there is none"))`
  `what` is "overhead" (call at 1564) or "profit" (call at 1568). One format string; no singular/plural. Fires only when the Markup component is absent (`rate == None`), i.e. a job with no markup at all.
* Not fired when the percentage exists but has no value: arm at 1556 `"{what} is not known ({source})"` (with the blank's source "not entered" this reads "profit is not known (not entered)", the form the one-typed case gives; see H).
* Flows to: `est.overhead.note`, `est.profit.note`, and the price's note by copy (`(_, None, _) => ... &overhead.note`, `(_, _, None) => ... &profit.note`, view.rs:1570-1571). Profit's base, when overhead has no figure, wraps it: `no_base` (1563) "profit is taken on the job cost and the overhead together, and the overhead has no figure: {overhead.note}" (so A is quoted inside it).
* Shown at: window sheet.rs:1102-1103 (Price, Overhead, Profit rows); CLI money.rs:506 and 541; export.rs:297 (recap note column, text only, on the `_` branch) and the formulas branch writes `"no figure"` instead.
* Not the same sentence, do not confuse: window "Not entered" in the box (sheet.rs:961, 1073), `PriceNeeds::said` "needs overhead and profit" / "needs overhead" / "needs profit" / "needs both" / "needs markup" (view.rs:1399-1414; chosen by `price_needs` 1421; `percent_not_entered` 1379 keys on the source string "not entered").
* Expectations holding A (2):

| path:line | held fragment |
|---|---|
| crates/world/tests/world_estimate.rs:42 | `est.price.note.contains("overhead has not been entered")` |
| demos/d5.sh:126 | `"PRICE no figure ? overhead has not been entered; enter a percentage, 0 if there is none"` (full sentence, read off the CLI estimate) |

  Neighbours that hold the "is not known" arm (profit): world_estimate.rs:59 `"profit is not known (not entered)"`; demos/d5.sh:134 `"PRICE no figure ? profit is not known (not entered)"`.
  Holders of "needs ..." words (a different sentence, listed so they are not lost): crates/world/tests/call318.rs:48,82,87,117-120,149-151; call290.rs (header comment only); demos/layoutsw.sh:237,281,287,356,357; demos/options.sh:116,117,125; demos/quietw.sh:40 (comment), 516.

## B. "there is no job cost: no line with a cost type and no allowance comes to a figure"

* Source: crates/world/src/view.rs:1561, `let no_cost = "there is no job cost: no line with a cost type and no allowance comes to a figure";` in `estimate()`. A single string.
* Used at: 1564 (`no_base` for overhead: `percent_of(cost, no_cost, ...)`, arm `(Some(_), None)` at 1557), 1566 (`no_base` for profit when `cost.is_none()`), 1569 (price: `(None, _, _) => ... no_cost`). So it is the note of overhead, profit (when job cost has none) and price.
* Shown at: window sheet.rs:1102-1103; CLI money.rs:506, 541; export.rs:297 (`_` branch).
* Related, not the same string: CLI money.rs:533 `"no line with a cost type comes to a figure"` (printed on the Job cost row when none; a fragment of B, different wording); window sheet.rs:1066 `"no line item with a cost type is priced"`; money.rs:258 `"an allowance that comes to a figure"` (allowances total).
* Expectations holding B (1):

| path:line | held fragment |
|---|---|
| demos/marks.sh:74 | `"PRICE                    no figure   ? there is no job cost"` |

  Nearby fragment holders (not B itself): demos/d4.sh:34 `"allowances   none: no element has an allowance that comes to a figure"` (another sentence, from the allowance total); demos/library.sh:104 `"Job cost none"` (row label, not the sentence). crates/world/tests/call318.rs:3 mentions "no job cost" in a doc comment only.
  No test asserts the CLI row text at money.rs:533.

## C. "Nothing is priced on 5 things that could be (4 walls, 1 room): they are in no line and no total above."

* Source: crates/world/src/view.rs:870-882, `pub fn not_priced_said(not_priced: &[(Kind, usize)]) -> Option<String>`:
  `format!("nothing is priced on {n} thing{} that could be ({}): {} in no line and no total above", if n == 1 { "" } else { "s" }, kinds.join(", "), if n == 1 { "it is" } else { "they are" })`
  Variants: n == 1 gives "nothing is priced on 1 thing that could be (1 wall): it is in no line and no total above"; n > 1 "things ... they are". `kinds` come from `Kind::so_many(n)` (e.g. "4 walls", "1 piece of equipment", "2 furnishings"). Lower case at the source; the first letter is upper-cased and "." appended by the window (sheet.rs:1123-1127) and by nothing else (the CLI prints it with its own "! " prefix and no full stop? see money.rs:343, 399, 546).
  (Docstring at 858-860 sits above `twice_said` by mistake; the function is at 870.)
* Rule for what is counted: `pricing()`/line 953 "Whether nothing is priced on a thing that could be" (view.rs:953-960).
* Shown at: window sheet.rs:1122-1127; CLI money.rs:343, 399, 546 (`! ` prefix). Not in export.rs.
* Different sentences of the same family (not produced by this function): CLI money.rs:292 `"not priced at all: {n} thing{} that could be ({})"` (the Pricing summary); window sheet.rs:1622 `"Not priced at all: {n} that could be ({})"`; window panels.rs:3384 `"Not priced: what is set down from it is in no line and no total until it is priced as an assembly."`.
* Expectations holding C (7 for the sentence; 2 more for the "not priced at all" cousin):

| path:line | held fragment |
|---|---|
| crates/cli/tests/cli.rs:154 | `"$672.00"` and `"! nothing is priced on 1 thing that could be (1 wall): it is in no line and no total above"` |
| crates/cli/tests/cli.rs:157 | `!...contains("nothing is priced on")` (negative) |
| demos/found.sh:138 | `"nothing is priced on 7 things that could be (3 footings, 4 walls)"` |
| demos/itemcost.sh:39 | `"nothing is priced on 2 things that could be (2 pieces of equipment)"` |
| demos/itemcost.sh:158 | same |
| demos/ifc-runs.sh:103 | `"nothing is priced on 2 things that could be (1 duct, 1 piece of equipment): they are in no line and no total above"` |
| demos/fixes197w.sh:133 | `"nothing is priced on 2 things that could be (2 furnishings)"` |
| demos/itemcost.sh:42 (cousin) | `"not priced at all: 2 things that could be (2 pieces of equipment)"` |
| demos/d4.sh:57 (cousin) | `"not priced at all:"` |

  Prose that quotes it: STATUS-history.md:4604, DECISIONS.md (J19-48); no manual/README quote.

## D. "the line has no price (no price entered)"

* Source: crates/world/src/lines.rs:279 in `fn extension` (255-300):
  `(None, _) => Derived::refused("$", &formula, inputs, &format!("{} has no price ({})", price.whose, at.source))`
  `price.whose` is "the line" (lines.rs:359 `whose: "the line".into()`), or for a line made of a material "its material, {name:?}," (lines.rs:366-ish: `format!("its material, {name:?},")`) giving "its material, "Copper, 20 oz", has no price (…)"; for NotSaid/Missing `whose` is empty and the line's note is the `why` itself (E / derive.rs strings).
  The parenthesis is `at.source`: the source text of the unit cost `Val`. "no price entered" is a source written as data in: job.rs:491 (a new cost line `CostLine::of(..., Val::unknown("", "no price entered"))`), job.rs:473 (item supply price), tables/prices.rs:231, pricelist.rs:253 (the price list's blank cell), sample.rs (about 10 sample lines), and library/sixteen-divisions.csv (201 rows say "no price entered"; embedded by tables.rs:187 `STARTER_LIBRARY = include_str!`). A typed-then-cleared price or an imported blank may carry another source, so the parenthesis varies ("asked for, not received" in world_estimate.rs:289).
  Variant with hours (F): lines.rs:278.
* Shown at: all the places named at the top (window under the line, "Excluded from job cost", CLI, xlsx/CSV/lenses). The window hides it under a line item when its own cells already say it (sheet.rs:1428).
  App code that depends on the text: crates/app/src/model.rs:1099 `r.note.starts_with("the line has no price") || r.note.starts_with("the line has no quantity")` (a behaviour switch: rewording breaks it).
* Expectations holding D (12):

| path:line | held fragment |
|---|---|
| crates/world/tests/world_rooms.rs:239 | `"\"Copper standing seam, installed\": the line has no price (no price entered)"` |
| crates/world/tests/world_rooms.rs:287 | `assert_eq!(e.note, "the line has no price (no price entered)")` |
| crates/world/tests/world_estimate.rs:289 | `why.contains("has no price (asked for, not received)")` |
| crates/world/tests/world_estimate.rs:300 | `why.contains("has no price")` |
| crates/cli/tests/cli.rs:267 | `"\"Frame the partition\": the line has no production rate (no production rate entered) and no price (no price entered)"` (also F) |
| crates/cli/tests/cli.rs:275 | `!said.contains("\"Frame the partition\": the line has no")` (negative, prefix of D and F) |
| demos/d4.sh:98 | `"the detail is not whole: its one line cannot be extended. \"Copper standing seam, installed\": the line has no price (no price entered)"` |
| demos/d5.sh:109 | `'? job-0001: "Dumpster": the line has no price (no price entered)'` |
| demos/library.sh:123 | `"? left out: job-0001: \"Dumpsters\": the line has no price (no price entered)"` |
| demos/lists.sh:144 | `"Demolish partition, haul off\|Subcontract\|\|144\|SF\|\|\|Unknown\|the line has no price (no price entered)\|2 Site Construction\|to demolish"` (a CSV lens row: the sentence is in the exported file) |
| demos/partwork.sh:160 | `"\"Protect the floors, both sides\": the line has no price"` |
| demos/pricelist.sh:48 | `"estimator ? no price (no price entered)"` (the price list cell, from pricelist.rs:253, not from `extension`) |

  Holders of only the source string "no price entered" (not the sentence): crates/cli/tests/cli.rs:203 (`",Unknown,no price entered,"` in the CSV of the starter library, the file format), crates/world/tests/call196.rs:123 (message only), crates/world/tests/finish.rs:280-281, world_later.rs:411,414,458 (they build lines with that source as input), demos/library.sh (comments).

## E. "the line is made of the element's material, and the element does not say what it is made of"

* Source: crates/world/src/lines.rs:352, in `fn worked_line` (match on `stock`), arm `Stock::NotSaid`:
  `refusal.clone().unwrap_or_else(|| "the line is made of the element's material, and the element does not say what it is made of".into())`
  Single string. It is the whole note (no "has no price" wrapper: `whose` is empty and the text goes through `Price.at = Err(why)`, then `extension` returns it at 272). `refusal` (when the element's assembly is unknown) takes precedence: "the element's assembly is not known ({source}), so what its lines come to is not" (lines.rs:333).
  `Stock::NotSaid` comes from derive.rs:328.
* Shown at: as D. Flows into every total's `left_out` for the line.
* Expectations holding E (2):

| path:line | held fragment |
|---|---|
| crates/world/tests/world_estimate.rs:328 | `.note.contains("does not say what it is made of")` |
| crates/world/tests/call196.rs:283 | `why.contains("does not say what it is made of")` (on `est.job_cost.left_out`) |

## F. "the line has no production rate (no production rate entered) and no price (no price entered)"

* Source: assembled from two parts:
  1. lines.rs:472, in `worked` for an hours line whose order factor has no value: `worked.note = format!("no production rate ({})", o.factor.source)`. The source text "no production rate entered" is data: library/sixteen-divisions.csv (29 rows), the starter library.
  2. lines.rs:276-278 in `extension`: `no_hours` is that note (it must start with "no production rate"); then
     `(None, _) if no_hours.is_some() => ... format!("{} has {} and no price ({})", price.whose, no_hours, at.source)` giving "the line has no production rate (no production rate entered) and no price (no price entered)".
  3. Variant with a price but no rate: lines.rs:280 `format!("{} has {}, so no hours to price", price.whose, no_hours)` giving "the line has no production rate (no production rate entered), so no hours to price".
  4. A line whose quantity is unknown: lines.rs:281-282 "the line has no quantity to price: a figure it is worked out from is not known" / "the line has no quantity to price: {base.note}".
* Shown at: as D. The "hours with no price" total sentence: view.rs:1228 `"{h} hr more on {n} line(s) with no price"`.
* Expectations holding F (3):

| path:line | held fragment |
|---|---|
| crates/cli/tests/cli.rs:267 | `"\"Frame the partition\": the line has no production rate (no production rate entered) and no price (no price entered)"` |
| crates/cli/tests/cli.rs:271 | `"\"Frame the partition\": the line has no production rate (no production rate entered), so no hours to price"` |
| crates/cli/tests/cli.rs:275 | `!...contains("\"Frame the partition\": the line has no")` (negative) |

  Also demos/library.sh:131 `"Frame the partition no figure no price"` (the CLI line cells, see G, not the sentence).
  Comments/prose only (not expectations): demos/library.sh:4,40; demos/gable.sh:107; README.md:415.

## G. "no price" in a unit-cost cell

Two producers; both print the plain two words.

1. By item table: crates/world/src/view.rs:1296-1302, `impl ItemTotal { pub fn no_one_price_said(&self) -> String }`:
   `0 => "no price".to_string()`, `n if n < self.places => format!("{n} of {} priced", self.places)`, `_ => "prices vary".to_string()`.
   Shown: window sheet.rs:1249 (11.0 type, red when `priced_places == 0`), CLI money.rs:376.
2. Line items table (CLI only): crates/cli/src/money.rs:440-444, both arms `"no price".to_string()` (unit cost `None`, or a `Val` with no value). Not in the model crate. The window's line-item cell for the same case shows a field, not the words (sheet.rs:1425-1427 comment says it already says "no price"/"no production rate" in a field; the amount cell reads "Unknown", sheet.rs:1416).
3. Also "no price" in the price list: crates/world/src/tables/prices.rs:241, 261 (done-messages: "{name} ... becomes no price"), pricelist.rs:397, cli tables_cmd.rs:173.

Expectations holding the "no price" cell (counted as lines that match a printed cell or a message; none of them tests `no_one_price_said` directly, there is no unit test for its three arms and none holds "prices vary" or "N of M priced"):

| path:line | held fragment |
|---|---|
| demos/cabinets.sh:76 | `grep -E "^  $code +Material +1 +1 EA +no price"` (by item) |
| demos/cabinetsw.sh:211 | same |
| demos/itemcost.sh:51, 52, 106 | `"Water heater, 50 gal 1.00 EA no price no figure"`, `"Set in place no figure no price"` |
| demos/pricelist.sh:61, 89, 91 | `lacks "$T/list.txt" "no price"`; `"estimator ? no price"`; `"Water heater, 50 gal 1.00 EA no price no figure"`; also :86 `"becomes no price"` (message) |
| demos/fixes197w.sh:167 | `"Set in place no figure no price"` |
| demos/library.sh:98, 100, 103, 131 | `"Lap siding 180.00 SF no price"`, `"Wall sheathing 7.00 sheet no price"`, `"Concrete, 4 in slab 5.00 CY no price"`, `"Frame the partition no figure no price"` |
| demos/partwork.sh:122, 134, 136, 140, 146, 147, 148, 150 | `"... ~144.00 SF no price no figure"`, `"... ~128.00 SF no price"`, `"Dust barrier [General conditions] no figure no price"`, `~180.00 SF no price`, `8.00 SF no price`, `~2.00 EA no price`, `"Shore the floor above no figure no price off (no figure)"` |
| demos/trim.sh:123, 197 | `"^  Downspouts +no figure +no price"`, `"^  Soffit +no figure +no price"` |
| demos/pricew.sh:114 | `"Frame and sheathe the wall ~5.4000 hr no price"` (window text from the sheet) |
| demos/d5.sh:126, 134 | contain "no price" only as part of A / profit lines |

  Count: 28 lines hold a printed "no price" cell (cabinets 1, cabinetsw 1, itemcost 3, pricelist 3, fixes197w 1, library 4, partwork 8, trim 2, pricew 1, plus pricelist:86 and kitchen.sh:145 for messages). The other "no price" hits in demos are comments or echo text. In crates tests: world_estimate.rs:106 holds `"16.77 hr more on 1 line with no price"` (`hours_unpriced_said`, view.rs:1228), a related sentence.

## H. The other reasons produced by the same functions (all arms; they will be reworded together)

### H1. A line's extension and quantity: crates/world/src/lines.rs

| line | sentence (as in code) |
|---|---|
| 222 | `"it comes to less than half a cent and would be written as $0.00"` |
| 223 and view.rs:945 | `"it comes to more than can be held to the cent"` (also inserted by `finish_total` as left-out who "the total") |
| 233 | const `ZERO_PRICE` `"its price is $0.00 as entered: nothing is charged for it"` (a note on a figure that exists) |
| 236 | const `ZERO_QUANTITY` `"the line's quantity is 0, so it comes to nothing"` |
| 272 | passes `why` of the price (E, `Stock::Missing`, or the assembly refusal) |
| 278 | `"{whose} has {no production rate (...)} and no price ({source})"` (F) |
| 279 | `"{whose} has no price ({source})"` (D) |
| 280 | `"{whose} has {no production rate (...)}, so no hours to price"` (F) |
| 281 | `"the line has no quantity to price: a figure it is worked out from is not known"` |
| 282 | `"the line has no quantity to price: {base.note}"` |
| 333 | `"the element's assembly is not known ({source}), so what its lines come to is not"` |
| 352 | E |
| 356-358 | `Stock::Missing(why)`: `why` below (derive.rs) |
| 393 | `"the line's quantity {why}"` |
| 434 | `"the formula comes out below zero"` |
| 457 | `"the line {why}"` (order conversion refusal, from `order_multiplies`) |
| 472 | `"no production rate ({source})"` (order step of an hours line) |
| 499 | `"a {kind:?} has no figure an allowance is a rate on"` |
| 503 | `"the allowance has no rate ({source})"` |
| 504 | `"its {name} has no figure{: note}"` |
| 523 | `"the detail is not whole: {how_many} cannot be extended. {description:?}: {why}{more}"` (the element detail; saved in the job file) |
| 543-545 | `detail.note`; `"its {name} has no figure"`; `"its {name} is nothing, and a price cannot be spread over nothing"` |
| 559 | `"the allowance is $0.00, and a difference is not a share of nothing"` |
| 564 | `why` for detail minus allowance |

derive.rs `Stock::Missing` strings (what E becomes when the material is named but unusable):
* 333 `"it is priced from the price list under {name:?}, and the price list has no price for that item yet"`
* 334, 348 `"... the job has {n} materials of that name ({paths}); use the path"` (two variants)
* 339 `"what the element is made of is not known ({source})"`
* 347 `"the element is made of {name:?}, and the job has no material of that name"`

lines.rs:42, 72 (stretch-out / height refusals, `"the line has none"`, `"the line has no stretch-out. ..."`) are entry-time errors, not estimate notes; held by crates/world/tests/call194.rs:171 and demos/sixteen-trim.sh:88,90,93 (`"the line has none"`).

### H2. The recap: crates/world/src/view.rs `estimate()`

| line | sentence |
|---|---|
| 1479 | `"it has no extension"` |
| 1525 | `"the line has no cost type, so it is in no row of the recap"` (`no_class`; seen as the left-out reason of a line with no class, and in the job cost) |
| 1555 | A |
| 1556 | `"{what} is not known ({source})"` |
| 1557 | `no_base` = B (overhead) or the profit base below |
| 1563 | `"profit is taken on the job cost and the overhead together, and the overhead has no figure: {overhead.note}"` (when the job cost has a figure) |
| 1561 | B |
| 1577-1579 | price note when the job cost leaves lines out: `"it leaves out {n} line{s}, named below: it is the price of the lines in the job cost, not of the job"` (value exists; note only) |
| 1591 | `"the line has no figure at any price: {line.amount.note}"` (supplier column, line has no figure at all) |
| 1592 | `"{supplier} has not quoted {material:?}"` / `"... its material"` |
| 992 | `"it has no {name}"` (a measure not held) |

Other home of the same reason family: view.rs:847 `"{n} had no price yet"`, 849 `"{n} switched off, and in no total"`, 836 `"none of them had come to a figure, so the price is as it was"` (`went_with_said`), 821 `"What is priced on the roof changed with it: ..."`; view.rs:1228 hours without price; export.rs 328/356/360/616 (export-only wording of left-out).

### H3. Expectations holding the H arms

| sentence | path:line | held fragment |
|---|---|---|
| "the line has no quantity to price" | crates/world/tests/world_rooms.rs:325 | `d.note.contains("the detail is not whole") && d.note.contains("the line has no quantity to price")` |
| "profit is not known (not entered)" | crates/world/tests/world_estimate.rs:59; demos/d5.sh:134 | the full fragment |
| "is not known (finish schedule not issued)" | crates/world/tests/world_estimate.rs:236 | arm 1556-like for a material's price source |
| "the element's assembly is not known" | world_estimate.rs:357 (`"... (nobody knows)"`), 666 | fragments |
| "has not quoted" | world_estimate.rs:269 `why.contains("has not quoted \"Copper, 20 oz\"")`; 666 negative; demos/d5.sh:161 `'? Tinners Yard leaves out plane-0017: "Standing seam panels": Tinners Yard has not quoted "Copper, 20 oz"'` |
| "the job has no material of that name" | world_estimate.rs:230; demos/d5.sh:209 `'? the element is made of "Zinc, 0.7 mm", and the job has no material of that name'` |
| "the price list has no price for that item yet" | demos/itemcost.sh:54 |
| "the detail is not whole" | world_rooms.rs:253, 325; demos/d4.sh:98, 103 (`"? left out: plane-0004: the detail is not whole"`) |
| "its price is $0.00 as entered: nothing is charged for it" | world_estimate.rs:377 (assert_eq on the whole note); crates/world/tests/call206c.rs:164 (assert_eq); demos/judged-1125.sh:266; demos/pricelist.sh:105 |
| "the line's quantity is 0, so it comes to nothing" | world_estimate.rs:368 (assert_eq on the whole note) |
| "less than half a cent" | world_rooms.rs:299 |
| "more than can be held to the cent" | world_estimate.rs:442, 739 |
| "it leaves out N line(s) ... not of the job" | world_estimate.rs:573, 580; demos/options.sh:158 (`"it leaves out 1 line"`) |
| "the line has no cost type, so it is in no row of the recap" | demos/d5.sh:125 |
| "no figure at any price" | none |
| "profit is taken on the job cost and the overhead together" | none |
| "16.77 hr more on 1 line with no price" | world_estimate.rs:106 |
| "N cost lines went with it: ... had no price yet" | demos/gablew.sh:105, 111; demos/moneyw.sh:118 |
| "the line has none" (entry error) | call194.rs:171; sixteen-trim.sh:88,90,93 |

## Counts per sentence (expectations, not counting comments, docs or the code that produces them)

| sentence | expectations |
|---|---|
| A overhead/profit "has not been entered; enter a percentage, 0 if there is none" | 2 (world_estimate.rs:42, d5.sh:126); plus 2 on the neighbour "is not known (not entered)" |
| B "there is no job cost: ..." | 1 (marks.sh:74) |
| C "nothing is priced on N things that could be (...): they are in no line and no total above" | 7 (cli.rs:154, 157 neg; found.sh:138; itemcost.sh:39, 158; ifc-runs.sh:103; fixes197w.sh:133), plus 2 on the "not priced at all" cousin (itemcost.sh:42, d4.sh:57) |
| D "the line has no price (no price entered)" | 12 (above), 4 of them through the CLI/CSV/lens file text |
| E "... does not say what it is made of" | 2 |
| F "no production rate (...) and no price (...)" | 3 (two positive, one negative at cli.rs:275 shared with D) |
| G "no price" in a unit-cost cell | about 28 printed-cell expectations, 0 unit tests of `no_one_price_said` |
| H other arms | about 30 across 17 distinct sentences (table H3) |

Code that reads a sentence (changing words changes behaviour): crates/app/src/model.rs:1099 (starts_with "the line has no price" / "the line has no quantity"); crates/world/src/lines.rs:276 (`base.note.starts_with("no production rate")`: the order step's note is parsed back by the extension step); crates/world/src/view.rs:1380 (`v.source == "not entered"`); export.rs:328 (`why.contains("no cost type")`).

## Surprises

1. **The line-level sentences are written into the saved job file.** `LineFigures.extension.note` (D, E, F, "the line has no quantity to price", Missing strings) is saved under `pl::line_quantities`, and an element's detail (`Priced`, "the detail is not whole") under `pl::priced` (file.rs:128-139; SPEC.md:252). `Derived` equality includes `note` (value.rs:147). On open, `file.rs:676-686` compares the worked figures to the ones in the file and pushes any difference into `report.stale`. Rewording a sentence will therefore make every old saved job list those elements as stale on open (the figures are recomputed, so no number is lost, but the report is noisy). Tests that open a saved job and assert `report.stale.is_empty()` (call159, 160, 167, 185, 192 and others) keep passing only if the job they open is written by the same build, which is the case for tests that save first; a fixed old job file in demos or fixtures with the old sentence would fail. I found no .json holding these sentences in the repository outside ignored folders, but Patrick's own job files will have them.
2. **Part of the sentence is data, not code.** "(no price entered)" and "(no production rate entered)" are the `source` of the unit cost / order factor and are saved with the value (Val.source). They are written by job.rs:473, 491, tables/prices.rs:231, pricelist.rs:253, sample.rs, and by the starter library CSV `library/sixteen-divisions.csv` (201 rows "no price entered", 29 rows "no production rate entered"), which is embedded in the program (tables.rs:187) and is also what the library export writes and brings back. Rewording that parenthesis is a file-format and library question (CSV round-trip; crates/cli/tests/cli.rs:203 holds `",Unknown,no price entered,"` in the written CSV). Rewording only the sentence around it ("the line has no price") is not, apart from item 1.
3. **Exports carry the sentences**: export.rs:297, 308-309, 548, 616 (xlsx and CSV recap, the left-out rows, the line notes) and the lens CSV (demos/lists.sh:144 holds a PM lens row ending `the line has no price (no price entered)`).
4. **The window parses a sentence**: model.rs:1099 skips showing an element row when its note starts with "the line has no price" or "the line has no quantity"; lines.rs:276 parses "no production rate" back out of a note; view.rs:1380 keys on the source "not entered".
5. **Sentence C is duplicated in kind**: the window's "Not priced at all: N that could be (...)" (sheet.rs:1622) and the CLI's "not priced at all: ..." (money.rs:292) are separate strings from `not_priced_said`; only the `not_priced_said` one is held by the 7 expectations above. The doc comment at view.rs:858-860 for `not_priced_said` sits above `twice_said` (misplaced).
6. **No unit test covers `no_one_price_said`** (the 3 arms) or B/C at the model level; B has one demonstration holding it, and the CLI wording of the Job cost row (money.rs:533) is held by none.
7. The CLI estimate output is the carrier for most demonstration expectations (`says "$T/x.txt" ...` greps the CLI text, whitespace collapsed); the window demonstrations hold almost none of these sentences (only fixes197w.sh:133, pricew.sh:114). vocab4w.sh:317 holds the window prefix "Excluded from job cost: " (not the model's text).
