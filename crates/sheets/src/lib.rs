//! Tables people already have, read for bringing in: a supplier's price list, a prior
//! estimate, an assembly library, as a CSV file or as a sheet of an XLSX workbook.
//!
//! What comes out is rows of cells as text, and a list of what was in the file and is
//! not in those rows. What the rows mean is not decided here: `buildos_world::tables`
//! reads a price list or an estimate out of them. Nothing here touches a disk.
//!
//! Ours, on two libraries: `csv` (MIT or Unlicense) reads and writes CSV as RFC 4180 has
//! it, and `calamine` (MIT) reads a workbook's cells. BIMCraft writes one sheet of XLSX
//! by hand and reads none back (`xlsx.rs`: "Nothing is read back").
//!
//! CSV comes back out as it went in: `csv` of the rows `read` gave is the same table,
//! but for one thing: a cell that begins with `=`, `+`, `-` or `@` and is not a figure is
//! written with an apostrophe in front, so that a spreadsheet does not run it as a
//! formula, and the apostrophe comes off when it is read. A
//! workbook does not, and says what it lost: its other sheets, its formulas (a cell is
//! read as what the formula last worked out to), its merged cells, its formats.

use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};

mod beside;
pub use beside::{beside, shown};

/// What sort of file a table came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Csv,
    Xlsx,
}

impl Sort {
    pub fn said(self) -> &'static str {
        match self {
            Sort::Csv => "CSV",
            Sort::Xlsx => "XLSX",
        }
    }
}

/// One table as read.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub sort: Sort,
    /// The workbook's sheet that was read; empty for a CSV file.
    pub name: String,
    /// Every row that holds anything, each cut after its last cell that holds anything.
    pub rows: Vec<Vec<String>>,
    /// The number each of `rows` has in its file, counted from 1 as a spreadsheet counts
    /// them: a row left out because it is empty still has its number.
    pub numbers: Vec<usize>,
    /// What the file held that is not in the rows, and what was guessed in reading it.
    pub lost: Vec<String>,
    /// The cells of a workbook that hold a formula and no figure saved for it, each read as empty: the row's number in the
    /// file, counted from 1, and the cell's place in its row of `rows`, counted from 0 (contract 410Y2 point 4). None for
    /// a CSV file.
    pub unsaved: Vec<(usize, usize)>,
}

/// The most rows read from one table. A longer one is cut there, and that is said.
pub const MOST_ROWS: usize = 200_000;

/// What sort of file this is, from what is in it: a workbook is a zip, a CSV file is
/// text. None for anything else.
pub fn sort_of(bytes: &[u8]) -> Option<Sort> {
    if bytes.starts_with(b"PK\x03\x04") {
        return Some(Sort::Xlsx);
    }
    // Text: no byte below a space but a tab, a line feed or a carriage return.
    let text = !bytes.is_empty() && !bytes.iter().any(|b| *b < 0x20 && !matches!(*b, b'\t' | b'\n' | b'\r'));
    text.then_some(Sort::Csv)
}

/// What a table of a kind not read is, and what to save it as (call 461 point 5): an old Excel workbook, or a LibreOffice
/// sheet, by what is in the file and not by its name. None for any other file.
pub fn not_read(bytes: &[u8]) -> Option<String> {
    let holds = |words: &str| {
        let wide: Vec<u8> = words.encode_utf16().flat_map(u16::to_le_bytes).collect();
        bytes.windows(wide.len()).any(|w| w == wide)
    };
    let save = |what: &str| Some(format!("it is {what}, which is not read: save it as XLSX or CSV"));
    // The old Office files are one container: a workbook has a part named Workbook (or Book, before 1997), and a new workbook
    // locked with a password is put in the same container.
    if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        if holds("EncryptedPackage") {
            return Some("the workbook is locked with a password: save it without one, as XLSX or CSV".into());
        }
        return if holds("Workbook") || holds("Book") { save("an old Excel workbook (XLS)") } else { None };
    }
    // An OpenDocument file is a zip whose first entry says what it is.
    let head = &bytes[..bytes.len().min(200)];
    let ods = b"application/vnd.oasis.opendocument.spreadsheet";
    if bytes.starts_with(b"PK\x03\x04") && head.windows(ods.len()).any(|w| w == ods) {
        return save("a LibreOffice sheet (ODS)");
    }
    None
}

/// The letter a byte of Windows-1252 is: an older spreadsheet's text on a US machine. Its five empty places are a letter not
/// read; a space that does not break is a space, and a hyphen that may is a hyphen.
fn letter_1252(b: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{fffd}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{fffd}', 'Ž', '\u{fffd}', //
        '\u{fffd}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{fffd}', 'ž', 'Ÿ',
    ];
    match b {
        0x80..=0x9F => HIGH[(b - 0x80) as usize],
        0xA0 => ' ',
        0xAD => '-',
        _ => char::from(b),
    }
}

