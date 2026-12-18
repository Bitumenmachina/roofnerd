# Survey: how estimating programs tie an assembly line to a priced item (run of 2026-12-16)

Working file, appended as found. Marks: (maker's page) = opened and read on the maker's own site; (search summary) = seen only in a search result summary.

## Buildxact
- Priced things live in "Catalogs"; a catalog is replaced by the up-arrow import icon on it; a blue icon "increase all item prices by a percentage" (confirmed with a second pop-up) (maker's page) https://help.buildxact.com/en/articles/5641496-supplier-dealer-loading-and-updating-a-price-file-item-catalog
- Single lines edited on the Item tab (add or delete categories, subcategories, line items; suited to discontinued items) (maker's page, same address)
- Catalog "availability" has an optional effective date and expiry date; customers subscribe only after status is "published" (maker's page, same address)
- Unit costs are loaded tax-exclusive; tax is added when used (search summary) https://help.buildxact.com/en/articles/3038604-how-do-i-add-my-own-price-list-from-excel
- Column layout and row matching: the preparing-a-catalog page (5489501) returned 404 to me; not confirmed.

## PlanSwift (ConstructConnect)
- Tie is the "Item #", entered in the Advanced view of the Item Properties window (maker's page) https://constructconnect-help.atlassian.net/wiki/spaces/PSUPPORT/pages/2213675014/Item+Properties+Update+Cost+Plugin
- Repricing is a plugin: on the Templates tab, change the template's unit cost ("Price Each"), click "Updates Costs"; it searches the open project for matching Item # and reports how many matched, then "Yes" (maker's page, same address). The page says both that only the open project changes and that future projects using the template get the new price; it contradicts itself.

## Buildxact (more)
- Words: "Catalogs"/"Price lists"/"price file" for the book; "Recipes" = "Assemblies" (same thing); the tie is a "linked" catalog item, shown as a label on the estimate line; click it for unit price, item code, source price list, description and "the date the catalog was last updated"; "Remove link to item", "Replace item", "Browse Price Lists" (maker's page) https://help.buildxact.com/en/articles/3728168-managing-linked-catalog-items
- Catalog items "searchable and reusable"; a recipe "groups SKUs/items"; most recipes built inside an estimate then saved (maker's page) https://help.buildxact.com/en/articles/13580574-catalogue-basics
- Item code: a "Code" column on the catalog item, entered in edit mode or by import; makes catalog updates easier "when descriptions change"; "mainly useful for supplier price lists" so supplier codes carry to purchase orders (maker's page) https://help.buildxact.com/en/articles/3829130-adding-item-codes-to-catalog-items . The page does not say the code is the match key on update.
- Estimates follow the book only through an alert: "Price Update Alert" appears on an estimate or template when the catalogs behind it changed (bulk percent, new Excel upload, manual edit, supplier adjustment); "Apply" replaces existing prices for all items; "Dismiss" hides it until the next change; accepted estimates show no alerts (contract totals fixed) (maker's page) https://help.buildxact.com/en/articles/7963792-estimate-and-template-price-alerts . "Get latest prices" shows the old and new price side by side (search summary).
- "Relink": lines tied to a catalog that expired, was deleted or changed price show an alert (red mark) on Estimate Costings; cog > "Update Linked Items", choose catalogs in order (first listed searched first), "Update New Links" (maker's page) https://help.buildxact.com/en/articles/4919860-using-update-linked-items-to-re-link-catalogue-items . Matching field for relink not stated.
- Dealer integration: dealer loads items by API in batches of 1000 with a batch id; catalogs "contain RRP pricing"; builder discounts via "Live Pricing"; match and missing-item rules not stated (maker's page) https://developer.buildxact.com/suppliers-price-file . Catalog effective and expiry dates optional, and a status "published" (maker's page, 5641496 above).
- Excel import has a "Linked Item Catalogue" field (search summary).

## Simpro (catalogue)
- Import by supplier catalogue; two modes: "Update Only" (matched rows updated, others ignored) and "Update and Create New Part" (unmatched rows become new items in the group and subgroup of the file; group created if missing). A third, "Complete", imports everything and may duplicate (maker's page) https://helpguide.simprogroup.com/Content/Service-and-Enterprise/Import-Generic-Supplier-Catalogues.htm
- Match key is the part number: "Compare the part numbers of items in the import file with those in the existing catalogue"; a match is merged into one catalogue item "with multiple suppliers"; trade prices are updated only when updating the default supplier (maker's page, same address). Columns and price dates not shown on the page text I got.
- Supplier quotes: send a list to several suppliers, compare returned prices, "nominate the winning supplier" (search summary) https://helpguide.simprogroup.com/Content/Service-and-Enterprise/Supplier-Quotes.htm
- A catalogue price change also updates the standard pre-build (assembly) (search summary, release notes).

## Sage Estimating
- "Repricing does not affect items in existing estimates"; new prices apply to estimates started after "Update Pricing" (Data tab > Updates > "By Category" or "By Price Code") (maker's page) https://help-sageestimating.na.sage.com/en-us/21_1/Content/pricing/hid_database_pricing_bycategory.htm
- Item grid labels: Phase, Item, Description, Unit, Formula, Crew, "Waste Factor %", "Price code", Attachment, BOM, Notes; item details tabs Pricing, Rounding, Links, Subcategory, Job Cost, WBS (maker's page) https://help-sageestimating.na.sage.com/en-us/23_1/Content/ph_item/changing_an_existing_item.htm
- Waste, takeoff unit versus order unit (vapor barrier taken off in SF, ordered by the roll), Pricing tab "used for ordering", "Apply waste" on Rounding tab increases only the order quantity (search summary) https://help-sageestimating.na.sage.com/en-us/25_2/Content/ph_item/hidd_itemedit.htm and https://help-sageestimating.na.sage.com/en-us/25_1/Content/Glossary.htm
- Crew on an item: labor and equipment prices then come from the crew and the estimate's rate table (search summary).

## JobTread
Its help and release-note pages returned only a page title when fetched (script-rendered), so everything here is (search summary) unless said.
- The book is the "cost catalog"; an entry is a "cost item" (types: Materials, Machinery & Equipment, Labor Rates, Subcontractors, fees, permits, insurance, overhead); "cost groups" bundle items for assemblies, selections, allowances, upgrades; items "can be imported directly" (maker's page) https://www.jobtread.com/features/cost-catalog
- A catalog item holds unit, cost and price; the values are defaults when the item is added to a budget and can be changed there (search summary) https://app.jobtread.com/help/add-cost-items
- Tie runs both ways by mass action: "Update cost items in catalog" (push budget edits to catalog: unit, cost, price, formulas, tax status chosen, reviewed then confirmed) and "Set to Catalog Cost/Price" (pull catalog values into selected budget items) (search summary) https://www.jobtread.com/product-updates/2023-11-17-update-catalog-items-from-job-budget and https://www.jobtread.com/product-updates/2022-10-28-update-the-cost-prices-in-budget-to-match-catalog
- Re-import: export a catalog view to a spreadsheet, edit, re-import; "Do not delete the ID column - this is how JobTread knows which existing item to update"; vendor is an editable field; a unit price can be worked from a margin, and if both are given the unit price is used (search summary) https://app.jobtread.com/help/mass-edit-and-delete-catalog-cost-items and https://app.jobtread.com/help/data-import-cost-items-and-cost-groups
- "Global Catalog" pulls items from supplier catalogs; a "Web Clipper" updates cost, price, description on existing items from supplier sites (search summary).

## Buildertrend
- Book: "Cost Catalog"; entry: "Cost Item" (a Cost Code given pricing); "Cost Groups"; stores Title, Description, Unit Cost, Markup; managed under Financials in Company Settings (search summary) https://buildertrend.com/help-article/cost-codes-overview/ . Estimate line: Unit Cost, Quantity, Unit, plus Markup or Margin (maker's page) https://buildertrend.com/help-article/estimate-overview/
- Tie: in Takeoff a part is linked by entering the catalog title in its "Cost Item" section ("Cost Code Item Search" window, Select); then cost and markup carry into the part and "will have to be done in the Buildertrend Cost Catalog" (maker's page) https://buildertrend.com/help-article/linking-cost-catalog-items-to-takeoff-parts/ . Units not described there.
- Catalog change applied to jobs by choosing where it applies; one job can break the link and price alone (search summary).
- Parts catalog (Takeoff): import with a column-mapping grid; default catalog parts cannot be changed, make another catalog; each part has "an industry-based formula" (maker's page) https://buildertrend.com/help-article/creating-and-importing-parts/
- Home Depot catalog pricing sync retired July 17, 2026; items stay but get no price updates (search summary).

## CoConstruct
Its help centre refused my fetch (403); all from search summary.
- Book: "catalog"; items added by spreadsheet (.csv template), Specs & Selections template, existing project, or by hand; duplicates merged (search summary) https://coconstruct.zendesk.com/hc/en-us/articles/360036130134-Adding-Costs-to-the-Catalog
- "Updating Prices": find changed costs, check them, "update them on templates and projects"; or push one change to one template/project from its menu (search summary) https://coconstruct.zendesk.com/hc/en-us/articles/360036130154-Updating-Prices . So the project follows only when told to.

## Houzz Pro
- Book: "My Items" under Library; fields named: Title, Vendor/Sub, Category, Unit Cost, Unit, Markup, URL, Wastage (takeoff), Cost Code; unit cost editable inline; "Bulk Edit" (maker's page) https://pro.houzz.com/pro-help/r/how-to-use-the-parts-and-categories-library
- Library edits do not flow into documents: changes "will not be reflected" on an item already on an estimate or other document (maker's page, same address). Takeoffs carry each item's unit cost, wastage and markup (same).
- Import: map columns to fields, "Ignore" for unwanted; only Name and Item Type required; same file twice is flagged "has already been imported"; matching and updating existing rows not described (maker's page) https://pro.houzz.com/pro-help/r/how-to-import-your-own-catalog-of-items
- Home Depot products update prices daily, user approves or updates all (search summary).

## Buildern
- "Cost Catalog" categories; Excel import maps columns to required "Name, Cost Type, Unit, and Unit Cost"; pricing marked tax excluded or included; imported items behave like others; update-existing behaviour not described (maker's page) https://help.buildern.com/en/articles/15203910-how-to-import-a-cost-catalog-from-excel-in-buildern
- Features page: materials, labor, equipment stored together; assemblies edited by component; supplier price lists imported in bulk; "When material prices change, your estimates reflect the updates instantly" (maker's page) https://buildern.com/features/construction-cost-catalog

## Procore (Cost Catalog, Estimating)
- Book: "Cost Catalog"; import needs "Item Name" and "Units of Measure (sold as)"; optional Cost Code, Unit Cost, Cost Type; fields "Supplier" and "Manufacturer"; unmatched-row rules and match key not stated; imports land in "Imported Parts"/"Imported Items" named by date and time; update = export, edit, re-import (maker's page) https://support.procore.com/products/online/user-guide/company-level/cost-catalog/tutorials/import-cost-catalog-items
- Re-import also updates the global catalog's assemblies (maker's page) https://support.procore.com/faq/are-assemblies-automatically-updated-when-i-import-items-to-the-cost-catalog-tool
- Estimate fields: "Unit Cost ($)" defaults from the catalogue; "Waste (%)" default is per cost type in the estimate Summary ("Lost Time & Waste"), overridable per line; subtotal = Quantity x (1+Waste %) x Item Cost; labour: "Unit Labour" (mins or hrs), "Labour Rate", "Difficulty" (maker's page) https://en-au.support.procore.com/faq/what-fields-are-in-an-estimate-and-how-are-they-calculated
- Replacing an item on an estimate only with same units (search summary).

## STACK
- Page fetch of the unit-cost overview gave 403. "Unit Costs are now linked together by Item": once a cost is set it applies across the estimate "no matter the Takeoff, Assembly, Label, or Sheet" (maker's page) https://www.stackct.com/blog/linked-unit-costs . Where the price is stored: page does not say.
- Cost data re-apply: "Update Costs" keeps manual changes; "Replace Manual Costs and Update" overwrites; manual cost shown bold (search summary) https://support.stackct.com/hc/en-us/articles/47345642789267
- Waste % is set per line on the worksheet and is copied (not summed) on roll-up; assemblies can "convert to another Purchase Unit"; labor hours per unit = (8 / Output) / crew size (search summary).

## PlanSwift
- See the top section. Waste: a property "Waste %" in Advanced Properties, group "Estimating", added to an item or part and multiplied into the Qty formula as "* ([Waste %]/100+1)"; some stock parts have it (maker's page) https://help.constructconnect.com/takeoff-and-estimating-frequently-asked-questions-244/planswift-add-waste-percentage-1820 . Labor production units in a labor unit library (search summary, product pages).

## Clear Estimates
- Maker's pages: prices "updated every quarter for every region and show up in your account automatically"; page does not say whether saved estimates change; your own edits to a part do not change the library default; labor hourly rates are your own and regional (maker's page) https://clearestimates.com/about/quarterly-price-updates
- Unit math, "part codes" drive refreshes, labor as hours per unit, no waste field found (search summary).

## RSMeans Data Online
- Unit cost lines include bare cost plus contractor overhead and profit; an assembly is a collection of unit cost lines, with O and P inside each assembly cost column; "Customize Assembly" adds, swaps or removes components (marked with a pencil icon); quantity is in the line's default unit of measure; "Bare Material" and "Bare Labor" columns (maker's page) https://www.rsmeans.com/resources/creating-unit-assembly-estimates-rsmeans-online
- Line items updated annually, location adjusted by "City Cost Index" released quarterly (search summary). Productivity columns not on the page I read.

---

# What they have in common (13 programs covered; 11 with something confirmed on a maker's page)

1. The tie. Buildxact, Buildertrend (Takeoff part to Cost Item), JobTread, Procore, Houzz Pro, Simpro, PlanSwift (Item #), STACK (linked by Item), Sage Estimating (price code) and Buildern say an estimate line draws its price from a book entry: 10 of 13. Where the pages say it, the line also keeps its own copy of the price (Buildxact "Apply", Houzz "will not be reflected", Sage "does not affect existing estimates", JobTread "Set to Catalog Cost/Price"). Exceptions: Buildern says estimates "reflect the updates instantly"; STACK and Simpro say a change flows through.
2. Bringing an estimate up to date is a separate act in 7: Buildxact (Apply on the price alert, relink), JobTread (mass action), PlanSwift (Updates Costs button), CoConstruct (update on templates and projects), STACK (Update Costs), Sage (new estimates only), Houzz (edit on the document).
3. Supplier list in: spreadsheet import with column mapping in 6 (Buildxact, Buildertrend parts, Houzz, Buildern, Procore, CoConstruct); Simpro takes a supplier catalogue file; Buildxact and Buildertrend/Houzz also have dealer connections (Home Depot). Match key stated on a maker's page: Simpro part number; JobTread ID column (export, edit, re-import); PlanSwift Item #; Sage price code. The other pages do not say.
4. Unmatched rows: only Simpro says it ("Update Only" skips them, "Update and Create New Part" adds them). Items of the estimator's with no row: no page said.
5. Several suppliers: only Simpro said it (a catalogue item "with multiple suppliers", a default supplier, nominate the winning supplier); Sage has vendor quotes in a quote summary; Houzz and Buildern show one "Vendor/Sub" or none. Most separate "supplier price list" books from the estimator's own book instead (Buildxact catalogs, searched in order).
6. Price age: Buildxact (catalog last updated date, effective and expiry date), Sage (dates in the Pricing tab, search summary). Few others.
7. Two units: Sage (takeoff unit, order unit, "Conversion"), Procore ("Units of Measure (sold as)"), STACK ("Purchase Unit"). The conversion lives on the item in Sage; elsewhere not stated.
8. Labor: in the same book as materials in JobTread (Labor Rates), Buildern, Procore, Buildxact; as "Crew" on the item in Sage; a labor unit library in PlanSwift; hourly rates plus hours per unit in Clear Estimates.
9. Waste: on the item as default and overridable on the line in Sage, Houzz (Wastage), PlanSwift (Waste % property), Procore (default per cost type on the estimate); on the worksheet line in STACK.

# Words on their screens
- Catalog: Buildxact, Buildern, CoConstruct, Buildertrend (Cost Catalog), JobTread (cost catalog), Procore (Cost Catalog), Simpro (catalogue). "Price list": Buildxact, Simpro. "My Items": Houzz Pro. "Database": Sage Estimating, PlanSwift.
- Entry: "item" (most), "Cost Item" (Buildertrend, JobTread), "part" (Buildertrend Takeoff, Simpro, PlanSwift), "Imported Parts" (Procore).
- Assembly: "recipe" or "assembly" (Buildxact), "Cost Group" (JobTread, Buildertrend), "assembly" (Procore, Buildern, RSMeans, STACK), "pre-build" (Simpro).
- Tie: "linked" (Buildxact, STACK), "relink" and "Update Linked Items" (Buildxact), "Cost Item" section (Buildertrend), "Item #" (PlanSwift), "Price code" (Sage).
- Update: "Apply" and "Price Update Alert" (Buildxact), "Updates Costs" (PlanSwift), "Update Costs" (STACK), "Update Pricing" (Sage), "Set to Catalog Cost/Price" (JobTread), "Update Only" (Simpro).
- Supplier name: "Supplier" (Procore), "Vendor/Sub" (Houzz), "vendor" (JobTread), "Code" and "supplier codes" (Buildxact), "part numbers" (Simpro).
- Units: "Takeoff unit", "Order unit", "Conversion" (Sage); "Units of Measure (sold as)" (Procore); "Purchase Unit" (STACK).
- Waste: "Waste Factor %" (Sage), "Waste %" (PlanSwift, Procore, STACK), "Wastage" (Houzz).
- Labor: "Labor Rates" (JobTread), "Crew" (Sage), "Unit Labour", "Labour Rate", "Difficulty" (Procore).
- Age: "date the catalog was last updated", "effective and expiry date" (Buildxact).

# Not confirmed
- Buildxact: the import column list and match rule on update (the preparing-a-catalog page returned 404); the "Updating catalogs and the consequent updates throughout your account" and "How do I link a catalog item to an estimate?" pages were not read; no multiple-supplier or preferred-supplier page found.
- JobTread: every help and release page returned only a title; all its claims are search summaries.
- CoConstruct and STACK unit-cost overview: 403.
- Houzz Pro, Buildern, Buildertrend: whether an import updates existing items, and which field is the match key.
- Sage Estimating: the Pricing tab's field labels (order unit, conversion, vendor quote) and price dates; the glossary gives "Conversion" and "Order unit" only.
- Simpro: import columns, price dates, how a default supplier is chosen.
- Labor production-rate field names for Buildxact, JobTread, Houzz, Buildern, PlanSwift, STACK, RSMeans.
- Not reached: ProEst, Cubit, Knowify, Bluebeam, BuilderMT, MarkSystems.
- Whether an assembly line names a material in a book (as against a whole item) is not said in these pages: they speak of whole items and recipes of items.
