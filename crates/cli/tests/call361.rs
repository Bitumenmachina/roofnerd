//! Call 361 (M1 of call 357): `find-walls` says when its box lies off the sheet, a typed price takes its unit
//! whatever its letters' case, and the project manager's list says it is at cost. Made-up jobs and sheet.

use std::path::Path;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_plumbline");

fn run(args: &[&str]) -> (i32, String) {
    let out = Command::new(BIN).args(args).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap_or(-1), said)
}

fn made(said: &str) -> String {
    said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(|w| w.rsplit_once('-').is_some_and(|(a, b)| !a.is_empty() && a.chars().all(|c| c.is_ascii_lowercase()) && !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()))).unwrap_or("").to_string()
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("plumbline-361-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A sheet of 1224 by 792 points with a building's walls as pairs of lines, at 18 points to the foot (68 ft by 44 ft).
fn sheet(path: &Path) {
    let mut c = String::from("0 G 0.5 w\n");
    for (x0, y0, x1, y1) in [(180.0, 150.0, 720.0, 150.0), (180.0, 159.0, 720.0, 159.0), (180.0, 150.0, 180.0, 402.0), (189.0, 159.0, 189.0, 402.0), (720.0, 150.0, 720.0, 402.0), (711.0, 159.0, 711.0, 402.0), (180.0, 402.0, 720.0, 402.0), (189.0, 393.0, 711.0, 393.0)] {
        c.push_str(&format!("{x0} {y0} m {x1} {y1} l S\n"));
    }
    let objs = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 1224 792] /Contents 4 0 R /Resources << >> >>".to_string(),
        format!("<< /Length {} >>\nstream\n{c}endstream", c.len()),
    ];
    let mut pdf = String::from("%PDF-1.4\n");
    let mut at = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        at.push(pdf.len());
        pdf.push_str(&format!("{} 0 obj\n{o}\nendobj\n", i + 1));
    }
    let x = pdf.len();
    pdf.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1));
    for a in &at {
        pdf.push_str(&format!("{a:010} 00000 n \n"));
    }
    pdf.push_str(&format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{x}\n%%EOF\n", objs.len() + 1));
    std::fs::write(path, pdf).unwrap();
}

#[test]
fn find_walls_refuses_a_box_wholly_off_the_sheet_and_says_when_one_runs_off_it() {
    let d = dir("walls");
    let (job, pdf) = (d.join("job.json"), d.join("sheet.pdf"));
    sheet(&pdf);
    let (job, pdf) = (job.to_str().unwrap(), pdf.to_str().unwrap());
    let a = ["--status", "Assumed", "--source", "made-up sheet"];
    assert_eq!(run(&["new", job, "A made-up building (not a real job)"]).0, 0);
    let level = made(&run(&[&["level", job, "First floor", "--elevation", "0 ft", "--height", "9 ft"], &a[..]].concat()).1);
    let drawing = made(&run(&[&["drawing", job, &level, "Made-up plan", "--file", pdf], &a[..]].concat()).1);
    let (code, said) = run(&[&["calibrate", job, &drawing, "--from", "180,402", "--to", "720,402", "--distance", "30 ft"], &a[..]].concat());
    assert_eq!(code, 0, "{said}");
    let before = std::fs::read(job).unwrap();

    // Wholly off: refused, one line, the sheet's size, nothing found.
    let (code, said) = run(&["find-walls", job, &drawing, "--within", "700,300", "1100,700"]);
    assert_eq!(code, 1, "{said}");
    assert_eq!(said.trim().lines().count(), 1, "{said}");
    assert!(said.contains("lies off the sheet") && said.contains("68 ft by 44 ft") && !said.contains("straight lines"), "{said}");
    assert_eq!(std::fs::read(job).unwrap(), before);

    // On the sheet: as before, and nothing said of its edge.
    let (code, said) = run(&["find-walls", job, &drawing, "--within", "2,2", "66,42"]);
    assert_eq!(code, 0, "{said}");
    assert!(!said.contains("off the sheet"), "{said}");

    // Half on, half off: found within what is on it, and said.
    let (code, said) = run(&["find-walls", job, &drawing, "--within", "10,5", "100,60"]);
    assert_eq!(code, 0, "{said}");
    assert_eq!(said.matches("runs off the sheet").count(), 1, "{said}");
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_price_typed_on_a_bar_line_takes_its_unit_in_either_case_and_refuses_another_unit() {
    let d = dir("price");
    let job = d.join("job.json");
    let job = job.to_str().unwrap();
    let k = ["--status", "Known", "--source", "made-up foundation plan"];
    assert_eq!(run(&["new", job, "A made-up foundation (not a real job)"]).0, 0);
    let level = made(&run(&[&["level", job, "foundation", "--elevation", "-4 ft", "--height", "4 ft"], &k[..]].concat()).1);
    let kind = made(&run(&[&["type", job, "footing", "footing 20 x 10", "--width", "20 in"], &k[..]].concat()).1);
    let footing = made(&run(&[&["footing", job, &level, &kind, "--points", "0,0 40,0", "--depth", "10 in"], &k[..]].concat()).1);
    assert_eq!(run(&["import", "assemblies", job, "starter"]).0, 0);
    assert_eq!(run(&["apply", job, &footing, "Strip footing, formed, two #4 bars", "--source", "made-up foundation plan"]).0, 0);
    let bars = "Footing bars, #4, continuous";
    for unit in ["LB", "lb"] {
        let (code, said) = run(&[&["set", job, &footing, "unit_cost", &format!("$1.10/{unit}"), "--line", bars], &k[..]].concat());
        assert_eq!(code, 0, "{unit}: {said}");
        let shown = run(&["show", job]).1;
        // 80 LF of bar and 12.5 % for laps is 90 LF, at 0.668 lb/LF is 60.12 lb: 60.12 x 1.10 = 66.13.
        assert!(shown.lines().any(|l| l.contains(&format!("extension: {bars} 66.13 $"))), "{unit}: no amount of 66.13 on the bars");
    }
    let (code, said) = run(&[&["set", job, &footing, "unit_cost", "$1.10/LF", "--line", bars], &k[..]].concat());
    assert_eq!(code, 1, "{said}");
    assert!(said.contains("a price does not carry from one unit to another"), "{said}");
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn the_project_managers_list_says_cost_only() {
    let d = dir("pm");
    let (job, csv) = (d.join("job.json"), d.join("pm.csv"));
    let (job, csv) = (job.to_str().unwrap(), csv.to_str().unwrap());
    assert_eq!(run(&["sixteen", job]).0, 0);
    let (code, said) = run(&["export", "pm", job, csv]);
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("at cost, with no overhead or profit") && !said.contains("no price") && !said.contains("or price"), "{said}");
    let text = std::fs::read_to_string(csv).unwrap();
    let second = text.lines().nth(1).unwrap();
    assert!(second.ends_with("Cost only: no overhead, no profit.\""), "{second}");
    assert!(!second.contains("no price"), "{second}");
    std::fs::remove_dir_all(&d).unwrap();
}