/// Rows with nothing in them dropped, and each row cut after its last cell with anything
/// in it. Cells keep their place across: an empty cell between two full ones stays. Each
/// row keeps the number it has in its file.
/// The upper half of Mac Roman, as an older spreadsheet on a Macintosh writes text.
const MAC_ROMAN: &str = "ÄÅÇÉÑÖÜáàâäãåçéèêëíìîïñóòôöõúùûü†°¢£§•¶ß®©™´¨≠ÆØ∞±≤≥¥µ∂∑∏π∫ªºΩæø¿¡¬√ƒ≈∆«»…\u{a0}ÀÃÕŒœ–—“”‘’÷◊ÿŸ⁄€‹›ﬁﬂ‡·‚„‰ÂÊÁËÈÍÎÏÌÓÔ\u{f8ff}ÒÚÛÙıˆ˜¯˘˙˚¸˝˛\u{2c7}";

/// Whether the letters of a text that is not UTF-8 are a Macintosh's: an accented letter beside a letter where its table
/// has one (or where the Windows table has nothing), and none where the Windows table has its own.
fn mac_letters(bytes: &[u8]) -> bool {
    let beside = |i: usize| (i > 0 && bytes[i - 1].is_ascii_alphabetic()) || bytes.get(i + 1).is_some_and(u8::is_ascii_alphabetic);
    let (mut mac, mut windows) = (false, false);
    for (i, b) in bytes.iter().enumerate().filter(|(_, b)| !b.is_ascii()) {
        match b {
            0x81 | 0x8D | 0x8F | 0x90 | 0x9D => mac = true,
            0x87..=0x8E | 0x9A | 0x9C | 0x9F if beside(i) => mac = true,
            // "Peña": the same byte is the Windows table's short dash, which does not stand before a vowel inside a word.
            // Its long dash, "tape—no", is a Macintosh's "ó" and says nothing either way.
            0x96 if i > 0 && bytes[i - 1].is_ascii_lowercase() && bytes.get(i + 1).is_some_and(|c| b"aeiou".contains(c)) => mac = true,
            0xC0..=0xFF if beside(i) => windows = true,
            _ => {}
        }
    }
    mac && !windows
}

fn tidy(rows: Vec<(usize, Vec<String>)>) -> (Vec<Vec<String>>, Vec<usize>) {
    let mut kept = Vec::new();
    let mut numbers = Vec::new();
    for (number, mut row) in rows {
        while row.last().is_some_and(|c| c.trim().is_empty()) {
            row.pop();
        }
        if !row.is_empty() {
            kept.push(row);
            numbers.push(number);
        }
    }
    (kept, numbers)
}

/// A cell a spreadsheet would run as a formula if it were opened there: one that begins
/// with `=`, `+`, `-` or `@` and is not a plain figure. Written with an apostrophe in
/// front, which a spreadsheet takes as "this is text" and does not show.
fn runs_as_formula(cell: &str) -> bool {
    cell.starts_with(['=', '+', '-', '@']) && cell.trim().parse::<f64>().is_err()
}

/// Read a table. `sheet` names the workbook's sheet to read; with none, its first.
pub fn read(bytes: &[u8], sheet: Option<&str>) -> Result<Sheet, String> {
    if bytes.iter().all(|b| b.is_ascii_whitespace()) {
        return Err("the file is empty".into());
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err("it is text saved as UTF-16 (\"Unicode text\"), which this does not read: save it as CSV, or as CSV UTF-8".into());
    }
    if let Some(why) = not_read(bytes) {
        return Err(why);
    }
    match sort_of(bytes) {
        None => Err("it is not a CSV file or an XLSX workbook".into()),
        Some(Sort::Csv) => {
            if sheet.is_some() {
                return Err("a CSV file is one table and has no sheets to name".into());
            }
            read_csv(bytes)
        }
        Some(Sort::Xlsx) => read_xlsx(bytes, sheet),
    }
}

