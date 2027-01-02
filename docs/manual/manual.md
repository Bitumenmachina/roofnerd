# BuildOS manual

This is the one page that says how each task is done in BuildOS and what state the
program is in. When a task changes, its section and its picture are replaced. Nothing
is added beside them. A picture has the commit it was taken on below it. A task with
no picture of the present build says so.

Each task below names the demonstration that proves it. A demonstration is a script
that operates the real program with a pointer and a keyboard, and checks the result.

## 1. Start

1. Install the program. `README.md` has the three steps.
2. Make a sample house: `cargo run -p buildos -- sixteen house.json`
3. Open it: `cargo run -p buildos-app -- house.json`

Two windows open. The **model window** shows the house. The **estimate window** shows
the price. Each change in one window shows in the other.

To start an empty job, give the name of a file that does not exist. The line
**Next:** at the top left tells you what to do first. Press it to read **The first
job**, step by step.

[picture: two-windows | The model window and the estimate window, open on the sample house. The job: the sample whole house as `buildos sixteen` makes it, opened, nothing changed.]

Proven by `demos/dressw.sh` and `demos/pricew.sh`.

## 2. The model window

- The **job's menu** is at the top left: the name of the job with a small arrow, then
  **Undo**, **Redo** and **Save**. Press the name to open the list: **Import**,
  **Export**, **Save**, **Save as**, **Activity log**, **Shortcuts**,
  **Getting started** and the text size.
- The **price** is at the top right: the price, what it leaves out, and how many
  VIF, with their cost impact. Press the count to open the
  VIF list.
- Under the job's name, **Next:** names the next step.
- The **tools** stand on one line at the foot: **Wall**, **Door**, **Window**,
  **Floor**, **Room**, **Roof**, then **Cabinets and items** and **Systems**, then
  **Move** and **Delete**. In a narrow window the two groups are in **More tools**.
- The **view's controls** are at the right foot: the level, **Layers**, **3D**,
  **Plan**, **Walk**, **Zoom to fit**, the north arrow and **View**. **Walk** and the
  north arrow come with the first wall.
- When you select a thing, its **panel** opens at the right, in rows: **Line items**,
  **Source** and **Work**. Press a row to open it.
- **Tab** puts every panel away and brings them back.

On a small screen the panels fold. The size of the lettering has four steps. The
program keeps the place and the size of each window for the next start.

If the program stops before you save, it keeps a recovery copy. At the next start it
offers the copy to you.

The picture in section 1 shows each of them.

Proven by `demos/glassw.sh` and `demos/screensw.sh`.

## 3. Move the view

- **Wheel**: the view dives at the place under the pointer. One wheel goes from the
  whole lot to one hinge.
- **Drag**: the ground moves with your hand. A flick continues and slows down.
- **Right drag**, or **Shift and drag**, or the **arrow keys**: tilt and turn.
- **Double-click** a thing: the view flies to it. **Zoom to fit** (or **F**) brings the
  whole job into view.
- **North arrow**: one click turns the view north-up. A double-click looks straight
  down.
- **Page Up** and **Page Down** go from level to level. **T** goes between plan and 3D.
- **Tilt on zoom** is a switch in the **View** list at the right foot.

No view jumps. Each move starts slowly and stops slowly.

[picture: view-dive | A strip of pictures across one dive of the wheel, from the lot to a fixture. The job: the sample whole house as `buildos sixteen` makes it, opened, nothing changed.]

Proven by `demos/navw.sh`. The script reads the path of the view frame by frame.

## 4. Bring in a plan and set its scale

1. In the job's menu, select **Import**, then **Drawing**. Pick the file from the
   list. Pick the page.
2. Select **Set scale**, beside the line at the top left. Click the two ends of one
   dimension on the drawing. Type the length that the dimension shows. After that,
   **Set scale** is in **Layers**, under **Plans**.
3. To put a second drawing in line with the first, select **Layers**, then **Align**
   (under **Plans**).

The program takes a PDF (drawn or scanned), a PNG, a JPEG and a scan (PLY) from the
window. Where a PDF has drawn lines, the pointer catches them.

[picture: plan-scale | A plan under the tracing, with its scale set from one dimension.]

Proven by `demos/planw.sh` and `demos/firstw.sh` (a plan in the public domain).

## 5. Trace the house

1. Select the level at the right foot, then **Add level**. Give the height to the next
   level.
