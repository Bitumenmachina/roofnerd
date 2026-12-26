# Out of the window and into it: everything the command line has (`demos/outinw.sh`)

Contract 498X (call 498). Written before the change. The rule: "Everything
that can be written out can be written out from the window". Every row calls
the function the command line calls, in `crates/files`; the window writes and
reads nothing of its own that is new here.

## The table of every kind

"Has it" is the window before this contract.

### What goes out

| The command line's word | Has it | Row under Export | Head |
|---|---|---|---|
| `export estimate`, `.xlsx` | yes | Estimate (Excel) | (first) |
| `export supplier` | yes | Supplier report | (first) |
| `export subcontractor` | yes | Subcontractor report | (first) |
| `export ifc` | yes | IFC | (first) |
| `export estimate`, `.csv` | yes | Estimate (CSV) | Estimate |
| `export owner` | no | Proposal (PDF) | Estimate |
| `export pm` | yes | PM report | Reports |
| `export page --for` | no | Job page: asks who it is for; for a subcontractor, which division | Reports |
| `plan-set` | no | Plan set (PDF): asks the level | Model |
| `export dxf --level` | no | CAD drawing (DXF): asks the level | Model |
| `export gltf` | yes | 3D file | Model |
| `export bcf` | yes | Clash list | Model |
| `copy --for` | no | Job copy: asks who it is for | Model |
| `export vif` | yes | VIF list | Field |
| `export field-sheet` | no | Field sheet (Excel) | Field |
| `export subcontractor --division` (the bid request) | no | Bid request: asks the division | Bids |
| `export database` | no | Database (Excel) | Database |
| `export items` | yes | Catalog (CSV) | Database |
| `export assemblies` | no | Assemblies (CSV) | Database |
| `export prices` | no | Price list (CSV) | Database |
| `export shapes` | no | Shapes (CSV) | Database |
| `export connections` | no | Connections (CSV) | Database |
| `export cabinet-rules` | no | Cabinet codes (CSV) | Database |
| `export crew-rates` | no | Crew rates (CSV) | Database |
| `export mounting-heights` (new with this contract: call 497 left it) | no | Mounting heights (CSV) | Database |

### What comes in

| The command line's word | Has it | Row under Import | Head |
|---|---|---|---|
| `kind`, then the verb for it | no | Any file: said for what it is; asks which where it can be two things | (first) |
| `drawing` | yes | Drawing (a CAD drawing or a TIFF: Any file) | (first) |
| `import prices` | yes | Price list | (first) |
| `import assemblies starter` | yes | Sample assemblies | (first) |
| `import items starter` | yes | Sample catalog | (first) |
| `import prior` | yes | Estimate | Estimate |
| `import marks` | no | Markups: asks the page where there are several | Estimate |
| `import scan` | yes | 3D scan (LAS, LAZ, E57: Any file) | Model |
| `import ifc` | yes | IFC model | Model |
| `import ifc --only runs` | no | IFC model, MEP only | Model |
| `import maker-model` | no | Product model: asks what it is, and the unit where the file has none | Model |
| `import spec` | yes | Spec sheet | Model |
| `compare` and `take` | no | Job copy back: lists what the copy changed; takes all, or one at a time | Model |
| `import field-sheet` | no | Field sheet | Field |
| `import bid` | no | Bid: asks whose it is | Bids |
| `import database` | no | Database | Database |
| `import database starter` | no | Sample database | Database |
| `import items` | yes | Catalog | Database |
| `import assemblies` | yes | Assemblies | Database |
| `import shapes` | no | Shapes | Database |
| `import connections` | no | Connections | Database |
| `import cabinet-rules` | no | Cabinet codes | Database |
| `import crew-rates` | no | Crew rates | Database |
| `import mounting-heights` (new, as above) | no | Mounting heights | Database |

### What stays out of the window, and why

- `order`: there is no such verb. What a yard is sent to quote is the Supplier
  report, which has a row.