fn read_csv(bytes: &[u8]) -> Result<Sheet, String> {
    let mut lost = Vec::new();
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    // A Macintosh's text: lines that end with a carriage return alone (call 481), or letters only its table puts there.
    let mac = (bytes.contains(&b'\r') && !bytes.contains(&b'\n')) || (std::str::from_utf8(bytes).is_err() && mac_letters(bytes));
    // Text as UTF-8; if it is not, as the Western European of older spreadsheets, which
    // is said, because a letter may have been read wrong.
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) if mac => {
            lost.push("the file is not UTF-8 text and is a Macintosh's by its line ends or its letters: it was read as Macintosh text, and an accented letter or a symbol may be wrong".to_string());
            let upper: Vec<char> = MAC_ROMAN.chars().collect();
            bytes.iter().map(|b| if b.is_ascii() { char::from(*b) } else { upper[usize::from(*b) - 128] }).collect()
        }
        Err(_) => {
            lost.push("the file is not UTF-8 text: it was read as Western European (Windows-1252), and an accented letter or a symbol may be wrong".to_string());
            bytes.iter().map(|b| letter_1252(*b)).collect()
        }
    };
    let text = if mac && !text.contains('\n') { text.replace('\r', "\n") } else { text };
    // What parts its cells: a comma, unless its first line has none and has semicolons
    // or tabs, as a spreadsheet set for another country writes it.
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let count = |c: char| first.matches(c).count();
    // A table with a Ref column says how it is parted in its own row of headings, whatever the title above it holds.
    let heads = text.lines().take(40).find(|l| {
        let l = l.to_lowercase();
        l.contains("ref") && l.contains("amount") && l.contains("unit")
    });
    let by_heads = heads.and_then(|h| [b'\t', b';', b','].into_iter().map(|d| (h.matches(char::from(d)).count(), d)).filter(|(n, _)| *n > 0).max_by_key(|(n, _)| *n)).map(|(_, d)| d);
    let delimiter = if by_heads == Some(b',') {
        b','
    } else if (by_heads == Some(b';')) || (by_heads.is_none() && count(',') == 0 && count(';') > 0) {
        lost.push("its cells are parted by semicolons, not commas: read that way. A list written like this often has a comma for its decimal mark (9,05): a figure with a comma is read only where the comma can part thousands, so check any figure in it that has one".to_string());
        b';'
    } else if by_heads == Some(b'\t') || (by_heads.is_none() && count(',') == 0 && count('\t') > 0) {
        lost.push("its cells are parted by tabs, not commas: read that way".to_string());
        b'\t'
    } else {
        b','
    };
    let mut reader = csv::ReaderBuilder::new().has_headers(false).flexible(true).delimiter(delimiter).from_reader(text.as_bytes());
    let mut rows: Vec<(usize, Vec<String>)> = Vec::new();
    let mut over = 0usize;
    for (i, record) in reader.records().enumerate() {
        let record = record.map_err(|_| "the CSV could not be read: a row of it is not laid out as CSV is (a quote that is never closed, most often)".to_string())?;
        if rows.len() >= MOST_ROWS {
            over += 1;
            continue;
        }
        // The line the row starts on: a row left out because it is empty, and a cell
        // with a line break in it, both keep the count right.
        // The reader's own place for a row is where it began looking, which is before
        // any empty lines above the row: those are stepped over here.
        let number = match record.position() {
            Some(p) => {
                let mut at = (p.byte() as usize).min(text.len());
                while text.as_bytes().get(at).is_some_and(|b| matches!(b, b'\n' | b'\r')) {
                    at += 1;
                }
                1 + text.as_bytes()[..at].iter().filter(|b| **b == b'\n').count()
            }
            None => i + 1,
        };
        // An apostrophe put in front of a cell so a spreadsheet does not run it (see
        // `csv`) comes off again.
        rows.push((number, record.iter().map(|cell| cell.strip_prefix('\'').filter(|rest| runs_as_formula(rest)).unwrap_or(cell).to_string()).collect()));
    }
    if over > 0 {
        lost.push(format!("{over} rows after the first {MOST_ROWS} were not read"));
    }
    let (rows, numbers) = tidy(rows);
    Ok(Sheet { sort: Sort::Csv, name: String::new(), rows, numbers, lost, unsaved: Vec::new() })
}

/// A number as a spreadsheet shows it with no format: 4.1, not 4.0999999999999996; 12,
/// not 12.0.
fn number(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1.0e15 {
        format!("{x:.0}")
    } else {
        // Fifteen figures is what a spreadsheet keeps; the sixteenth is noise.
        let s = format!("{x:.15e}");
        let parsed: f64 = s.parse().unwrap_or(x);
        let short = format!("{}", (parsed * 1.0e12).round() / 1.0e12);
        if short.parse::<f64>().is_ok_and(|y| (y - x).abs() <= x.abs() * 1.0e-12) {
            short
        } else {
            format!("{x}")
        }
    }
}

/// The names of the sheets a workbook shows, in the order they lie in it; none of a CSV file, or of a workbook that cannot be read.
pub fn shown_tabs(bytes: &[u8]) -> Vec<String> {
    if sort_of(bytes) != Some(Sort::Xlsx) {
        return Vec::new();
    }
    let Ok(book) = Xlsx::new(Cursor::new(bytes)) as Result<Xlsx<_>, _> else { return Vec::new() };
    book.sheets_metadata().iter().filter(|m| m.visible == calamine::SheetVisible::Visible).map(|m| m.name.clone()).collect()
}

/// Every tab of a workbook, each read as `read` would read it by its name, in the order they
/// lie in the workbook. The note that other sheets were not read is left off each: they are
/// all read. A CSV file is one table and has no tabs.
pub fn read_tabs(bytes: &[u8]) -> Result<Vec<Sheet>, String> {
    if let Some(why) = not_read(bytes) {
        return Err(why);
    }
    if sort_of(bytes) != Some(Sort::Xlsx) {
        return Err("it is not a workbook (an .xlsx file): a CSV file is one table and has no tabs".into());
    }
    let book: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).map_err(|_| "the workbook could not be read: it is damaged, locked with a password, or not a workbook (an .xlsx file) at all".to_string())?;
    let mut out = Vec::new();
    for name in book.sheet_names() {
        let mut sheet = read_xlsx(bytes, Some(&name))?;
        sheet.lost.retain(|l| !l.starts_with(&format!("the sheet \"{}\" was read;", sheet.name)));
        out.push(sheet);
    }
    Ok(out)
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

