//! A reader that runs apart (call 302): the reading is done by a process of its own, started from the program's own file, under a limit on
//! time and on memory. The program waits for it, and stops it at the limit. A reader that takes memory without bound stops itself on the
//! memory limit (the process is allowed no more address space than the limit) and the program goes on.
//!
//! The process is the program itself run as `<program> <lead...> <obj|step|dwg> <file>`: the caller says what to run (`Program`), and the program's
//! `main` hands such a run to `child_main`. It writes the body as one line of text and exits 0, or says why not on its error output and
//! exits 1.

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::{read_here_said, Body, Format, Unit};

/// The limits a reading is held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub time: Duration,
    /// Bytes of memory the reader's process may map.
    pub memory: u64,
}

impl Default for Limits {
    /// 60 s and 2 GB (call 302).
    fn default() -> Limits {
        Limits { time: Duration::from_secs(60), memory: 2 * 1024 * 1024 * 1024 }
    }
}

impl Limits {
    fn time_said(&self) -> String {
        if self.time.as_millis() % 1000 == 0 {
            format!("{} s", self.time.as_secs())
        } else {
            format!("{} ms", self.time.as_millis())
        }
    }
    fn memory_said(&self) -> String {
        const GB: u64 = 1024 * 1024 * 1024;
        const MB: u64 = 1024 * 1024;
        if self.memory % GB == 0 {
            format!("{} GB", self.memory / GB)
        } else {
            format!("{} MB", self.memory / MB)
        }
    }
}

/// What to run for the reader: a file, and the words that come before the format.
#[derive(Clone, Debug)]
pub struct Program {
    pub exe: PathBuf,
    pub lead: Vec<OsString>,
}

impl Program {
    /// The program that is running, asked to read as its hidden verb `body-reader`.
    pub fn this_one() -> Result<Program, String> {
        let exe = std::env::current_exe().map_err(|e| format!("cannot find the program to run the reader apart: {e}"))?;
        Ok(Program { exe, lead: vec![OsString::from("body-reader")] })
    }
}

/// Read a body in a process of its own, under `limits`. A reader stopped at a limit is said in one line that names the limit.
pub fn read_apart(program: &Program, path: &Path, format: Format, limits: Limits) -> Result<Body, String> {
    read_apart_said(program, path, format, limits, None)
}

/// `read_apart`, with the unit the person said for a file that states none (the reader is given it as its third word).
pub fn read_apart_said(program: &Program, path: &Path, format: Format, limits: Limits, said: Option<Unit>) -> Result<Body, String> {
    let mut command = Command::new(&program.exe);
    command.args(&program.lead).arg(format.word()).arg(path);
    if let Some(unit) = said {
        command.arg(unit.short());
    }
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // A limit on the address space counts every thread's stack and every allocator arena: a few of each, so that the limit is the file's and not
    // the machine's number of cores.
    command.env("RAYON_NUM_THREADS", "8").env("MALLOC_ARENA_MAX", "4");
    set_memory_limit(&mut command, limits.memory)?;
    let mut child = command.spawn().map_err(|e| format!("cannot start the reader: {e}"))?;
    let mut out = child.stdout.take().ok_or("cannot read the reader's answer")?;
    let mut err = child.stderr.take().ok_or("cannot read the reader's answer")?;
    let out_thread = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        s
    });
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = err.read_to_string(&mut s);
        s
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() >= limits.time => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(e) => return Err(format!("cannot wait for the reader: {e}")),
        }
    };
    let said = out_thread.join().unwrap_or_default();
    let complained = err_thread.join().unwrap_or_default();
    let Some(status) = status else {
        return Err(format!("the reader was stopped at its limit on time ({}): the file was not read", limits.time_said()));
    };
    let stopped = "the reader stopped without an answer: the file was not read".to_string();
    if status.success() {
        return serde_json::from_str::<Body>(said.trim()).map_err(|_| stopped);
    }
    let complaint = complained.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string();
    // A reader that asks for more than the limit gives has its allocation refused: Rust says so and aborts. Only that, or the limit itself, is the
    // limit on memory; a reader that ends any other way is said to have stopped.
    if complained.contains("memory allocation") || complained.contains("ThreadPoolBuildError") {
        return Err(format!("the reader was stopped at its limit on memory ({}): the file was not read", limits.memory_said()));
    }
    // The reader's own refusal is one plain line, written for a person (exit 1); anything else is a stop.
    if status.code() == Some(1) && !complaint.is_empty() {
        return Err(complaint);
    }
    Err(stopped)
}

#[cfg(unix)]
#[allow(unsafe_code)]
fn set_memory_limit(command: &mut Command, bytes: u64) -> Result<(), String> {
    use std::os::unix::process::CommandExt;
    // Between fork and exec: only the system call, nothing that allocates.
    unsafe {
        command.pre_exec(move || {
            let limit = libc::rlimit { rlim_cur: bytes as libc::rlim_t, rlim_max: bytes as libc::rlim_t };
            if libc::setrlimit(libc::RLIMIT_AS, &limit) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    Ok(())
}

#[cfg(not(unix))]
fn set_memory_limit(_command: &mut Command, _bytes: u64) -> Result<(), String> {
    Err("a limit on the reader's memory cannot be set on this system, so the file is not read".to_string())
}

/// What the reader's process does: `args` are what follows the lead, `<obj|step|dwg> <file> [the unit the person said]`. Writes the body to the standard output as one
/// line, and returns the exit code (0), or says why not on the standard error and returns 1.
pub fn child_main(args: &[String]) -> i32 {
    let (Some(word), Some(file)) = (args.first(), args.get(1)) else {
        eprintln!("the reader takes a format and a file");
        return 2;
    };
    let Some(format) = Format::from_word(word) else {
        eprintln!("the reader reads obj, step or dwg, not {word}");
        return 2;
    };
    let said = match args.get(2) {
        Some(word) => match Unit::from_word(word) {
            Some(unit) => Some(unit),
            None => {
                eprintln!("the reader takes in, ft, mm, cm or m, not {word}");
                return 2;
            }
        },
        None => None,
    };
    match read_here_said(Path::new(file), format, said) {
        Ok(body) => match serde_json::to_string(&body) {
            Ok(line) => {
                println!("{line}");
                0
            }
            Err(e) => {
                eprintln!("the reader's answer could not be written: {e}");
                1
            }
        },
        Err(why) => {
            // One line: the reader's words as it gave them, its line breaks taken out.
            eprintln!("{}", why.split_whitespace().collect::<Vec<_>>().join(" "));
            1
        }
    }
}
