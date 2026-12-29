//! A copy of the job sent to another party and brought back (contract 379C): `me`, `copy --for`, `compare` of two files
//! and `take`. What differs and what is done about it is `buildos_world::copyback`'s; here are the words typed.
//!
//!   buildos me "<name>" "<trade>"                          who is working on this machine; `me` alone says who, `me none` forgets
//!   buildos copy <job> <file> --for "<party>" [--with hours|price|costs]
//!                                                          a copy that says which job it was made from, when and for whom: the
//!                                                          takeoff and the party's own prices, and the builder's only when said (499Y, 533E)
//!   buildos compare <job> <copy>                           what the copy has that the job has not, and what each moves in the price
//!   buildos take <job> <copy> --all | --only "<name>" ... | --but "<name>" ...
//!   buildos take <job> <copy> --use-copy "<row>"           the copy's side of one row that both changed (contract 499C)
//!   buildos taken <job>                                    what was taken into the job from its copies, the newest first (544T)
//!
//! Who is working is kept in `me.txt`, a file of its own beside the window's `settings.txt` (`~/.config/buildos` on
//! Linux, Application Support on a Mac, AppData on Windows), never in a job. BUILDOS_ME names another file.

use std::io::Write as _;
use std::path::PathBuf;

use buildos_files::party;
use buildos_world::copyback::{taken_by_whom, taken_said, wrong_way, Sent, Which, Who};
use buildos_world::name::{NAME, WORD};
use buildos_world::{file, job};

use crate::read;

macro_rules! say {
    ($($arg:tt)*) => {{ let _ = writeln!(std::io::stdout(), $($arg)*); }};
}

/// Where who is working is kept, given the program's surroundings.
fn me_path_from(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let env = |n: &str| env(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(named) = env("BUILDOS_ME") {
        return Some(named);
    }
    let place = if cfg!(target_os = "windows") {
        env("APPDATA").map(|a| a.join(NAME))
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library").join("Application Support").join(NAME))
    } else {
        env("XDG_CONFIG_HOME").map(|c| c.join(WORD)).or_else(|| env("HOME").map(|h| h.join(".config").join(WORD)))
    };
    place.map(|p| p.join("me.txt"))
}

fn me_path() -> Option<PathBuf> {
    me_path_from(&|n| std::env::var(n).ok())
}

fn who_in(text: &str) -> Option<Who> {
    let of = |key: &str| text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().to_string()));
    Who::new(&of("name")?, &of("trade")?).ok()
}

/// Who is working on this machine, where it was said.
pub fn who() -> Option<Who> {
    who_in(&std::fs::read_to_string(me_path()?).ok()?)
}

/// What was typed, with who is working said in the source it gives. With no name kept, what was typed.
pub fn signed(args: Vec<String>) -> Vec<String> {
    match who() {
        Some(w) => signed_by(args, &w, &job::now()[..10]),
        None => args,
    }
}

fn signed_by(mut args: Vec<String>, who: &Who, day: &str) -> Vec<String> {
    let mut given = false;
    for i in 1..args.len() {
        if args[i - 1] == "--source" {
            args[i] = who.signed(&args[i], day);
            given = true;
        }
    }
    // A copy of a thing needs no source and has one of its own: it is said by whom too.
    let of_a_thing = matches!(args.first().map(String::as_str), Some("copy" | "repeat")) && !args.iter().any(|a| a == "--for");
    if of_a_thing && !given && args.len() > 2 {
        args.extend(["--source".to_string(), who.signed("copied at the command line", day)]);
    }
    args
}

