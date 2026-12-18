//! An OBJ file by `tobj`: one reading, triangulated, one index to a vertex; nothing else is tried. Only faces make a body: a point or a line
//! alone is not one. A point no face uses is left out of the extent and counted.
//!
//! Before the reader has the file (call 312): the three bytes a Windows editor writes first (EF BB BF) are taken off, as not part of the
//! file (N4); and a point is given the reader as its first three numbers (N5). A fourth number alone is a weight for curves, which a face
//! does not use (the reader would divide the point by it): it is not used, and a point that carries one that is not 1 is counted. More numbers
//! than four after a point (a colour, with or without a fourth) are not read.
//!
//! A line the reader does not know (call 314, T1) is not passed over in silence: a line that is not empty, not a comment and does not begin
//! with a word OBJ has is counted, the first kept with its line number, and a body with any has no sizes. The reader would pass over such a
//! line, and a point written `V` or with the three bytes in the middle of a file is then lost and every face after it reads one point off.
//! A point whose fourth word is not a number (`x`, `nan`, `inf`) is such a line too (T3).

use std::path::Path;

use crate::{without_mark, Body, Format};

/// The words an OBJ line begins with: its points, faces and groups, its materials, and the words of its curves and surfaces.
const WORDS: &[&[u8]] = &[
    b"v", b"vt", b"vn", b"vp", b"f", b"l", b"p", b"o", b"g", b"s", b"mtllib", b"usemtl", b"usemap", b"cstype", b"deg", b"bmat", b"step", b"curv", b"curv2", b"surf", b"parm", b"trim", b"hole", b"scrv", b"sp", b"end", b"con", b"mg", b"bevel", b"c_interp", b"d_interp", b"lod", b"shadow_obj", b"trace_obj", b"ctech", b"stech", b"maplib", b"call", b"csh",
];

/// The file as the reader is given it, and what was found on the way.
struct Prepared {
    text: Vec<u8>,
    /// Points with a fourth number, alone, that is not 1.
    weighted: usize,
    /// Lines not read, and the first of them as a person is shown it: `line 4: "V 500 0 0"`.
    unread: usize,
    unread_first: Option<String>,
}

pub fn read(path: &Path) -> Result<Body, String> {
    let bytes = std::fs::read(path).map_err(|_| said(tobj::LoadError::OpenFileFailed))?;
    let Prepared { text, weighted, unread, unread_first } = prepare(without_mark(&bytes));
    let options = tobj::LoadOptions { triangulate: true, single_index: true, ignore_points: true, ignore_lines: true };
    // The materials a file names are read beside it, as `tobj::load_obj` reads them; none of them is used.
    let loaded = tobj::load_obj_buf(&mut std::io::Cursor::new(&text), &options, |mat_path| {
        let full_path = match path.parent() {
            Some(parent) => parent.join(mat_path),
            None => mat_path.to_owned(),
        };
        tobj::load_mtl(full_path)
    });
    let (models, _materials) = match loaded {
        Ok(read) => read,
        // A face that names a point the file does not have, in a file with a line not read: the line is the cause (a point written so that it
        // was not read), and the body comes in without sizes, saying so.
        Err(tobj::LoadError::FaceVertexOutOfBounds | tobj::LoadError::FaceTexCoordOutOfBounds | tobj::LoadError::FaceNormalOutOfBounds | tobj::LoadError::FaceColorOutOfBounds) if unread > 0 => {
            return Ok(Body { format: Format::Obj, lo: [0.0; 3], hi: [0.0; 3], unit: None, unit_unread: None, triangles: 0, solids: 0, faces: 0, unmeshed: 0, unused: 0, weighted, unread, unread_first, dwg: None, read_two_ways: [false; 3] });
        }
        Err(why) => return Err(said(why)),
    };
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let (mut vertices, mut triangles, mut objects) = (0usize, 0usize, 0usize);
    let mut not_a_number = false;
    for model in &models {
        if model.mesh.indices.is_empty() {
            continue;
        }
        objects += 1;
        for point in model.mesh.positions.chunks_exact(3) {
            for i in 0..3 {
                if !point[i].is_finite() {
                    not_a_number = true;
                }
                lo[i] = lo[i].min(point[i] as f64);
                hi[i] = hi[i].max(point[i] as f64);
            }
        }
        vertices += model.mesh.positions.len() / 3;
        triangles += model.mesh.indices.len() / 3;
    }
    if not_a_number {
        return Err("the file has a point that is not a number the program holds (not a number, or beyond any size): export it again from the program that made it (a point is not finite)".to_string());
    }
    if vertices == 0 || triangles == 0 {
        return Err("the file has no faces, so there is no body to size: export it again from the program that made it, as a model with faces (no face line found)".to_string());
    }
    // The extent in double width, from the file's own numbers (call 331, point 1): the reader keeps a point in single width, and a body far
    // from the origin lost its size among the figures of where it stands. The reader's numbers above stay the test of a point beyond any size.
    // The two readings are held against each other (call 335, ruling 2): a direction in which they do not agree has no size.
    let mut read_two_ways = [false; 3];
    if let Some((wide_lo, wide_hi)) = extent_wide(&text) {
        read_two_ways = disagree((wide_lo, wide_hi), (lo, hi));
        (lo, hi) = (wide_lo, wide_hi);
    }
    let unused = unused_points(&text);
    Ok(Body { format: Format::Obj, lo, hi, unit: None, unit_unread: None, triangles, solids: objects, faces: 0, unmeshed: 0, unused, weighted, unread, unread_first, dwg: None, read_two_ways })
}

