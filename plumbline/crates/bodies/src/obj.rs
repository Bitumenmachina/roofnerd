//! An OBJ file by `tobj`: one reading, triangulated, one index to a vertex; nothing else is tried. Only faces make a body: a point or a line
//! alone is not one. A point no face uses is left out of the extent and counted.

use std::io::BufRead;
use std::path::Path;

use crate::{Body, Format};

pub fn read(path: &Path) -> Result<Body, String> {
    let options = tobj::LoadOptions { triangulate: true, single_index: true, ignore_points: true, ignore_lines: true };
    let (models, _materials) = tobj::load_obj(path, &options).map_err(|e| said(e))?;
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
    let unused = unused_points(path).unwrap_or(0);
    Ok(Body { format: Format::Obj, lo, hi, unit: None, unit_unread: None, triangles, solids: objects, faces: 0, unmeshed: 0, unused })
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
fn unused_points(path: &Path) -> Option<usize> {
    let file = std::fs::File::open(path).ok()?;
    let mut reader = std::io::BufReader::new(file);
    let mut line = Vec::new();
    let mut points = 0usize;
    let mut used: Vec<bool> = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line).ok()? == 0 {
            break;
        }
        let text = String::from_utf8_lossy(&line);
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
    Some(used.iter().filter(|u| !**u).count())
}
