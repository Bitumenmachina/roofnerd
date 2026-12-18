# Trial on makers' own files: what was fetched, 2026-12-11 (call 302, piece F1a)

Worker's record, written as it went. Files lie in the scratch folder
`scratch/301F1a/files/<short-name>/`
and are never in the repository. Nothing fetched was opened by a program beyond
reading a zip's list and cutting one member out of it (Python's zipfile, member
bytes written only into the file's own folder). Nothing was executed.

## Maker 1: Sub-Zero, Wolf and Cove (appliances)

Page: https://www.subzero-wolf.com/trade-resources/product-specifications ("CAD
Libraries", nine formats, each one a zip of the whole catalogue: 2D DWG 191 MB,
3D DWG 365.9 MB, DXF 312.6 MB, RFA 340.9 MB, OBJ 6.3 GB, and 3DS, MAX, GSM,
SKP). The page's answer page https://www.subzero-wolf.com/assistance/answers/cad-file-drawings
says "Available file formats include: 3DS, DWG, DXF, GSM, MAX, OBJ, RFA, and SKP.
Other file formats are not available", that files "open" in "a post-2007" CAD
program, and "If there is not a CAD file online, it does not exist." No sign-in,
form or licence text bars download on those pages; the links are plain public
links and the site's robots.txt does not list them. Only one small member of
each catalogue zip was taken, by HTTP range requests (the zip's list, then the
one member), so none of the large zips was downloaded whole.

Unit: none of the pages states a unit for the files.

| folder | file | kind | size (bytes) | taken from (zip, member) |
|---|---|---|---|---|
| sz-vs24-3d-dwg | `vs24_3d_dwg.dwg` | DWG, header AC1027 (AutoCAD 2013), 3D | 19,526 | `.../szg-api/cad-library/6e6209a7-67c4-49da-9eff-65eadbdddf21/renditions/original/as/3d-autocad-dwg.zip`, member `vs24_3d_dwg.dwg` |
| sz-ms24-3d-dwg | `MS24_dwg.dwg` | DWG, header AC1018 (AutoCAD 2004), in the 3D library | 16,798 | same zip, member `ms24_dwg.zip` (a zip inside the zip, one file in it) |
| sz-ms24-dxf | `MS24_dxf.dxf` | DXF, `$ACADVER` AC1018, text | 190,390 | `.../ccce01f7-9041-4144-aa02-9d2d11f10120/.../autocad-dxf.zip`, member `ms24_dxf.zip` |
| sz-id30f-rfa | `ID-30F.rfa` | Revit family, OLE compound file (D0 CF 11 E0 magic) | 335,872 | `.../7e613b86-bc6f-4671-b164-5a97b18f941c/.../revit-files-rfa.zip`, member `id-30f_rfa.zip` |
| sz-wwd30-rfa | `WWD30.rfa` | Revit family | 307,200 | same zip, member `wwd30_rfa.zip` (zip in a zip) |
| sz-vw30b-obj | `VW30B.obj` (+ `.mtl`, `map.jpg`) | OBJ, 3ds Max exporter v0.97b, 284 `v` lines, 244 `f` lines | 22,442 | `.../a7f6fcfa-c664-4a77-9a5f-96c8fb69530e/.../wavefront-3d-obj.zip`, member `vw30b_obj.zip` |
| sz-cw24-obj | `CW24-S.obj` (+ `.mtl`) | OBJ, same exporter, 352 `v`, 372 `f` | 40,566 | same zip, member `cw24-s_obj.zip` |

Notes on the files, from reading them as text only: the OBJ files state no unit
(the first vertex of CW24-S reads x from -28.2 to 29.4, which a 24 in product
would not give in inches, so the unit is not to be guessed); the MS24 DXF's
header block is the usual AC1018 one with `$EXTMIN`/`$EXTMAX` left at the
1e20 placeholders (so a box from the header is not available; the reader must
walk the entities). What each model number is: the pages give the code only, not a product name; the record does not guess one.

The extra copies in some folders (`*_rfa.zip`, `*_obj.zip` twice) are the
container zips and one repeated fetch; the files above are the ones the trial
reads.

## Maker 2: S&S Hinge (hardware: continuous hinges, STEP)

Page: https://www.sandshinge.com/cad-files/ ("Free Downloads 3D STEP Model Files.
Downloadable CAD files can save time and help engineers in the design process.
For this reason, we offer free CAD 2D and CAD 3D Model files for most of our hinge
profiles. All files are for our 8' long hinges. Engineers can trim the models to
length using their favorite 3D Modeling software."). Plain public links (hosted
on the maker's Dropbox, `?dl=1`), no sign-in or form; the page lists a STEP file
per part number. The page gives thickness, pin diameter, knuckle length and open
width of each hinge, which are a hand check on what a reader returns.