2. Select the **Wall** tool. The tool shows the sizes that it will make. Accept them or
   type other sizes. **Assembly** says what the wall is made of: select it and pick an
   assembly, or leave it at Not priced. Click each corner. To make a wall of an exact
   length, type the length and press Enter.
3. Select **Door** or **Window**. Click on a wall.
4. Select **Floor**, then **Room**. Click in a closed room and give it a name.
5. Select **Roof**. Click the corners of the footprint. Set the pitch.
6. Select **3D** at the right foot. The house stands on the tracing.

Each traced value is **Assumed** and says where it came from. **Undo** takes back one
step.

**Door**, **Window** and **Floor** have **Assembly** too. A pick stays until it is
changed: each thing drawn after it is priced that way, and the program says so.

[picture: trace | Walls traced over a plan, in Plan view.]
[picture: priced-card | The Wall tool with Assembly picked, and what is said of the wall drawn. The job: made-up walls, no plan under them.]
[picture: house-3d | The 3D house made from the tracing.]

Proven by `demos/draww.sh`, `demos/planw.sh` and `demos/firstw.sh`.

## 6. Enter a field measurement

1. Select the thing. Its panel opens at the right; the values are in it (a level's
   are under **Source**).
2. Select **Measure** beside a value. Type the measured length, or shoot it with a
   laser in keyboard mode. The laser types the number at the cursor.
3. The value is now **Known**. Its source is your measurement.

A clash that depended on the value confirms or clears. The price in the estimate
window changes at the same time.

To take the list to the site on paper, write out the field sheet. Fill it in, with a
name on each row filled: a row with no name is not taken. Bring it back as a file
(section 18).

[picture: field | A measured height typed for a level. The value becomes Known.]

Proven by `demos/fieldw.sh` and `demos/field-sheet.sh`.

## 7. Clashes and the verify-in-field list

- A clash between **Assumed** things is **VIF**: a question for the field.
- A clash between **Known** things is **Known**: the drawings clash.
- In the estimate window, the tab **Clashes** lists them. The tab **VIF list**
  lists each question, where it is, and its cost impact. The largest
  dollars are first. The count at the top right of the model window opens the same list.
- Pick up a thing and move it (section 9). Its clashes light and clear while it moves.

[picture: clash | Clashes marked on the house. The Layers list says how many are Known and how many are VIF. The job: the sample whole house with an LVL beam on two 6x6 posts, each on a pad footing, and a joist line on each floor and a rafter line on the roof with no price yet, all added at the command line (`demos/tradesw.sh`). That is why it reads 3 things not priced, 89 to verify, $27,058.62 riding and 12 clashes, where the house as made reads none not priced, 85, $17,060.62 and 11.]

Proven by `demos/clashw.sh`, `demos/tradesw.sh`, `demos/clash.sh` and `demos/vif.sh`.

## 8. The estimate window

- The tab **Estimate** shows the **Recap** and the 16 divisions. Other tabs show one
  division, the budget, the clashes and the field list.
- Each line shows its quantity, its formula and its source. You can change the
  stretch-out on the line.
- You can switch labor on or off for each line.
- **Overhead** and **Profit** are fields. Type a new percent.
- **Price list** (in the job's menu, under **Import**) brings in a supplier's list. **Quotes** shows
  three suppliers side by side.
- A line of a sample assembly says what it is **made of**. One price for that material prices every
  line made of it. A unit cost typed on a line is that material's price when it has none, and the
  other lines made of it follow; when the material has a price, the typed figure is that line's own.
- The workbook written for a supplier has an empty **Price** column. Filled in, it comes back as a
  **Price list**: the supplier's prices stand beside yours. A row left empty sets nothing. (Shown at
  the command line; not yet shown in the window.)
- A price at twice the one it replaces or more, or half or less, is **held**: it is said and not
  taken. If it is right, set it. A list priced by the hundred or the thousand is not read as a
  price for one.
- A price per SF or LF grows into line items for the same condition. The detail rolls
  up again to the same line.

[picture: estimate | The estimate window: the Recap and the divisions. The job: the sample whole house as `buildos sixteen` makes it, opened, nothing changed.]

**To price what was traced.** A house traced from a plan has no line items yet. The
Estimate says how many things are not priced.

1. Select **Assembly**. The list shows them by type: the walls of each type, the
   doors, the windows, the floor, the roof planes.
2. Select a group, then an assembly. Every wall of that type is priced, and a wall of
   that type drawn later is priced the same way.
3. **Undo** takes back one pick.

