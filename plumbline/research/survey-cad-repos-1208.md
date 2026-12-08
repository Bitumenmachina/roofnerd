# Survey: eight CAD repositories, 2026-12-08

Method: every claim below comes from a page opened on 2026-12-08 through a page fetch (README, LICENSE, Cargo.toml, release page, commit feed). The page fetch returns an answer drawn from the page, not the page itself, so "quote" lines are as returned. The command-line GitHub tools were refused for this session, so star counts come from the repository front pages. Contributor counts were never shown on any page opened: "not shown" below means exactly that. Where a page was not opened it says "not opened".

## Table

| Project | Exists | Licence | Kernel licence | Linkable in a permissive Rust program | Network: what is sent, to whom |
|---|---|---|---|---|---|
| SolidCraft | yes (20.6k stars) | MIT OR Apache-2.0 (README, Cargo.toml); Apache-2.0 shown on the front page; brand art separate | solidcore, Apache-2.0 (see below) | yes in principle (path crates, not on crates.io as a library, no library statement); run beside is the sane use | nothing sent for geometry (local); in-app updates are fetched from GitHub; no account stated |
| SolidCore | yes (556 stars, read-only mirror) | Apache-2.0 | itself; derived from SMLib (Apache-2.0 per SolidCraft's Cargo.toml) | yes (Apache-2.0, pure Rust; says 0.0.x experimental; no STEP in its own README) | nothing stated; local library |
| build123d | yes (4.0k stars) | Apache-2.0 (LICENSE first line "Apache License") | Open Cascade (LGPL 2.1 with exception) through OCP | no (Python; run beside only) | nothing; local library |
| OpenSCAD | yes (10.8k stars) | GPL (COPYING opens with a CGAL linking exception, then GPL text) | CGAL (5.4+), OpenCSG; Manifold optional | no (GPL, C++; run beside only) | nothing; local program |
| FreeCAD | yes (36.3k stars) | LGPL-2.1 (LICENSE first line "GNU LESSER GENERAL PUBLIC LICENSE Version 2.1") | OpenCASCADE | no (LGPL C++/Python; run beside only) | nothing; local program |
| FreeCAD MCP | yes (3.7k stars) | MIT | none itself; drives FreeCAD (LGPL) | no use as a library; it is a Python bridge; run beside only | localhost only by default |
| Zoo Design Studio | yes (1.4k stars) | MIT ("The MIT License (MIT) Copyright (c) 2023 The Zoo Authors") | geometry engine is hosted by Zoo; a local renderer is under development | no (TypeScript/React app); run beside only, and it needs their service | yes: the part's code and modeling commands go to Zoo's hosted geometry engine (their FAQ: it "uses cloud services to run your code and render models"); account sign-in; the engine is not open source and no self-host option is described. A house would pass through it |
| Sculta | yes (13.9k stars) | GPL-3.0-or-later (LICENSE first line "GNU GENERAL PUBLIC LICENSE") | own, GPL | no (GPL); run beside only | nothing stated at run time (offline kit offered); install needs network; no account |

Per the owner's correction, "needs a network" is not a disqualifier; only what leaves the machine is recorded. Only Zoo sends the model out, and any house drawn in it would pass through their engine.

Honest reading of the carousel: all eight exist and all had commits on 2026-12-08. Star counts on three of them (SolidCraft 20.6k, Sculta 13.9k with 273 commits) are very high for their ages and commit counts; I could not verify why. See each section.

---

## 1. SolidCraft (`tangency-labs/solidcraft`)

a. Exists: https://github.com/tangency-labs/solidcraft . 20.6k stars, 3.0k forks, 5k+ issues, 872 pull requests, 34,485 commits on main. Contributors: not shown. The commit feed (https://github.com/tangency-labs/solidcraft/commits/main.atom) shows the newest entries on 2026-12-08 at 22:19:15, 22:19:19 and 22:19:22 UTC, all by one handle, `tangency-repo-manager`, and the oldest entry in the feed page is 21:01 the same day. So it is under heavy, seconds-apart, automated-looking commit activity by one account. It is maintained, and it does not read like a few-weeks-old hobby project, but it does read like a machine-driven one. The workspace version is 0.59.0, Rust 1.95, edition 2024.

b. Licence: README says "MIT OR Apache-2.0, at your option." Cargo.toml: `license = "MIT OR Apache-2.0"`. The front page says "Apache-2.0 and 2 other licenses found." The LICENSE URL I tried (raw, `main/LICENSE`) returned 404, so the first line of the file was not read. Brand and artwork are under a separate LICENSE-BRAND that needs written permission to reuse. Geometry: `solidcore` (Apache-2.0, its own repository) and a Rust port of SMLib; `spade` 2.15 (MIT OR Apache-2.0); `rhai` 1.27 (MIT OR Apache-2.0); `gltf`, `image`, `zip`, `quick-xml` named with no licence given in that file; a crypto set stated in aggregate as "Apache-2.0; BSD-3-Clause"; `egui`/`wgpu` vendored. Not opened: licence of each of those unlisted crates.

c. Rust. Workspace of path crates (solidcraft-geom, -kernel, -kernel-solidcore, -smlib and others). No statement about use as a library or about crates.io; a Python client is on PyPI. Solidcore is a separable library (see section 2).

d. No network for geometry stated. The README says "Nothing is downloaded by the host" for the plugin host; app updates come from GitHub Releases; a browser version exists at solidcraft.io.

e. Formats (README): STEP, IGES, 3MF, STL, OBJ and glTF "in and out where supported"; URDF export; its own `.sc` designs (and older `.solidcraft`); JSON command scripts; plugin packages (`plugin.json` plus a `.wasm` component). IFC: not mentioned. DXF, SVG: not mentioned.

f. Human-readable form: a JSON list of commands. Copied from the README, "Run explicitly" section:
```json
{
  "command": "plugin.run",
  "params": {
    "path": "/path/to/example-box",
    "approval": "<exact approval hash returned by plugin.inspect>",
    "entry": "make",
    "params": {"length": 20, "width": 10, "height": 3}
  }
}
```
Run as `cargo run --release -p solidcraft-cli -- run examples/bracket.json --out bracket.step`. The `.sc` file text form: not opened.

g. Agent use: CLI verbs `commands`, `run`, `mcp`, `exec`; flags `--headless`, `--connect` (drive a running app), `--out`, `--results`. MCP tools from docs/mcp.md (https://raw.githubusercontent.com/tangency-labs/solidcraft/main/docs/mcp.md, first 100,000 of 120,219 characters read): `execute` (with `delta: true` returns `valid` and `problems`), `batch` (returns `failing`, with an `expect` check on volume, body count, bounding box), `screenshot` (a picture, says which renderer drew it), `compare_picture` (overlay PNG plus overlap 0 to 1 and edge offsets in mm), `measure` (area, bounding box, topology counts, closed flag; volume and centre of mass only for closed bodies), `inspect_design`, `body_topology`, `set_parameter`, `check_parameters`, `find_commands`, `list_commands`, `describe_command`, `export`. README claim: "75 of 76 public reference parts match their analytic or FreeCAD-computed volume, area, centre of mass and bounding box."

h. Borrow: the reply shape. Every agent step answers with `valid`, `problems`, and an `expect` check against a stated volume or box; that is the model for the harness loop (a command returns what broke and a number to check). Also a `check_parameters` "try it without keeping it". Why not: it is a mechanical-part CAD whose model is a timeline of features; nothing in it speaks houses or IFC, and 34k commits by one automated account means the code cannot be read or kept up with by a person.

## 2. SolidCore (`tangency-labs/solidcore`)

a. https://github.com/tangency-labs/solidcore . 556 stars, 168 forks, 5,399 commits. Contributors and last-commit date not shown on the front page; the commit feed (https://github.com/tangency-labs/solidcore/commits/main.atom) showed the newest entry as v0.1.33 on 2026-11-29. The README says this repository is a read-only mirror of work done in SolidCraft's repository. It calls its API "experimental (0.0.x)", although the workspace Cargo.toml says version 0.1.0.

b. Licence: Apache-2.0 (Cargo.toml, README; LICENSE first line not quoted by the page fetch). With NOTICE and ATTRIBUTION.md. README: independent of NVIDIA, not endorsed by it; upstream's C++ is used as a reading reference only, "not built or linked". The only workspace dependency declared at top level is `thiserror` 2; the other crates' own dependencies were not shown.

c. Rust, 25 workspace crates (solidcore, -kernel, -sweep, -blend, -offset, -step, -step-export, -tess, cad-nurbs and others). README says a CI release publishes the `solidcore` crate to crates.io on a version tag, but it does not confirm a published version; crates.io page not opened. Claims: safe Rust, no `unsafe`, no panics on bad input, deterministic, no global state. Targets `wasm32-unknown-unknown` (wasm has no stack guard page; link with 8 MiB).

d. No network use described.

e. The README mentions no formats other than a `.smb` body for its diagnostic tool; it says OCCT translators are out of scope. Yet the workspace has `solidcore-step` and `solidcore-step-export` crates. Whether STEP works: not verified.

f. No human-readable file form; it is a library.

g. Not driven by an agent directly; SolidCraft's CLI sits on it.

h. Borrow: it is the only clean-licence (Apache-2.0) exact-solid kernel in pure Rust found here, with a STEP crate beside it. Why not: the author says integration is unfinished, the tests need a local clone of upstream, development happens elsewhere, and solids for tubs and vanities are not what the program needs (it already draws its own shapes from `library/shapes.csv`).

## 3. build123d (`gumyr/build123d`)

a. https://github.com/gumyr/build123d . 4.0k stars, 3,670 commits on `dev`, contributors not shown. Feed (https://github.com/gumyr/build123d/commits/dev.atom): newest 2026-12-08 18:55, with a message "Point the project at build123d/build123d after the repository transfer", so the address is moving to the `build123d` organisation. Maintained and real.

b. Licence: LICENSE first line "Apache License" (Version 2.0). Kernel: Open Cascade through OCP. OCP (https://github.com/CadQuery/OCP, 219 stars): the bindings are Apache-2.0, but the bundled OCCT headers are redistributed under LGPL 2.1 with a special exception, copyright Open Cascade SAS.

c. Python. Not a Rust crate; not linkable. Kernel is C++ (OpenCascade).

d. Nothing sent anywhere that I found; it is a local library (no page opened says otherwise).

e. README: export STL and STEP; import SVG and STEP; says it works with FreeCAD and SolidWorks. Import and export reference page names more; not read (a docs page returned 404 or lacked it).

f. Copied from the README (Builder mode, first 11 lines; the block continues):
```py
with BuildPart() as part_context:
    with BuildSketch() as sketch:
        with BuildLine() as line:
            l1 = Line((0, -3), (6, -3))
            l2 = JernArc(l1 @ 1, l1 % 1, radius=3, arc_size=180)
            l3 = PolarLine(l2 @ 1, 6, direction=l2 % 1)
            l4 = Line(l1 @ 0, l3 @ 1)
        make_face()

        with Locations((6, 0, 0)):
            Circle(2, mode=Mode.SUBTRACT)
```
The README also shows an "algebra" form: `part = extrude(sketch, amount=2)`.

g. It has no agent interface of its own; an agent writes Python and runs it. Nothing returned except what the script prints or exports.

h. Borrow: a part is a short program a person can read, and `@` and `%` select a point and direction along an edge by position. Why not: Python on an LGPL C++ kernel; it can only be run beside the program, and its parts are machine parts, not houses.

## 4. OpenSCAD (`openscad/openscad`)

a. https://github.com/openscad/openscad . 10.8k stars, 1.8k forks, 12,417 commits on master, contributors not shown; the releases list was empty in what I read. Feed (https://github.com/openscad/openscad/commits/master.atom): newest 2026-12-08 13:25. Alive and long-established.

b. Licence: the front page links COPYING and does not name the licence. https://raw.githubusercontent.com/openscad/openscad/master/COPYING begins: "As a special exception, you have permission to link this program with the CGAL library and distribute executables, as long as you follow the requirements of the GNU GPL in regard to all of the software in the executable aside from CGAL." So it is GPL with a CGAL exception; the GPL version number was not read. Kernel: CGAL (5.4 or newer), GMP, MPFR, Boost, OpenCSG, Eigen, Qt; Manifold is an optional backend (`--backend=manifold`). Licences of those: not read from a page.

c. C++. Not a crate; the GPL rules out linking.

d. Nothing sent; geometry is computed locally.

e. README: reads and writes STL and OFF; DXF for 2D outlines; binary STL export in the Node.js example. A fuller list (3MF, SVG, AMF, OBJ): not opened here.

f. The README gives only one line, `cylinder(h = 30, r = 8);`. A fuller part from a docs page: not opened.

g. Command-line verbs and an agent interface: the README shows `--export-format=binstl` and `--backend=manifold` in its Node.js (WebAssembly) example; no MCP or agent tool listed.

h. Borrow: the model "a part is a plain text file of parameters and operations" is exactly the rule that every table be readable text. Why not: GPL; its CGAL exact arithmetic is slow, and it does not read or write STEP or IFC.

## 5. FreeCAD (`FreeCAD/FreeCAD`)

a. https://github.com/FreeCAD/FreeCAD . 36.3k stars, 6.5k forks, 49,735 commits, contributors not shown. Feed (https://github.com/FreeCAD/FreeCAD/commits/main.atom): newest 2026-12-08 18:54. Very much alive.

b. Licence: LICENSE first lines "GNU LESSER GENERAL PUBLIC LICENSE / Version 2.1, February 1999". Kernel: OpenCASCADE, which its README calls the most important component. (OCCT's own licence: not opened here; build123d's OCP page says LGPL 2.1 with exception.)

c. C++ and Python. Not linkable in a permissive program; LGPL.

d. Nothing sent; local program.

e. Front page names no formats; not opened further.

f. Not applicable (its own files are zipped XML); a Python console exists. Not opened.

g. See section 6.

h. Release check: the carousel is right. https://github.com/FreeCAD/FreeCAD/releases lists "FreeCAD 26.3, 03 Dec (stable, marked Latest)". It follows 1.1, and the next planned release is 27.1; no 1.2. The 26.3 notes add a "Mass Properties" command (volume, mass, density, surface area, centre of gravity, inertia, material-aware) and say recomputes "run in the background and are fine-grained so large models stay responsive." The carousel's claims hold. Borrow: a Mass Properties report on any selection, and background recompute so the window stays live. Why not: a mechanical modeller with a very large surface; running it beside the program for a part's shape is possible but costs a 1 GB install for little.

## 6. FreeCAD MCP (`neka-nat/freecad-mcp`)

a. https://github.com/neka-nat/freecad-mcp . 3.7k stars, 430 forks, 300 commits, contributors not shown. Feed: newest 2026-11-29 (v0.1.33 and merges). Real but small; a bridge, not a CAD.

b. Licence: MIT (front page; LICENSE file not opened). It links no geometry kernel itself; it drives FreeCAD (LGPL).

c. Python; installed with `uvx freecad-mcp`; an addon inside FreeCAD runs a local RPC server. Not a crate.

d. The MCP server talks to FreeCAD's addon over `localhost` by default (nothing leaves the machine); remote and HTTP transports are optional settings, contents not read. The assistant client the user connects it to (for example a chat app) is a separate matter and receives whatever the tools return, screenshots included.

e. Whatever FreeCAD reads and writes.

f. No part file of its own; objects are made by tool calls or Python.

g. From https://github.com/neka-nat/freecad-mcp/blob/main/docs/tools.md: `create_document`, `list_documents`, `reload_document`, `create_object`, `edit_object`, `delete_object`, `get_objects`, `get_object`, `get_view` (a screenshot), `execute_code` (Python on the GUI thread), `execute_code_async` / `get_async_status` (a background job), `execute_code_headless` (a separate `freecadcmd` process, returns exit status and output), `get_rpc_status`, `insert_part_from_library`, `get_parts_list`, `run_fem_analysis` (returns max von Mises stress, displacement extremes and so on). Most edit tools return a screenshot, optional with `include_screenshot: false`.

h. Borrow: the shape of a harness tool set, a small number of verbs, a picture back after each edit that can be turned off, and a headless route beside the live one. Why not: it is a way to drive FreeCAD, nothing more; and "execute arbitrary Python" is the opposite of the safe, limited command line the program wants to offer its harnesses.

## 7. Zoo Design Studio (`KittyCAD/modeling-app`)

a. https://github.com/KittyCAD/modeling-app . 1.4k stars, 8,099 commits, contributors not shown. Feed: newest 2026-12-08 22:41. Maintained, a company product.

b. Licence: MIT (LICENSE first lines "The MIT License (MIT) / Copyright (c) 2023 The Zoo Authors"). Geometry engine: not in this repository; hosted by Zoo.

c. TypeScript (React, TailwindCSS, XState, CodeMirror) plus a Rust KCL library (`kcl-lib` appears on docs.rs). Linkable `kcl-lib`: not opened; its licence not read.

d. What is sent, to whom: the model's code (KCL) and the modeling commands go to Zoo's hosted geometry engine over WebSockets. Their FAQ (https://zoo.dev/docs/faq) says: "Zoo Design Studio still uses cloud services to run your code and render models" and that a local library "does not make Zoo Design Studio an offline CAD application"; modeling, rendering, Zookeeper and sync all need a connection. An account is needed (getting-started: "sign in or create an account"; browser app confirmed, desktop not stated). "Cloud Sync" uploads KCL code, project metadata and other project files, and "does not detect secrets in your files"; a Directory library does not upload unless moved to Personal Cloud. Zoo MCP uses the user's API token, and billable use is metered; modeling itself is stated unlimited and the app free. Self-hosting: "our CAD geometry engine is not open source", and no self-host or local engine option is described. Their training-policy sentence in the FAQ was an unrendered placeholder, so no policy was read. So a client's house would reach Zoo's servers if modeled in it; a catalog item alone would too, because the engine does all the geometry. The README says: "The 3D view in Design Studio is just a video stream from our hosted geometry engine." It also says the app sends modeling commands to the engine over WebSockets. So the carousel's reading holds: geometry is computed by their hosted engine, and that rules it out for this program. Counter-signal (not described in any docs page): recent issue and pull-request titles in the repository (opened) include "Local renderer: MBD", "Default to the local renderer in staging", "Offer cloud rendering when the local renderer can't display a model". So a local renderer is being built; whether geometry is then computed locally: not stated on any page opened.

e. Formats: the README names none. Not opened.

f. KCL, copied from https://zoo.dev/docs/kcl-lang/sketch-on-face (first example, 11 lines, header omitted):
```kcl
squareSketch = sketch(on = XY) {
  line1 = line(start = [var 0mm, var 0mm], end = [var 1mm, var 0mm])
  line2 = line(start = [var 1mm, var 0mm], end = [var 1mm, var 1mm])
  coincident([line1.end, line2.start])
  line3 = line(start = [var 1mm, var 1mm], end = [var 0mm, var 1mm])
  coincident([line2.end, line3.start])
  line4 = line(start = [var 0mm, var 1mm], end = [var 0mm, var 0mm])
  coincident([line3.end, line4.start])
}
region001 = region(segments = [squareSketch.line1, squareSketch.line2])
cube = extrude(region001, length = 1)
```
Units are written in the file (`1mm`). The older form (`startSketchOn('XZ')`, `startProfileAt`) is soft-deprecated per the search result.

g. The README does not mention a CLI or MCP server. A "Zookeeper" chat pane exists (a commit message mentions it); not opened further.

h. Borrow: a written unit on every number (`1mm`) and a constraint line such as `coincident` that is checked, not drawn. Why not: it needs their service for the model and is a mechanical modeller.

## 8. Sculta (`wrong-nebula/sculta`)

a. https://github.com/wrong-nebula/sculta . 13.9k stars, 1.1k forks, 40 open issues, 95 pull requests, only 273 commits, one author handle (`wrong-nebula`) on the three newest merges. Feed (https://github.com/wrong-nebula/sculta/commits/main.atom): newest 2026-12-08 19:55 UTC. Stars very high against 273 commits; reasons not verified. Active, other contributors' branches are merged.

b. Licence: GPL-3.0-or-later. LICENSE first line: "GNU GENERAL PUBLIC LICENSE". Cargo.toml `license = "GPL-3.0-or-later"`. Workspace members: sculta-core, -lang, -cli, -mcp, -server, -wasm, -print, -cad. Dependencies not shown in that workspace file; kernel is its own.

c. Rust workspace, but GPL: not linkable in a permissive program. An npm package exists (called "zero-dependency").

d. Nothing sent that I could find: README says it works in "No-Network Sandboxes" with an offline kit, and the WASM build is described as having no imports. No account or key. The README does not say outright that there are no network calls. Installing needs a network. The "optional Blender bridge" for `.blend` runs a local Blender.

e. Export: `.glb`, `.3mf`, `.stl`, `.obj`, `.step` (AP214), `.svg`, `.png`, and `.blend` (needs a local Blender). Import: `.glb`, `.obj`, `.stl` only. No IFC.

f. The pipe language. README example (Quickstart): `flange = box(4, 2, 0.4) | cut(cyl(0.5, 1))`. The README lists the chain "box | bevel | shell | cut" in prose and describes selectors such as `top_rim` and `vertical`; the carousel's longer line (`box(4, 2, 0.4) | bevel(vertical, 0.3) | shell(0.15) | cut(holes: 5)`) was not found on the page. Units: `units("mm")` or `--unit mm`.

g. CLI verbs: `spec` (also `spec --gbnf`, a grammar file for a model), `eval`, `inspect`, `lint`, `render`, `draw`; flags `--strict`, `--critique`, `--out`, `--json`, `--unit`. Four MCP tools: `eval`, `inspect`, `tx`, `export`, with a schema budget the README gives as 900 tokens. The agent gets back: a PNG render (a four-view or single view), `inspect` output (planes, bores, bosses, symmetry, minimum and median wall thickness), and lint labels `INTERSECTING`, `CONTACT`, `NEAR_GAP`, `DISJOINT`.

h. Borrow: the lint labels, which are a clash report in four words (a contact is not a clash), and a small fixed tool set with a printed grammar file so the agent cannot write something that does not parse. Why not: GPL, so reference only; all benchmark figures (95.5% pass, binary size 1.7 MB versus 953 MB for Blender) are the project's own; the carousel's "1.2 MB" is the About line while the README says about 1.7 MB native.

---

## Also

**`ricosjp/truck`** (https://github.com/ricosjp/truck): licence "Apache License 2.0" (README). A Rust B-rep kernel: crates for geometry, topology, mesh, modeling, boolean operations on solids (`truck-shapeops`), a wgpu renderer and a JavaScript wrapper. `truck-stepio` "Reads/writes STEP files from/to truck" (its README; its licence not stated on the page). Alive: the commit feed shows entries on 2026-12-08 (wgpu v31 upgrade). Its README's tutorials mention the 0.6.x series; stars not read.

**`hannobraun/fornjot`** (https://github.com/hannobraun/fornjot): licence 0BSD (README). Stars 2.5k. Status: the README says "This project has been shut down. Its goals were never reached." Archived by its owner on 2026-06-19 and read-only. Not an option.

**`elalish/manifold`** (https://github.com/elalish/manifold): Apache-2.0, about 2.5k stars. A mesh-boolean library (not a solid-with-curved-faces kernel). Used by OpenSCAD. Bindings: C, JavaScript, Python in the repository; Rust bindings are outside it: `manifold-csg` and a native port `manifold-rust` which the page says has no C++ dependency. Their licences and states: not opened (a crates.io fetch returned no content).

**A permissively licensed pure-Rust STEP reader.** `ricosjp/ruststep` (https://github.com/ricosjp/ruststep): Apache-2.0, 178 stars, "A STEP toolkit for Rust", pure Rust, reads ISO 10303-21 ASCII into Rust structs and has an EXPRESS compiler (`espr`). Its README: "This project is still in experimental stage. DO NOT USE FOR PRODUCT." Version 0.1.0; last commit date not shown. `truck-stepio` (above) is the other. IFC is a STEP-family file, so a reader like ruststep could in principle read IFC with an IFC schema; not checked and not claimed.

## What the lead should take from this

- Only Zoo sends a model off the machine; for the others nothing is sent.
- Nothing here can be linked into the program except SolidCore and truck (both Apache-2.0 Rust); both are about solid mechanical geometry, and neither is needed for a house drawn from boxes, walls and `shapes.csv`.
- Carousel claims that hold: the repositories exist; SolidCraft's CLI and MCP server; Sculta's four-tool MCP and its export list; build123d to STEP; Zoo's code form; FreeCAD 26.3 (3 Dec 2026) with Mass Properties and background recompute.
- Carousel claims that do not hold as stated: Sculta's longer pipe example is not in its README; Sculta is GPL (the carousel said nothing); Zoo's geometry is hosted by Zoo; SolidCore's own README does not claim STEP.
- Worth borrowing for the harness: SolidCraft's answer shape (`valid`, `problems`, an `expect` check), Sculta's four contact words and printed grammar, FreeCAD MCP's picture-back-after-edit with an off switch.
