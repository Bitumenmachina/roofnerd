//! The road for the walls found on a drawn sheet, called without the command line (call 366, M3a; demos/sheetroad.md line s8): on the
//! made-up sheet of demos/bandwalls.py the walls it finds are the ten new ones drawn as bands, the standing house's two and two in
//! doubt, and the job it lays is, byte for byte, the job `plumbline find-walls --lay` writes. It is here, with the command line's
//! tests, so that the command it is held against is the one cargo has just built (call 370): it is never skipped.

use plumbline_files::walls::{self, Ask, Looked, Pick};
use plumbline_world::editing::{self, Entered};
use plumbline_world::{file, plans, Job, Status};

fn copy_folder(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
    }
}

#[test]
fn the_road_lays_what_the_command_lays() {
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let base = std::env::temp_dir().join(format!("sheetroad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let first = base.join("first");
    std::fs::create_dir_all(&first).unwrap();
    // The made-up sheet A, drawn by the demonstration's own script.
    let made = std::process::Command::new("python3").arg(manifest.join("../../demos/bandwalls.py")).arg(first.join("sheet.pdf")).status().expect("python3 draws the made-up sheet");
    assert!(made.success(), "demos/bandwalls.py did not draw the sheet");
    // An empty job, the sheet brought in, scaled from the north wall's outside line (23 ft), as demos/bandwalls.sh does it.
    let job_path = first.join("job.json");
    let job_name = job_path.to_str().unwrap();
    let how = Entered { status: Status::Assumed, source: "made-up sheet" };
    let mut job = Job::new("A made-up building (not a real job)", "test", "2026-12-15");
    let level = editing::storey(&mut job, "First floor", "0 ft", "9 ft", how).unwrap();
    let said = plumbline_files::bring::plan(&mut job, job_name, &level, "Made-up plan", first.join("sheet.pdf").to_str().unwrap(), 1, Status::Assumed, "made-up sheet").unwrap();
    let drawing = said.split(':').next().unwrap().to_string();
    plans::calibrate(&mut job, &drawing, [306.0, 402.0], [720.0, 402.0], "23 ft", how).unwrap();
    std::fs::write(&job_path, file::save(&mut job)).unwrap();

    // The road, alone, on a copy of that folder.
    let road = base.join("road");
    copy_folder(&first, &road);
    let road_job = road.join("job.json");
    let road_name = road_job.to_str().unwrap();
    let (mut job, _) = file::load(&std::fs::read_to_string(&road_job).unwrap()).unwrap();
    let sheet = walls::sheet_of(&mut job, &drawing).unwrap();
    let seen = match walls::find(road_name, &drawing, &sheet.drawing, &sheet.name, &Ask::default()).unwrap() {
        Looked::Seen(s) => s,
        Looked::NoLines { .. } => panic!("sheet A has lines"),
    };
    let banded = seen.found.walls.iter().filter(|w| w.band && w.doubt.is_none()).count();
    assert_eq!(banded, 10, "the ten walls drawn as filled bands on sheet A");
    let sound = seen.found.walls.iter().filter(|w| w.doubt.is_none()).count();
    let doors = Some(6.0 + 8.0 / 12.0);
    let pick = Pick { take: Vec::new(), doors, windows: Some((3.0, 6.0 + 8.0 / 12.0)) };
    let laid = walls::lay(road_name, &mut job, &sheet.level, &sheet.name, &seen.found, &pick).ok().expect("the walls are laid");
    let made = laid.made.expect("something was laid");
    assert_eq!(made.walls.len(), laid.walls.len());
    assert_eq!(laid.walls.len(), sound, "the walls not in doubt are laid (the ten bands and the standing house's two), and the two in doubt are not");
    assert_eq!(laid.not_laid_doubt.len(), 2);
    let openings: Vec<f64> = laid.walls.iter().flat_map(|w| w.openings.iter().map(|o| ((o.to - o.from) * 12.0).round() / 12.0)).collect();
    assert_eq!(openings.len(), 4, "four openings: {openings:?}");
    let mut wide = openings.clone();
    wide.sort_by(f64::total_cmp);
    assert_eq!(wide, vec![2.5, 3.0, 3.0, 4.0], "openings of 2 ft 6 in, 3 ft, 3 ft and 4 ft");

    // The command, on its own copy: the job it writes is the job the road wrote.
    let cmd = base.join("command");
    copy_folder(&first, &cmd);
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_plumbline")).current_dir(&cmd).args(["find-walls", "job.json", &drawing, "--lay", "--doors", "6 ft 8 in", "--windows", "3 ft", "6 ft 8 in"]).output().unwrap();
    assert!(run.status.success(), "find-walls --lay: {}", String::from_utf8_lossy(&run.stdout));
    assert_eq!(std::fs::read(cmd.join("job.json")).unwrap(), std::fs::read(&road_job).unwrap(), "the job the command wrote and the job the road wrote");
    let _ = std::fs::remove_dir_all(&base);
}
