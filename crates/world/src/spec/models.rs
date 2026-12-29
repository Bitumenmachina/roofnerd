//! Which model a sheet's lines are of, and what kind of thing the sheet says it is (contract 543P points 2 and 6). Ours.
//!
//! A maker's sheet of more than one model writes them three ways: a block of lines under each model's own line; a table with
//! a row to each model, under a heading that starts with "Model"; or a table with a column to each, the models along its first
//! row. The lines of one model are what stands over all of them and its own.

use super::{after_label, by_between, figures, kind_said, order_named, plain, text, way_of, words_of, Found, Line, MODEL_LABELS};

/// Whether a word is written as a model number is: a figure in it, and no unit's mark.
fn numbered(word: &str) -> bool {
    word.chars().any(|c| c.is_ascii_digit()) && !word.contains(['"', '\'', '='])
}

/// Whether the model a sheet gives is the one asked for: the same in any capitals, whole or by its first word.
pub(super) fn is_called(model: &str, asked: &str) -> bool {
    crate::check::same_name(model, asked) || model.split_whitespace().next().is_some_and(|w| crate::check::same_name(w, asked))
}

/// The models a line gives by its label: "Model BX-060" one, "Models: BX-060, BX-100" and "Model   BX-060   BX-100" two.
/// None where the line only speaks of a model ("Replaces model BX-050").
/// The second says that they stand along a row with only spaces between: models only where the lines under them have a figure to each.
fn given(line: &str) -> (Vec<String>, bool) {
    let lower = line.to_ascii_lowercase();
    // "Models" is "model" for more than one.
    let one = match lower.find("models") {
        Some(at) if !lower[at + 6..].starts_with(|c: char| c.is_ascii_alphabetic()) => format!("{}{}", &line[..at + 5], &line[at + 6..]),
        _ => line.to_string(),
    };
    let lower = one.to_ascii_lowercase();
    if let Some(at) = MODEL_LABELS.iter().filter_map(|l| lower.find(l)).min() {
        if words_of(&lower[..at]).iter().any(|w| matches!(w.as_str(), "fits" | "fit" | "replaces" | "for" | "with" | "use" | "uses" | "see" | "to" | "coil" | "this" | "these" | "all" | "other")) {
            return (Vec::new(), false);
        }
    }
    let Some(value) = after_label(&one, &MODEL_LABELS) else { return (Vec::new(), false) };
    // Every column of it, not the first alone.
    let whole = one.find(value.as_str()).map(|at| one[at..].trim().to_string()).unwrap_or_else(|| value.clone());
    let listed: Vec<String> = whole.split([',', '/']).flat_map(|p| p.split("   ")).flat_map(|p| p.split(" and ")).map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
    let whole_ones = |v: &[String]| v.len() > 1 && v.iter().all(|m| numbered(m) && m.len() >= 3 && !m.contains(' ') && m.chars().any(|c| c.is_ascii_alphabetic()) && figures(&plain(m)).iter().all(|f| f.unit.is_none()));
    if whole_ones(&listed) {
        return (listed, false);
    }
    let words: Vec<String> = whole.split_whitespace().map(str::to_string).collect();
    if whole_ones(&words) {
        return (words, true);
    }
    (one_of(value), false)
}

/// The one model a label's value gives; none where it is only words.
fn one_of(value: String) -> Vec<String> {
    if !value.split_whitespace().take(2).any(numbered) {
        return Vec::new();
    }
    // Sizes that run on after it are not of its name.
    let c = plain(&value);
    match figures(&c).iter().find(|f| f.unit.is_some()) {
        Some(_) => value.split([' ', ',']).next().map(|w| vec![w.to_string()]).unwrap_or_default(),
        None => vec![value],
    }
}

/// The columns of a table of models by its heading ("Model Width Depth Height"), past the model's own; None where the line is
/// no such heading. A column is what is written over it, with its unit where it has one.
fn heading(line: &str) -> Option<Vec<String>> {
    let lower = line.trim_start().to_ascii_lowercase();
    if !lower.starts_with("model") || line.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let rest = line.trim_start()[5..].trim_start_matches(['s', 'S']);
    let rest = ["number", "no.", "no", "#"].iter().find_map(|w| rest.trim_start().get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).map(|_| &rest.trim_start()[w.len()..])).unwrap_or(rest).trim_start_matches([':', '.', ' ']);
    if !words_of(rest).iter().any(|w| way_of(w).is_some() || order_named(&plain(w)).is_some()) {
        return None;
    }
    if order_named(&plain(rest)).is_some() {
        return Some(vec![rest.trim().to_string()]);
    }
    if rest.contains("   ") {
        return Some(rest.split("   ").map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect());
    }
    // One space between columns: each ends with its size's word, or "weight", and the brackets after it.
    let (mut out, mut now): (Vec<String>, Vec<&str>) = (Vec::new(), Vec::new());
    for word in rest.split_whitespace() {
        if word.starts_with('(') && now.is_empty() {
            if let Some(last) = out.last_mut() {
                last.push(' ');
                last.push_str(word);
                continue;
            }
        }
        now.push(word);
        if way_of(word).is_some() || word.eq_ignore_ascii_case("weight") {
            out.push(now.join(" "));
            now.clear();
        }
    }
    if !now.is_empty() {
        out.push(now.join(" "));
    }
    Some(out)
}

