//! Call 461 point 6 (contract 461W): every sheet of every workbook the program writes prints. The estimate is the made-up
//! priced job's (`priced`), which has suppliers side by side; the rest are the made-up sample house's (`sixteen`). The heading
//! rows below were read by eye off each sheet, and are in demos/printing.md.

use std::io::Read;
use std::process::Command;

fn ok(dir: &std::path::Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{args:?}: {said}");
    said
}

/// The parts of a workbook, by name.
fn parts(path: &std::path::Path) -> std::collections::BTreeMap<String, String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).expect("a workbook");
    (0..z.len())
        .map(|i| {
            let mut f = z.by_index(i).unwrap();
            let mut s = String::new();
            f.read_to_string(&mut s).unwrap();
            (f.name().unwrap().to_string(), s)
        })
        .collect()
}

/// How wide a column of a sheet is, in characters.
fn width(xml: &str, column: usize) -> f64 {
    let attr = |tag: &str, name: &str| tag.split(&format!("{name}=\"")).nth(1).and_then(|r| r.split('"').next()).and_then(|v| v.parse::<f64>().ok());
    xml.split("<col ")
        .skip(1)
        .find(|c| attr(c, "min").unwrap() as usize <= column && column <= attr(c, "max").unwrap() as usize)
        .and_then(|c| attr(c, "width"))
        .unwrap_or(8.43)
}

/// Each workbook written, and each of its sheets with the row its headings are on (as a workbook counts rows, from 1).
const BOOKS: [(&str, &[(&str, usize)]); 13] = [
    ("estimate", &[("Estimate", 4), ("Recap", 3), ("Divisions", 3), ("Suppliers", 3)]),
    ("supplier", &[("To quote", 4)]),
    ("subcontractor", &[("Scope", 4)]),
    ("pm", &[("Lines", 4), ("Budget", 3), ("Verify in field", 3)]),
    ("vif", &[("VIF list", 1)]),
    ("field-sheet", &[("Field sheet", 1)]),
    ("database", &[("Shapes", 1), ("Items", 1), ("Cabinet codes", 1), ("Connections", 1), ("Assemblies", 1), ("Prices", 1), ("Mounting heights", 1)]),
    ("items", &[("Items", 1)]),
    ("prices", &[("Prices", 1)]),
    ("assemblies", &[("Assemblies", 1)]),
    ("shapes", &[("Shapes", 1)]),
    ("connections", &[("Connections", 1)]),
    ("cabinet-rules", &[("Cabinet codes", 1)]),
];

#[test]
fn every_sheet_of_every_workbook_written_out_prints() {
    let dir = std::env::temp_dir().join(format!("buildos-461w-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ok(&dir, &["sixteen", "h.json"]);
    ok(&dir, &["priced", "p.json"]);
    let job = |what: &str| if what == "estimate" { "p.json" } else { "h.json" };
    let named: Vec<String> = ["p.json", "h.json"]
        .iter()
        .map(|f| std::fs::read_to_string(dir.join(f)).unwrap().split("\"title\": \"").nth(1).unwrap().split('"').next().unwrap().to_string())
        .collect();
    // Four at a time.
    for some in BOOKS.chunks(4) {
        let dir = &dir;
        std::thread::scope(|s| some.iter().for_each(|(what, _)| drop(s.spawn(move || ok(dir, &["export", what, job(what), &format!("{what}.xlsx")])))));
    }
    let mut wrong = Vec::new();
    for (what, sheets) in BOOKS {
        let file = format!("{what}.xlsx");
        let parts = parts(&dir.join(&file));
        let book = &parts["xl/workbook.xml"];
        assert_eq!(book.matches("<sheet ").count(), sheets.len(), "{what}");
        for (i, (name, row)) in sheets.iter().enumerate() {
            let xml = &parts[&format!("xl/worksheets/sheet{}.xml", i + 1)];
            let quoted = if name.contains(' ') { format!("'{name}'") } else { name.to_string() };
            let mut want = |has: bool, said: &str| {
                if !has {
                    wrong.push(format!("{what}, {name}: {said}"));
                }
            };
            want(xml.contains(&format!("<pane ySplit=\"{row}\" topLeftCell=\"A{}\" activePane=\"bottomLeft\" state=\"frozen\"/>", row + 1)), "its heading rows are not frozen");
            want(book.contains(&format!("{quoted}!$1:${row}</definedName>")), "its heading rows are not on every page");
            want(xml.contains("<pageSetUpPr fitToPage=\"1\"/>") && xml.contains("fitToHeight=\"0\""), "it is not one page wide");
            want(xml.contains("<pageMargins left=\"0.5\" right=\"0.5\""), "its margins are not set");
            want(xml.contains(&format!("&amp;L{}&amp;Rpage &amp;P of &amp;N</oddFooter>", named[(what != "estimate") as usize])), "its footer does not name the job and the page");
        }
        // Wider than an upright page: the estimate's ten columns lie on their side, and the field list's six; the budget's five stand.
        for (n, side) in [("estimate", "landscape"), ("vif", "landscape")] {
            if n == what && !parts["xl/worksheets/sheet1.xml"].contains(&format!("orientation=\"{side}\"")) {
                wrong.push(format!("{what}: its first sheet is not {side}"));
            }
        }
        if what == "pm" && !parts["xl/worksheets/sheet2.xml"].contains("orientation=\"portrait\"") {
            wrong.push("pm, Budget: it is not upright".into());
        }
        // Three columns that cut what is in them, each with the characters it needs (demos/printing.md, "Widths"). The field sheet's
        // was headed "Riding on its question", 22 letters and 18 wide; it is "Cost impact" since call 561, 11 letters, and its writer's 14 holds it.
        for (n, sheet, column, least) in [("estimate", 2, 6, 18.0), ("field-sheet", 1, 6, 14.0), ("cabinet-rules", 1, 9, 28.0)] {
            let had = if n == what { width(&parts[&format!("xl/worksheets/sheet{sheet}.xml")], column) } else { least };
            if had < least {
                wrong.push(format!("{what}, sheet {sheet}: column {column} is {had:.1} wide and needs {least}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}
