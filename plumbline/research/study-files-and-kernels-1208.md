# Study: files each seat is handed, and the kernels that read them (call 301, F0), 2026-12-08

Worker's report for the lead. Written as it went. Every claim about a product carries the URL opened; "not opened" says so. Scratch work: `/tmp/claude-0/-home-user-roofnerd/ca6a484f-c0e5-523e-99ce-c9d574b09f03/scratchpad/301F0/` (sources and results kept; target and venv removed at the end).

Read today by BuildOS (from `crates/files/src/kind.rs`, line 126): pdf, png, jpg/jpeg, tif/tiff, dxf, ply, las, laz, e57, ifc, csv, xlsx, json (the job).

## Part C: the trial (written first, as it ran)

### C1. The parts, made by build123d run beside (Python venv in scratch)

build123d 0.14.0 with `cadquery-ocp-novtk` 8.0.1.1.0 installed by pip into a venv in scratch (781 MB). Script: `scratchpad/301F0/py/make_parts.py`; figures written by build123d itself to `scratchpad/301F0/parts/true_figures.txt`:

| part | bounding box (mm) | volume (mm3), build123d | faces |
|---|---|---|---|
| box | 0..600, 0..500, 0..850 | 255,000,000.000 | 6 planes |
| box_hole (100 dia through the 850 height, centred) | same | 248,324,115.611 | 7 (plane, cylinder) |
| hinge_leaf (plate 100 x 40 x 3, 10 dia knuckle barrel along the long edge, three 90-degree countersunk holes 5 dia / 10 head) | 0..100, -5..40, -3.5..6.5 | 18,003.731 | 12 (plane, cylinder, cone) |
| box_hole_offcentre (80 dia at x 150, y 120) | same as box | 250,727,433.991 | 7 |

**The brief's hand figure for the hole is off by 5 mm3.** pi x 50^2 x 850 = 2,125,000 pi = 6,675,884.39 mm3; 255,000,000 - 6,675,884.39 = **248,324,115.61**, not 248,324,121. build123d agrees to the third decimal. Off-centre by hand: 255,000,000 - pi x 40^2 x 850 = 250,727,433.99; build123d agrees.

To find where readers break, six more parts were made the same way (`py/isolate.py`, `py/isolate2.py`): the plate with the barrel only; the plate with countersinks only; the plate with plain holes; a 10 dia x 100 round bar; a half round bar (arcs that are not whole circles); a round bar with a flat (y 2 to 5 kept: true width 2 x sqrt(25 - 4) = 9.165 mm); a 600 x 500 x 850 box with its four upright edges rounded 20 mm (a cabinet-like part, volume 254,708,141.502).

### C2. truck (crates.io: truck-stepio 0.3.0, truck-meshalgo 0.4.0, truck-modeling 0.6.0, truck-shapeops 0.4.0, all released 2024-09-20; Apache-2.0 in each Cargo.toml)

Read with `Table::from_step`, each shell `to_compressed_shell`, `robust_triangulation(tol)`, joined; volume by signed tetrahedra; tolerances 1, 0.1, 0.01 mm. Source: `scratchpad/301F0/trial/src/main.rs`.