/// The file with every point's line cut to its first three numbers; the points with a fourth number alone that is not 1, counted; and the lines
/// not read, counted, the first kept. A line ends at a line feed, at a carriage return, or at the two together (call 316, U3), and is given the
/// reader ended by a line feed. A line with no character that shows is an empty line (U1): it can hold no point.
fn prepare(bytes: &[u8]) -> Prepared {
    let mut out = Vec::with_capacity(bytes.len());
    let (mut weighted, mut unread) = (0usize, 0usize);
    let mut unread_first = None;
    for (at, body) in lines(bytes).into_iter().enumerate() {
        if !shows(body) {
            out.push(b'\n');
            continue;
        }
        let lead = body.iter().take_while(|b| **b == b' ' || **b == b'\t').count();
        let trimmed = &body[lead..];
        let word_end = trimmed.iter().position(|b| *b == b' ' || *b == b'\t').unwrap_or(trimmed.len());
        let word = &trimmed[..word_end];
        // A line (`l`) or a point (`p`) is not a face (call 335, ruling 3): the reader would make faces of a line of three points or more
        // (tobj 4.0.5, `src/lib.rs`: `parse_obj_line` reads `l` as it reads `f`), so it is not given the reader. Its line keeps its place.
        if word == b"l" || word == b"p" {
            out.push(b'\n');
            continue;
        }
        let mut not_read = !(trimmed[0] == b'#' || WORDS.contains(&word));
        let mut cut: Option<(String, bool)> = None;
        if word == b"v" {
            if let Ok(text) = std::str::from_utf8(trimmed) {
                let words: Vec<&str> = text.split_whitespace().collect();
                if words.len() >= 5 && !body.ends_with(b"\\") {
                    match words[4].parse::<f64>() {
                        Ok(w) if w.is_finite() => cut = Some((format!("v {} {} {}", words[1], words[2], words[3]), words.len() == 5 && w != 1.0)),
                        // A fourth word that is not a number the program holds: the line is not read (T3). The point keeps its place.
                        _ => {
                            not_read = true;
                            cut = Some((format!("v {} {} {}", words[1], words[2], words[3]), false));
                        }
                    }
                }
            }
        }
        if not_read {
            unread += 1;
            if unread_first.is_none() {
                unread_first = Some(quoted(at + 1, body));
            }
        }
        match cut {
            Some((point, weight)) => {
                out.extend_from_slice(point.as_bytes());
                if weight && !not_read {
                    weighted += 1;
                }
            }
            None => out.extend_from_slice(body),
        }
        out.push(b'\n');
    }
    Prepared { text: out, weighted, unread, unread_first }
}

/// The file's lines, each less its end. A line ends at a line feed, at a carriage return, or at the two together. The end-of-file mark old
/// DOS programs write (Ctrl-Z) and a byte of nothing are taken off a line's end.
fn lines(bytes: &[u8]) -> Vec<&[u8]> {
    let mut found = Vec::new();
    let (mut start, mut at) = (0usize, 0usize);
    while at < bytes.len() {
        if bytes[at] == b'\n' || bytes[at] == b'\r' {
            found.push(&bytes[start..at]);
            if bytes[at] == b'\r' && bytes.get(at + 1) == Some(&b'\n') {
                at += 1;
            }
            start = at + 1;
        }
        at += 1;
    }
    if start < bytes.len() {
        found.push(&bytes[start..]);
    }
    for line in &mut found {
        let mut end = line.len();
        while end > 0 && (line[end - 1] == 0x1a || line[end - 1] == 0) {
            end -= 1;
        }
        *line = &line[..end];
    }
    found
}