/// A row of a table of models, read as a line to each column; None where its figures are not one to a column.
fn row(line: &str, columns: &[String], tall: f64, over: &str) -> Option<Vec<Line>> {
    let trimmed = line.trim();
    let model = trimmed.split_whitespace().next()?;
    let rest = trimmed[model.len()..].trim();
    let made = |read: String| Line { read, said: trimmed.to_string(), note: Some(format!("under \u{201c}{over}\u{201d}")), tall };
    let named = |column: &str, cell: &str| made(format!("{}: {cell}", column.trim_end_matches(':')));
    if let [only] = columns {
        return Some(vec![named(only, rest)]);
    }
    let cells: Vec<&str> = rest.split("   ").map(str::trim).filter(|c| !c.is_empty()).collect();
    if cells.len() == columns.len() {
        return Some(columns.iter().zip(cells).map(|(col, cell)| named(col, cell)).collect());
    }
    let c = plain(rest);
    let found = figures(&c);
    if found.len() != columns.len() || found.first().is_none_or(|f| !text(&c, 0, f.span.0).trim().is_empty()) {
        return None;
    }
    let ends = found.iter().skip(1).map(|f| f.span.0).chain([c.len()]);
    Some(columns.iter().zip(found.iter().zip(ends)).map(|(col, (f, end))| named(col, text(&c, f.span.0, end).trim())).collect())
}

/// The figure a line gives in each of `n` columns, with the line's own name before it: "Width 17 in 24 in" for the second of
/// two is "Width: 24 in". None where the line's figures are not one to a column.
fn in_column(line: &str, n: usize, at: usize) -> Option<String> {
    let cells: Vec<&str> = line.split("   ").map(str::trim).filter(|c| !c.is_empty()).collect();
    if n > 0 && cells.len() == n + 1 && cells[1..].iter().all(|c| c.chars().any(|d| d.is_ascii_digit())) {
        return Some(format!("{}: {}", cells[0].trim_end_matches(':'), cells[at + 1]));
    }
    let c = plain(line);
    let found = figures(&c);
    let apart = found.windows(2).all(|w| !by_between(&c, w[0].span.1, w[1].span.0) && words_of(&text(&c, w[0].span.1, w[1].span.0)).iter().all(|w| matches!(w.as_str(), "lb" | "lbs" | "kg")));
    let label = text(&c, 0, found.first()?.span.0);
    if found.len() != n || !apart || words_of(&label).is_empty() {
        return None;
    }
    let end = found.get(at + 1).map_or(c.len(), |f| f.span.0);
    Some(format!("{}: {}", label.trim().trim_end_matches(':'), text(&c, found[at].span.0, end).trim()))
}

