//! A STEP file by `monstertruck-io`, meshed by `monstertruck-meshing`: one reading, no other tried (as the trial of call 307 ran them).

use std::collections::HashMap;
use std::path::Path;

use monstertruck_io::step::load::Table;
use monstertruck_meshing::prelude::*;

use crate::{without_mark, Body, Format, Unit};

/// How near a curve is read, in millimetres of the thing (call 312, N8).
pub const MESH_MM: f64 = 0.1;

/// The mesh where the file's unit is not known: 0.1 of the file's own unit (no size is given from it).
const MESH_UNKNOWN: f64 = 0.1;

/// The size of a mesh's longest side in the file's own numbers: 0.1 mm of the thing in the unit, where it is known.
pub fn mesh_in(unit: Option<Unit>) -> f64 {
    match unit {
        Some(u) => MESH_MM / (u.inches() * 25.4),
        None => MESH_UNKNOWN,
    }
}

/// `said`: the unit the person said, for a file that states none.
pub fn read(path: &Path, said: Option<Unit>) -> std::result::Result<Body, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read the file: {e}"))?;
    let text = String::from_utf8_lossy(without_mark(&bytes)).to_string();
    let (unit, unit_unread) = unit_in(&text);
    let mesh = mesh_in(match (unit, &unit_unread) {
        (Some(u), _) => Some(u),
        (None, None) => said,
        (None, Some(_)) => None,
    });
    let table = Table::from_step(&text).map_err(|e| broken(&format!("{e:?}")))?;
    let mut whole = PolygonMesh::default();
    let (mut solids, mut faces, mut unmeshed) = (0usize, 0usize, 0usize);
    for (_, holder) in table.shell.iter() {
        let (shell, report) = table.to_compressed_shell_reported(holder).map_err(|e| broken(&format!("{e:?}")))?;
        solids += 1;
        faces += shell.faces.len() + report.lost(monstertruck_io::step::load::LossCategory::Face);
        // A face that points to nothing, or one that could not be meshed: the extent may be short.
        unmeshed += report.total_lost();
        let meshed = shell.robust_triangulation(mesh);
        unmeshed += meshed.faces.iter().filter(|f| f.surface.is_none()).count();
        let mut poly = meshed.to_polygon();
        poly.put_together_same_attrs(TOLERANCE * 50.0).remove_degenerate_faces().remove_unused_attrs();
        whole.merge(poly);
    }
    let points = whole.positions();
    if points.is_empty() {
        return Err(if solids == 0 {
            "the file has no solid body in it: export it again from the program that made it, as a solid (not surfaces or lines) (no closed shell found)".to_string()
        } else {
            "none of the file's faces could be read: export it again from the program that made it".to_string()
        });
    }
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for q in points {
        for i in 0..3 {
            lo[i] = lo[i].min(q[i]);
            hi[i] = hi[i].max(q[i]);
        }
    }
    if lo.iter().chain(&hi).any(|x| !x.is_finite()) {
        return Err("the file has a point that is not a number the program holds (not a number, or beyond any size): export it again from the program that made it".to_string());
    }
    let triangles = whole.faces().triangle_iter().count();
    Ok(Body { format: Format::Step, lo, hi, unit, unit_unread, triangles, solids, faces, unmeshed, unused: 0, weighted: 0, unread: 0, unread_first: None, dwg: None, read_two_ways: [false; 3] })
}

/// What a refusal says of a file the reader could not take: one plain line first, and the reader's own message in brackets, cut to the words
/// it is made of (the wrappers of the program that made them, and where in the file it stopped, taken off: the place it names is not the fault's).
fn broken(debug: &str) -> String {
    let mut said = debug.trim();
    // `Parse(TokenizeFailed(Error while tokenizing STEP input ...))`: the words inside.
    loop {
        let head = said.find('(');
        match head {
            Some(at) if said[..at].chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && at > 0 && said.ends_with(')') => said = said[at + 1..said.len() - 1].trim(),
            _ => break,
        }
    }
    let first = said.lines().next().unwrap_or("").trim().trim_matches('"');
    let words = if first.is_empty() { "no reason given".to_string() } else { first.to_string() };
    format!("the file is not a whole STEP file, or it is damaged: export it again from the program that made it ({words})")
}

