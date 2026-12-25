//! Calls 409 and 455 (contract 409N): the program's name is in one place, `buildos_world::name`, and every file written and
//! every reply takes it from there. Each written file is read for the constant's value, and none carries the name of before;
//! no other source file of the program spells the name in a string of its own. A made-up house; every name is invented.

use buildos_world::name::{NAME, WORD};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_buildos");

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(BIN).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let (good, said) = run(dir, args);
    assert!(good, "{args:?}\n{said}");
    said
}

fn folder(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-409-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The word of before, put together so that this file is not a place of its own.
fn before() -> String {
    ["plumb", "line"].concat()
}

/// All a written file says, as text: a zip (a workbook, an issue list) opened, each part after its name.
fn read(path: &Path) -> String {
    let bytes = std::fs::read(path).unwrap();
    if !bytes.starts_with(b"PK") {
        return String::from_utf8_lossy(&bytes).into_owned();
    }
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut all = String::new();
    for i in 0..z.len() {
        let mut part = z.by_index(i).unwrap();
        let mut held = Vec::new();
        part.read_to_end(&mut held).unwrap();
        all.push_str(&format!("{}\n{}\n", part.name().unwrap(), String::from_utf8_lossy(&held)));
    }
    all
}

/// Words as a PDF's document information holds them: UTF-16 in hexadecimal.
fn as_pdf(words: &str) -> String {
    format!("<FEFF{}>", words.encode_utf16().map(|u| format!("{u:04X}")).collect::<String>())
}

/// A word a job's header holds, by its name there.
fn header(job: &Path, field: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(job).unwrap()).unwrap();
    v["header"][field].as_str().unwrap().to_string()
}

