//! CAD drawings (DXF) at the command line (DECISIONS.md call 221): one brought in as a sheet to trace, its layers
//! switched on and off, and the plan of a level written out.
//!
//!   buildos drawing <job> <level> "<name>" --file <a DXF> --status Assumed --source "<where from>"
//!   buildos layers <job> <drawing>
//!   buildos layer <job> <drawing> "<layer>" <on|off>
//!   buildos export dxf <job> <out.dxf> --level <level>
//!
//! The reader and writer are `buildos_plans::dxf`; bringing a drawing in and writing a plan out are `buildos_files::cad`
//! (call 242). This file is what a view of a placed drawing's layers needs.

use buildos_world::name::WORD;
use std::io::Write as _;

use buildos_plans::dxf::{self, Cad};
use buildos_world::job::Job;
use buildos_world::{file, plans};

macro_rules! say {
    ($($arg:tt)*) => {{
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The drawing's file, read from beside the job, and the drawing as the job has it.
fn load(path: &str, drawing: &str) -> Result<(Job, plans::Drawing, Cad), String> {
    let text = std::fs::read_to_string(path).map_err(|e| crate::said::not_read(path, &e))?;
    let (mut job, _) = file::load(&text).map_err(|e| format!("{path}: {e}"))?;
    let e = job.find(drawing).ok_or_else(|| format!("no element {drawing}"))?;
    let d = job.world.get::<plans::Drawing>(e).cloned().ok_or_else(|| format!("{drawing} is not a drawing"))?;
    let file_name = d.file.value.clone().unwrap_or_default();
    let folder = std::path::Path::new(path).parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(std::path::Path::new(".")).to_path_buf();
    let bytes = std::fs::read(folder.join(&file_name)).map_err(|e| format!("cannot read the sheet's file for {drawing} ({e}): it is kept beside the job"))?;
    if bytes.len() as u64 != d.bytes || buildos_plans::checksum(&bytes) != d.checksum {
        return Err(format!("the file of {drawing} HAS CHANGED since the drawing was made from it: import the sheet again"));
    }
    if buildos_plans::sort_of(&bytes) != Some(buildos_plans::Sort::Dxf) {
        return Err(format!("{drawing} is not a CAD drawing (DXF): only a CAD drawing has layers"));
    }
    let cad = dxf::read(&bytes)?;
    Ok((job, d, cad))
}

/// `buildos layers <job> <drawing>` and `buildos layer <job> <drawing> "<layer>" <on|off>`.
pub fn layers(args: &[String]) -> Result<(), String> {
    let cmd = args[0].as_str();
    let (path, drawing) = match (args.get(1), args.get(2)) {
        (Some(p), Some(d)) => (p, d),
        _ => return Err(if cmd == "layers" { format!("layers takes the job's file and the drawing: {WORD} layers <job> <drawing>") } else { format!("layer takes the job's file, the drawing, the layer and on or off: {WORD} layer <job> <drawing> \"WALLS\" off") }),
    };
    let drawing = &crate::thing_of(path, drawing)?;
    let (mut job, d, cad) = load(path, drawing)?;
    if cmd == "layers" {
        if args.len() > 3 {
            return Err(format!("layers takes the job's file and the drawing; {:?} would be ignored", args[3]));
        }
        say!("{drawing}: {} in the CAD drawing {}", count(cad.layers.len(), "layer", "layers"), d.file.value.clone().unwrap_or_default());
        for l in &cad.layers {
            let off = d.layers_off.contains(&l.name);
            say!("  {} {}", if off { "off" } else { "on " }, cad.layer_said(l).replace(" (off in the file)", ""));
        }
        let page = cad.page(&d.layers_off);
        say!("  {} to snap to with these layers (curves count as their straight pieces)", count(page.lines.len(), "straight piece", "straight pieces"));
        return Ok(());
    }
    let [_, _, _, name, how] = args else {
        return Err(format!("layer takes the job's file, the drawing, the layer and on or off: {WORD} layer <job> <drawing> \"WALLS\" off"));
    };
    let on = match how.as_str() {
        "on" => true,
        "off" => false,
        other => return Err(format!("{other:?} is not on or off: say whether the layer is to be on or off")),
    };
    let layer = match cad.layers.iter().find(|l| l.name == *name).or_else(|| {
        let same: Vec<&dxf::Layer> = cad.layers.iter().filter(|l| l.name.eq_ignore_ascii_case(name)).collect();
        if same.len() == 1 { Some(same[0]) } else { None }
    }) {
        Some(l) => l.name.clone(),
        None => return Err(format!("the drawing has no layer {name:?}; its layers are {}", cad.layers.iter().map(|l| l.name.as_str()).collect::<Vec<_>>().join(", "))),
    };
    let before = cad.page(&d.layers_off).lines.len();
    let off = plans::switch_layer(&mut job, drawing, &layer, on)?;
    let after = cad.page(&off).lines.len();
    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
    say!("{drawing}: layer {layer} is {}; {} to snap to now ({} before)", if on { "on" } else { "off" }, count(after, "straight piece", "straight pieces"), before);
    if !off.is_empty() {
        say!("  off: {}", off.join(", "));
    }
    Ok(())
}

// ---- Out ----

/// `buildos export dxf <job> <out.dxf> --level <level>`: the plan of a level as a CAD drawing, in inches at true size.
pub fn export(args: &[String]) -> Result<(), String> {
    let mut plain: Vec<&String> = Vec::new();
    let mut level: Option<&String> = None;
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--level" => {
                level = Some(args.get(i + 1).ok_or("--level wants the level: its name or its path")?);
                i += 1;
            }
            f if f.starts_with("--") => return Err(format!("export dxf does not take {f}")),
            _ => plain.push(&args[i]),
        }
        i += 1;
    }
    let (path, out) = match plain.as_slice() {
        [p, o] => (p.as_str(), o.as_str()),
        _ => return Err(format!("export dxf takes the job's file and the DXF to write: {WORD} export dxf <job> <out.dxf> --level <level>")),
    };
    let level = level.ok_or("export dxf wants the level whose plan is written: --level \"First Floor\"")?;
    buildos_files::cad::refuse(path, out)?;
    let text = std::fs::read_to_string(path).map_err(|e| crate::said::not_read(path, &e))?;
    let (mut job, _) = file::load(&text).map_err(|e| format!("{path}: {e}"))?;
    let said = buildos_files::cad::export(&mut job, out, level)?;
    let _ = std::io::stdout().write_all(said.as_bytes());
    Ok(())
}