fn read_xlsx(bytes: &[u8], sheet: Option<&str>) -> Result<Sheet, String> {
    let mut book: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).map_err(|_| "the workbook could not be read: it is damaged, locked with a password, or not a workbook (an .xlsx file) at all".to_string())?;
    let names = book.sheet_names();
    // A sheet the workbook hides is not what the person sees when they open it: with no
    // sheet named, the first one on show is read.
    let hidden: Vec<String> = book.sheets_metadata().iter().filter(|m| m.visible != calamine::SheetVisible::Visible).map(|m| m.name.clone()).collect();
    let name = match sheet {
        Some(asked) => names.iter().find(|n| n.eq_ignore_ascii_case(asked)).cloned().ok_or_else(|| format!("the workbook has no sheet \"{asked}\"; it has: {}", names.join(", ")))?,
        None => names.iter().find(|n| !hidden.contains(n)).or(names.first()).cloned().ok_or("the workbook has no sheets")?,
    };
    let mut lost = Vec::new();
    if hidden.contains(&name) {
        lost.push(format!("the sheet \"{name}\" is hidden in the workbook: it was read because {}", if sheet.is_some() { "it was asked for" } else { "the workbook shows no sheet" }));
    }
    let others: Vec<&String> = names.iter().filter(|n| **n != name).collect();
    if !others.is_empty() {
        lost.push(format!(
            "the sheet \"{name}\" was read; {} not: {}",
            if others.len() == 1 { "1 other sheet was".to_string() } else { format!("{} other sheets were", others.len()) },
            others.iter().map(|n| if hidden.contains(n) { format!("\"{n}\" (hidden)") } else { format!("\"{n}\"") }).collect::<Vec<_>>().join(", ")
        ));
    }
    // Cells shown as a percentage hold the fraction (9.05% is 0.0905): they are read as
    // they are shown, so that a percentage is never taken for a price or a quantity.
    let percent: std::collections::HashSet<(u32, u32)> = book
        .worksheet_style(&name)
        .map(|styles| styles.cells().filter(|(_, _, style)| style.number_format.as_ref().is_some_and(|f| f.format_code.contains('%'))).map(|(r, c, _)| (r, c)).collect())
        .unwrap_or_default();
    let range = book.worksheet_range(&name).map_err(|_| format!("the sheet \"{name}\" could not be read: the workbook is damaged, or is not laid out as a workbook is"))?;
    let (mut errors, mut dates, mut percents) = (0usize, 0usize, 0usize);
    let mut rows: Vec<(usize, Vec<String>)> = Vec::new();
    let mut over = 0usize;
    // A sheet's used cells may start below its first row or right of its first column;
    // the rows keep their cells' places from the first used column, and each row the
    // number the workbook gives it.
    let (top, left) = range.start().unwrap_or((0, 0));
    for (i, row) in range.rows().enumerate() {
        if rows.len() >= MOST_ROWS {
            over += 1;
            continue;
        }
        let at = top + i as u32;
        rows.push((
            at as usize + 1,
            row.iter()
                .enumerate()
                .map(|(j, cell)| match cell {
                    Data::Empty => String::new(),
                    Data::String(s) => s.clone(),
                    Data::Int(_) | Data::Float(_) if percent.contains(&(at, left + j as u32)) => {
                        percents += 1;
                        let x = match cell {
                            Data::Int(i) => *i as f64,
                            Data::Float(f) => *f,
                            _ => 0.0,
                        };
                        format!("{}%", number(x * 100.0))
                    }
                    Data::Int(i) => i.to_string(),
                    Data::Float(f) => number(*f),
                    Data::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
                    // A date is not a figure: it is read as words, with the day number
                    // the workbook keeps, so nothing takes it for a price.
                    Data::DateTime(d) => {
                        dates += 1;
                        format!("a date or a time (day {})", number(d.as_f64()))
                    }
                    Data::DateTimeIso(s) | Data::DurationIso(s) => {
                        dates += 1;
                        format!("a date or a time ({s})")
                    }
                    Data::Error(_) => {
                        errors += 1;
                        String::new()
                    }
                })
                .collect(),
        ));
    }
    if over > 0 {
        lost.push(format!("{over} rows after the first {MOST_ROWS} were not read"));
    }
    // A formula is read as the figure the file saved for it. A workbook written by a program that does not work its
    // formulas out saves none: that cell was read as empty, and is said for that, never as a figure read (contract
    // 410Y2 point 4).
    let mut unsaved = Vec::new();
    let (mut worked, mut none) = (0usize, 0usize);
    if let Ok(formulas) = book.worksheet_formula(&name) {
        let (ftop, fleft) = formulas.start().unwrap_or((0, 0));
        for (r, c, f) in formulas.cells() {
            if f.is_empty() {
                continue;
            }
            let (r, c) = (ftop + r as u32, fleft + c as u32);
            match range.get_value((r, c)) {
                Some(Data::Empty) | None => none += 1,
                Some(Data::String(s)) if s.is_empty() => none += 1,
                Some(_) => {
                    worked += 1;
                    continue;
                }
            }
            if c >= left {
                unsaved.push((r as usize + 1, (c - left) as usize));
            }
        }
    }
    if worked > 0 {
        lost.push(format!("{} a formula: what it last worked out to was read, not the formula", if worked == 1 { "1 cell holds".to_string() } else { format!("{worked} cells hold") }));
    }
    if none > 0 {
        lost.push(format!("{} a formula with no figure saved and {} read as empty", if none == 1 { "1 cell holds".to_string() } else { format!("{none} cells hold") }, if none == 1 { "was" } else { "were" }));
    }
    if errors > 0 {
        lost.push(format!("{} an error (like #DIV/0!) and {} read as empty", if errors == 1 { "1 cell holds".to_string() } else { format!("{errors} cells hold") }, if errors == 1 { "was" } else { "were" }));
    }
    if dates > 0 {
        lost.push(format!("{} a date or a time, which is read as those words and not as a figure", if dates == 1 { "1 cell holds".to_string() } else { format!("{dates} cells hold") }));
    }
    if percents > 0 {
        lost.push(format!("{} shown as a percentage and {} read as shown (9.05%), not as the fraction the workbook keeps", if percents == 1 { "1 cell is".to_string() } else { format!("{percents} cells are") }, if percents == 1 { "is" } else { "are" }));
    }
    if let Ok(merged) = book.merge_cells_by_sheet_name(&name) {
        if !merged.is_empty() {
            lost.push(format!("{}: what is in each is in its first cell only", plural(merged.len(), "run of cells is merged into one", "runs of cells are merged into one")));
        }
    }
    lost.push("how its cells are shown (dollar signs, decimals, color, bold) was not read: a cell is the figure in it".to_string());
    let (rows, numbers) = tidy(rows);
    Ok(Sheet { sort: Sort::Xlsx, name, rows, numbers, lost, unsaved })
}

