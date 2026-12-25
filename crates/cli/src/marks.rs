//! The marks on a marked-up PDF at the command line (call 227): `marks` lists them. Bringing them in and what is said of them
//! are `buildos_files::marks` (call 242).

use buildos_world::name::WORD;
use buildos_files::marks::{file_name, listing, page_of};
use buildos_plans::marks as read_marks;


/// `buildos marks <pdf> [--page n]`: the marks of a page, in the page's own order.
pub fn list(args: &[String]) -> Result<(), String> {
    let mut plain: Vec<&str> = Vec::new();
    let mut page: Option<&str> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--page" => {
                page = Some(args.get(i + 1).ok_or("--page needs a page number after it")?.as_str());
                i += 1;
            }
            f if f.starts_with("--") => return Err(format!("marks does not take {f}: {WORD} marks <a marked-up PDF> [--page <n>]")),
            a => plain.push(a),
        }
        i += 1;
    }
    let [pdf] = plain.as_slice() else {
        return Err(format!("marks takes one PDF and nothing else: {WORD} marks <a marked-up PDF> [--page <n>]"));
    };
    let page = page_of(page)?;
    let bytes = std::fs::read(pdf).map_err(|e| format!("cannot read {pdf}: {e}"))?;
    let got = read_marks::read(&bytes, page).map_err(|why| format!("{pdf}: {why}"))?;
    let _ = std::io::Write::write_all(&mut std::io::stdout(), listing(&file_name(pdf), &got).as_bytes());
    Ok(())
}