#[test]
fn every_written_file_takes_the_name_from_the_one_place() {
    let dir = folder("files");
    ok(&dir, &["sixteen", "h.json"]);
    ok(&dir, &["sample", "s.json"]);
    ok(&dir, &["new", "n.json", "Made-up house"]);
    assert_eq!(header(&dir.join("n.json"), "id"), format!("{WORD}/made-up-house"));
    assert_eq!(header(&dir.join("n.json"), "author"), WORD);
    for j in ["h.json", "s.json"] {
        assert!(header(&dir.join(j), "id").starts_with(&format!("{WORD}/")), "{j}");
        assert_eq!(header(&dir.join(j), "author"), format!("{WORD} sample"), "{j}");
    }
    let level = {
        let (mut job, _) = buildos_world::file::load(&read(&dir.join("h.json"))).unwrap();
        buildos_world::building::storey_totals(&mut job)[0].path.clone()
    };
    let written: [(&[&str], &str); 15] = [
        (&["export", "ifc", "h.json"], "h.ifc"),
        (&["export", "gltf", "h.json"], "h.glb"),
        (&["export", "bcf", "h.json"], "h.bcfzip"),
        (&["plan-set", "h.json", &level], "h.pdf"),
        (&["export", "estimate", "h.json"], "h.xlsx"),
        (&["export", "estimate", "h.json"], "h.csv"),
        (&["export", "supplier", "h.json"], "yard.xlsx"),
        (&["export", "subcontractor", "h.json"], "sub.xlsx"),
        (&["export", "pm", "h.json"], "pm.xlsx"),
        (&["export", "vif", "h.json"], "vif.xlsx"),
        (&["export", "field-sheet", "h.json"], "field.xlsx"),
        (&["export", "database", "h.json"], "db.xlsx"),
        (&["export", "prices", "h.json"], "prices.csv"),
        (&["export", "items", "h.json"], "items.csv"),
        (&["export", "supplier", "h.json"], "yard.csv"),
    ];
    for (verb, file) in written {
        let mut args = verb.to_vec();
        args.push(file);
        ok(&dir, &args);
        let text = read(&dir.join(file));
        assert!(!text.to_lowercase().contains(&before()) && !text.contains(&as_pdf(&before())), "{file} carries the name of before");
    }
    let ifc = read(&dir.join("h.ifc"));
    assert!(ifc.contains(&format!(",(''),(''),'{NAME}','{NAME}','');")), "FILE_NAME: {:?}", ifc.lines().find(|l| l.starts_with("FILE_NAME")));
    for set in ["Values", "Roof"] {
        assert!(ifc.contains(&format!("'{NAME}_{set}'")), "no set {NAME}_{set}");
    }
    assert!(read(&dir.join("h.pdf")).contains(&format!("/Producer {}", as_pdf(NAME))), "the PDF's Producer");
    assert!(read(&dir.join("h.glb")).contains(&format!("\"generator\":\"{NAME}\"")), "the 3D file's generator");
    assert!(read(&dir.join("h.bcfzip")).contains(&format!("<CreationAuthor>{NAME}</CreationAuthor>")), "the issue list's author");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_usage_and_a_refusal_take_the_name_from_the_one_place() {
    let dir = folder("said");
    let (_, usage) = run(&dir, &[]);
    assert!(usage.contains(&format!("\n  {WORD} sixteen <file>")) && !usage.to_lowercase().contains(&before()), "{}", &usage[..200]);
    let (good, said) = run(&dir, &["layers"]);
    assert!(!good && said.starts_with(&format!("{WORD}: ")) && said.contains(&format!(": {WORD} layers <job> <drawing>")), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The strings of a source file, each with the line it starts on: comments passed over, a letter in quotes too.
fn strings(source: &str) -> Vec<(usize, String)> {
    let c: Vec<char> = source.chars().collect();
    let (mut out, mut i, mut line) = (Vec::new(), 0, 1);
    while i < c.len() {
        match c[i] {
            '\n' => line += 1,
            '/' if c.get(i + 1) == Some(&'/') => {
                while i + 1 < c.len() && c[i + 1] != '\n' {
                    i += 1;
                }
            }
            // A letter in quotes ('"' and '\''); a lifetime has no closing quote so near.
            '\'' if c.get(i + 1) == Some(&'\\') => {
                i += 3;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
            }
            '\'' if c.get(i + 2) == Some(&'\'') => i += 2,
            'r' if matches!(c.get(i + 1), Some('"' | '#')) && !(i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_') && c[i - 1] != 'b') => {
                let mut hashes = 0;
                while c.get(i + 1 + hashes) == Some(&'#') {
                    hashes += 1;
                }
                if c.get(i + 1 + hashes) == Some(&'"') {
                    let (from, mut at) = (line, i + 2 + hashes);
                    let mut s = String::new();
                    while at < c.len() && !(c[at] == '"' && (1..=hashes).all(|h| c.get(at + h) == Some(&'#'))) {
                        line += usize::from(c[at] == '\n');
                        s.push(c[at]);
                        at += 1;
                    }
                    out.push((from, s));
                    i = at + hashes;
                }
            }
            '"' => {
                let from = line;
                let mut s = String::new();
                i += 1;
                while i < c.len() && c[i] != '"' {
                    line += usize::from(c[i] == '\n');
                    s.push(c[i]);
                    if c[i] == '\\' {
                        i += 1;
                        line += usize::from(c.get(i) == Some(&'\n'));
                        s.extend(c.get(i));
                    }
                    i += 1;
                }
                out.push((from, s));
            }
            _ => {}
        }
        i += 1;
    }
    out
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// What may still spell it: the place itself; a switch of the build's or of a demonstration's (BUILDOS_MAP), and the crate's
/// own name in the address of its shader, which nobody is shown; the reader's names of sets in models already written.
#[test]
fn no_other_source_file_spells_the_name_in_a_string() {
    assert_eq!(strings("let a = '\"'; // \"no\"\nlet b = \"x \\\" y\"; r#\"q\"z\"#"), [(2, "x \\\" y".to_string()), (2, "q\"z".to_string())]);
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut files = Vec::new();
    for c in std::fs::read_dir(&crates).unwrap() {
        sources(&c.unwrap().path().join("src"), &mut files);
    }
    assert!(files.len() > 50, "{}", files.len());
    let mut found = Vec::new();
    for f in files {
        let at = f.strip_prefix(&crates).unwrap().to_string_lossy().replace('\\', "/");
        for (line, s) in strings(&std::fs::read_to_string(&f).unwrap()) {
            let low = s.to_lowercase();
            let a_switch = s.strip_prefix("BUILDOS_").is_some_and(|r| r.chars().all(|c| c.is_ascii_uppercase() || c == '_'));
            let let_through = at == "world/src/name.rs" || a_switch || s == "embedded://buildos_app/frost.wesl" || (at == "ifc/src/lib.rs" && (s.ends_with("_Values") || s.ends_with("_Roof")));
            if (low.contains("buildos") || low.contains(&before())) && !let_through {
                found.push(format!("{at}:{line}: {}", s.chars().take(90).collect::<String>()));
            }
        }
    }
    assert!(found.is_empty(), "the name is spelled in {} strings outside crates/world/src/name.rs:\n{}", found.len(), found.join("\n"));
}
