# Survey: words to confirm, from makers' own pages (2026-12-08)

Method: web search, then fetch of the maker's page where the fetch succeeded. "confirmed" means the maker's page was fetched and the words were read from it. "snippet only" means the words were seen only in a search result's text about a maker's page, or the fetch did not echo the label. "not confirmed" means not seen. Nothing is filled from memory. The two earlier surveys (`survey-words-estimating-1208.md`, `survey-words-trades-1208.md`) are not repeated.

Honest limit: many makers' pages (Chief Architect, Graphisoft, Procore, Buildertrend, Sage) either returned 404 or only reached us through search summaries in this run. Rows say which.

## 1. Putting a catalog object into the model at a point

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Autodesk Revit | "Place a Component"; ribbon button "Component"; "Load Family"; the thing placed is a family "instance" ("Create Instance" in the Project Browser menu) | https://help.autodesk.com/cloudhelp/2014/ENU/Revit-LT/files/GUID-09AD3010-7186-45FA-BC26-C2AD843B6ABE.htm | snippet only |
| Chief Architect | select the item in the library, then click in the plan "to place"; "Library Browser"; "Add to Library" | https://www.chiefarchitect.com/support/article/KB-00608/adding-light-fixtures-and-other-electrical-objects-to-a-plan.html | snippet only |
| Graphisoft Archicad | "Placing an Object"; "Object tool"; "Library Parts"; "Library Manager" | https://helpcenter.graphisoft.com/user-guide/134901/ | snippet only |
| SketchUp | not checked for this item | | not confirmed |

## 2. Keeping a floating panel open, putting it away

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Autodesk Revit | "Dockable Windows"; "docked (pinned to a location)"; "Close" button (X); clear the check box to close. No auto-hide found for Revit | https://help.autodesk.com/cloudhelp/2024/ENU/Revit-GetStarted/files/GUID-2FCA3097-36CC-4EED-B6BB-BAF431EC9475.htm | snippet only |
| Autodesk AutoCAD (for comparison) | "Auto-hide"; "Anchor Left/Right" | https://help.autodesk.com/view/ACD/2025/ENU/?guid=GUID-0AA644F1-1165-492F-A4D1-3EDA8598C644 | snippet only |
| SketchUp | "Default Tray"; "Manage Trays"; floating trays "pinned again by double clicking the tray's title bar" | https://help.sketchup.com/en/sketchup/managing-dialog-boxes-windows | snippet only |
| Bluebeam Revu | pin / auto-hide: not found on fetched pages | | not confirmed |

## 3. Showing the whole model or drawing

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| SketchUp | "Zoom Extents" ("Camera > Zoom Extents", Shift+Z): "To instantly make your whole model visible and centered in the drawing area" | https://help.sketchup.com/en/sketchup/viewing-model | confirmed |
| Autodesk Revit | "Zoom to Fit"; "Zoom All to Fit"; "Zoom in Region"; "Zoom Sheet Size" (navigation bar) | https://help.autodesk.com/cloudhelp/2022/ENU/Revit-DocumentPresent/files/GUID-A6EF8F77-302C-4E51-9296-6A7477A20989.htm | confirmed |
| Bluebeam Revu | "Fit Page" (Ctrl+9); "Fit Width"; "Actual Size" | https://support.bluebeam.com/online-help/revu21/Content/RevuHelp/Menus/View/View-Menu--MV.htm | confirmed |
| Chief Architect | "Fill Window" (F6); "Fill Window Building Only" | https://cloud.chiefarchitect.com/1/pdf/documentation/chief-architect-x10-reference-manual.pdf | snippet only |
| Autodesk Navisworks | "Zoom" set; "Focus"/"Home" not checked | https://help.autodesk.com/cloudhelp/2019/ENU/Navisworks/files/GUID-9E4C4E2C-FFCC-4DA2-B921-34391141EA7F.htm | snippet only |

## 4. Lining things up

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Autodesk Revit | "Align" (Modify tab, Modify panel); "Multiple Alignment"; padlock to lock | https://help.autodesk.com/cloudhelp/2015/ENU/Revit-Model/files/GUID-9C867721-1970-4ECC-90F1-3C112B9EC2E6.htm | snippet only |
| Bluebeam Revu | "Alignment" toolbar; "Align Left"; "Align Center"; "Align Middle" | https://support.bluebeam.com/user-manual/toolbars/alignment-toolbar.html | snippet only |
| Chief Architect | "Align/Distribute Objects"; "Left Edges"; "Centers"; "Space Evenly" | https://cloud.chiefarchitect.com/1/pdf/documentation/chief-architect-x12-reference-manual.pdf | snippet only |
| SketchUp LayOut | "Align Left, Right, Top, or Bottom"; "Align Vertically or Horizontally"; "Center"; "Space" | https://help.sketchup.com/en/layout/arranging-moving-rotating-and-scaling-entities | snippet only |