fn statements(text: &str) -> HashMap<u64, String> {
    let data = match text.to_ascii_uppercase().find("\nDATA;") {
        Some(at) => &text[at + 6..],
        None => text,
    };
    let mut out = HashMap::new();
    for statement in data.split(';') {
        let statement = statement.trim();
        let Some(rest) = statement.strip_prefix('#') else { continue };
        let Some((id, body)) = rest.split_once('=') else { continue };
        if let Ok(id) = id.trim().parse::<u64>() {
            out.insert(id, body.split_whitespace().collect::<Vec<_>>().join(" "));
        }
    }
    out
}

/// The ids a text names, in order: `#12`.
fn refs(text: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'#' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if let Ok(n) = text[start..end].parse::<u64>() {
                out.push(n);
            }
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// What one length unit statement says.
enum One {
    Read(Unit),
    /// Stated, and not read: what to call it, in words.
    Not(String),
    /// The name and the measure it is given in disagree: what the file gives.
    Disagrees(String),
}

fn prefix_scale(prefix: &str) -> Option<(f64, &'static str)> {
    Some(match prefix {
        ".EXA." => (1e18, "exa"),
        ".PETA." => (1e15, "peta"),
        ".TERA." => (1e12, "tera"),
        ".GIGA." => (1e9, "giga"),
        ".MEGA." => (1e6, "mega"),
        ".KILO." => (1e3, "kilo"),
        ".HECTO." => (1e2, "hecto"),
        ".DECA." => (1e1, "deca"),
        "$" | "*" | "" => (1.0, ""),
        ".DECI." => (1e-1, "deci"),
        ".CENTI." => (1e-2, "centi"),
        ".MILLI." => (1e-3, "milli"),
        ".MICRO." => (1e-6, "micro"),
        ".NANO." => (1e-9, "nano"),
        ".PICO." => (1e-12, "pico"),
        ".FEMTO." => (1e-15, "femto"),
        ".ATTO." => (1e-18, "atto"),
        _ => return None,
    })
}

/// The metres in one of an SI length unit statement, and its words: `( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )`.
fn si_metres(statement: &str) -> Option<(f64, String)> {
    let upper = statement.to_ascii_uppercase();
    let at = upper.find("SI_UNIT")?;
    let args = upper[at..].split('(').nth(1)?.split(')').next()?;
    let mut parts = args.split(',').map(str::trim);
    let (prefix, base) = (parts.next()?, parts.next()?);
    if base != ".METRE." {
        return None;
    }
    let (scale, word) = prefix_scale(prefix)?;
    Some((scale, format!("{word}metres")))
}

fn one_unit(id: u64, all: &HashMap<u64, String>) -> Option<One> {
    let statement = all.get(&id)?;
    let upper = statement.to_ascii_uppercase();
    if !upper.contains("LENGTH_UNIT") {
        return None;
    }
    if upper.contains("CONVERSION_BASED_UNIT") {
        let name = statement.split('\'').nth(1).unwrap_or("").trim().to_ascii_lowercase();
        let (metres, word) = match name.as_str() {
            "inch" | "inches" | "in" => (0.0254, "inches"),
            "foot" | "feet" | "ft" => (0.3048, "feet"),
            other => return Some(One::Not(if other.is_empty() { "a unit with no name".to_string() } else { other.to_string() })),
        };
        // The measure it is given in, where that is an SI length: INCH is 25.4 mm.
        let measure = refs(statement.split("CONVERSION_BASED_UNIT").nth(1).unwrap_or("")).into_iter().next().and_then(|m| all.get(&m));
        if let Some(measure) = measure {
            let upper = measure.to_ascii_uppercase();
            let factor = upper.split("LENGTH_MEASURE(").nth(1).and_then(|s| s.split(')').next()).and_then(|s| s.trim().parse::<f64>().ok());
            let inner = refs(&upper).into_iter().last().and_then(|u| all.get(&u)).and_then(|s| si_metres(s));
            if let (Some(factor), Some((scale, inner_word))) = (factor, inner) {
                let given = factor * scale;
                if ((given - metres) / metres).abs() > 1e-4 {
                    let shown = if scale == 1e-3 { format!("{factor} millimetres") } else { format!("{factor} {inner_word}") };
                    return Some(One::Disagrees(format!("names {} but gives one as {shown}", word)));
                }
            }
        }
        return Some(One::Read(if metres == 0.0254 { Unit::In } else { Unit::Ft }));
    }
    match si_metres(statement) {
        Some((scale, word)) => Some(if scale == 1e-3 {
            One::Read(Unit::Mm)
        } else if scale == 1e-2 {
            One::Read(Unit::Cm)
        } else if scale == 1.0 {
            One::Read(Unit::M)
        } else {
            One::Not(word)
        }),
        None => Some(One::Not("a length unit of another kind".to_string())),
    }
}

fn said_unit(one: &One) -> String {
    match one {
        One::Read(u) => u.said().to_string(),
        One::Not(words) => words.clone(),
        One::Disagrees(words) => words.clone(),
    }
}

/// The length unit the file states: the one its shape's context names (`GLOBAL_UNIT_ASSIGNED_CONTEXT`, the entity in its list that is a length
/// unit), never the first length unit statement in the text (a unit given by conversion stands after the SI unit it is given in, or before it:
/// the order of two statements is the writer's). `(Some(unit), None)`: read. `(None, None)`: the file states no length unit. `(None, Some(words))`:
/// it states one that is not read, or two, or one that cannot be followed, said as the file's own sentence beginning "the file".
pub fn unit_in(text: &str) -> (Option<Unit>, Option<String>) {
    let all = statements(text);
    let mut contexts: Vec<Vec<u64>> = Vec::new();
    let mut ids: Vec<&u64> = all.keys().collect();
    ids.sort();
    for statement in ids.into_iter().map(|id| &all[id]) {
        let upper = statement.to_ascii_uppercase();
        if let Some(at) = upper.find("GLOBAL_UNIT_ASSIGNED_CONTEXT") {
            let inside = &upper[at + "GLOBAL_UNIT_ASSIGNED_CONTEXT".len()..];
            let list = inside.trim_start().strip_prefix('(').and_then(|s| s.split("))").next()).unwrap_or("");
            contexts.push(refs(list));
        }
    }
    let any_length_unit = all.values().any(|s| s.to_ascii_uppercase().contains("LENGTH_UNIT"));
    if contexts.is_empty() {
        return if any_length_unit { (None, Some("names a length unit that could not be found".to_string())) } else { (None, None) };
    }
    // Every length unit each context lists is followed (call 312, N1): one context that lists two that differ is two units, as two contexts are.
    // A reference to a statement the file does not have cannot be followed, and could be a length unit.
    let mut found: Vec<One> = Vec::new();
    let mut not_followed = false;
    for list in &contexts {
        let before = found.len();
        for id in list {
            if !all.contains_key(id) {
                not_followed = true;
            } else if let Some(one) = one_unit(*id, &all) {
                found.push(one);
            }
        }
        // A context that lists no length unit, where the file states one, does not lead to it.
        if found.len() == before && any_length_unit {
            not_followed = true;
        }
    }
    if found.is_empty() {
        // A context that lists no length unit, in a file that states none, is a file that states no unit (N3).
        return if any_length_unit || not_followed { (None, Some("names a length unit that could not be found".to_string())) } else { (None, None) };
    }
    // Units that differ, in one context or in two: every one named, in the file's order, each once (call 314, T2).
    let mut differ: Vec<String> = Vec::new();
    for word in found.iter().map(said_unit) {
        if !differ.contains(&word) {
            differ.push(word);
        }
    }
    if differ.len() > 1 {
        let count = match differ.len() {
            2 => "two".to_string(),
            3 => "three".to_string(),
            4 => "four".to_string(),
            5 => "five".to_string(),
            n => n.to_string(),
        };
        let last = differ.pop().unwrap_or_default();
        return (None, Some(format!("names {count} different length units ({} and {last})", differ.join(", "))));
    }
    if not_followed {
        return (None, Some("names a length unit that could not be found".to_string()));
    }
    match &found[0] {
        One::Read(u) => (Some(*u), None),
        One::Not(words) => (None, Some(format!("states a length unit that is not read ({words})"))),
        One::Disagrees(words) => (None, Some(format!("{words}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(units: &str, list: &str) -> String {
        format!("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n#1 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT\n(({list})) REPRESENTATION_CONTEXT('c','3D') );\n{units}\nENDSEC;\nEND-ISO-10303-21;\n")
    }

    const MM: &str = "#2 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );\n#3 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );";
    const INCH: &str = "#4 = ( CONVERSION_BASED_UNIT('INCH',#5) LENGTH_UNIT() NAMED_UNIT(#6) );\n#5 = LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(25.4),#2);\n#6 = DIMENSIONAL_EXPONENTS(1.,0.,0.,0.,0.,0.,0.);";

    #[test]
    fn the_unit_the_context_names_is_read() {
        assert_eq!(unit_in(&file(MM, "#2,#3")), (Some(Unit::Mm), None));
        assert_eq!(unit_in(&file("#2=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.CENTI.,.METRE.));", "#2")), (Some(Unit::Cm), None));
        assert_eq!(unit_in(&file("#2=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.));", "#2")), (Some(Unit::M), None));
    }

    #[test]
    fn a_unit_given_by_conversion_is_the_unit_in_either_order_of_the_two_statements() {
        // The millimetre first, the inch given in it, the context naming the inch: the usual way.
        assert_eq!(unit_in(&file(&format!("{MM}\n{INCH}"), "#4,#3")), (Some(Unit::In), None));
        // The two statements the other way about.
        assert_eq!(unit_in(&file(&format!("{INCH}\n{MM}"), "#4,#3")), (Some(Unit::In), None));
        let foot = "#4 = ( CONVERSION_BASED_UNIT('FOOT',#5) LENGTH_UNIT() NAMED_UNIT(#6) );\n#5 = LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(304.8),#2);";
        assert_eq!(unit_in(&file(&format!("{foot}\n{MM}"), "#4")), (Some(Unit::Ft), None));
    }

    #[test]
    fn a_name_and_a_measure_that_disagree_leave_the_unit_unread_and_say_what_the_file_gives() {
        let bad = INCH.replace("25.4", "10");
        let (unit, said) = unit_in(&file(&format!("{MM}\n{bad}"), "#4"));
        assert_eq!(unit, None);
        let said = said.unwrap();
        assert!(said.contains("inches") && said.contains("10 millimetres"), "{said}");
    }

    #[test]
    fn a_unit_not_read_is_said_in_words_and_not_as_the_files_own_statement() {
        let (unit, said) = unit_in(&file("#2 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.KILO.,.METRE.) );", "#2"));
        assert_eq!(unit, None);
        assert_eq!(said.as_deref(), Some("states a length unit that is not read (kilometres)"));
        let (_, said) = unit_in(&file("#4=(CONVERSION_BASED_UNIT('YARD',#5)LENGTH_UNIT()NAMED_UNIT(#6));", "#4"));
        assert!(said.unwrap().contains("yard"));
    }

    #[test]
    fn two_contexts_that_name_different_units_are_said_and_not_read() {
        let text = "ISO-10303-21;\nDATA;\n#1=(GLOBAL_UNIT_ASSIGNED_CONTEXT((#3)));\n#2=(GLOBAL_UNIT_ASSIGNED_CONTEXT((#4)));\n#3=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));\n#4=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.));\nENDSEC;";
        let (unit, said) = unit_in(text);
        assert_eq!(unit, None);
        assert!(said.unwrap().contains("two different length units (millimetres and metres)"));
    }

    #[test]
    fn a_unit_the_context_does_not_lead_to_is_not_found_and_a_file_with_none_states_none() {
        let (unit, said) = unit_in(&file(MM, "#99"));
        assert_eq!(unit, None);
        assert_eq!(said.as_deref(), Some("names a length unit that could not be found"));
        assert_eq!(unit_in("ISO-10303-21;\nDATA;\nENDSEC;"), (None, None));
    }

    #[test]
    fn a_readers_words_are_cut_to_its_message() {
        let said = broken("Parse(TokenizeFailed(Error while tokenizing STEP input\n0: at line 9, in Tag:\nDATA;\n^\n\n))");
        assert_eq!(said, "the file is not a whole STEP file, or it is damaged: export it again from the program that made it (Error while tokenizing STEP input)");
    }
}