/// Rows written as CSV: a cell with a comma, a quote or a line break in it is quoted,
/// lines end with a line feed, and the text is UTF-8. Reading it back gives the rows.
pub fn csv(rows: &[Vec<String>]) -> String {
    let mut writer = csv::WriterBuilder::new().flexible(true).terminator(csv::Terminator::Any(b'\n')).from_writer(Vec::new());
    for row in rows {
        // A row of one empty cell would be written as an empty line and read back as
        // no row at all; `tidy` drops such rows on the way in, so none is written.
        // A cell a spreadsheet would run as a formula goes out with an apostrophe in
        // front; `read` takes it off again.
        let _ = writer.write_record(row.iter().map(|cell| if runs_as_formula(cell) { format!("'{cell}") } else { cell.clone() }));
    }
    String::from_utf8(writer.into_inner().unwrap_or_default()).unwrap_or_default()
}

/// One cell of a workbook to be written.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Empty,
    Text(String),
    /// A quantity, a rate or a count, shown to as many places as it has, up to four.
    Number(f64),
    /// A quantity that is a whole number, shown as one: "34", not "34.00" (the yard's sheet, call 418 point 6).
    Whole(f64),
    Dollars(f64),
    /// A formula, with what it comes to as it is written, so a reader that does not
    /// work formulas out still shows the figure. Shown as dollars.
    Formula { text: String, value: Option<f64> },
    /// A formula that counts, with the count as it is written. Shown as a whole number.
    FormulaCount { text: String, value: usize },
    /// A formula that comes to a quantity (the hours of a cost type), shown as one; to nothing where there is none.
    FormulaNumber { text: String, value: Option<f64> },
    /// A formula that, as written, comes to a word or to nothing ("none" for a cost type
    /// with no priced line yet; nothing for an amount with no price yet): it turns to a
    /// figure when what it rests on is filled in.
    FormulaText { text: String, shown: String },
}

/// One sheet of a workbook to be written. `head` is its row of headings, from 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub name: String,
    pub rows: Vec<Vec<Cell>>,
    pub head: usize,
    pub widths: Vec<f64>,
}

/// A workbook written as XLSX: each tab a sheet, its headings and its first row in
/// bold, dollars as dollars, and every formula live. It is set up to print, with no job's name on it: what is written out
/// of a job goes by `xlsx_of`.
pub fn xlsx(tabs: &[Tab]) -> Result<Vec<u8>, String> {
    xlsx_of("", tabs)
}

/// `xlsx`, with the job's name at the foot of every page printed (call 461 point 6).
pub fn xlsx_of(job: &str, tabs: &[Tab]) -> Result<Vec<u8>, String> {
    written(tabs, &[], Some(job))
}

/// How wide an upright page is between its margins, in the pixels a column is measured in: 7 1/2 in of a letter sheet, 96 to
/// the inch.
const UPRIGHT: u32 = 720;

/// The widest a column can be, in the same pixels (255 characters).
const WIDEST: u32 = 1790;

/// How wide a cell has to be to show all of what is in it, where that is a figure: a number, an amount, or words that
/// begin as a figure does and are no more than 40 characters ("24 × 30 in", "$7,800.00"). None for other words: the
/// writer says how wide those are shown.
fn figure_width(cell: &Cell) -> Option<u32> {
    use buildos_world::view::{figure, money};
    use rust_xlsxwriter::utility::cell_autofit_width as wide;
    // Room for one more digit than is written, for a figure that grows when a price is typed.
    let grows = |s: String| Some(wide(&format!("{s}0")));
    match cell {
        Cell::Number(x) | Cell::FormulaNumber { value: Some(x), .. } => grows(figure(*x, 4)),
        Cell::Whole(x) => grows(figure(*x, 0)),
        Cell::Dollars(x) | Cell::Formula { value: Some(x), .. } => grows(money(*x)),
        Cell::FormulaCount { value, .. } => grows(value.to_string()),
        Cell::Text(s) | Cell::FormulaText { shown: s, .. } => {
            let begins = s.trim_start_matches(['$', '-', '+', '~']).starts_with(|c: char| c.is_ascii_digit());
            (begins && s.chars().count() <= 40).then(|| wide(s))
        }
        Cell::Empty | Cell::Formula { value: None, .. } | Cell::FormulaNumber { value: None, .. } => None,
    }
}