| file | read | bounding box to 0.01 mm | volume diff at tol 1 / 0.1 / 0.01 | triangles at 0.01 | time at 0.01 |
|---|---|---|---|---|---|
| box | yes | yes | 0 / 0 / 0 | 12 | 0.002 s |
| box_hole | yes | yes | +0.069% / +0.0071% / +0.0007% | 648 | 0.025 s |
| box_hole_offcentre | yes | yes | +0.049% / +0.0055% / +0.0006% | 580 | 0.018 s |
| round bar | yes | yes at 0.01 (4.9901 against 5) | -24% / -2.6% / -0.26% | 196 | 0.002 s |
| **hinge_leaf** | **no: never returns** | - | - | - | - |
| **plate with barrel** | **no: never returns** | - | - | - | - |
| plate with countersinks | yes | yes | (+0.8% at 1, +0.09% at 0.1 against build123d's 11,626.936) | 264 at 0.1 | 0.007 s |
| **half round bar** | **wrong, no error** | x right, but volume 40 against 3,927 | **-99%** | 20 | |
| **bar with a flat** | **wrong, no error** | **no: x -5..5, true -4.58..4.58** | -31% / -3.0% | 32 | |
| **rounded-corner box** | **no: never returns** | - | - | - | - |

**The hinge fails, and how.** `robust_triangulation(1.0)` on the hinge grew memory without end: the first run took the machine's whole 16 GB and the kernel killed a process for lack of memory (it may not have been mine; no window run held the lock at that time). Rerun under `ulimit -v 3000000`: `memory allocation of 805306368 bytes failed`, abort, exit 134. Every one of its 12 faces tessellated alone fails the same way (robust and plain triangulation both), so the fault is in the shell's edges, not one face. Isolated: the countersinks read fine; the plate joined to the barrel fails; the rounded-corner box fails (`memory allocation of 201326592 bytes failed`). The parts that fail have edges that are arcs of a circle shorter than a whole turn lying on planes (OCCT writes their parameter curves as rational B-splines). The half bar and the bar with a flat do not hang but come out wrong and open (mesh condition `Oriented`, not `Closed`), with no error: the worst outcome for "flag, never fabricate". **truck-stepio 0.3.0 cannot be used for makers' models.** Its last release is from 2024-09-20; the GitHub repository has later commits (2026-12-08 per the earlier survey), not tried here.

ruststep (0.4.0, Apache-2.0) is what truck-stepio parses with; parsing was never the fault (every file parsed in under 5 ms). ruststep only parses; it has no tessellation, so it cannot be tried alone as a reader of solids. SolidCore: the crate `solidcore` 1.0.1 (Apache-2.0, crates.io) says tessellation "is not ported yet", and no `solidcore-step` crate is on crates.io (API: not found); not tried.

### C3. monstertruck (a 2026 fork of truck; crates.io 0.4.3, 2026-11-23; Apache-2.0 in monstertruck-io's Cargo.toml)

`monstertruck-io` (feature `step`), `-meshing`, `-modeling`, `-solid`, `-topology`, `-mesh`, all 0.4.3. Its README (https://crates.io/api/v1/crates/monstertruck-io/0.4.3/readme): "step is monstertruck's own reader and writer, moved here from the retired monstertruck-step crate ... is measured against a corpus, routes analytic surfaces onto closed forms ... and reports what a file lost." monstertruck-meshing's README: "Forked from truck-meshalgo v0.4.0 by ricosjp." Same API as truck with small changes (`from_step` returns `Result`). Source: `scratchpad/301F0/trial2/src/main.rs`.

| file | read | bounding box to 0.01 mm | volume diff at tol 1 / 0.1 / 0.01 | triangles at 0.01 | time at 0.01 (parse + mesh) |
|---|---|---|---|---|---|
| box | yes, closed | yes | 0 / 0 / 0 | 12 | 0.003 s |
| box_hole | yes, closed | yes | +0.018% / +0.012% / +0.0012% | 7,964 | 0.079 s |
| box_hole_offcentre | yes, closed | yes | +0.012% / +0.0085% / +0.0009% | 7,462 | 0.069 s |
| **hinge_leaf** | **yes, closed** | yes at 0.1 and 0.01 (z -3.4999..6.4999); no at 1 (-3.4569..6.4569: chord) | **-5.1% / -0.195% / -0.056%** | 18,846 | 0.202 s |
| plate with barrel | yes, closed | as hinge | -5.5% / -0.22% / -0.058% | 3,846 | 0.027 s |
| half round bar | yes, closed | yes | -10% / -0.46% / -0.14% | 2,146 | 0.016 s |
| bar with a flat | yes, closed | **yes** (x -4.5826..4.5826) | -15% / -0.65% / -0.13% | 1,998 | 0.012 s |
| rounded-corner box | yes, closed | yes | -0.011% / -0.0002% / -0.0002% | 8,100 | 0.051 s |
| round bar 10 dia | yes, closed | yes at 0.01 (4.9986) | -13% / -0.68% / -0.15% | 4,288 | 0.047 s |

Every file read, every mesh closed, every bounding box within 0.01 mm at a tolerance of 0.1 mm or finer. The volume shortfall on small round parts at 0.01 mm (0.06% to 0.15%) is what chords inside a 5 mm radius give; it falls with the tolerance and is not a reading fault. At 1 mm the hinge is 5% light: a 1 mm tolerance is too coarse for hardware and right for a cabinet. A tolerance tied to the part's size (the example uses diameter x 0.001) is the sane default.

### C4. A solid cut in Rust with no outside tool (box 600 x 500 x 850 minus a cylinder standing 10 mm past the box at each end, so no face of the one lies on a face of the other)

| kernel, call | shape tolerance | centred cut (true 248,324,115.61) | off-centre cut (true 250,727,433.99) | time of the cut |
|---|---|---|---|---|
| truck-shapeops 0.4.0 `and(box, not cylinder)` | 0.05 | closed; +0.029% / +0.0029% / +0.0005% at mesh tol 1 / 0.1 / 0.01 | closed; +0.020% / +0.0037% / +0.0003% | 1.7 s / 1.4 s |
| monstertruck-solid 0.4.3 `difference(box, cylinder)` | 0.05 | **failed**: `InvalidOutputShell { operation: "and", source: NotClosedShell }` | **failed**, same | 0.75 s |
| monstertruck-solid 0.4.3 `difference` | 0.01 | closed; +0.0011% at mesh tol 0.1 | closed; +0.0007% at mesh tol 0.1 | 2.6 s / 2.5 s |

Both kernels cut a hole straight and off-centre and the volume comes to the hand figure within what the mesh tolerance gives. monstertruck's cut depends on the shape tolerance (fails at 0.05, holds at 0.01) and says so with an error rather than a wrong solid. A cut of 1.4 to 2.6 s for one hole is slow for a window that moves things live; it is fine for making an item once. csgrs: not tried (disk fell below the 3.5 GB line, see C5).

### C5. What linking costs (4 cores, release, `strip = true`)

| | truck 0.3/0.4/0.6 set | monstertruck 0.4.3 set | empty `fn main(){}` |
|---|---|---|---|
| clean build | 49.4 s | about 59 s (52 s to a compile error in my main, 7 s after) | 0.1 s |
| stripped binary | 3,250,576 bytes | 4,606,560 bytes | 337,672 bytes |
| added | +2.9 MB | +4.3 MB | |
| crates in Cargo.lock (with build-only and proc-macros) | 135 | 132 | 0 |
| crates in the normal tree | 100 | 96 | |
| target folder | 345 MB | 351 MB | |

Licences (`cargo tree --prefix none --format "{p} {l}" | sort -u`): every crate in both trees is MIT, Apache-2.0, BSD-2-Clause, Zlib, BSL-1.0, or an OR of those with Unlicense or 0BSD; unicode-ident is "(MIT OR Apache-2.0) AND Unicode-3.0". **No crate off the permitted list** (those offering Unlicense all offer MIT beside it). The lists are in `scratchpad/301F0/out/tree_truck.txt` and `tree_mt.txt`. Both trees carry crates that "will be rejected by a future version of Rust" (truck: nom 3.2.1, quick-xml 0.22.0; monstertruck: proc-macro-error2 2.0.1).

Disk: free space fell from 6.2 GB to 3.0 GB during the work (my peak was about 1.5 GB: venv 807 MB, two targets 700 MB; the rest was other work on the machine), so building stopped there as the brief says.

## Part A: what files each seat is handed

Method: searches and page fetches on 2026-12-08/09. "Opened" means the page was fetched and read (the fetch returns an answer drawn from the page). "Not opened" means only a search snippet was seen; what the snippet said is given. Several makers' and aggregators' pages refused the fetch (403/503): those are said.

### A1. Makers' download pages (product models)

| product kind | maker page | formats it offers | opened? |
|---|---|---|---|
| kitchen appliances (range, refrigerator) | https://products.geappliances.com/appliance/gea-support-search-content?contentId=17025 | DWG, 2D and 3D: "AutoCAD files of appliances are available in DWG format". "We are not able to provide this information in alternate formats such as BIM or Revit (.rvt) files." | opened |
| premium appliances (refrigeration, cooking) | https://www.subzero-wolf.com/assistance/answers/cad-file-drawings | "Available file formats include: 3DS, DWG, DXF, GSM, MAX, OBJ, RFA, and SKP." "Other file formats are not available." | opened |
| windows and doors | https://www.andersenwindows.com/for-professionals/architect/architectural-tools/ | "3D - Revit" (a .zip of Revit files), "2D - Detail File" as PDF, CSI guide spec as .docx; 2D elevation column format not named | opened |
| windows and doors | https://pella.com/professionals/downloads/ | snippet: DWG cross-sections, Revit in zips, SketchUp in zips; the page came back empty | not opened (empty) |
| HVAC (packaged and split, light commercial) | https://www.carrier.com/us/en/commercial/software/revit-3d-templates/revit-configurator/ | Revit models and .rfa families "authored in Revit version 2016" with type-catalog text files; residential furnaces not mentioned | opened |
| HVAC | https://www.trane.com/commercial/north-america/us/en/resources/bim-and-selection-tools.html | snippet: "download BIM-Revit or CAD drawings", commercial; residential not named | not opened |
| water heaters (tankless) | https://www.rheem.com/about/news-releases/rheem-tankless-water-heaters-now-available-as-autodesk®-revit®-bim-objects/ | "Rheem Tankless Revit model files are available for download free of charge" (release of 2013-01-18; may be stale) | opened |
| plumbing fixtures | https://assist.kohler.com/en/other-products/Cutout-Templates | "2D and 3D CAD files of KOHLER products"; formats not named. Kohler's architect page (https://www.kohler.com/en/for-professionals/architect-designer-resources) returned 503 | opened (formats not named) |
| lighting | https://www.cooperlighting.com/global/revit-files | "We provide native Autodesk Revit® files", plus IES photometric files; DWG not mentioned. Acuity (Lithonia) https://acuitybrands.com/bim returned 403 | opened |
| framing connectors (framer, engineer) | https://seblog.strongtie.com/?p=4186 | "PDF, IFC ..., SAT ... and STL ..., along with our previous DWG, DXF and RFA (Revit) file formats" | opened |
| cabinet hardware (hinges, for the cabinet shop) | https://www.blum.com/eu/en/landingpages/services/pro-ds/ | snippet: partner data service lists 3D as DAE, DWG, GLB, SAT, SKP, STEP, STL, WRL, X_T, behind credentials; public pages say "all the usual formats" | not opened |
| cabinets | https://www.2020spaces.com/customers/wellborn-forest-products/ | snippet: cabinet makers publish catalogs for 2020 Design (a closed catalog inside that program), not model files | not opened |
| doors (fiberglass entry) | https://www.arcat.com/content-type/cad/openings-08/fiberglass-doors-081613 | snippet: DWG or PDF via an aggregator; aggregator's key "RFA / RVT ..., SKP ..., DWG / IFC / GLB"; arcat.com refused the fetch (403) | not opened |

Count over the eight opened maker pages (GE, Sub-Zero, Andersen, Carrier, Rheem, Kohler, Cooper, Simpson): Revit (RVT/RFA) 6; DWG 3; DXF 2; PDF 2; SKP 1; OBJ 1; 3DS 1; IFC 1; STL 1; SAT 1; GSM/MAX 1; IES 1; **STEP 0; glTF 0.** Kohler named no format. **STEP is not what residential building-product makers publish**; it appears only where hardware makers serve machine shops (Blum, not opened). The maker's model a builder is most often handed is a Revit family, then DWG.

### A2. What each seat is handed and hands on

| seat | is handed | hands on | sources |
|---|---|---|---|
| estimator | PDF plan sets (vector and scanned), sometimes TIFF and DWG; supplier price lists | estimate (xlsx/PDF) | PlanSwift supports PDF, DWG, DXF, JPG, TIFF/TIF, PLN (search snippet of https://help.constructconnect.com/takeoff-and-estimating-frequently-asked-questions-244/planswift-supported-image-file-types-1908, not opened; the list page https://constructconnect-help.atlassian.net/wiki/x/FID5jQ came back empty); "only PDF and TIF files can use PlanSwift's built-in Scales" (same snippet) |
| general builder | PDF sets; the designer's model (IFC or native); makers' cut sheets (PDF) | PDF sets and schedules to trades; estimate | Revit "supports ... IFC4, IFC2x3, and IFC2x2" for export (https://help.autodesk.com/cloudhelp/2026/ENU/Revit-DocumentPresent/files/GUID-6708CFD6-0AD7-461F-ADE8-6527423EC895.htm, opened) |
| architect / designer | makers' RFA, DWG, SKP; surveys as DWG/PDF | PDF sets, DWG, IFC; SketchUp users: SKP, plus DWG/DXF, IFC, glTF, STL, OBJ, 3DS, COLLADA (page sidebar names an article for each) | https://help.sketchup.com/en/sketchup/importing-and-exporting-cad-files (opened); Chief Architect exports plan and 3D views as DWG/DXF and wall framing as .EZF (snippet from https://www.chiefarchitect.com/support/article/KB-00013/converting-plan-files-to-dwg-or-dxf.html, not opened) |
| structural engineer | architect's PDF/DWG/IFC; truss layouts | PDF calculations and drawings; connector RFA/DWG from makers | Simpson page above; Sapphire member data to ForteWEB by an export file (snippet; https://www.techsupport.weyerhaeuser.com/hc/en-us/articles/217981948 refused, 403) |
| electrician | PDF plans (lighting and power sheets) | bid; lighting maker IES and RFA go the other way to the designer | electrical estimating makers' pages did not name file types (search; McCormick https://www.mccormicksys.com not opened in detail). Cooper page above for IES/Revit |
| plumber | PDF plans; fixture cut sheets (PDF) | bid; fixture RFA/DWG are the designer's | Kohler page above |
| HVAC contractor | PDF or DWG/DXF floor plans for load calculation | Manual J/S/D reports (PDF), duct layout | Wrightsoft: PDF import into Right-Draw (2011), DWG/DXF import (2007) (snippets from https://www.wrightsoft.com/faq/; https://wrightsoft.com/product/right-draw opened but names no formats) |
| framer / truss supplier | PDF/DWG plans | truss layouts as PDF, DWG, DXF, IFC (and native .MMDL, MXF) | snippet of an Autodesk forum reply: "Sapphire program will save layout files to DWG, DXF, ETP, IFC, MXF, PDF, and TBK" (https://forums.autodesk.com/t5/revit-structure-forum/mitek-sapphire-to-revit/td-p/7070028, refused 403: not opened) |
| cabinet / millwork shop | plans (PDF/DWG), designer's layout | shop drawings PDF; DXF to CNC; catalogs in 2020 Design | forum snippets only (Cabinet Vision exports DXF: https://forums.sketchup.com/t/export-cabinetvision-file-into-sketchup-or-import-cabinetvision-file-into-sketchup/74007, not opened) |
| countertop fabricator | site template from a laser templator as DXF | DXF to saw/CNC, layout on slab | snippet: "This unit provides field measurements in .dxf format" (Stone World, https://www.stoneworld.com/articles/84913-digital-templating-roundup, not opened; the article opened at .../91535 names no format); Prodim brochure snippet "export DXF CAD-files" (not opened) |
| homeowner | PDF sets, renderings (images), sometimes a link to a viewer | nothing technical | no page opened; reading: a homeowner needs a file that opens without the program (PDF; a 3D file a phone or browser opens, glTF/GLB or USDZ: not sourced here) |

Free converter a user can run (DWG): ODA File Converter, "For converting between different versions of .dwg and .dxf", Linux x64, macOS, Windows builds (https://www.opendesign.com/guestfiles/oda_file_converter, opened; the page does not state its price).

### A3. The table

| format | who hands it to whom | how common (opened pages offering it, of 8 makers + software pages) | read by BuildOS today | open or closed |
|---|---|---|---|---|
| PDF | designer to builder, estimator, every trade; makers' sheets | universal; 2 of 8 makers as a download type, every takeoff program reads it | yes | open (ISO 32000) |
| PNG / JPEG / TIFF | scans, aerials; TIFF in takeoff | common in takeoff (PlanSwift) | yes | open |
| DWG | designer to trades; makers (GE, Sub-Zero, Simpson; Pella and Arcat by snippet) | 3 of 8 makers; most design programs write it | **no** | closed (Autodesk; reverse-engineered by ODA) |
| DXF | trades' shop and CNC (countertops, cabinets); makers (Sub-Zero, Simpson) | 2 of 8 makers; countertop templators | yes | published by Autodesk, open to read |
| RVT / RFA (Revit) | makers to designer; designer to builder | **6 of 8 makers**, the most common maker model | **no** | closed |
| SKP (SketchUp) | makers to designers; designer to builder | 1 of 8 (Sub-Zero; Pella by snippet) | **no** | closed |
| IFC | designer, truss supplier, connector maker to builder | 1 of 8 makers; Revit, SketchUp, Sapphire write it | yes | open (ISO 16739) |
| STEP (AP203/214/242) | hardware makers to shops | **0 of 8** opened; Blum by snippet | **no** | open (ISO 10303) |
| glTF / GLB | viewers, web; aggregators | 0 of 8 opened; SketchUp names it; Arcat and Blum by snippet | **no** | open (Khronos, ISO/IEC 12113) |
| OBJ | makers for rendering | 1 of 8 (Sub-Zero) | **no** | open (de facto) |
| 3DS / MAX | makers for rendering | 1 of 8 (Sub-Zero) | **no** | closed (3DS de facto known) |
| STL | connector maker; 3D printing | 1 of 8 (Simpson) | **no** | open (de facto) |
| SAT (ACIS) | connector maker | 1 of 8 (Simpson) | **no** | closed (Spatial) |
| COLLADA (DAE) | SketchUp, hardware (snippet) | 0 of 8 opened | **no** | open (Khronos) |
| 3MF | 3D printing | 0 of 8 | **no** | open (3MF Consortium) |
| BCF | clash issues between BIM programs | no maker; coordination programs | **no** | open (buildingSMART; its page refused the fetch) |
| IES | lighting makers to designers | 1 of 8 (Cooper) | **no** | open (IES LM-63) |
| CSV / XLSX | suppliers' price lists, estimates | universal | yes | open |
| PLY / LAS / LAZ / E57 | scanners | (not studied here) | yes | open |

## Part B: which permissive Rust crate reads and writes each format not read today

Versions, dates and licences are from the crates.io API for the newest version (its licence field is the one in that version's Cargo.toml; for the truck and monstertruck crates and ruststep the Cargo.toml in `~/.cargo/registry/src` was read as well). "Pure Rust" is from the crate's own README where it says so; otherwise "not checked". Downloads are the crates.io total, a rough sign of use. Young crates (first release in 2026, under a few thousand downloads) are named as such.

| format | crate | version, date | licence | reads / writes | pure Rust | note |
|---|---|---|---|---|---|---|
| STEP | **monstertruck-io** (feature `step`) | 0.4.3, 2026-11-23 | Apache-2.0 | read and write into a B-rep | yes (its tree has no -sys crate and no `cc`) | **passed every trial file** (Part C) |
| STEP | truck-stepio | 0.3.0, 2024-09-20 | Apache-2.0 | read and write | no: the truck set pulls `lzma-sys` (C liblzma, MIT/Apache-2.0) | **hangs or returns wrong solids** on partial arcs (Part C) |
| STEP | step-io | 0.4.0, 2026-11-26 | MIT OR Apache-2.0 | reads every AP into B-rep entities; writes AP242 | not checked | README: "Experimental"; gives faces and curves, no tessellation; not tried |
| STEP | cadmpeg-codec-step | 0.7.0, 2026-12-05 | Apache-2.0 | read and write AP203/214/242 into its own IR, reports losses | not checked | monstertruck's README says it dropped a whole solid on one file (cadmpeg#79); not tried |
| STEP (parse only) | ruststep | 0.4.0, 2024-09-20 | Apache-2.0 | parse Part 21 | yes | README (earlier survey): "DO NOT USE FOR PRODUCT" |
| glTF / GLB | gltf | 1.4.1, 2024-05-10 | MIT OR Apache-2.0 | read; write through its `gltf-json` types | yes | 13 M downloads |
| glTF + 60 formats | polysmelt | 0.24.1, 2026-12-07 | **"MIT-0 AND MIT"** | reads FBX, USD, COLLADA, OBJ, 3DS and more into glTF; writes GLB, FBX | yes (README) | MIT-0 is not on the permitted list as written; lead's call; young (1,985 downloads) |
| OBJ | tobj | 4.0.5, 2026-08-02 | MIT | read | not checked | 3.6 M downloads |
| OBJ | obj | 0.10.2, 2020-11-30 | Apache-2.0 | read and write | not checked | old |
| STL | stl_io | 0.11.1, 2026-12-03 | MIT | read and write | not checked | 6 M downloads |
| 3MF | threemf | 0.8.1, 2026-10-20 | 0BSD | read and write | not checked | |
| 3MF | lib3mf | 0.1.7, 2026-10-23 | MIT | read and write | yes (description) | young |
| COLLADA | dae-parser | 0.11.0, 2024-10-04 | MIT OR Apache-2.0 | read and write | not checked | 1 M downloads |
| COLLADA | collada | 0.17.0, 2025-12-06 | MIT | read | not checked | |
| OBJ/STL/DAE | mesh-loader | 0.1.13, 2024-10-15 | Apache-2.0 | read | not checked | |
| OBJ/glTF/STL/3MF | three-d-asset | 0.10.0, 2026-04-17 | MIT | read; writes 3MF | not checked | |
| 3DS | none found by name on crates.io except inside polysmelt | | | | | convert: makers who offer 3DS also offer OBJ (Sub-Zero) |
| DWG | cadkit-dwg | 0.5.7, 2026-12-07 | MIT OR Apache-2.0 | **read only**, R14 to 2018; "entity coverage is still growing"; "There is no DWG writer" | not checked | first release 2026-10-01, 9,548 downloads |
| DWG | cadrender-dwg | 0.2.0, 2026-11-16 | MIT OR Apache-2.0 | read, R2004 to R2018 | yes (description) | 156 downloads |
| DWG | acadrust | 0.6.9, 2026-12-01 | **MPL-2.0** | read and write DXF and DWG | yes (description) | not linkable |
| DWG | behin-dwg | 0.1.0, 2026-11-28 | **GPL-3.0-or-later** | read and write | | not linkable |
| DWG (convert) | ODA File Converter, run by the user | | closed, free to download (price not stated on the page) | DWG to DXF | | https://www.opendesign.com/guestfiles/oda_file_converter (opened); BuildOS reads DXF today |
| RVT / RFA | rvt (rvt-rs) | 0.28.0, 2026-12-06 | Apache-2.0 | reads "metadata, preview images and embedded schema"; elements and geometry by Revit release: "Opening a file and reading its metadata does not mean its elements or geometry can be recovered, and every export comes with diagnostics" | not checked | first release 2026-09-27; worth a trial on a maker's RFA before any claim |
| RVT / RFA (convert) | Revit itself exports IFC4, IFC2x3, IFC2x2 | | closed | | | https://help.autodesk.com/cloudhelp/2026/ENU/Revit-DocumentPresent/files/GUID-6708CFD6-0AD7-461F-ADE8-6527423EC895.htm (opened). A builder without Revit cannot convert; the designer can |
| SKP | openskp 0.5.0 / skpwright 0.6.1 (and their -cli) | 2026-10-11 / 2026-11-16 | **GPL-3.0-only** | read and write | clean-room | **no permissive reader**; their command-line tools may be run beside; or the SketchUp user exports IFC, glTF, OBJ, DAE, STL (https://help.sketchup.com/en/sketchup/importing-and-exporting-cad-files, opened, sidebar) |
| BCF | zumen-bcf | 0.5.0, 2026-11-29 | MIT OR Apache-2.0 | read and write BCF 2.1 and 3.0 bcfzip | not checked | 88 downloads, README not published (crates.io returned NoSuchKey); not trustworthy yet |
| BCF | openbim-bcf, axioval-bcf | 0.7.2 / 0.10.0 | **AGPL-3.0-or-later OR commercial** | read and write | | not linkable |
| BCF (own writer) | a BCF file is a zip of XML (markup, viewpoint, PNG snapshot) | | | | | with `zip` and `quick-xml` (both permissive, both already common) a writer is small; buildingSMART's page refused the fetch (403), so the schema was not read here |

### B2. Solid cutting (booleans) and modelling kernels

| crate(s) | version, date | licence | kind | cut | fillet/chamfer | revolve | sweep | tessellate | state |
|---|---|---|---|---|---|---|---|---|---|
| truck (truck-modeling, -shapeops, -meshalgo, -topology, -polymesh, -geometry, -stepio) | 0.6.0/0.4.0/0.3.0, 2024-09-20 | Apache-2.0 | exact B-rep, NURBS | yes (`and`, `or`; minus = `and` with `not`): **held on both trial cuts** | no crate for it in this release | yes (`rsweep`) | yes (`tsweep`) | yes | no crates.io release for two years; repository active (survey) |
| monstertruck (-modeling, -solid, -fillet, -meshing, -healing, -io) | 0.4.3, 2026-11-23 | Apache-2.0 | fork of truck, exact B-rep | yes (`and`, `or`, `difference`, `plane_cut`): held at shape tol 0.01, **failed with an error at 0.05** | yes (`monstertruck-fillet`, "rolling-ball fillet") | yes (`revolve`) | yes (`extrude`, `multi_sweep`) | yes | active; one fork's author (virtualritz) |
| solidcore | 1.0.1, 2026-10-30 | Apache-2.0 | exact B-rep, Rust port of SMLib | "booleans" ported | "fillets and chamfers" ported | (primitives, sweeps) | "sweeps" ported | **"tessellation ... not ported yet"** | young; 2,102 downloads; no STEP crate on crates.io |
| csgrs | 0.20.1, 2025-07-24 | MIT | mesh CSG by BSP trees | yes (union, difference, intersection, xor) | no (mesh) | extrude/revolve of 2D shapes (README: OpenSCAD-like) | | it is a mesh | not tried (disk) |
| manifold-rust | 0.19.6, 2026-11-22 | Apache-2.0 | **pure-Rust port** of Manifold (C++ v3.5.4), mesh booleans | yes; "exact on clean geometry, robust on real-world geometry"; swept over Thingi10K with 0 NotClosed failures (its README) | no (mesh) | via constructors and cross-sections | extrusion | it is a mesh | 328 k downloads; the strongest mesh option |
| manifold-csg / manifold3d | 0.4.2, 2026-11-13 | Apache-2.0 OR MIT | **bindings to the C++ library** (manifold-csg-sys builds C++) | yes | no | | | | not pure Rust |
| manifold-rs | 0.7.0, 2026-02-24 | MIT OR Apache-2.0 | wrapper for C++ manifold | yes | | | | | not pure Rust |
| arris | 0.13.0, 2026-12-03 | MIT OR Apache-2.0 | B-rep, "booleans with provenance, blends", STEP AP214 in arris-io | yes (claimed) | blends (claimed) | | sweeps (arris-ops) | arris-mesh | first release 2026-09; 1,279 downloads; not tried |
| cadr | 0.6.3, 2026-12-08 | Apache-2.0 | B-rep, NURBS | (claimed) | | | | | first release 2026-12-04; too young |
| polystrata-3d | 0.1.0, 2026-10-22 | MIT | planar B-rep booleans only | planar only | | | | | 18 downloads |
| BREP_kernel and family | 0.36.0, 2026-12-04 | **"non-standard"** | B-rep | | | | | | licence not usable as listed |
| axiolid-brep-boolean | 0.1.15 | **MPL-2.0 OR commercial** | exact B-rep booleans | | | | | | not linkable |
| curvo | 0.3.3, 2026-10-19 | MIT | NURBS curves and surfaces (no solids) | | | | | | a NURBS library, not a solid kernel |
| fornjot | | 0BSD | | | | | | | shut down (earlier survey) |

## Recommendation (the worker's; the lead decides)

1. STEP in: **monstertruck-io 0.4.3** with monstertruck-meshing, not truck-stepio 0.3.0. It read all nine trial files closed and to size; truck hung on the hinge and on a rounded box, and silently returned wrong, open solids for a half bar and a bar with a flat.
2. Solid cuts: **monstertruck-solid** for exact cuts of an item's shape (with a tolerance near 0.01 mm and its error kept, never a silent fallback), and **manifold-rust** (pure-Rust Manifold port, Apache-2.0) as the mesh alternative to try next; truck-shapeops held both cuts but has no release in two years.
3. But STEP is the format residential makers publish least (0 of 8 pages opened). Revit families (6 of 8) and DWG (3 of 8) are what an estimator is handed. The `rvt` crate (Apache-2.0, 2026) and `cadkit-dwg` (MIT/Apache, 2026, read only) are the readers to try next, on a real maker's RFA and DWG, before F1's order is set; SKP has only GPL readers (run beside, or ask for the maker's OBJ/DWG).
4. What would stop me: monstertruck is one person's fork, three months old on crates.io, and its boolean failed at a 0.05 tolerance; a corpus of real makers' STEP files (not only build123d's) has not been run; cuts take 1.5 to 2.6 s each.
5. Cost is small: about +4.3 MB stripped, about a minute's clean build on 4 cores, 96 crates in the normal tree, every licence permitted.

## What was not done, or not opened

- csgrs and manifold-rust were not built or tried: free disk fell below 3.5 GB (to 3.0 GB) partly from other work on the machine, and building stopped there.
- monstertruck cuts at shape tolerances 0.5 and 2.0 were queued behind a window run's lock and stopped unrun when the work ended.
- truck's GitHub head (newer than its 2024 release) was not tried; step-io, cadmpeg-codec-step, arris, solidcore were not tried.
- No real maker's STEP, RFA or DWG file was read; all trial parts are made-up ones from build123d (OCCT writes them; another writer may differ).
- Pages that refused the fetch: Kohler architect page (503), Acuity BIM (403), Arcat (403), bimobject (403), buildingSMART BCF (403), Weyerhaeuser (403), the Autodesk forum thread on Sapphire (403); Pella's downloads page came back empty; PlanSwift's list page came back empty. Their contents above are search snippets and say so.
- The homeowner seat and the electrician's and plumber's software have no source opened that names file types.
- The first truck run on the hinge took all 16 GB of memory before a cap was set; the kernel killed a process, which may have been another program's. No window run held the lock at that moment (the lock appeared at 00:11, the kill was about 00:03).
- Disk: peak use by this work about 1.5 GB in scratch (venv 807 MB, two targets 345 MB and 351 MB) plus about 160 MB of downloaded crate sources in `~/.cargo/registry` (outside scratch, left there as cargo's cache). Targets and venv removed; sources, STEP files, scripts and results kept in `scratchpad/301F0/` (`parts/`, `py/`, `trial/`, `trial2/`, `out/`).