| folder | file | kind | size (bytes) | page's line for it |
|---|---|---|---|---|
| ss-1107-step | `1107_HINGE.STEP` | STEP AP203 (`CONFIG_CONTROL_DESIGN`), written by SolidWorks 2013 on 2019-04-28; length unit in the file: `SI_UNIT(.MILLI.,.METRE.)`; 968 `ADVANCED_FACE` lines; first coordinates run to -2438.4 (8 ft is 2438.4 mm) | 2,541,809 | link "1107 HINGE.STEP" on the 1100 series table |
| ss-1713-step | `1713_HINGE.STEP` | STEP AP203, same writer; mm; 488 `ADVANCED_FACE` lines | 1,277,423 | link "1713 HINGE.STEP" |

A hinge of 968 faces with round knuckles is the kind of part on which the
F0 trial's `truck-stepio` ran out of memory; that is why the trial runs under a
limit. Hand figures to check against: length 2438.4 mm (8 ft by the page); the
other two sizes are the page's open width and the knuckle diameter for the part
number, read off the page's table when the lead runs it.

## Makers tried and not taken

| maker | page | why not taken |
|---|---|---|
| any maker, glTF or GLB | searched five ways ("download GLB", lighting, faucet, building products, door) | no maker's own download page offering glTF or GLB was found; every hit was a marketplace (TurboSquid, CGTrader, Sketchfab, RenderHub, FurniMesh, Mint.gg, Sloyd), made by their sellers, not by a maker of a house product. Blum's partner service lists GLB but behind credentials (F0). `t-gltf` is written and has no file |
| Simpson Strong-Tie | https://seblog.strongtie.com/?p=4186 (opened, F0) and the European page https://www.strongtie.eu/eu-EU/drawings | the pages name DWG, DXF, RFA, SAT, IFC, STL and not STEP; connector files were not needed once S&S Hinge gave two STEP. Not fetched |
| Knape & Vogt (drawer slides) | https://www.knapeandvogt.com/content/8400-3d-cad | the page came back 404; a search snippet says the 3D file downloads free "directly into your own project", formats not seen. Not taken |
| Guden (hinges, lid supports) | https://www.guden.com/control/cadmodels | "The CAD files are available in Parasolid, STEP, and IGES" from item pages; not opened further (S&S Hinge already supplied the STEP) |
| TraceParts, 3Dfindit, Accu, 3DCadBrowser, CADdetails | aggregators | account or paid plan named on the page, or files made by others than the maker; not taken |
| Arcat (Hager, Andersen etc.) | https://www.arcat.com | refused the fetch with 403 in F0; not retried |
| Kohler | https://assist.kohler.com/en/other-products/Cutout-Templates | architect page returned 500 in F0; not retried |

## The crates (each from its page on crates.io and docs.rs, and the crate's own source read)

All five read from the `.crate` files at https://static.crates.io/crates/<name>/<name>-<version>.crate,
unpacked into `scratchpad/301F1a/crates/<name>-<version>/` (read only, never built).
Licence is the crate's own field in crates.io's API, 2026-12-11.