/// How wide each column of a tab is, in pixels: as wide as its writer has it, and wider where its heading or a figure in it
/// would be cut.
fn column_widths(tab: &Tab) -> Vec<u32> {
    // A column so many characters wide is that many digits and a margin.
    let mut widths: Vec<u32> = tab.widths.iter().map(|w| (w * 7.0 + 5.0).round() as u32).collect();
    let mut fits = |c: usize, needs: u32| {
        while widths.len() <= c {
            widths.push(64); // a column nobody has set
        }
        widths[c] = widths[c].max(needs.min(WIDEST));
    };
    for (r, row) in tab.rows.iter().enumerate().skip(tab.head) {
        for (c, cell) in row.iter().enumerate() {
            match cell {
                // A heading is in bold, a tenth wider at the most.
                Cell::Text(s) if r == tab.head => fits(c, rust_xlsxwriter::utility::cell_autofit_width(s) * 11 / 10 + 1),
                _ => figure_width(cell).into_iter().for_each(|w| fits(c, w)),
            }
        }
    }
    widths
}

/// The job's name as the foot of a page takes it: its "&" doubled, on one line, and cut where the foot has no more room (255
/// characters in all), the cut shown.
fn foot(job: &str) -> String {
    let mut name = String::new();
    for c in job.chars() {
        let c = if c.is_control() { ' ' } else { c };
        if name.encode_utf16().count() > 200 {
            name.push('\u{2026}');
            break;
        }
        name.push(c);
        if c == '&' {
            name.push('&');
        }
    }
    format!("&L{name}&Rpage &P of &N")
}

/// A sheet set up to be read on the screen and printed (call 461 point 6), in this one place for every workbook written: its
/// rows down to its headings stay in sight and are on every page; its columns show each heading and figure whole; it is one
/// page wide, on its side where it is wider than an upright page, with the job's name and the page at its foot. Nothing in a
/// cell is touched.
fn prints(sheet: &mut rust_xlsxwriter::Worksheet, tab: &Tab, job: &str) -> Result<(), rust_xlsxwriter::XlsxError> {
    let widths = column_widths(tab);
    for (c, width) in widths.iter().enumerate() {
        sheet.set_column_width_pixels(c as u16, *width)?;
    }
    let head = tab.head as u32;
    sheet.set_freeze_panes(head + 1, 0)?;
    sheet.set_repeat_rows(0, head)?;
    if widths.iter().sum::<u32>() > UPRIGHT {
        sheet.set_landscape();
    } else {
        sheet.set_portrait();
    }
    // Letter; one page wide and as many long as it takes; margins of 1/2 in, 3/4 in at the foot.
    sheet.set_paper_size(1).set_print_fit_to_pages(1, 0).set_margins(0.5, 0.5, 0.5, 0.75, 0.3, 0.3).set_footer(foot(job));
    Ok(())
}

/// `xlsx`, with the columns of each tab whose words wrap (`wrap[t]`, by the tab's place): each text cell below the headings
/// in such a column is written to wrap, and so is the column, for what is typed in it later (call 419 point 7).
/// `job` is the name at the foot of its pages; with none it is the cells alone, not set up to print, which only the test
/// that the cells are the same either way asks for.
fn written(tabs: &[Tab], wrap: &[Vec<usize>], job: Option<&str>) -> Result<Vec<u8>, String> {
    use rust_xlsxwriter::{Format, Formula, Workbook};
    let fault = |e: rust_xlsxwriter::XlsxError| format!("the workbook could not be written: {e}");
    let mut book = Workbook::new();
    let bold = Format::new().set_bold();
    let dollars = Format::new().set_num_format("$#,##0.00");
    // Two places always and up to four: "40.00", "419.2627". ("#,##0.####" writes a
    // whole 40 as "40." with a point and nothing after it.)
    let figure = Format::new().set_num_format("#,##0.00##");
    let count = Format::new().set_num_format("0");
    let whole = Format::new().set_num_format("#,##0");
    let wrapped = Format::new().set_text_wrap();
    for (t, tab) in tabs.iter().enumerate() {
        let wraps = |c: u16| wrap.get(t).is_some_and(|w| w.contains(&(c as usize)));
        let sheet = book.add_worksheet();
        // A formula that comes to nothing is written with nothing, not with 0 (J17C-5).
        sheet.set_formula_result_default("");
        sheet.set_name(&tab.name).map_err(fault)?;
        if let Some(job) = job {
            prints(sheet, tab, job).map_err(fault)?;
        }
        for c in wrap.get(t).into_iter().flatten() {
            sheet.set_column_format(*c as u16, &wrapped).map_err(fault)?;
        }
        for (r, row) in tab.rows.iter().enumerate() {
            let strong = r == 0 || r == tab.head;
            for (c, cell) in row.iter().enumerate() {
                let (r, c) = (r as u32, c as u16);
                match cell {
                    Cell::Empty => {}
                    Cell::Text(s) if s.is_empty() => {}
                    Cell::Text(s) if strong => {
                        sheet.write_string_with_format(r, c, s, &bold).map_err(fault)?;
                    }
                    Cell::Text(s) if wraps(c) => {
                        sheet.write_string_with_format(r, c, s, &wrapped).map_err(fault)?;
                    }
                    Cell::Text(s) => {
                        sheet.write_string(r, c, s).map_err(fault)?;
                    }
                    Cell::Number(x) => {
                        sheet.write_number_with_format(r, c, *x, &figure).map_err(fault)?;
                    }
                    Cell::Whole(x) => {
                        sheet.write_number_with_format(r, c, *x, &whole).map_err(fault)?;
                    }
                    Cell::Dollars(x) => {
                        sheet.write_number_with_format(r, c, *x, &dollars).map_err(fault)?;
                    }
                    Cell::Formula { text, value } => {
                        let formula = match value {
                            Some(v) => Formula::new(text).set_result(format!("{v}")),
                            None => Formula::new(text),
                        };
                        sheet.write_formula_with_format(r, c, formula, &dollars).map_err(fault)?;
                    }
                    Cell::FormulaCount { text, value } => {
                        sheet.write_formula_with_format(r, c, Formula::new(text).set_result(value.to_string()), &count).map_err(fault)?;
                    }
                    Cell::FormulaNumber { text, value } => {
                        let worked = value.map(|v| v.to_string()).unwrap_or_default();
                        sheet.write_formula_with_format(r, c, Formula::new(text).set_result(worked), &figure).map_err(fault)?;
                    }
                    Cell::FormulaText { text, shown } => {
                        sheet.write_formula_with_format(r, c, Formula::new(text).set_result(shown.clone()), &dollars).map_err(fault)?;
                    }
                }
            }
        }
    }
    book.save_to_buffer().map_err(fault)
}