pub fn me(args: &[String]) -> Result<(), String> {
    let path = me_path().ok_or("this machine gives no place to keep a name")?;
    match &args[1..] {
        [] => match who() {
            Some(w) => say!("{}: said on each change made on this machine", w.said()),
            None => say!("no name is kept: {WORD} me \"<name>\" \"<trade>\""),
        },
        [none] if none.eq_ignore_ascii_case("none") => {
            if who().is_some() {
                std::fs::remove_file(&path).map_err(|e| format!("cannot take the name away: {e}"))?;
            }
            say!("no name is kept now");
        }
        [name, trade] => {
            let w = Who::new(name, trade)?;
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("cannot keep the name: {e}"))?;
            }
            std::fs::write(&path, format!("# Who is working on this machine. {NAME} says it on each change made.\nname = {}\ntrade = {}\n", w.name, w.trade)).map_err(|e| format!("cannot keep the name: {e}"))?;
            say!("{}: said on each change made on this machine from now on", w.said());
        }
        _ => return Err(format!("me takes a name and a trade: {WORD} me \"Ana Ruiz\" \"plumbing\"")),
    }
    Ok(())
}

/// Whether `copy` was asked for the whole job, for a party, and not for one thing of it.
pub fn is_for_a_party(args: &[String]) -> bool {
    args.iter().any(|a| a == "--for")
}

/// Whether `copy` was given two files and no party: a thing of the job is named by its number or its name, never as a job file is.
pub fn party_forgotten(args: &[String]) -> bool {
    !is_for_a_party(args) && !args.iter().any(|a| a == "--by") && args.get(2).is_some_and(|to| to.to_ascii_lowercase().ends_with(".json"))
}

pub fn copy(args: &[String]) -> Result<(), String> {
    if let (true, [_, from, to, ..]) = (party_forgotten(args), args) {
        return Err(format!("say who the copy is for with --for: {WORD} copy {from} {to} --for \"<party>\""));
    }
    let how = || format!("a copy of the job is made with: {WORD} copy <job> <file> --for \"<party>\" [--with hours | --with price | --with costs]");
    let (Some(from), Some(to)) = (args.get(1), args.get(2)) else { return Err(how()) };
    let (mut party, mut with) = (None, None);
    for pair in args[3..].chunks(2) {
        match pair {
            [flag, said] if flag == "--for" && party.is_none() => party = Some(said),
            [flag, said] if flag == "--with" && with.is_none() => {
                with = Some(match said.as_str() {
                    "hours" => Sent::Hours,
                    "costs" => Sent::Costs,
                    "price" => Sent::Price,
                    _ => return Err(format!("--with {said} is not one: --with hours sends your hours and production rates, --with price the price and each part's price, --with costs unit costs, labor rates, hours, overhead, profit and the price; another party's prices are never sent")),
                });
            }
            _ => return Err(how()),
        }
    }
    let Some(party) = party else { return Err(how()) };
    party::copy_refuse(to)?;
    let (mut job, _) = read(from)?;
    let said = party::copy(&mut job, from, to, party, with.unwrap_or(Sent::Unpriced))?;
    let _ = std::io::stdout().write_all(said.as_bytes());
    Ok(())
}

/// The job and the copy, in that order: the job is never taken into its own copy (contract 544T point 1). `then` is what follows the two names.
fn both(verb: &str, args: &[String], then: &[String]) -> Result<(buildos_world::Job, buildos_world::Job), String> {
    let (first, second) = (&args[1], &args[2]);
    let (job, copy) = (read(first)?.0, read(second)?.0);
    let Some(wrong) = wrong_way(&job, &copy)? else { return Ok((job, copy)) };
    let typed = |a: &String| if a.contains([' ', '"', '\'', '(', '&', ';']) { format!("{a:?}") } else { a.clone() };
    let then: String = then.iter().map(|a| format!(" {}", typed(a))).collect();
    let (one, two) = (typed(first), typed(second));
    Err(if wrong.job_second {
        format!("{first} is {}, and {second} is the job: the job goes first: {WORD} {verb} {two} {one}{then}", wrong.whose())
    } else {
        format!("{first} is {}, and {second} is no copy of it: the job goes first: {WORD} {verb} <job> {two}{then}", wrong.whose())
    })
}

pub fn compare(args: &[String]) -> Result<(), String> {
    let (mut job, mut copy) = both("compare", args, &[])?;
    let list = party::compare(&mut job, &mut copy, &args[2])?;
    say!("{}", list.lines().join("\n"));
    Ok(())
}