| crate | version, date | licence | address | calls used | what its page says it cannot do |
|---|---|---|---|---|---|
| cadkit-dwg (with cadkit-core 0.5.8, same licence, deps serde, serde_json, thiserror) | 0.5.8, 2026-12-09 | MIT OR Apache-2.0 | https://docs.rs/cadkit-dwg/0.5.8/cadkit_dwg/ , https://crates.io/crates/cadkit-dwg | `sniff(&[u8]) -> bool`, `inspect(&[u8], &ReadOptions) -> Result<Summary>`, `read(&[u8], &ReadOptions) -> Result<Document>`; on the document `units`, `warnings`, `models[].entities`, `blocks[].entities`, `Document::bbox(model_index) -> Option<BBox>`, `EntityKind::type_name()`, `Units::meters_per_unit()` | "Clean-room DWG reader for AC1014 (R14) through AC1032 (2018)"; "R13 (AC1012) is untested; entity coverage is still growing. There is no DWG writer." Recoverable problems become `Document::warnings`; it fails "only when no useful document can be built". A 3D solid it does not model comes back as `EntityKind::Unknown { type_name }`: the trial counts those by name |
| rvt | 0.29.0, 2026-12-09 | Apache-2.0 (deps cfb 0.17 MIT, flate2, md-5, sha2, earcut, thiserror, anyhow, clap, serde: MIT or Apache-2.0 or MIT; memchr Unlicense OR MIT; encoding_rs (Apache-2.0 OR MIT) AND BSD-3-Clause; quick-xml MIT; simd-adler32 MIT) | https://docs.rs/rvt , https://crates.io/crates/rvt , https://github.com/DrunkOnJava/rvt-rs | `RevitFile::open(path)`, `has_revit_signature()`, `missing_required_streams()`, `summarize_strict()` (version, build, file_size, locale, class names, `partatom` with entry title, OmniClass, categories), `preview_png()`, `rvt::ifc::RvtDocExporter.export_with_diagnostics(&mut rf)` (model entities and `diagnostics.warnings`, `unsupported_features`, `skipped`) | its README: "reads a file's metadata, preview images and embedded schema"; element geometry only "on the Revit releases it supports" with project files of 2023 to 2025 rated partial or verified, 2026 and 2027 experimental, and the families column "metadata, previews and schema". "Opening a file and reading its metadata does not mean its elements or geometry can be recovered". Edition 2024, Rust 1.87 or newer |
| tobj | 4.0.5, 2026-08-02 | MIT | https://docs.rs/tobj/4.0.5/tobj/ , https://crates.io/crates/tobj | `load_obj(path, &LoadOptions { triangulate, single_index, ignore_points, ignore_lines }) -> Result<(Vec<Model>, Result<Vec<Material>, LoadError>), LoadError>`; `Model.mesh.positions` (flat f32), `mesh.indices`; `LoadError` has `Display` | the OBJ format carries no unit and tobj has no unit call; no BIM or object tree beyond named models; an error is one of an enum of eighteen words ("face parse error", "invalid polygon") with no line number |
| gltf | 1.4.1, 2024-05-10 | MIT OR Apache-2.0 (gltf-json, lazy_static, byteorder, image 0.25, base64: MIT or Apache-2.0) | https://docs.rs/gltf/1.4.1/gltf/ , https://crates.io/crates/gltf | `gltf::import(path) -> Result<(Document, Vec<buffer::Data>, Vec<image::Data>)>`; `Document::default_scene`, `scenes`, `Node::transform().matrix()`, `children`, `mesh`, `Mesh::primitives`, `Primitive::reader(..)`, `read_positions`, `read_indices`, `mode` | the crate reads and validates; applying node transforms is the caller's job (the trial does it); the unit is the metre by the glTF 2.0 rule, not a field. The crate's last release is 2024-05-10, older than the others |
| monstertruck-io (feature `step`), -meshing, -modeling, -topology, -mesh | 0.4.3, 2026-11-23 | Apache-2.0 | https://crates.io/crates/monstertruck-io , https://github.com/virtualritz/monstertruck | `monstertruck_io::step::load::Table::from_step(&str)`, `table.shell`, `table.to_compressed_shell(holder)`, `shell.robust_triangulation(tol)`, `.to_polygon()`, `shell_condition()` (the F0 trial's own working calls) | its README (read in F0): reports "what a file lost"; F0 found a cut fails with an error at shape tolerance 0.05; one maintainer; its README says a fork dropped a whole solid on one file (cadmpeg#79). The unit is not given by the reader: the trial scans the file text for `LENGTH_UNIT` lines |

No crate fell outside MIT, Apache-2.0, BSD, ISC or Zlib families. `cargo tree`
by the lead will list the whole tree; the direct dependency lists above are from
crates.io's API.

## The trial program

`scratch/301F1a/trial/`
(`Cargo.toml`, `src/bin/t_dwg.rs`, `t_rvt.rs`, `t_obj.rs`, `t_gltf.rs`, `t_step.rs`,
`RUN.txt` with the commands and limits). Not built by its writer: calls were taken
from the crates' own source and docs.rs pages, so the first build may need a
signature mended. Each command prints the box (three sizes and the unit the file
states, or "unit not stated"), counts, and the reader's own error text, and tries
no second reading.

What the files are expected to show, for the lead to check against the runs (not
results): the OBJ files and the Sub-Zero DWG files state no unit on the pages;
the DXF's header extents are placeholders; the STEP files state mm.

## Memory incident (added after the coordinator's message)

