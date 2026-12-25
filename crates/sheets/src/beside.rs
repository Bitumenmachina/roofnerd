//! What a workbook shows a person that its cells' figures do not say (call 468): a text box, a
//! picture, a comment, a chart, a row hidden or struck through, a format that puts words or
//! another currency beside a figure. The parts of the file are read by name; what they mean for
//! a bid is `buildos_world::bids`'s to say.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use buildos_world::bids::Shown;
use calamine::{Data, Reader, Xlsx};
use quick_xml::events::Event;

type Zip<'a> = zip::ZipArchive<Cursor<&'a [u8]>>;

/// The largest part of a workbook read here.
const MOST: u64 = 64 * 1024 * 1024;

fn part(zip: &mut Zip, name: &str) -> Option<String> {
    let file = zip.by_name(name.trim_start_matches('/')).ok()?;
    let mut text = String::new();
    file.take(MOST).read_to_string(&mut text).ok()?;
    Some(text)
}

/// One element as it opens or closes, or words between.
enum Xml {
    Open(String, BTreeMap<String, String>),
    Close(String),
    Words(String),
}

/// A part as its elements and words, names without their prefixes. An element closed where it
/// opens is both.
fn read(xml: &str) -> Vec<Xml> {
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut out = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Eof) | Err(_) => return out,
            Ok(Event::Start(e)) => out.push(open(&e)),
            Ok(Event::Empty(e)) => {
                let n = e.local_name().as_ref().to_string();
                out.push(open(&e));
                out.push(Xml::Close(n));
            }
            Ok(Event::End(e)) => out.push(Xml::Close(e.local_name().as_ref().to_string())),
            Ok(Event::Text(t)) => out.push(Xml::Words(t.to_string())),
            Ok(Event::CData(t)) => out.push(Xml::Words(t.to_string())),
            // An entity is an event of its own: "&amp;", "&#233;".
            Ok(Event::GeneralRef(r)) => {
                let r = format!("&{};", &*r);
                out.push(Xml::Words(quick_xml::escape::unescape(&r).map(|w| w.into_owned()).unwrap_or(r)));
            }
            _ => {}
        }
    }
}

fn open(e: &quick_xml::events::BytesStart) -> Xml {
    let words = |raw: &str| quick_xml::escape::unescape(raw).map(|w| w.into_owned()).unwrap_or_else(|_| raw.to_string());
    let attributes = e.attributes().flatten().map(|a| (a.key.local_name().as_ref().to_string(), words(&a.value))).collect();
    Xml::Open(e.local_name().as_ref().to_string(), attributes)
}

/// What a part points at: each by its id, its kind (the last word of its type) and its path.
fn pointed(zip: &mut Zip, from: &str) -> Vec<(String, String, String)> {
    let (folder, file) = from.rsplit_once('/').unwrap_or(("", from));
    let Some(xml) = part(zip, &format!("{folder}/_rels/{file}.rels")) else { return Vec::new() };
    read(&xml)
        .into_iter()
        .filter_map(|x| {
            let Xml::Open(n, a) = x else { return None };
            if n != "Relationship" || a.get("TargetMode").is_some_and(|m| m == "External") {
                return None;
            }
            let target = a.get("Target")?;
            let mut path: Vec<&str> = if target.starts_with('/') { Vec::new() } else { folder.split('/').filter(|p| !p.is_empty()).collect() };
            for p in target.split('/').filter(|p| !p.is_empty() && *p != ".") {
                if p == ".." {
                    path.pop();
                } else {
                    path.push(p);
                }
            }
            Some((a.get("Id")?.clone(), a.get("Type")?.rsplit('/').next().unwrap_or_default().to_string(), path.join("/")))
        })
        .collect()
}

/// The workbook's tabs in their order: each name, what kind of tab, and its part.
fn tabs(zip: &mut Zip) -> Vec<(String, String, String)> {
    let Some(xml) = part(zip, "xl/workbook.xml") else { return Vec::new() };
    let parts = pointed(zip, "xl/workbook.xml");
    read(&xml)
        .into_iter()
        .filter_map(|x| {
            let Xml::Open(n, a) = x else { return None };
            if n != "sheet" {
                return None;
            }
            let (_, kind, path) = parts.iter().find(|(id, _, _)| Some(id) == a.get("id"))?;
            Some((a.get("name")?.clone(), kind.clone(), path.clone()))
        })
        .collect()
}