## 5. Showing or hiding dimensions as a display switch

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Chief Architect | dimensions sit on layers; "Tools > Layer Settings > Display Options"; "Disp" column; layer "Dimensions, Automatic" | https://www.chiefarchitect.com/support/article/KB-03183/understanding-layers.html | snippet only |
| SketchUp | "Dimension" tool; AR viewer: hide or delete "all dimensions" | https://help.sketchup.com/en/sketchup/adding-text-labels-and-dimensions-model | snippet only |
| Autodesk Revit | not checked | | not confirmed |

## 6. A line that divides rooms where there is no wall

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Autodesk Revit | "Room Separation Line" (Architecture > Room & Area); "room-bounding" | https://help.autodesk.com/cloudhelp/2016/ENU/Revit-Model/files/GUID-6B8BDC71-D0A4-4ABA-8561-34F7AD6BAB55.htm | confirmed |
| Chief Architect | "Room Divider" (Build > Wall > Room Divider): "can be used to define rooms without creating a physical wall" | https://www.chiefarchitect.com/support/category/13/rooms.html | snippet only |
| AutoCAD Architecture | "Space Separator" | https://help.autodesk.com/cloudhelp/2015/ENU/AutoCAD-Architecture/files/GUID-255A6943-FEBF-4B1C-ACFA-56AF82A265EB.htm | snippet only |

## 7. Size of the interface's text

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Bluebeam Revu | no interface text-size setting found; "Resolution" under Advanced > 2D Rendering (display calibration, 96 ppi default); markup "font size" | https://support.bluebeam.com/revu/how-to/calibrate-display-scale.html | snippet only |
| Chief Architect | "Preferences > Appearance > Minimum Display Size"; "Character Height" for plan text; no interface font setting found | https://www.chiefarchitect.com/support/article/KB-00183/adjusting-the-font-size-of-text.html | snippet only |
| Others | none seen | | not confirmed |

Result: no maker's page was seen that names an interface text-size control. "Text size" and "Font size" are not confirmed as the word.

## 8. What the price leaves out, and what it includes

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Procore (bid form) | "Include/Exclude" option on a bid line; bidder "exclusions" (each limited to 140 characters); "Adjustments" | https://support.procore.com/faq/what-is-the-adjustments-section-on-a-bid-form-in-the-bid-room | snippet only |
| Procore Estimating | "Include Alternates in Estimate Total" | https://support.procore.com/tc/procore/Legacy/Release_Documentation_Archives/2021/Procore_Estimating%3A_Include_or_Exclude_Alternates_from_Primary_Bid_Total | snippet only |
| Buildertrend | no Exclusions page found | | not confirmed |
| CoConstruct | no exclusions page found | | not confirmed |

## 9. Alternate versions of part of a job

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Sage Estimating | "alternates" ("About using alternates") | https://help-sageestimating.na.sage.com/en-us/25_1/Content/alternates/About%20alternates.htm | snippet only |
| Trimble (Viewpoint) Estimating | "Alternates tab" | https://help.trimble.com/doc/viewpoint-estimating/viewpoint-estimating/estimating/estimating/estimating-tasks/alternates-tab | snippet only |
| Procore | "Alternates" (bid room, estimating) | see item 8 | snippet only |
| Autodesk Revit | "Design Options"; "Design Option Set"; "primary option"; "secondary option"; "Make Primary" | https://help.autodesk.com/cloudhelp/2017/ENU/Revit-Model/files/GUID-AB630DF7-1BC2-46E6-B2B8-172C6919A48F.htm | snippet only |
| Buildertrend | groups marked "optional"; "Selections"; "allowance" | https://buildertrend.com/help-article/advanced-estimate-overview/ | snippet only |
| CoConstruct | selection "options"; "allowances"; "Predefined Choices" | https://www.coconstruct.com/learn-construction-software/creating-an-estimate | snippet only |

## 10. One catalog item opened alone and edited

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Autodesk Revit | "Family Editor"; "Type Selector" | https://help.autodesk.com/cloudhelp/2016/ENU/Revit-Model/files/GUID-B3C148AE-54E9-44E9-A48F-BAA905C8DB1C.htm | snippet only |
| Graphisoft Archicad | "Open and Edit Library Part"; "Object Tool Settings" | https://helpcenter.graphisoft.com/user-guide/88773/ | snippet only |
| Chief Architect | open the object with the edit button; "Specification" dialog | https://www.chiefarchitect.com/support/article/KB-00349/using-the-space-planning-tools.html | confirmed for "open a box to change its name, function..." only |
| Buildertrend | "Cost Catalog" item edit | https://buildertrend.com/help-article/linking-cost-catalog-items-to-takeoff-parts/ | snippet only |

