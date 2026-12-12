//! The reader's process, on its own: `plumbline-body-reader <obj|step|dwg> <file>`. The program runs the same thing as its own hidden verb
//! `body-reader`; this is the form the crate's own tests run.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(plumbline_bodies::child_main(&args));
}