pub fn take(args: &[String]) -> Result<(), String> {
    const HOW: &str = "say what to take: --all, --only \"<name>\" ..., --but \"<name>\" ... or --use-copy \"<row>\"";
    if args.len() < 4 {
        return Err(format!("{HOW}: {WORD} take <job> <copy> --all"));
    }
    let names: Vec<String> = args[4..].to_vec();
    if let Some(flag) = names.iter().find(|n| n.starts_with("--")) {
        return Err(format!("{flag} would be ignored; {HOW}, one of the four"));
    }
    let which = match args[3].as_str() {
        "--all" if names.is_empty() => Which::All,
        "--only" => Which::Only(names),
        "--but" => Which::But(names),
        "--use-copy" => match names.as_slice() {
            [one] => Which::TheCopys(one.clone()),
            _ => return Err(format!("the copy's side is taken one row at a time: {WORD} take {} {} --use-copy \"<row>\"", args[1], args[2])),
        },
        _ => return Err(HOW.into()),
    };
    let (mut job, mut copy) = both("take", args, &args[3..])?;
    let done = party::take(&mut job, &mut copy, &args[2], &which)?;
    if done.changed {
        if let Some(who) = who() {
            taken_by_whom(&mut job, &who);
        }
        std::fs::write(&args[1], file::save(&mut job)).map_err(|e| format!("cannot write {}: {e}", args[1]))?;
    }
    let _ = std::io::stdout().write_all(done.said.as_bytes());
    Ok(())
}

/// What was taken into the job from its copies, the newest first.
pub fn taken(args: &[String]) -> Result<(), String> {
    let [_, path] = args else { return Err(format!("taken takes the job alone: {WORD} taken <job>")) };
    say!("{}", taken_said(&read(path)?.0).join("\n"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(s: &[&str]) -> Vec<String> {
        s.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_source_is_signed_once_and_nothing_else_is_touched() {
        let w = Who::new("Ana Ruiz", "plumbing").unwrap();
        let once = signed_by(typed(&["measure", "j", "type-0002", "width", "20 in", "--source", "laser"]), &w, "2026-12-25");
        assert_eq!(once[6], "laser, Ana Ruiz, plumbing, 2026-12-25");
        assert_eq!(signed_by(once.clone(), &w, "2026-12-25"), once);
        let bare = typed(&["remove", "j", "wall-0004"]);
        assert_eq!(signed_by(bare.clone(), &w, "2026-12-25"), bare);
    }

    #[test]
    fn a_thing_copied_says_by_whom_and_a_copy_for_a_party_takes_no_source() {
        let w = Who::new("Ana Ruiz", "plumbing").unwrap();
        assert_eq!(signed_by(typed(&["copy", "j", "wall-0004", "--by", "6 ft north"]), &w, "2026-12-25").last().unwrap(), "copied at the command line, Ana Ruiz, plumbing, 2026-12-25");
        let job = typed(&["copy", "j", "k", "--for", "Reyes Plumbing"]);
        assert_eq!(signed_by(job.clone(), &w, "2026-12-25"), job);
    }

    #[test]
    fn the_name_is_kept_where_the_window_keeps_its_own_settings() {
        let env = |all: &'static [(&'static str, &'static str)]| move |n: &str| all.iter().find(|(k, _)| *k == n).map(|(_, v)| v.to_string());
        assert_eq!(me_path_from(&env(&[("BUILDOS_ME", "/t/me"), ("HOME", "/home/x")])), Some(PathBuf::from("/t/me")));
        assert_eq!(me_path_from(&env(&[])), None);
        if cfg!(target_os = "linux") {
            assert_eq!(me_path_from(&env(&[("HOME", "/home/x")])), Some(PathBuf::from(format!("/home/x/.config/{WORD}/me.txt"))));
            assert_eq!(me_path_from(&env(&[("HOME", "/home/x"), ("XDG_CONFIG_HOME", "/cfg")])), Some(PathBuf::from(format!("/cfg/{WORD}/me.txt"))));
        }
        assert_eq!(who_in("# x\nname = Ana Ruiz\ntrade = plumbing\n"), Who::new("Ana Ruiz", "plumbing").ok());
        assert_eq!(who_in("name = Ana Ruiz\n"), None);
    }
}