Around 07:17 UTC my own helper `tools/rz.py` (Python, scratch folder) was cutting one member out of the 6.3 GB OBJ catalogue zip by range requests. A bad size read (the server answered a HEAD request with 404, so the file size was wrong) made it ask for far too large a range, and the machine reported a process killed for memory in that command's output. That one was mine; I stopped the leftover `rz.py` with pkill and changed the size read to a range request. I did not run anything of mine at 07:23: from about 07:20 I only ran curl for page and crate fetches, short Python text filters on small web pages, and `tar` on five small `.crate` files. I cannot say that the 10 GB process at 07:23 was not a leftover of mine, but I know of none running then. I will do nothing further with Python or any program on fetched files.

## What the readers gave (the lead's run, 2026-12-11)

The trial built on the first try (release, 2 min 38 s; one unused import warned)
and each program was run on one file at a time under a 4 GB limit on memory and
a limit on time. The whole output is kept in the scratch folder
(`scratch/301F1a/out.txt`); what it says:

| file | reader | time | what it gave |
|---|---|---|---|
| `1107_HINGE.STEP` | monstertruck 0.4.3 | 7 s | 2 closed shells, 968 faces (the file has 968), 90,764 triangles at 0.1; box 2438.4000 x 5.7150 x 34.6075; the file states mm; volume 127,977.9 |
| `1713_HINGE.STEP` | monstertruck 0.4.3 | 7 s | 2 closed shells, 488 faces (the file has 488), 122,604 triangles; box 2438.4000 x 7.8740 x 54.7370, mm; volume 253,487.6 |
| `MS24_dwg.dwg` (AC1018) | cadkit-dwg 0.5.8 | under 1 s | units stated by the file (mm); one insert of a block of 3 meshes, 112 triangles; box 629 x 610 x 378 |
| `vs24_3d_dwg.dwg` (AC1027) | cadkit-dwg 0.5.8 | under 1 s | units stated (inch); 9 inserts and 2 MESH entities it does not model, said in its own warning ("2 MESH entities mapped to Unknown"); no box |
| `VW30B.obj` | tobj 4.0.5 | under 1 s | 2 objects, 559 vertices, 488 triangles; box 75.2544 x 76.1990 x 48.4903, unit not stated |
| `CW24-S.obj` | tobj 4.0.5 | under 1 s | 2 objects, 528 vertices, 696 triangles; box 58.1801 x 13.9700 x 39.4018, unit not stated |
| `ID-30F.rfa` (Revit 2014) | rvt 0.29.0 | under 1 s | the family's name, its category (Generic Models), a preview picture of 4,660 bytes; no shape ("No building elements were exported; output is scaffold-only") |
| `WWD30.rfa` (Revit 2015) | rvt 0.29.0 | under 1 s | name, category (Furniture), a preview of 1,808 bytes; no shape |

**Checked by hand against the maker's page** (the hinge maker's table, read
again on 2026-12-11: 1107 is 0.050 in thick, pin 0.120 in, open width 2.500 in
(63.50 mm); 1713 is 0.060 in thick, pin 0.187 in, open width 4.000 in (101.60
mm); "All files are for our 8' long hinges"):

- Length: 8 ft is 2438.4 mm. Both boxes read 2438.4000.
- Width: each box runs from the knuckle's far side to the leaf's edge, and its
  far edge stands at 31.750 and 50.800 from the pin's centre: half of 63.50 and
  half of 101.60. The model is one leaf.
- Knuckle: 5.715 mm (0.225 in) against pin 3.05 + two thicknesses 2.54 = 5.59;
  7.874 mm (0.310 in) against 4.75 + 3.04 = 7.79. The table does not give the
  knuckle's outside, so this is near and not a check.
- Volume, one leaf with knuckles on half its length and the pin: 1107 is
  (31.75 - 2.86) x 1.27 x 2438.4 = 89,470, plus pi x (2.857^2 - 1.525^2) x
  2438.4 / 2 = 22,360, plus pi x 1.525^2 x 2438.4 = 17,815: 129,645 mm3 by
  hand, 127,978 read (1.3% under). 1713 the same way: 173,690 + 37,760 +
  43,210 = 254,660 by hand, 253,488 read (0.5% under). The hand figure leaves
  out the knuckle's curl and the gaps, so agreement within about 1% is what it
  can show.
- The DWG's 610 mm is 24.0 in, the product's nominal width by its number. The
  OBJ's 76.199 is 30.0 in only if the file is in centimetres; the file does
  not say so, and the program must not.

Nothing was read wrong without a word. Where a reader could not model what a
file holds (the newer DWG's MESH, a Revit family's shape) it said so itself.
