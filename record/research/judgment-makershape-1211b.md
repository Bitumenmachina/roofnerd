# Second judgment: OBJ and STEP import after call 310 fixes (judge f1b2)
Program: .../312/bin/plumbline. My files: .../312/judge/ (f/ = made files, run.sh = one import into a fresh copy of the sample).
Note N0 (small, brief only): the brief's form `import <job> <file> --as` prints the whole usage; the real form is `import maker-model <job> <file> --as ...`.

## M1 (blocks): HELD
base-box-inch.step -> "the file states inches", 600/500/850 in (right). Same with the inch unit written before the mm statement (inch-order.step), lower-case 'inch', whitespace/exponent measure (2.54E1), inch given as 2.54 cm: all inches, right. FOOT with 304.8 -> 7200/6000/10200 in (right). Name/measure disagreeing (INCH with 25.0; FOOT with 25.4) -> Unknown x3 saying "names inches but gives one as 25 millimetres". Two contexts with different units -> Unknown "names two different length units (millimetres and inches)". Context naming no unit / dangling ref -> Unknown. An unused inch unit elsewhere in file does not disturb a mm file (second-ctx.step -> mm, right). Metre, centimetre right.

## N1 (estimator; should fix) one context listing two length units picks the first listed, silently
f/two-units.step = base-box-inch.step with GLOBAL_UNIT_ASSIGNED_CONTEXT ((#351,#347,#348)) changed to ((#351,#346,#347,#348)) (inch listed, then mm):
`import maker-model j two-units.step --as furnishing` -> "the file states inches", 600 x 500 x 850 in, Assumed.
f/two-units-rev.step, list ((#346,#351,#347,#348)) (mm then inch) -> "the file states millimetres", 23.622 x 19.685 x 33.4646 in.
Same file, same two units, answer differs 25.4x by the order of a list, no word. The contract says "where contexts name different units ... Unknown"; two units in one context is not caught (it is not valid STEP, but a wrong size with "the file states ..." is exactly M1's harm). Expected: Unknown, "names two different length units".

## N2 (builder, small) 'INCHES' (a plural written by some programs) is "a length unit that is not read (inches)"
inch-es.step: head `the file states a length unit that is not read (inches)`. Says "not read" of a word it prints as inches; the plain reading is the program does not take the plural. Safe (Unknown). Small; a builder would wonder why inches is not read.

## N3 (builder, small) context with no length unit at all reads "names a length unit that could not be found"
nounit.step / no-unit-ctx.step: nothing is named, so "names" is wrong; should say the file states no length unit (and then --unit may apply?). Check next whether --unit is offered.

## N4 (estimator, builder; should fix) A UTF-8 byte-order mark (a file saved by a Windows editor) silently drops the file's first point
f/bom6.obj: BOM, then `v -90 0 0` (the one point at x = -90), four more points, faces 1..4 only. `import maker-model j bom6.obj --as furnishing --unit in`:
 width 10 in, depth 10 in, height 10 in (Assumed, no warning). Same file without the BOM: width 100 in (right: -90..10). So the first `v` line is lost; every face number then points one point off, and the extent is wrong with no word. Where the file is short of points the refusal blames "a face names a point the file does not have" (bom.obj): wrong cause. Expected: strip the BOM.

## N5 (builder, small) an OBJ point with colour and alpha is refused for the wrong reason
f/color7.obj (`v x y z r g b a`): "a number in the file could not be read: numbers are written with a decimal point, not a comma ... (color parse error (too many ...". There is no comma. `v x y z r g b` (six) reads fine; `v x y z w` (four) reads but the 4th number is DIVIDED INTO the point (w.obj: `v 10 0 0 2` gave width 5, `v 0 10 0 0.5` gave depth 20, no word): by the OBJ rule w is a weight, and most programs ignore it; a size 2x wrong or half with Assumed and no warning. should-fix for the estimator if such files exist (rare), small otherwise.

## N6 (builder, small) unit words are case- and spelling-blind-less
`--unit IN`, `--unit Mm`, `--unit inch` each refused with `the unit is in, ft, mm, cm or m` (job unchanged). Plain, but M4 stands as before (no change was built). `--up Y` likewise.

## N7 (builder, small) import and kind disagree about a file whose ending lies
`kind f/objasstep.step` (an OBJ named .step): "the file is not what its ending says: it is not written as a STEP file". `import` of the same: "it is not an IFC file this can read (not a STEP file: it has no HEADER section)". Empty .step the same. An STEP file named .obj: kind "no vertex line (v x y z)"; import "the file has no faces, so there is no body to size ... as a model with faces". Each blames the wrong thing (a builder who picked a maker's model is told about IFC, headers, faces). Expected the kind verb's words. (M13 was the same family; the fix covered --name only.)

## N8 (estimator, small) a size-tolerance in the file's unit
Source line says "curves read to within 0.1 <unit>": 0.1 in for an inch file, 0.1 ft (1.2 in) for feet, 0.1 m (3.9 in) for metres. Contract point 10 asks for exactly that, so it is as built, but for a file in metres or feet the claimed tolerance is 10x-300x coarser than for a mm file. I could not build a scaled curved STEP in metres to see whether the extent of a curved small part is really that loose (the hinge leaf's curve gives 0.3936 against hand 0.3937 in mm). Not tested; lead to try a metre file of a small part with arcs.

## N9 (builder, small) refusal of a coordinate beyond a job's limit
big30.obj (1e30 in): `the new item width: is not a length a job can have: it is not a figure, or it is more than 1,000,000 ft`. Does not say it is the file's body that is that large, nor what to do. (Same as old M16 tail; not in contract.) big7.obj (10,000,000 in = 833,333 ft, accepted, Assumed, no remark): a 158-mile "cabinet" passes; only the person's unit stands behind it.

## N10 (builder, small) brackets after the plain line still carry reader words
`(position parse error)`, `(a point is not finite)`, `(Error while tokenizing STEP input)`, `(no closed shell found)`, `(face vertex index out of bounds)`: by contract (reader's own words in brackets, no library name). "tokenizing", "vertex" are software words from any trade seat. Contract-conformant; the lead decides.

## N11 (plumber/HVAC, small) three-way "flat" for a single point or line
pt.obj (three identical points) and line.obj: all three/two sizes say "its body is flat in that direction" - true but a point is not "flat". Nothing wrong with numbers; wording only. Also note `exp.obj` showed `2 1/2 in` in the same list as `23.622 in`: item sizes mix fractions (when exact) and decimals.

## N12 (carpenter, small, also M2/M14 ruled) the ruling's reason does hold up in use, but the carpenter reading is plain: "33.4646 in", "23.622 in". Not new.

## Not tested
- A STEP file with two real solids (my two-solid.step reused one shell and read "1 solid"; not a test). The OBJ side of M5 (two objects, groups; an object with only points not counted) held.
- A flat STEP body (could not construct one coherently).
- The 60 s / 2 GB stops (M17). A STEP of tens of MB.
- No file of a real maker was used.

## M1 to M18: how each stands
- M1 HELD (see top), with N1 (one context listing two units: order-dependent) as a remaining hole.
- M2 left by ruling: reason holds in the sense it is consistent with items/show today; not re-argued.
- M3 HELD: unit named by word (kilometres, micrometres, decimetres, furlong, inches-plural), head line says "a length unit that is not read (...)"; no raw text. (N2: 'INCHES' plural is "not read".)
- M4 NOT FIXED (small, not in contract): `IN`, `Mm`, `inch` refused plainly; see N6.
- M5 HELD for OBJ (objects and groups counted, "box round all of them"; an object with only points not counted); STEP not testable (see above).
- M6 HELD: flat in x, y or z each gives the two sizes Assumed, the third Unknown naming the file's axis (flat-sheet.obj, flatx, flaty).
- M7 HELD: noface, empty, lines, badidx, comma, huge/NaN/inf each give one plain line plus a bracket; no library name; job unchanged. Brackets remain technical (N10).
- M8 HELD: lines.obj refused as no faces; NaN/inf used by a face refused; a point no face uses is left out and counted ("2 points no face uses are left out").
- M9 HELD: unused points said; NaN says not-a-number. (Contract's M9/M12 about --as and IFC --name also held: `--as` then a flag: "--as takes a word after it"; --name/--unit/--up on IFC refused with reason.)
- M10 left by ruling; reason holds (kind says "a maker's model" for comma.obj and bom6.obj, which then misread or refuse; N4).
- M11 HELD for cut-short, cut-late, garbled middle, no end line, bad number: one plain line saying export again. Line numbers no longer shown.
- M12 HELD: header-only STEP: "has no solid body in it: export it again ... as a solid (not surfaces or lines)".
- M13 PARTLY: --name on IFC now has its reason; ending-lies files still get the wrong words (N7).
- M14 left by ruling.
- M15 HELD: "taken as standing on z ..." now stands above the sizes; --up y reads right (hood 30/20/18; base box with --up y swaps depth and height correctly).
- M16 HELD: missing face ref and a ref to a non-face give Unknown with "1 face of its 7 faces could not be read"; an unmeshable face gives Unknown with "3 faces of its 6 faces could not be read".
- M17 left by ruling; not reachable.
- M18 left by ruling; "12 triangles read" remains (piece V5).

## Count
- blocks: 0
- should fix: 2 (N1 two units in one context picks the first listed; N4 a UTF-8 byte-order mark silently drops the first point and shifts every face)
- small: 10 (N0 brief's command form; N2, N3, N5 (w-divide and colour alpha), N6, N7, N8, N9, N10, N11)