/// The estimate, or a lens on it, as a workbook: each sheet the model laid out, its
/// figures written as the formulas they are. Returns the file and how many of its
/// cells are formulas. One way of writing it, for the command line and the window. `job` is the job's name, at the foot of
/// every page.
pub fn workbook(job: &str, sheets: &[buildos_world::export::OutSheet]) -> Result<(Vec<u8>, usize), String> {
    use buildos_world::export::Out;
    let tabs: Vec<Tab> = sheets
        .iter()
        .map(|s| Tab {
            name: s.name.clone(),
            head: s.head,
            widths: s.widths.clone(),
            rows: s
                .rows
                .iter()
                .map(|r| {
                    r.iter()
                        .map(|c| match c {
                            Out::None => Cell::Empty,
                            Out::Text(t) => Cell::Text(t.clone()),
                            Out::Number(x) => Cell::Number(*x),
                            Out::Whole(x) => Cell::Whole(*x),
                            Out::Dollars(x) => Cell::Dollars(*x),
                            Out::Formula { text, value } => Cell::Formula { text: text.clone(), value: *value },
                            Out::FormulaCount { text, value } => Cell::FormulaCount { text: text.clone(), value: *value },
                            Out::FormulaNumber { text, value } => Cell::FormulaNumber { text: text.clone(), value: *value },
                            Out::FormulaText { text, shown } => Cell::FormulaText { text: text.clone(), shown: shown.clone() },
                        })
                        .collect()
                })
                .collect(),
        })
        .collect();
    let formulas = sheets.iter().flat_map(|s| s.rows.iter().flatten()).filter(|c| matches!(c, Out::Formula { .. } | Out::FormulaCount { .. } | Out::FormulaNumber { .. } | Out::FormulaText { .. })).count();
    let wrap: Vec<Vec<usize>> = sheets.iter().map(|s| s.wrap.clone()).collect();
    Ok((written(&tabs, &wrap, Some(job))?, formulas))
}

#[cfg(test)]
mod tabs_tests {
    use super::*;

    fn text(rows: &[&[&str]]) -> Vec<Vec<Cell>> {
        rows.iter().map(|r| r.iter().map(|c| if c.is_empty() { Cell::Empty } else { Cell::Text(c.to_string()) }).collect()).collect()
    }