## 11. The list of switches that turn kinds of things on and off

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Autodesk Revit | "Visibility/Graphics Overrides"; "Worksets" tab; "Design Options" tab | https://help.autodesk.com/cloudhelp/2024/ENU/Revit-GetStarted/files/GUID-FB8D0ABE-8521-4EA0-A47E-FF3DEBC403A5.htm | snippet only |
| Graphisoft Archicad | "Layer Settings" (Document > Layers); "Layer Combinations"; eye icons; "Quick Layers" | http://helpcenter.graphisoft.com/guides/archicad-18/archicad-18-int-reference-guide/user-interface-reference/dialog-boxes/layer-settings-dialog-box/ | snippet only |
| Chief Architect | "Layer Settings > Display Options"; "Disp" column; "Layer Hider" | https://www.chiefarchitect.com/support/article/KB-03183/understanding-layers.html | snippet only |
| Bluebeam Revu | "Layers" panel; not fetched | | not confirmed |

## 12. Comparing two versions side by side

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Bluebeam Revu | "Compare Documents" (Document menu); "Document A" / "Document B"; presets "Printed Documents (same printer)", "Scanned Documents"; "Overlay Pages" is the other tool | https://support.bluebeam.com/user-manual/menus/document/compare-documents.html | page fetched (settings labels read: "Auto-alignment", "Offset", "Include Markups"); the menu words "Compare Documents" are from the page title and a search summary |
| Chief Architect | summary lists "Compare Chief Architect to Home Designer" (a product chart, not a command) | | not confirmed as a command |

## Also: the status line, and the walk-through view

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Buildertrend (earlier survey) | "Activity Log" | earlier file | confirmed earlier |
| SketchUp | "Walk" tool; with "Position Camera" and "Look Around"; page title "Walking through a Model" | https://help.sketchup.com/en/sketchup/walking-through-model | confirmed |
| Autodesk Revit | "Walkthrough" (View tab, Create panel, 3D View drop-down) | https://help.autodesk.com/cloudhelp/2017/ENU/Revit-DocumentPresent/files/GUID-79898421-FFB9-44C3-8A06-1084B8A99DC5.htm | confirmed |
| Autodesk Navisworks | "Walk"; "Walk/Fly" drop-down | https://help.autodesk.com/cloudhelp/2023/ENU/Navisworks/files/GUID-963D180B-1D41-4930-83B6-E448092DA8D7.htm | snippet only |
| Status bar word | "Status Bar" not seen on any fetched maker page | | not confirmed |

## 13. How the view moves

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| SketchUp | "Orbit": "you move around, above, or below your model" (Camera > Orbit); "Pan" (Camera > Pan); "Look Around"; "Walk"; "Position Camera" | https://help.sketchup.com/en/sketchup/viewing-model ; https://help.sketchup.com/en/sketchup/walking-through-model | confirmed |
| Autodesk Navisworks | "Pan"; "Zoom"; "Orbit"; "Look"; "Walk"; "Fly" (Walk/Fly drop-down); wheels: "Full Navigation Wheels" | https://help.autodesk.com/cloudhelp/2016/ENU/Navisworks/files/GUID-B74CB2E3-EF2E-4170-8387-9B08A2D1EDBA.htm | snippet only |
| Autodesk Revit | "Zoom in Region"; "Zoom Out (2X)"; "Previous Pan/Zoom" | https://help.autodesk.com/cloudhelp/2022/ENU/Revit-DocumentPresent/files/GUID-A6EF8F77-302C-4E51-9296-6A7477A20989.htm | confirmed |

## 14. Seeing through walls as a display style

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| SketchUp | "X-Ray" ("make all faces transparent"); "Wireframe"; "Transparency" | https://help.sketchup.com/en/face-style | snippet only |
| Autodesk Revit | "Wireframe"; "Hidden Line"; "Shaded"; "Realistic"; "Transparent surfaces" / "Transparency"; no "Ghost" seen | https://help.autodesk.com/cloudhelp/2016/ENU/Revit-DocumentPresent/files/GUID-12C2D6B0-71ED-490E-9CC6-AD3C635F092B.htm | snippet only |
| Chief Architect | "Transparency" is an editing-handle setting only; nothing seen for walls | | not confirmed |

## 15. Turning a placed object

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Autodesk Revit | "Rotate" (Modify tab); "Angle"; Spacebar "rotates ... 90 degree increments" while placing; fabrication parts "Rotate 90 Degrees" | https://help.autodesk.com/view/RVT/2024/ENU/?guid=GUID-7783971E-9DEC-4BEF-BB57-A992C94745C4 | snippet only |
| Chief Architect | "Rotate" edit handle; no "Rotate 90" seen | https://cloud.chiefarchitect.com/1/pdf/documentation/chief-architect-x12-reference-manual.pdf | snippet only |
| SketchUp LayOut | "Rotate" among arrange tools | https://help.sketchup.com/en/layout/arranging-moving-rotating-and-scaling-entities | snippet only |

