//! An OBJ file by `tobj`: one reading, triangulated, one index to a vertex; nothing else is tried. Only faces make a body: a point or a line
//! alone is not one. A point no face uses is left out of the extent and counted.
//!
//! Before the reader has the file (call 312): the three bytes a Windows editor writes first (EF BB BF) are taken off, as not part of the
//! file (N4); and a point is given the reader as its first three numbers (N5). A fourth number alone is a weight for curves, which a face
//! does not use (the reader would divide the point by it): it is not used, and a point that carries one that is not 1 is counted. More numbers
//! than four after a point (a colour, with or without a fourth) are not read.

use std::path::Path;

use crate::{without_mark, Body, Format};

pub fn read(path: &Path) -> Result<Body, String> {
    let bytes = std::fs::read(path).map_err(|_| said(tobj::LoadError::OpenFileFailed))?;
    let (text, weighted) = points_of_three(without_mark(&bytes));
    let options = tobj::LoadOptions { triangulate: true, single_index: true, ignore_points: true, ignore_lines: true };
    // The materials a file names are read beside it, as `tobj::load_obj` reads them; none of them is used.
    let (models, _materials) = tobj::load_obj_buf(&mut std::io::Cursor::new(&text), &options, |mat_path| {
        let full_path = match path.parent() {
            Some(parent) => parent.join(mat_path),
            None => mat_path.to_owned(),
        };
        tobj::load_mtl(full_path)
    })
    .map_err(said)?;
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
    let unused = unused_points(&text);
    Ok(Body { format: Format::Obj, lo, hi, unit: None, unit_unread: None, triangles, solids: objects, faces: 0, unmeshed: 0, unused, weighted })
}

/// The file with every point's line cut to its first three numbers, and how many points carried a fourth number alone (a weight) that is not 1.
/// A line that goes on to the next (ending in a backslash) is left as it is.
fn points_of_three(bytes: &[u8]) -> (Vec<u8>, usize) {
    let mut out = Vec::with_capacity(bytes.len());
    let mut weighted = 0usize;
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        let cut = std::str::from_utf8(line).ok().and_then(|text| {
            let body = text.trim_end_matches(['\r', '\n']);
            let trimmed = body.trim_start();
            if !(trimmed.starts_with("v ") || trimmed.starts_with("v\t")) || body.ends_with('\\') {
                return None;
            }
            let words: Vec<&str> = trimmed.split_whitespace().collect();
            if words.len() < 5 {
                return None;
            }
            Some((format!("v {} {} {}", words[1], words[2], words[3]), words.len() == 5 && words[4].parse::<f64>().map(|w| w != 1.0).unwrap_or(false), &text[body.len()..]))
        });
        match cut {
            Some((point, weight, end)) => {
                out.extend_from_slice(point.as_bytes());
                out.extend_from_slice(end.as_bytes());
                if weight {
                    weighted += 1;
                }
            }
            None => out.extend_from_slice(line),
        }
    }
    (out, weighted)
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

/// How many points the file has that no face names: its `v` lines, less those a `f` line uses.
fn unused_points(text: &[u8]) -> usize {
    let mut points = 0usize;
    let mut used: Vec<bool> = Vec::new();
    for line in text.split(|b| *b == b'\n') {
        let text = String::from_utf8_lossy(line);
        let text = text.trim_start();
        if text.starts_with("v ") || text.starts_with("v\t") {
            points += 1;
            used.push(false);
        } else if text.starts_with("f ") || text.starts_with("f\t") {
            for token in text[1..].split_whitespace() {
                if let Ok(i) = token.split('/').next().unwrap_or("").parse::<i64>() {
                    let at = if i < 0 { points as i64 + i } else { i - 1 };
                    if at >= 0 && (at as usize) < used.len() {
                        used[at as usize] = true;
                    }
                }
            }
        }
    }
    used.iter().filter(|u| !**u).count()
}
