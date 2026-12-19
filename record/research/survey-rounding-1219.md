# Where a material sold whole is rounded up (2026-12-19)

For call 408 point 2 and call 411. The first table is the leads, from two
searches' own extracts. **The second part is the pages opened** (a worker,
2026-12-19, through a fetch that returns a page's sentences): call 411 rests on
those, and where a line is the fetch's summary and not the page's words it
says so.

| Program | What its page is said to say | Page |
|---|---|---|
| Sage Estimating | Quantities on the estimate's spreadsheet are not rounded by themselves. "Round quantities" is an option of a report and of the job-cost transactions; an item's Rounding tab sets the method and the increment, on the order quantity. Items combined on a report have their order quantities totalled and the total rounded. | help-sageestimating.na.sage.com, "Round quantities", "Rounding tab", "Quantity columns" |
| PaintScout | Exact product quantities are summed across the items and the total rounded on the work order; "always round up" is the safe choice. | help.paintscout.com, "product rounding" |
| zzTakeoff (its users' requests) | Rounding each takeoff line up overbuys; rounding is wanted at the report. | zztakeoff.com community, feature requests |
| An estimators' forum | Pipe and stock in lengths are rounded per run to full lengths (950 LF bought as 960 LF of 20 ft sticks). | communityhub.sage.com, "Rounding tab on database item form" |

## What it points to (the lead's reading, not yet a call)

- A line of the estimate carries its exact share of a roll or a gallon. That
  is what call 408 point 1 made the starter's rows.
- The sheet a yard is sent totals a material over the job and rounds the total
  up once, saying the exact figure beside it.
- Stock cut for one place (a sheet on a wall, a stick in a run) is rounded
  where it is cut. The rule the model has for sheets and studs stands.
- Whether the estimate's price carries the rounded buy or the exact share:
  the first program above leaves the estimate exact and rounds on what goes
  out. Working assumption until the pages are opened: the estimate is exact;
  the yard's sheet says the whole units and what they come to beside the
  estimate's figure.

## The pages, opened

Note: pages were fetched through a tool that returns quoted sentences (small model); each page was opened, quotes are as returned.

## Sage Estimating, "Round quantities" (report option), v25.2
URL: https://help-sageestimating.na.sage.com/en-us/25_2/Content/rptopt/hidc_rpt_round_qty.htm
- "Controls whether combined items have rounded order quantities."
- "Shows unrounded quantities." (option off)
- "Rounds based on the method and increment of the last item in each combined group."
- "Sage Estimating (SQL) totals the order quantities of the combined items and rounds that quantity."
Means: rounding is a report option; combined items are totalled, then rounded once.

## Sage Estimating, item "Rounding tab", v25.2
URL: https://help-sageestimating.na.sage.com/en-us/25_2/Content/ph_item/ei_rounding.htm
- "These fields control rounding if you mark the Round quantities option when printing a report or generating transactions for job cost."
- "Rounding is done on the order quantity, used to calculate costs."
- "Spreadsheet quantities are not rounded because cumulative rounding would create a significant error."
- "If you want to round the quantities on the spreadsheet, set up a formula for the item that includes the Round function."
Means: spreadsheet (estimate) is unrounded; rounding only at report/job-cost output.
Not said: whether cost on the spreadsheet comes from takeoff or order quantity (the line "Rounding is done on the order quantity, used to calculate costs" is ambiguous).

## Sage Estimating, "Quantity columns (all categories)", v20.1 (older version)
URL: https://help-sageestimating.na.sage.com/en-us/20_1/Content/ss/ss_orderqty_unit.htm
- "For each category, this spreadsheet column shows how many order units of each item are needed for the job."
- "The order quantity is the same as the takeoff quantity except when the item was set up with one of the following:" (waste factor; conversion/production factor)
Means: order quantity = takeoff qty + waste + unit conversion; no rounding named here. Not said: which quantity the amount uses.

## Sage Estimating, "Round quantities to whole numbers", v25.2
URL: https://help-sageestimating.na.sage.com/en-us/25_2/Content/rptopt/hidc_rpt_round_to_whole.htm
- "Determines whether the report shows quantities as whole numbers."
Means: display option on the report (nearest whole), separate from the order rounding.

## PaintScout, "Product rounding"
URL: https://help.paintscout.com/support/customization/products/product-rounding
- "Pricing is always based on exact quantities, regardless of your rounding setting."
- Sums the exact quantities across all items, then rounds the total on the work order; variance never more than 0.5 gallons per product (summary of the page).
- Modes: No Rounding (default); Round to Nearest Unit (can round small quantities down to 0); Always Round Upwards ("never underestimates the product to purchase").
Means: once on the total, on the work order; the price carries the exact fraction.

## Estimating Edge, "Auto round"
URL: https://www.estimatingedge.com/knowledgebase/auto-round/
- "rounds order quantities to the next whole number" when activated (5.7 boxes becomes 6); set per item, enabled in the Item's properties, applied "on the Pricing screen".
Means: rounding up per item, on order quantity; whether line-by-line or summed: not said.

## Sage 100 Contractor, "Using minimum part quantities in takeoffs"
URL: https://help-sage100contractor.na.sage.com/Sage100Contractor/US/26_3/Content/Modules/9-Estimating_PartsAndAssemblies/Using%20minimum%20part%20quantities%20in%20takeoffs.htm
- "Sage 100 Contractor determines the quantity necessary to order the next complete package."
- "Sage 100 Contractor then adds the amount to the extended part quantity where the part first appears in the takeoff."
Means: the package top-up is added once, on the first line where the part appears (a once-per-part approach inside the takeoff, and it does change the estimate's quantity). Whether price uses it: not said.

## Not found
PlanSwift, STACK, ProEst, Buildertrend, CoConstruct, RSMeans, Xactimate, lumberyard/trade-association pages: not searched/opened; not said.