/// A character that puts nothing on a screen: a space of any kind, a control character, a mark of no width.
fn unseen(c: char) -> bool {
    c.is_whitespace() || c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}')
}

/// Whether a line has any character that shows. Bytes that are not text show (as the mark of a character that could not be read).
fn shows(line: &[u8]) -> bool {
    String::from_utf8_lossy(line).chars().any(|c| !unseen(c))
}

/// A line not read, as a person is shown it: its number, and at most 40 characters of it in quotes. The three bytes a Windows editor writes
/// first are not shown as a character (they show as nothing), and are said; any other character that does not show is shown as `?` where it
/// is a control character, left out where it has no width, and said (call 316, U2).
fn quoted(number: usize, line: &[u8]) -> String {
    let text = String::from_utf8_lossy(line);
    let mark = text.contains('\u{feff}');
    let other = text.chars().any(|c| c != ' ' && c != '\t' && c != '\u{feff}' && unseen(c));
    let shown: Vec<char> = text.chars().filter(|c| !matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}')).map(|c| if c == '\t' { ' ' } else if c.is_control() { '?' } else { c }).collect();
    let cut = shown.len() > 40;
    let words: String = shown.into_iter().take(40).collect();
    let said = match (mark, other) {
        (true, _) => ", with the three bytes a Windows editor writes at a file's head in it",
        (false, true) => ", with a character in it that does not show",
        (false, false) => "",
    };
    format!("line {number}: \"{words}{}\"{said}", if cut { "..." } else { "" })
}

/// The reader's words, as a person is told them: one plain line first, then its own message in brackets.
fn said(why: tobj::LoadError) -> String {
    use tobj::LoadError as E;
    let own = why.to_string();
    match why {
        E::PositionParseError | E::NormalParseError | E::TexcoordParseError | E::ColorParseError => format!("a number in the file could not be read: numbers are written with a decimal point, not a comma; export it again from the program that made it ({own})"),
        E::FaceVertexOutOfBounds | E::FaceTexCoordOutOfBounds | E::FaceNormalOutOfBounds | E::FaceColorOutOfBounds => format!("the file is damaged: a face names a point the file does not have; export it again from the program that made it ({own})"),
        E::OpenFileFailed | E::ReadError => format!("the file could not be read ({own})"),
        _ => format!("the file is not an OBJ file the program can read, or it is damaged: export it again from the program that made it ({own})"),
    }
}

/// The file's points in double width, and which of them a face uses, as the reader makes its faces (call 335, ruling 1; tobj 4.0.5,
/// `src/lib.rs`): an `f` line of three corners or more is a face (`parse_face`; one or two corners make a point or a line, which are not
/// read); a corner written as a negative number counts back from the points written before its line (`VertexIndices::parse`); a corner
/// written as a positive number is found among the points when the reader closes the object (`export_faces`, from `pop_model` at the next
/// `o` or `g`, at a change of material, and at the file's end), so a face may name a point written after it. A file the reader takes names
/// no point past its object's end, so a positive corner is found here among all the file's points: the same point. A point whose numbers
/// cannot be read here is `None`.
fn points_wide(text: &[u8]) -> (Vec<Option<[f64; 3]>>, Vec<bool>) {
    let mut points: Vec<Option<[f64; 3]>> = Vec::new();
    // Each face's corners: counted back already, or a positive number to be found once all the points are read.
    let mut corners: Vec<i64> = Vec::new();
    for line in text.split(|b| *b == b'\n') {
        let text = String::from_utf8_lossy(line);
        let text = text.trim_start();
        if text.starts_with("v ") || text.starts_with("v\t") {
            let words: Vec<&str> = text[1..].split_whitespace().take(3).collect();
            let numbers: Vec<f64> = words.iter().filter_map(|w| w.parse::<f64>().ok()).collect();
            points.push(if numbers.len() == 3 { Some([numbers[0], numbers[1], numbers[2]]) } else { None });
        } else if text.starts_with("f ") || text.starts_with("f\t") {
            let face: Vec<i64> = text[1..]
                .split_whitespace()
                .filter_map(|token| token.split('/').next().unwrap_or("").parse::<i64>().ok())
                .map(|i| if i < 0 { points.len() as i64 + i } else { i - 1 })
                .collect();
            if face.len() >= 3 {
                corners.extend(face);
            }
        }
    }
    let mut used = vec![false; points.len()];
    for at in corners {
        if at >= 0 && (at as usize) < used.len() {
            used[at as usize] = true;
        }
    }
    (points, used)
}

