//! `taken-by <file> ...`: for each file, every kind whose reader would take it, what it is said to be first, separated by " | ".
//! `plumbline kind` prints only what a file is said to be (call 247 point 2); this prints the whole of the readers' answer, for
//! demos/kind.sh to look at.
fn main() {
    for f in std::env::args().skip(1) {
        match plumbline_files::kind::taken_by(&f) {
            Ok(kinds) => println!("{f}: {}", kinds.iter().map(|k| k.words.as_str()).collect::<Vec<_>>().join(" | ")),
            Err(why) => println!("{f}: not read: {why}"),
        }
    }
}