- `proposal`: prints the page that Proposal (PDF) writes.
- `page <pdf> --png`: a look at how a drawing was read, not something of the job.
- `sample`, `house`, `sixteen`, `new`: each makes a job; the window makes one by
  opening it.
- `find-walls`: finds walls on a sheet that is in the job. It is a tool, not a file.
- `import connections starter`, `import cabinet-rules starter`: both are in
  Sample database, and the program's own cabinet codes are in force without it.
- A database as a folder of CSV files: the workbook is the same tables; a folder
  is not a file that can be picked.

## What a person does, and what he must see

**1. Out** (session a). The made-up whole house with its assemblies, the sample catalog,
one crew rate and one mounting height of its own, so that no table is only headings. Export
opens on four rows and six heads: Estimate, Reports, Model, Field, Bids,
Database. One head is open at a time. Each row of the table is pressed, and
what it asks is answered by a pick. No key is typed.

- **x1** every row wrote its file: 25 rows, 29 files (Job page is asked for each of five
  parties), each beside the job.
- **x2** every file that holds no date is, by `cmp`, the file the command line
  writes from the same job. The files that hold a date and a time (IFC, the clash list,
  Job copy, and every workbook, which says in its head when it was made) are compared with the date and time taken out of both.
- **x3** the job itself is not changed by any of it (its checksum).
- **x4** nothing the window said on the way names a flag, a command, a folder
  of the machine or a file's ending.

**2. In, on an empty job** (sessions b and c). The files of step 1 are put beside a new job. Import
opens on five rows and five heads (nothing that comes in is a report).

- **i1** Shapes, Catalog, Connections, Cabinet codes, Assemblies, Price list, Crew rates and
  Mounting heights are each brought in from their CSV by a click on the file, in that order
  (an item names its shape, an assembly its item). The job is saved. `buildos check`
  passes, and its database written out has the checksum the same eight verbs give at the
  command line on an empty job.
- **i2** another empty job takes the one workbook, Database, instead. Its database has the
  checksums of the house's own, table by table. (The eight tables one by one do not: a price
  list alone has no rows for the lines of a house that is not there. Tried at the command line first:
  112 of 128 rows, there as here, which is why i1 is held against the command line and i2 against the house.)
- **i5** then Product model, a hood drawn with no unit (`demos/maker-shape/range-hood.obj`):
  Equipment is picked, the window asks what it is drawn in (Inches, Feet, Millimeters,
  Centimeters, Meters, Not known), Centimeters is picked, and the saved job is, byte for
  byte, the one `import maker-model --as equipment --unit cm` leaves.
- **i3** the estimate, Estimate (CSV), brought in as a prior estimate: what
  `buildos compare` gives is what it gives after the command line's import.
- **i4** Any file, given the catalog's CSV: it brings it in as the catalog without a
  question. Given a PDF: it asks, in the words `buildos kind` has for that file:
  "a plan, with 5 measured marks" or "a maker's sheet".

**3. Back into the house** (session d). What only makes sense on the job it left: a copy of the house takes
its field sheet with one value filled, a bid request with prices filled, marks off a
marked-up drawing, and the plumber's copy with a line and its price added.

- **b1** each leaves the job the command line's verb leaves it: the two saved
  jobs have one checksum, with the date and time taken out where the job keeps them.
- **b2** Job copy back lists the change by name, with Take all; taking it moves the job cost to
  what `buildos take --all` gives.

**4. The sheets.** `demos/vocab1w.sh` holds their rows and heads in order (v4, v5), and
that each opens with its heads shut (v4f, v5b).

## Before the change

Export has ten rows and Import ten; no head. Each session stops at the first thing that is not
there: `Export: Database`, `Import: Database`, `Database`, `Field sheet`; every line but x3 and x4 is red (nothing
was done to the job, and nothing said), and v4, v4f, v5 and v5b of `demos/vocab1w.sh`.