/// The lowest and highest point, in double width, of the points a face uses (`points_wide`). `None` where such a point's numbers cannot be
/// read here, or there is none (the reader's own extent then stands).
fn extent_wide(text: &[u8]) -> Option<([f64; 3], [f64; 3])> {
    let (points, used) = points_wide(text);
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let mut any = false;
    for (point, _) in points.iter().zip(&used).filter(|(_, u)| **u) {
        let p = (*point)?;
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
        any = true;
    }
    any.then_some((lo, hi))
}

/// How many points the file has that no face uses, counted as `points_wide` counts them, so the extent and this count never disagree.
fn unused_points(text: &[u8]) -> usize {
    points_wide(text).1.iter().filter(|u| !**u).count()
}

/// One step of single width at a figure: the gap between it, held in single width, and the next figure single width holds beyond it.
fn single_step(figure: f64) -> f64 {
    let held = (figure.abs() as f32).max(f32::MIN_POSITIVE);
    f64::from(f32::from_bits(held.to_bits() + 1)) - f64::from(held)
}

/// The directions (x, y, z) in which the extent in double width and the reader's own, in single width, do not agree (call 335, ruling 2).
/// They agree where each end of the one is within one step of single width of the same end of the other, the step taken at the larger of
/// the two figures: the reader rounds each number to the nearest figure single width holds, half a step at most, and a number read first in
/// double width and then held in single width may land one step from the reader's own; more than that is two readings of different points.
fn disagree(wide: ([f64; 3], [f64; 3]), single: ([f64; 3], [f64; 3])) -> [bool; 3] {
    let apart = |a: f64, b: f64| (a - b).abs() > single_step(a.abs().max(b.abs()));
    [0, 1, 2].map(|i| apart(wide.0[i], single.0[i]) || apart(wide.1[i], single.1[i]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_readings_far_from_the_origin_agree_within_a_step_of_single_width() {
        // Step 22's box at a site's coordinates: the reader holds 1234591.2776 as 1234591.25 (a step there is 0.125).
        let wide = ([1234567.25, 7654321.5, 100.125], [1234591.2776, 7654339.5, 134.625]);
        let single = ([1234567.25, 7654321.5, 100.125], [f64::from(1234591.2776_f32), 7654339.5, 134.625]);
        assert_eq!(single.1[0], 1234591.25);
        assert_eq!(disagree(wide, single), [false, false, false]);
    }

    #[test]
    fn two_readings_that_differ_are_found_in_the_direction_they_differ() {
        // F1: the box round part of the body (24 across, 34.5 up) against the box round all of it (124 across, 36 up).
        let wide = ([0.0, 0.0, 0.0], [24.0, 18.0, 34.5]);
        let single = ([0.0, 0.0, 0.0], [124.0, 18.0, 36.0]);
        assert_eq!(disagree(wide, single), [true, false, true]);
        // Far from the origin, a quarter (two steps of single width there) is two readings.
        let wide = ([1234567.25, 0.0, 0.0], [1234591.0, 1.0, 1.0]);
        let single = ([1234567.25, 0.0, 0.0], [1234591.25, 1.0, 1.0]);
        assert_eq!(disagree(wide, single), [true, false, false]);
    }

    #[test]
    fn a_face_may_name_a_point_written_after_it_and_lines_are_not_faces() {
        let text = b"f 1 2 3\nv 0 0 0\nv 1 0 0\nv 0 1 0\nv 9 9 9\nf -4 -3 -1\nv 5 5 5\nf 5 4\n";
        let (points, used) = points_wide(text);
        assert_eq!(points.len(), 5);
        assert_eq!(used, vec![true, true, true, true, false], "the last point is named only by a line of two corners");
        assert_eq!(unused_points(text), 1);
        assert_eq!(extent_wide(text), Some(([0.0, 0.0, 0.0], [9.0, 9.0, 9.0])));
    }
}