The drawing tools say it before a thing is drawn (section 5). In the **Takeoff** tab a
thing in no line reads **Not priced**.

The price reads Unknown until a price list is brought in. The list for a wall shows
every wall assembly in the job; it does not yet put the ones that fit first.

[picture: priced-as | Assembly, with the outside walls opened to their assemblies. The job: a made-up cottage traced with no line items.]

[picture: made-of | Each sheathing line says what it is made of and waits on that material's price. The shingles' price was typed once on one line; it is the material's, and all four planes follow it. The job: a made-up hip roof.]

Proven by `demos/moneyw.sh`, `demos/pricew.sh`, `demos/d4w.sh`, `demos/d5w.sh` and
`demos/pricedw.sh`, `demos/pricedcardw.sh`, `demos/madeof.sh`, `demos/yard.sh` and `demos/typed.sh`.

## 9. Items: place, move, and edit

1. In the job's menu, select **Import**, then **Sample catalog**. The items of each
   trade come in. An item from a maker's sheet comes in with **Spec sheet**.
2. Select **Cabinets and items**, then **Fixture** or **Equipment**. Pick the item.
   Click where it goes. **All items**, at the foot of that list, opens the Catalog.
3. Select **Move**. Pick up the thing and put it down in its new place. A wall that
   you move takes the walls that meet it.
4. Select an item, then **Edit item** in its panel, to see it alone: its sizes, its shape, where it
   connects, and how it is priced.

Each size of an item from a sheet is Assumed and names the line of the sheet. A size
that the sheet does not give is Unknown.

[picture: items | The Catalog at the left and an item's panel at the right; each size is Assumed and says where it came from.]
[picture: move | A wall moved. The message says what followed it.]
[picture: bench | An item being edited. The job: the sample whole house with the sample catalog imported and this vanity placed twice in front of the house, in the window (`demos/benchw.sh`). The two vanities are priced by nothing and their places are Assumed: that is why it reads 2 things not priced and 87 to verify, where the house as made reads 85.]

Proven by `demos/itemlibw.sh`, `demos/itemneww.sh`, `demos/movew.sh`, `demos/benchw.sh`
and `demos/shapebenchw.sh`.

## 10. Kitchens, renovation and alternates

- **Cabinets**: select **Cabinets and items**, then **Cabinets**. Click a wall. Type the codes of the boxes
  (for example `B15 B30 SB36`). The run stands along the wall with its countertop.
- **Renovation**: select a wall. In **Work** in its panel, mark it **Existing**,
  **To demolish** or **New work**. The lists
  show what to build, what stays and what comes down.
- **Room divider**: (a choice in the **Room** tool) divides an open plan into two rooms with no wall.
- **Alternates**: select **Save as alternate**, change it, and select **Compare**
  to see the two side by side: rooms, walls, job cost, price, and what the
  price leaves out. A price reads "needs markup" until overhead and profit
  are entered on the Estimate tab.

[picture: cabinets | A run of cabinet boxes along a kitchen wall.]
[picture: renovation | A renovation: a wall marked existing is washed pale; a wall to demolish is a red dashed ghost.]

Proven by `demos/cabinetsw.sh`, `demos/renow.sh`, `demos/roomlinew.sh` and
`demos/layoutsw.sh`.

## 11. See each trade

**Layers** at the right foot opens a list with one switch for each layer. At its head
are one-press sets: **All**, **Foundation**, **Framing**, **Outside**, **Plumbing**,
**HVAC**, **Electrical**, **Inside**. Under **Building** are Ground, Finishes, Trim,
Framing, Architectural and Roof. Under **Systems** are Mechanical, Electrical and
Plumbing, and each run of them. Under **On the model** are See through, Sizes, Known,
Assumed, Unknown and Clashes. Each switch reads on or off at a glance. **Pin** keeps
the list open. A trade is drawn only where the estimate prices it.

**Sun**, in the **View** list, sets the month and the hour.

[picture: trades-framing | The frame of the walls, with the Framing layer switched on. The job: the sample whole house as `buildos sixteen` makes it, opened, nothing changed.]
[picture: trades-hvac | The ducts, with the house see-through. The job: the sample whole house with an LVL beam on two 6x6 posts, each on a pad footing, and a joist line on each floor and a rafter line on the roof with no price yet, all added at the command line (`demos/tradesw.sh`). That is why it reads 3 things not priced, 89 to verify, $27,058.62 riding and 12 clashes, where the house as made reads none not priced, 85, $17,060.62 and 11.]

Proven by `demos/tradesw.sh`, `demos/dressw.sh`, `demos/trimw.sh` and `demos/lightw.sh`.

## 12. The foundation

Select **Layers** at the right foot, then **Foundation**. The ground is taken away. The
footings and the foundation walls stand solid and the house above them is glass. Each
footing, foundation wall and pad footing carries its size: **footing 24 in x 12 in**,
**foundation wall, 8 in concrete**, **Pad 36 x 36**. Select one to open its panel: its
line items (the concrete by the CY) and where each size came from.

At the command line, `buildos takeoff <job>` gives the footings in LF and in CY of
concrete. A pad footing is not in that list yet.

[picture: trades-foundation | The foundation alone: the footings, the foundation walls and a pad footing, each with its size, the house above as glass. One of the two pads is in sight. The job: the sample whole house with an LVL beam on two 6x6 posts, each on a pad footing, and a joist line on each floor and a rafter line on the roof with no price yet, all added at the command line (`demos/tradesw.sh`). That is why it reads 3 things not priced, 89 to verify, $27,058.62 riding and 12 clashes, where the house as made reads none not priced, 85, $17,060.62 and 11.]

Proven by `demos/tradesw.sh`.

## 13. The structure: joists, rafters, beam and posts

Select **Layers**, then **Framing**. The walls are drawn as their frames, with the
joists, the rafters, the beams and the posts, and the rest of the house is glass. A
beam or a post carries its size (**LVL 3 1/2 x 11 7/8**, **6x6 post**). Joists whose
direction is not given say so on the floor: **joists: direction not said**.

Select a wall, then **Source** in its panel: **Bearing** says whether the
wall carries load. At the command line, `buildos show <job> <wall>` says what stands
on the wall and what it stands on.

A floor can say what its joists bear on (at the command line: `buildos set <job>
<floor> joists_bear_on <walls and beams>`). The joists are then cut and counted at each bearing, and
`buildos carries <job>` says which walls and beams the floor says it bears on. (Not
yet in the window.)

[picture: trades-structure | The frame of the house: studs, joists and rafters, with the beam and its two posts tagged with their sizes. Studs, joists and rafters carry no size on the house. The job: the sample whole house with an LVL beam on two 6x6 posts, each on a pad footing, and a joist line on each floor and a rafter line on the roof with no price yet, all added at the command line (`demos/tradesw.sh`). That is why it reads 3 things not priced, 89 to verify, $27,058.62 riding and 12 clashes, where the house as made reads none not priced, 85, $17,060.62 and 11.]

Proven by `demos/tradesw.sh` and `demos/renow.sh`.

## 14. Electrical

Select **Layers**, then **Electrical**. The power and lighting runs are drawn alone and
the rest of the house is glass. Each run carries its size: **2 in conduit, power** for a
conduit, **power, size not known** for a cable: the job holds how thick a cable's jacket
is, so that it takes room and can clash, and not its conductors, which is the size an
electrician reads. The Layers list gives
the length of each system in LF: **Power** and **Lighting**.

At the command line, `buildos takeoff` gives each run by size, the pieces and the LF,
and the fixtures by count.

[picture: trades-electrical | The power and lighting runs alone, each tagged with its size. The job: the sample whole house with an LVL beam on two 6x6 posts, each on a pad footing, and a joist line on each floor and a rafter line on the roof with no price yet, all added at the command line (`demos/tradesw.sh`). That is why it reads 3 things not priced, 89 to verify, $27,058.62 riding and 12 clashes, where the house as made reads none not priced, 85, $17,060.62 and 11.]

Proven by `demos/tradesw.sh`.

## 15. Plumbing

Select **Layers**, then **Plumbing**. The pipes are drawn alone and the rest of the house
is glass. Each pipe carries its size and what it carries: **3/4 in cold water**,
**3/4 in hot water**, **2 in waste**, **3 in waste stack**, **2 in vent**. The Layers
list gives the length of each system in LF: **Cold water**, **Hot water**,
**Sanitary** and **Vent**.

At the command line, `buildos takeoff` gives each system by pipe size, the pieces
and the LF.

[picture: trades-plumbing | The pipes alone, each tagged with its size and what it carries. The job: the sample whole house with an LVL beam on two 6x6 posts, each on a pad footing, and a joist line on each floor and a rafter line on the roof with no price yet, all added at the command line (`demos/tradesw.sh`). That is why it reads 3 things not priced, 89 to verify, $27,058.62 riding and 12 clashes, where the house as made reads none not priced, 85, $17,060.62 and 11.]

Proven by `demos/tradesw.sh`.

## 16. The roof

Each plane of the roof carries its name, its area in SF and its pitch on the house:
**Plane 1 184 SF 8:12**. Select a plane to open its panel: its line items and where
its pitch came from. The eaves, hips and ridge are drawn in their own colours.

At the command line, `buildos takeoff <job>` gives the whole roof in SF and SQ, its
pitch, and the eaves, hips and ridge in LF.

[picture: roof-planes | A hip roof at 8:12: each plane in sight with its area and pitch. The job: a small made-up house (`demos/pricew.sh`), walls 24 by 16 ft and a hip roof 26 by 18 ft at 8:12, opened, nothing changed. Its four planes are 184, 97, 184 and 97 SF; 562 SF, 5.62 SQ in all.]

Proven by `demos/pricew.sh`.

## 17. Outside trim, doors and windows

Select **Layers**, then **Outside**. The house stands as it will be built: siding,
stone, the roof, and the windows and doors with their casings and the corner boards.
Each is drawn from what the estimate prices on it, and **Trim** in the Layers list
switches the trim alone. Select a window or a door to open its panel: its size and its
line items.

At the command line, `buildos trim <job> --pieces` lists each piece of outside trim
(each eave and rake, each corner board, each casing) with its length.

[picture: trades-outside | The house as it will be built: lap siding over a stone wainscot, the windows and the door with their casings, the corner boards and the eaves. The job: the sample whole house with an LVL beam on two 6x6 posts, each on a pad footing, and a joist line on each floor and a rafter line on the roof with no price yet, all added at the command line (`demos/tradesw.sh`). That is why it reads 3 things not priced, 89 to verify, $27,058.62 riding and 12 clashes, where the house as made reads none not priced, 85, $17,060.62 and 11.]

Proven by `demos/tradesw.sh` and `demos/trimw.sh`.

## 18. Bring in and write out

The window brings in these files, each picked from a list:

| File | Row under Import (job's menu) |
|---|---|
| Plan: PDF, PNG, JPEG | Drawing |
| 3D scan: PLY | 3D scan |
| Another trade's or a designer's model: IFC | IFC model |
| Supplier's price list: CSV, XLSX | Price list |
| Assemblies and a prior estimate: CSV, XLSX | Assemblies, Estimate |
| A maker's sheet: PDF | Spec sheet |
| Items by trade: CSV | Catalog |

In the job's menu, **Export** writes the BIM model (IFC), the estimate as a workbook
with live formulas, the estimate as a list (CSV), and one workbook each for suppliers,
subcontractors and the project manager, the catalog and the VIF list.

The command line does more today. The window does not have these yet:

| Task | Command |
|---|---|
| A CAD drawing (DXF) or a TIFF as a plan | `buildos drawing <job> <level> "<name>" --file <file>` |
| The plan of a level as a CAD drawing (DXF) | `buildos export dxf <job> <out.dxf> --level <level>` |
| A scanner's own file (LAS, LAZ, E57) | `buildos import scan <job> <file> --level <level>` |
| The measured marks on a PDF as quantities | `buildos import marks <job> <marked-up PDF>` |
| All tables of the job in one workbook, out and back | `buildos export database`, `buildos import database` |
| The field sheet, out and back | `buildos export field-sheet`, `buildos import field-sheet` |
| The clashes as an issue list (BCF) | `buildos export bcf <job> <out.bcfzip>` |
| The house as one 3D file (glTF) | `buildos export gltf <job> <out.glb>` |

`buildos` with no words after it lists each command. When a file loses something on
the way in or out, the program says what it lost.

[picture: bring-in | A designer's model brought in from the window. The program says what it read.]

Proven by `demos/bringw.sh`, `demos/scanw.sh` and the command-line demonstrations
`imports`, `export`, `dxf`, `scan-files`, `marks`, `database`, `field-sheet`, `bcf` and
`gltf`.

## 19. Two plans side by side

At the top of the estimate window, select **Plan**. The window shows a plan in place
of the estimate. Select **Two plans** to show two: two levels, or a drawing beside its
tracing. Each plan moves by the same wheel and drag as the model window. A thing that
you select in one window is marked in the other.

[picture: two-plans | The second window with the first floor beside the second floor. The job: the sample whole house as `buildos sixteen` makes it, opened, nothing changed.]

Proven by `demos/twoplansw.sh`.