    /// Call 223: every tab of a workbook is read, by its name, in the order it lies, and none says the others were not read.
    #[test]
    fn every_tab_is_read_by_its_name() {
        let tabs = [
            Tab { name: "Items".into(), rows: text(&[&["Item", "Width"], &["Range", "30 in"]]), head: 0, widths: vec![] },
            Tab { name: "Notes".into(), rows: text(&[&["Remember"], &["the supplier"]]), head: 0, widths: vec![] },
        ];
        let bytes = xlsx(&tabs).unwrap();
        let read = read_tabs(&bytes).unwrap();
        assert_eq!(read.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Items", "Notes"]);
        assert_eq!(read[0].rows, vec![vec!["Item".to_string(), "Width".to_string()], vec!["Range".to_string(), "30 in".to_string()]]);
        assert_eq!(read[0].numbers, vec![1, 2]);
        assert!(read.iter().all(|s| s.lost.iter().all(|l| !l.contains("other sheet"))), "{:?}", read.iter().map(|s| &s.lost).collect::<Vec<_>>());
        // A CSV file is one table and has no tabs.
        assert!(read_tabs(b"a,b\n1,2\n").is_err());
    }

    /// The parts of a workbook, by name.
    fn parts(bytes: &[u8]) -> std::collections::BTreeMap<String, String> {
        use std::io::Read;
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        (0..z.len())
            .map(|i| {
                let mut f = z.by_index(i).unwrap();
                let mut s = String::new();
                f.read_to_string(&mut s).unwrap();
                (f.name().unwrap().to_string(), s)
            })
            .collect()
    }

    /// Contract 461W: a sheet set up to print holds, byte for byte, the cells it holds without it: every kind of cell, a column
    /// that wraps, and two sheets whose words are held once for both.
    #[test]
    fn setting_a_sheet_up_to_print_changes_no_cell() {
        let t = |s: &str| Cell::Text(s.into());
        let rows = vec![
            vec![t("A made-up job: the estimate")],
            vec![t("Line"), t("Quantity"), t("Unit cost"), t("Amount"), t("Note")],
            vec![t("Studs"), Cell::Number(419.2627), Cell::Dollars(6.5), Cell::Formula { text: "ROUND(B3*C3,2)".into(), value: Some(2725.21) }, t("a note that wraps")],
            vec![t("Plates"), Cell::Whole(34.0), Cell::Empty, Cell::Formula { text: "ROUND(B4*C4,2)".into(), value: None }, t("")],
            vec![t("Lines"), Cell::FormulaCount { text: "COUNT(D3:D4)".into(), value: 1 }, Cell::FormulaText { text: "IF(COUNT(C4)=0,\"none\",C4)".into(), shown: "none".into() }],
        ];
        let tabs = [Tab { name: "One".into(), rows: rows.clone(), head: 1, widths: vec![20.0, 3.0] }, Tab { name: "Two".into(), rows, head: 1, widths: vec![] }];
        let wrap = [vec![4], vec![]];
        let (plain, set) = (parts(&written(&tabs, &wrap, None).unwrap()), parts(&written(&tabs, &wrap, Some("A job")).unwrap()));
        for sheet in ["xl/worksheets/sheet1.xml", "xl/worksheets/sheet2.xml"] {
            let cells = |p: &std::collections::BTreeMap<String, String>| p[sheet].split_once("<sheetData>").unwrap().1.split_once("</sheetData>").unwrap().0.to_string();
            assert_eq!(cells(&plain), cells(&set), "{sheet}");
            assert!(!plain[sheet].contains("<pane") && set[sheet].contains("<pane"), "{sheet}: only the second is set up");
        }
        for part in ["xl/sharedStrings.xml", "xl/styles.xml"] {
            assert_eq!(plain[part], set[part], "{part}");
        }
    }

    /// Contract 461W, the widths worked by hand (demos/printing.md, "Widths"): seven pixels to a digit.
    #[test]
    fn a_column_shows_its_heading_and_its_figures_whole() {
        let t = |s: &str| Cell::Text(s.into());
        let tab = Tab {
            name: "Recap".into(),
            // The first row is a title, which runs on over the empty cells beside it: it widens nothing.
            rows: vec![
                vec![t("A made-up job with a long name: the recap of its estimate")],
                vec![t("Cost"), t("Hours, as written"), t("Amount"), t("Size"), t("Note")],
                vec![t("Labor"), Cell::Number(12.0), Cell::Dollars(1234567.89), t("36 \u{d7} 36 \u{d7} 36 in"), t("a note longer than its column, which its writer says the width of")],
            ],
            head: 1,
            widths: vec![10.0, 5.0, 5.0, 5.0, 20.0],
        };
        // Cost: as given, 10 x 7 + 5. Hours: 105 and 7 is 112, a tenth more and 1 is 124. Amount: "$1,234,567.89" and a digit more is
        // eleven sevens and three fours, 89 and 7. Size: six digits 42, two signs of 8, five spaces 15, "in" 12: 85 and 7. Note: as given.
        assert_eq!(column_widths(&tab), [75, 124, 96, 92, 145]);
        // Nothing narrower than its writer has it, and a column nobody set is as a workbook has it until something in it needs more.
        let bare = Tab { name: "x".into(), rows: vec![vec![t("a"), t("Riding on its question")]], head: 0, widths: vec![] };
        assert_eq!(column_widths(&bare)[0], 64);
        assert!(column_widths(&bare)[1] > 130);
    }

    /// The foot of a page: "&" is an instruction there unless it is doubled, and the whole of it holds 255 characters.
    #[test]
    fn a_job_s_name_is_at_the_foot_as_it_is_written() {
        assert_eq!(foot("Oak & Elm, lot 4"), "&LOak && Elm, lot 4&Rpage &P of &N");
        assert_eq!(foot(""), "&L&Rpage &P of &N");
        assert_eq!(foot("two\nlines"), "&Ltwo lines&Rpage &P of &N");
        let long = foot(&"&\u{1d400}".repeat(300));
        assert!(long.encode_utf16().count() <= 255 && long.contains('\u{2026}'), "{long}");
        // A sheet with a name that long is written with its foot, not without it.
        let tab = Tab { name: "x".into(), rows: text(&[&["Item"]]), head: 0, widths: vec![] };
        assert!(parts(&xlsx_of(&"A long name ".repeat(40), &[tab]).unwrap())["xl/worksheets/sheet1.xml"].contains("<oddFooter>"));
    }
}
