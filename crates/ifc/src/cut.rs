//! A file with lines gone from it (call 543, contract 543I): what its other lines still point at and it does not hold.

use super::*;

/// How many missing things are named one by one before the rest are counted.
const NAMED: usize = 6;

/// One thing the file points at and does not hold.
#[derive(Default)]
struct Missing {
    lines: usize,
    /// What the lines that point at it say it was, in the words the reader has for a kind.
    kinds: BTreeSet<String>,
}

/// "7 lines point at #106, which is not in the file: the file is cut or damaged. They say it was a wall". None for a file that
/// holds everything its lines point at.
pub(super) fn cut_said(file: &File) -> Option<String> {
    let mut missing: BTreeMap<u64, Missing> = BTreeMap::new();
    let mut lines = 0;
    for e in file.entities.values() {
        let mut to = BTreeSet::new();
        e.args.iter().for_each(|v| points_at(v, &mut to));
        to.retain(|id| !file.entities.contains_key(id) && !file.passed.contains(id));
        lines += usize::from(!to.is_empty());
        for id in to {
            let m = missing.entry(id).or_default();
            m.lines += 1;
            m.kinds.extend(kind_by(file, e, id));
        }
    }
    let count = |n: usize| if n == 1 { "1 line".to_string() } else { format!("{n} lines") };
    let point = if lines == 1 { "points" } else { "point" };
    let kind = |m: &Missing| match m.kinds.len() {
        1 => m.kinds.first().map(|k| format!("{} {k}", if k.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" })),
        _ => None,
    };
    const CUT: &str = "the file is cut or damaged";
    if let (1, Some((id, m))) = (missing.len(), missing.first_key_value()) {
        let was = kind(m).map(|k| format!(". {} it was {k}", if lines == 1 { "It says" } else { "They say" })).unwrap_or_default();
        return Some(format!("{} {point} at #{id}, which is not in the file: {CUT}{was}", count(lines)));
    }
    if missing.is_empty() {
        return None;
    }
    // Those whose kind is said first: a wall gone matters more to a person than a point of its outline.
    let mut each: Vec<(bool, u64, String)> = missing.iter().map(|(id, m)| (kind(m).is_none(), *id, format!("#{id}{} ({})", kind(m).map(|k| format!(", {k}")).unwrap_or_default(), count(m.lines)))).collect();
    each.sort();
    let more = each.len().saturating_sub(NAMED);
    let named: Vec<String> = each.into_iter().take(NAMED).map(|e| e.2).collect();
    Some(format!("{} {point} at {} things that are not in the file: {CUT}. Not there: {}{}", count(lines), missing.len(), named.join("; "), if more > 0 { format!("; and {more} more") } else { String::new() }))
}

fn points_at(v: &V, out: &mut BTreeSet<u64>) {
    match v {
        V::Ref(id) => drop(out.insert(*id)),
        V::List(all) => all.iter().for_each(|v| points_at(v, out)),
        V::Typed(_, inner) => points_at(inner, out),
        _ => {}
    }
}

/// What a line that points at `id` says it was, where it does: the kind of its type, the kind the standard's own set of notes or
/// quantities on it is for (`Pset_DoorCommon`, `Qto_WallBaseQuantities`), or that it is joined to a wall end to end.
fn kind_by(file: &File, line: &Entity, id: u64) -> Option<String> {
    let r = Reader { file };
    let is_of = |v: &V| Reader::list(v).iter().any(|v| matches!(v, V::Ref(x) if *x == id));
    let class = match line.name.as_str() {
        "IFCRELDEFINESBYTYPE" if is_of(r.arg(line, 4)) => {
            let (_, t) = r.get(r.arg(line, 5))?;
            t.name.strip_suffix("TYPE").or_else(|| t.name.strip_suffix("STYLE"))?.to_string()
        }
        "IFCRELDEFINESBYPROPERTIES" if is_of(r.arg(line, 4)) => {
            let (_, set) = r.get(r.arg(line, 5))?;
            let name = Reader::text(r.arg(set, 2))?;
            let of = name.strip_prefix("Pset_").and_then(|n| n.strip_suffix("Common")).or_else(|| name.strip_prefix("Qto_").and_then(|n| n.strip_suffix("BaseQuantities")))?;
            format!("IFC{}", of.to_ascii_uppercase())
        }
        "IFCRELCONNECTSPATHELEMENTS" => "IFCWALL".to_string(),
        _ => return None,
    };
    // A kind the reader has no word of its own for is not named.
    Some(said(&class)).filter(|k| !k.starts_with('"'))
}