/// The things a drawing part holds, each by its kind, with its words where it has any.
fn drawn(xml: &str) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = Vec::new();
    let (mut shape, mut chart, mut words, mut in_words, mut skip) = (false, false, String::new(), false, 0usize);
    for x in read(xml) {
        // A second way of writing the same thing, for an older program.
        match &x {
            Xml::Open(n, _) if n == "Fallback" => skip += 1,
            Xml::Close(n) if n == "Fallback" => skip = skip.saturating_sub(1),
            _ => {}
        }
        if skip > 0 {
            continue;
        }
        match x {
            Xml::Open(n, _) => match n.as_str() {
                "sp" => (shape, words) = (true, String::new()),
                "graphicFrame" => chart = false,
                "chart" => chart = true,
                "t" => in_words = shape,
                "pic" => out.push(("a picture", String::new())),
                "cxnSp" => out.push(("a line", String::new())),
                _ => {}
            },
            Xml::Close(n) => match n.as_str() {
                "sp" => {
                    let said = words.split_whitespace().collect::<Vec<_>>().join(" ");
                    out.push((if said.is_empty() { "a shape" } else { "a text box" }, said));
                    shape = false;
                }
                "p" if shape => words.push(' '),
                "t" => in_words = false,
                "graphicFrame" => out.push((if chart { "a chart" } else { "a drawing" }, String::new())),
                _ => {}
            },
            Xml::Words(w) => {
                if in_words {
                    words.push_str(&w);
                }
            }
        }
    }
    out
}

/// The words of each comment on a comments part.
fn comments(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut words, mut in_words) = (String::new(), false);
    for x in read(xml) {
        match x {
            Xml::Open(n, _) => match n.as_str() {
                "comment" | "threadedComment" => words.clear(),
                "t" | "text" => in_words = true,
                _ => {}
            },
            Xml::Close(n) => match n.as_str() {
                "comment" | "threadedComment" => out.push(words.split_whitespace().collect::<Vec<_>>().join(" ")),
                "t" | "text" => in_words = false,
                _ => {}
            },
            Xml::Words(w) => {
                if in_words {
                    words.push_str(&w);
                }
            }
        }
    }
    out
}

/// What the workbook holds that is no cell, each said by its kind and its tab: "a text box on tab
/// Scope: its words". A page's header and footer are not among them.
pub fn beside(bytes: &[u8]) -> Vec<String> {
    let Ok(mut zip) = zip::ZipArchive::new(Cursor::new(bytes)) else { return Vec::new() };
    let mut out = Vec::new();
    for (name, kind, path) in tabs(&mut zip) {
        let mut found: Vec<(&'static str, String)> = Vec::new();
        for (_, pointed_at, at) in pointed(&mut zip, &path) {
            let Some(xml) = part(&mut zip, &at) else { continue };
            match pointed_at.as_str() {
                "drawing" => found.extend(drawn(&xml)),
                "comments" => found.extend(comments(&xml).into_iter().map(|w| ("a comment", w))),
                _ => {}
            }
        }
        // A tab that is a chart and nothing else is one whatever its drawing holds.
        if kind == "chartsheet" && !found.iter().any(|(k, _)| *k == "a chart") {
            found.insert(0, ("a chart", String::new()));
        }
        out.extend(found.into_iter().map(|(what, words)| format!("{what} on tab {name}{}{words}", if words.is_empty() { "" } else { ": " })));
    }
    out
}

/// What the tab that was read shows of its cells: struck through, a row hidden, a figure's format,
/// and which cells hold a figure and not words. By the row's number in the file and the cell's
/// place in its row, as `read` gives them.
pub fn shown(bytes: &[u8], tab: &str) -> Shown {
    let mut out = Shown::default();
    let Ok(mut book) = Xlsx::new(Cursor::new(bytes)) else { return out };
    let Ok(range) = book.worksheet_range(tab) else { return out };
    let (top, left) = range.start().unwrap_or((0, 0));
    let styles = book.worksheet_style(tab).ok();
    for (i, row) in range.rows().enumerate() {
        let at = top + i as u32;
        for (j, cell) in row.iter().enumerate() {
            if matches!(cell, Data::Empty) {
                continue;
            }
            let key = (at as usize + 1, j);
            let style = styles.as_ref().and_then(|s| s.get((at, left + j as u32)));
            if style.and_then(|s| s.font.as_ref()).is_some_and(|f| f.strikethrough) {
                out.struck.insert(key);
            }
            if matches!(cell, Data::Int(_) | Data::Float(_)) {
                out.figures.insert(key);
                if let Some(format) = style.and_then(|s| s.number_format.as_ref()) {
                    out.formats.insert(key, format.format_code.clone());
                }
            }
        }
    }
    let Ok(mut zip) = zip::ZipArchive::new(Cursor::new(bytes)) else { return out };
    let path = tabs(&mut zip).into_iter().find(|(n, _, _)| n == tab).map(|(_, _, p)| p);
    if let Some(xml) = path.and_then(|p| part(&mut zip, &p)) {
        let mut number = 0usize;
        for x in read(&xml) {
            let Xml::Open(n, a) = x else { continue };
            if n != "row" {
                continue;
            }
            number = a.get("r").and_then(|r| r.parse().ok()).unwrap_or(number + 1);
            let flat = a.get("ht").and_then(|h| h.parse::<f64>().ok()).is_some_and(|h| h <= 0.0);
            if flat || a.get("hidden").is_some_and(|h| h == "1" || h == "true") {
                out.hidden.insert(number);
            }
        }
    }
    out
}