/// The models a sheet gives, each with the line that gives it, and the lines to read: for the one asked for, what stands over
/// every model and its own; for a sheet of one model or none, all of them. Refused where the one asked for is not there.
pub(super) fn lines_of(lines: &[(String, f64)], asked: Option<&str>) -> Result<(Vec<Found<String>>, Vec<Line>), String> {
    let as_is = |(line, tall): &(String, f64)| Line { read: line.clone(), said: line.clone(), note: None, tall: *tall };
    let mut models: Vec<Found<String>> = Vec::new();
    // Whose each line is: None, every model's.
    let mut whose: Vec<(Option<Vec<String>>, Vec<Line>)> = Vec::new();
    let mut add = |value: &str, line: &str| {
        if !models.iter().any(|m| crate::check::same_name(&m.value, value)) {
            models.push(Found { value: value.to_string(), line: line.to_string(), note: None });
        }
    };
    let mut now: Option<Vec<String>> = None;
    let mut columns: Vec<String> = Vec::new();
    let mut n = 0;
    while n < lines.len() {
        let (line, tall) = &lines[n];
        if let Some(over) = heading(line) {
            let mut next = n + 1;
            while let Some((row_line, row_tall)) = lines.get(next) {
                let Some(model) = row_line.split_whitespace().next().filter(|w| numbered(w)) else { break };
                if figures(&plain(&row_line.trim()[model.len()..])).is_empty() {
                    break;
                }
                add(model, row_line);
                whose.push((Some(vec![model.to_string()]), row(row_line, &over, *row_tall, line.trim()).unwrap_or_else(|| vec![as_is(&lines[next])])));
                next += 1;
            }
            if next > n + 1 {
                now = None;
                n = next;
                continue;
            }
        }
        let (mut its, by_spaces) = given(line);
        // Up to the first line of figures under them.
        let under = by_spaces && lines[n + 1..].iter().take_while(|(l, _)| given(l).0.is_empty()).any(|(l, _)| in_column(l, its.len(), 0).is_some());
        if by_spaces && !under {
            its = one_of(its.join(" "));
        }
        if !its.is_empty() {
            its.iter().for_each(|m| add(m, line));
            columns = if its.len() > 1 { its.clone() } else { Vec::new() };
            // Models along a row are over their columns where the lines under them have a figure to each; else what follows is theirs together.
            now = Some(its);
            whose.push((now.clone(), vec![as_is(&lines[n])]));
        } else if columns.len() > 1 && (0..columns.len()).all(|at| in_column(line, columns.len(), at).is_some()) {
            for (at, model) in columns.iter().enumerate() {
                let read = in_column(line, columns.len(), at).unwrap_or_default();
                whose.push((Some(vec![model.clone()]), vec![Line { read, said: line.clone(), note: Some(format!("under {model}")), tall: *tall }]));
            }
        } else {
            whose.push((now.clone(), vec![as_is(&lines[n])]));
        }
        n += 1;
    }
    // A model with no figure in it ("Model Nova") is the sheet's where it gives no other; a table's heading is no model.
    if models.is_empty() {
        if let Some((value, line)) = lines.iter().filter(|l| heading(&l.0).is_none()).find_map(|(l, _)| after_label(l, &MODEL_LABELS).map(|v| (v, l))) {
            models.push(Found { value, line: line.clone(), note: None });
        }
    }
    let asked = match asked {
        Some(asked) => match models.iter().find(|m| is_called(&m.value, asked)) {
            Some(m) => Some(m.value.clone()),
            None if models.is_empty() => return Err(format!("it gives no model, so {asked:?} is not on it")),
            None => return Err(format!("{asked:?} is not a model on it; it has {}", models.iter().map(|m| m.value.as_str()).collect::<Vec<_>>().join(", "))),
        },
        None => None,
    };
    let its = |w: &Option<Vec<String>>| match (w, &asked) {
        (Some(w), Some(asked)) => w.iter().any(|m| crate::check::same_name(m, asked)),
        _ => true,
    };
    let read = whose.into_iter().filter(|(w, _)| its(w)).flat_map(|(_, l)| l).collect();
    Ok((models, read))
}

/// The kind of thing the sheet's own lines say it is, and the words that say so: a short line, or what a line says before its
/// model or after "Type:", that ends in the name of a kind ("Gas Furnace Model BX96-080"). A word that is as often one part of
/// a thing (a cabinet, a fan, a light) is taken only where no line says better.
pub(super) fn kind_on(lines: &[Line]) -> Option<(crate::Kind, String)> {
    let mut found: Vec<(crate::Kind, &'static str, String)> = Vec::new();
    for line in lines.iter().filter(|l| l.read == l.said) {
        let mut said = line.said.trim();
        if let Some((label, rest)) = said.split_once(':') {
            let label = words_of(label);
            if label.iter().any(|w| matches!(w.as_str(), "type" | "description" | "product" | "equipment" | "category" | "item" | "series")) {
                said = rest.trim();
            } else if !label.contains(&"model".to_string()) {
                continue;
            }
        }
        let lower = said.to_ascii_lowercase();
        let end = MODEL_LABELS.iter().filter_map(|l| lower.find(l)).chain(lower.find(|c: char| c.is_ascii_digit() || matches!(c, ',' | '(' | ';'))).min().unwrap_or(said.len());
        let phrase = said[..end].trim().trim_end_matches(['-', '\u{2013}', '\u{2014}', ' ']);
        let words = words_of(phrase);
        if words.is_empty() || words.len() > 6 {
            continue;
        }
        // It ends in the kind's own words: "Heat pump", not "Heat pump accessories".
        let ends = (0..words.len()).find_map(|from| kind_said(&words[from..].join(" ")).filter(|(_, word)| *word == words[from..].join(" ")));
        if let Some((kind, word)) = ends {
            found.push((kind, word, phrase.to_string()));
        }
    }
    let weak = |word: &str| matches!(word, "cabinet" | "casework" | "shelf" | "shelving" | "light" | "table" | "bench" | "fan" | "pump" | "register" | "grille" | "range" | "heater");
    found.iter().find(|(_, word, _)| !weak(word)).or(found.first()).map(|(kind, _, said)| (*kind, said.clone()))
}