## 16. Sample or starter content shipped with the program

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Buildertrend Takeoff | "Starter Packages" (default assemblies; "duplicate" before editing); "Template"; "Excel Template" | https://buildertrend.com/help-article/creating-assemblies/ | snippet only |
| Sage Estimating | "Database Installer"; "sample databases"; "Set Default" | https://help-sageestimating.na.sage.com/en-us/23_1/Content/EstManConsole/Overview/SageEstimatingDatabaseSetupWindow/hidd_SageEstimatingDatabaseSetupWindow.htm | snippet only |
| Buildxact | "Manage templates"; its own templates may be copied | https://help.buildxact.com/en/articles/3038614-3-ways-to-create-a-template | snippet only |
| PlanSwift, STACK | not searched in this run | | not confirmed |

## 17. The manufacturer's one- or two-page product document

| Maker | Exact words on its screen | URL | Status |
|---|---|---|---|
| Procore | default submittal types: "Product Information", "Product Manual", "Sample", "Shop Drawing", "Specification"; "Product Data" is a recommended custom type | https://support.procore.com/products/online/user-guide/project-level/submittals/best-practices-submittals | snippet only |
| Autodesk Build | submittal "Type" list includes "Product Data", "Shop Drawing", "Samples" | https://help.autodesk.com/cloudhelp/ENU/Build-Submittals/files/admin-submittals/Submittal_Types.html | snippet only |
| Rheem (manufacturer) | "Specification Sheet" under "Documentation" on a product page; PDFs titled "Spec Sheet" | https://www.rheem.com/professionals/residential-water-heating/product-documentation/ | snippet only |
| Kohler (manufacturer) | "Specifications Sheet" and "Installation & Service Parts Guides"; hub "Technical Specs" | https://www.kohler.com/en/for-professionals/technical-specifications | snippet only |
| Andersen (manufacturer) | "Product Details" documents; "Product Guides"; "Technical Documents" | https://www.andersenwindows.com/for-professionals/documents/product-details | snippet only |
| Carrier (manufacturer) | "Documents" heading on product page; "Product Specifications"; PDFs called "product data" on the packaged-system page | https://www.carrier.com/us/en/residential/combined-heating-cooling/48nl/ | snippet only |

## The word, by count

Count is of makers whose page named the word, split as confirmed (page fetched) / snippet only.

| # | Thing | Word most makers use | Confirmed / snippet only |
|---|---|---|---|
| 1 | Put a catalog object in | Place ("Place a Component", "Placing an Object"; click to place) | 0 / 3 |
| 2 | Panel kept open, put away | Dock / Close (Revit); Pin (SketchUp trays); Auto-hide only in AutoCAD | 0 / 3 |
| 3 | Show the whole model | Zoom (to) Fit / Zoom Extents; Fit Page for drawings; Fill Window (Chief) | 3 / 2 |
| 4 | Line things up | Align | 0 / 4 |
| 5 | Dimensions switch | Not settled: a layer's "Display" (Chief); Dimension tool | 0 / 2 |
| 6 | Divide rooms, no wall | Room Separation Line (Revit); Room Divider (Chief); Space Separator (ACA) | 1 / 2 |
| 7 | Interface text size | No maker word found | not confirmed |
| 8 | Left out of the price | Exclusions (Procore bid form); Include/Exclude | 0 / 1 |
| 9 | Alternate versions | Alternates (Sage, Trimble, Procore); Design Options (Revit); Options (Buildertrend, CoConstruct) | 0 / 6 |
| 10 | One item opened alone | Family Editor (Revit); Open and Edit Library Part (Archicad) | 0 / 3 |
| 11 | Kinds on and off | Layers (Archicad, Chief); Visibility/Graphics (Revit) | 0 / 3 |
| 12 | Compare two versions | Compare (Compare Documents) | 0 / 1 (page fetched, label from title) |
| 13 | How the view moves | Orbit, Pan, Zoom, Look Around, Walk, Fly | 2 / 1 |
| 14 | Seeing through | X-Ray (SketchUp); Wireframe; Transparency (Revit) | 0 / 2 |
| 15 | Quarter turn | Rotate (no maker seen writing "Rotate 90" for general objects; Revit fabrication parts only) | 0 / 3 |
| 16 | Starter content | Template; Starter Packages (Buildertrend); sample databases (Sage) | 0 / 3 |
| 17 | Product document | Spec Sheet / Specification Sheet (Rheem, Kohler); Product Data (Procore, Autodesk Build) | 0 / 6 |

FINISHED
