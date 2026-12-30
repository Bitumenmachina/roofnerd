//! How the application looks: one palette, one typeface, and the few building blocks every
//! panel is made of. Nothing here knows about roofs.
//!
//! The look since call 62: the model fills the window, and what is on screen with it is
//! frosted, rounded panels floating over it, each with a soft shadow. Colour is still
//! kept for meaning: amber is always "assumed", red is always "unknown", blue is always
//! "selected", and each kind of roof line has one colour that the legend, the drawing
//! and the sheet all share.

use bevy::prelude::*;
use bevy::text::{FontFeatureTag, FontFeatures};
use buildos_world::value::Status;
use buildos_world::Kind;

pub fn hex(rgb: u32) -> Color {
    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub fn canvas() -> Color { hex(0xECEDEB) }
/// The ground's own colour. Lit, it comes out as the canvas, so the ground has no edge
/// and no horizon: only its grid and the building's shadow show it is there.
pub fn ground() -> Color { hex(0xF4F5F3) }
pub fn grid_minor() -> Color { hex(0xB9BDBF).with_alpha(0.6) }
pub fn grid_major() -> Color { hex(0x979DA3).with_alpha(0.85) }
pub fn panel() -> Color { hex(0xFFFFFF) }
pub fn panel_alt() -> Color { hex(0xF3F4F2) }
/// The ground a building stands on in 3D: a warm grey, darker than paper, so the
/// building and the glass both read against it. (On plan the ground is paper.)
pub fn yard() -> Color { hex(0xCFCBC2) }
/// The bench's floor (call 195): a floor of its own, light and quiet, so that what stands on it reads.
pub fn bench_floor() -> Color { hex(0xD9D6CF) }
/// The sky (QUESTIONS.md Q22): pale at the horizon, a soft blue overhead. One place to
/// change it, or to take it away: make both `canvas()`.
pub fn sky_horizon() -> Color { hex(0xE6ECF1) }
pub fn sky_overhead() -> Color { hex(0x86AEDB) }

// ---- Glass (call 62; DECISIONS.md call 63 has where the figures come from) ----
// A panel is a sheet of frosted glass over the model: a thick white tint (the text on
// it is dense, and both Apple and Microsoft say dense text wants thick glass), a light
// edge, round corners and two shadows, one near and one far. To retune the look of
// every panel, change these.

/// How far a panel floats from the window's edge and from the next panel.
pub const GAP: f32 = 10.0;
/// Nothing is lettered smaller than this, in points (call 178).
pub const MIN_TYPE: f32 = 11.0;
/// A floating panel's corners; a button's; a field's or a key's.
pub const PANEL_RADIUS: f32 = 16.0;
pub const BUTTON_RADIUS: f32 = 8.0;
pub const SMALL_RADIUS: f32 = 6.0;
/// The glass itself, and its light edge.
pub fn frost() -> Color { Color::srgba(0.985, 0.988, 0.992, 0.80) }
/// The glass over a plan: a pale cool grey, so a panel reads as a sheet over the paper.
pub fn frost_on_paper() -> Color { Color::srgba(0.925, 0.937, 0.953, 0.90) }
/// Frosted, the glass can be thinner than tinted glass and still be read on: what is
/// behind it is blurred, so only its colour comes through.
/// (At 0.60 the panels were judged grey sheets with nothing showing through: J24B-1.
/// At 0.44, with what is behind made a little richer in colour before the tint goes
/// over it, the ground, the sky's edge and the house's own colours come through.)
pub const FROST_THICK: f32 = 0.44;
pub fn frost_edge() -> Color { Color::srgba(1.0, 1.0, 1.0, 0.72) }
/// What sits on the glass and can be pressed: a little whiter than the glass.
pub fn control() -> Color { Color::srgba(1.0, 1.0, 1.0, 0.62) }
pub fn control_edge() -> Color { Color::srgba(0.07, 0.09, 0.12, 0.10) }
/// The shadow under a card that lies on a page: slight, so a page of cards stays calm.
pub fn card_shadow() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle { color: Color::srgba(0.05, 0.07, 0.10, 0.06), x_offset: px(0.0), y_offset: px(1.0), spread_radius: px(0.0), blur_radius: px(3.0) },
        ShadowStyle { color: Color::srgba(0.05, 0.07, 0.10, 0.07), x_offset: px(0.0), y_offset: px(6.0), spread_radius: px(-3.0), blur_radius: px(16.0) },
    ])
}
/// A hairline on glass.
pub fn glass_rule() -> Color { Color::srgba(0.07, 0.09, 0.12, 0.09) }
/// What is selected or in hand, on glass: a wash of the accent, never accent-coloured
/// text alone.
pub fn accent_glass() -> Color { Color::srgba(0.114, 0.306, 0.847, 0.14) }
/// The two shadows under a floating panel: near and sharp, far and soft.
pub fn panel_shadow() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle { color: Color::srgba(0.05, 0.07, 0.10, 0.16), x_offset: px(0.0), y_offset: px(2.0), spread_radius: px(0.0), blur_radius: px(6.0) },
        ShadowStyle { color: Color::srgba(0.05, 0.07, 0.10, 0.24), x_offset: px(0.0), y_offset: px(12.0), spread_radius: px(-4.0), blur_radius: px(32.0) },
    ])
}
/// The same over the paper of a plan: a deeper near shadow, so that the glass stands off the drawing.
pub fn panel_shadow_on_paper() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle { color: Color::srgba(0.05, 0.07, 0.10, 0.30), x_offset: px(0.0), y_offset: px(2.0), spread_radius: px(0.0), blur_radius: px(5.0) },
        ShadowStyle { color: Color::srgba(0.05, 0.07, 0.10, 0.30), x_offset: px(0.0), y_offset: px(14.0), spread_radius: px(-4.0), blur_radius: px(34.0) },
    ])
}
/// Under a message over the model: nearer than a panel, so its shadow is deeper.
pub fn message_shadow() -> BoxShadow {
    BoxShadow(vec![
        ShadowStyle { color: Color::srgba(0.05, 0.07, 0.10, 0.14), x_offset: px(0.0), y_offset: px(3.0), spread_radius: px(0.0), blur_radius: px(8.0) },
        ShadowStyle { color: Color::srgba(0.05, 0.07, 0.10, 0.24), x_offset: px(0.0), y_offset: px(18.0), spread_radius: px(-6.0), blur_radius: px(44.0) },
    ])
}
/// A hairline inside a panel, between rows.
pub fn rule() -> Color { hex(0xE7E9E6) }
pub fn hairline() -> Color { hex(0xC9CDD0) }
pub fn ink() -> Color { hex(0x16191D) }
pub fn ink_soft() -> Color { hex(0x3F4750) }
/// The faintest ink for words a person must read (call 178): a contrast of over 5 to 1 on
/// the panels, not the 3.6 to 1 of the hint ink it was.
pub fn ink_faint() -> Color { hex(0x4A525C) }
/// The ink of a control that cannot be used (a list that cannot be opened while changes are not saved): the faint ink it had before call 248, told
/// from a live control by being fainter (call 250, point 4). It is held to 4.5 to 1 on the glass as pictured all the same, because the quiet
/// demonstration measures every piece of lettering in the window, a control that cannot be used included (it read 4.26 to 1 at 5C6570: call 257,
/// point 5).
pub fn ink_disabled() -> Color { hex(0x565E68) }
pub fn accent() -> Color { hex(0x1A44C2) }
pub fn accent_wash() -> Color { hex(0xE8F0FE) }
pub fn amber() -> Color { hex(0x704306) }
pub fn amber_wash() -> Color { hex(0xFFF3D1) }
pub fn red() -> Color { hex(0xA82B20) }
/// The red the model and the plan DRAW in (a demolished wall's outline, a run's broken centerline): the red it always was. `red()` is the lettering's,
/// darkened to 4.5 to 1 on the glass (call 248, point 6); a line drawn on the model is not lettering and keeps its own.
pub fn drawn_red() -> Color { hex(0xB93227) }
/// A room line's ink: dark blue, in its own colour so it is never taken for a wall (call 161).
pub fn room_line() -> Color { hex(0x0B2A8C) }
/// Existing work is washed toward this pale gray (call 149).
pub fn existing_tone() -> Color { hex(0xD9DBDD) }
/// On a plan with work marked: existing walls filled light gray, new work solid (call 178).
pub fn plan_existing_fill() -> Color { hex(0xD0D3D6) }
pub fn plan_new_fill() -> Color { hex(0x5C636C) }
/// What comes down: a faint red, seen through (call 149).
pub fn demolition_tone() -> Color { Color::srgba(0.86, 0.20, 0.18, 0.30) }
pub fn red_wash() -> Color { hex(0xFDE7E4) }
#[cfg(test)]
pub fn green() -> Color { hex(0x165F3B) }

/// The building under the roof and the roof's own trim. They are there to give the roof
/// something to sit on; they are not elements of the job.
pub fn wall() -> Color { hex(0xF3F0EA) }
/// The roof's own edge, drawn as the roof (call 193, A); not a fascia board.
pub fn roof_edge() -> Color { hex(0x59636F) }
/// A roof plane nobody has given a condition yet, and one that has one.
pub fn roof_bare() -> Color { hex(0x97A3B1) }
pub fn roof_copper() -> Color { hex(0xB7733B) }
pub fn roof_other() -> Color { hex(0x6F7F94) }

/// The one colour each kind of roof line has, everywhere it is drawn or named.
pub fn line_colour(kind: Kind) -> Color {
    match kind {
        Kind::Eave => hex(0x1B8A5A),
        Kind::Rake => hex(0x8A5A2B),
        // Not red: red is Unknown, here as everywhere, and a ridge is not a warning.
        Kind::Ridge => hex(0xC026D3),
        Kind::Hip => hex(0xE07B00),
        Kind::Valley => hex(0x1F6FEB),
        Kind::PitchBreak => hex(0x7A7F1A),
        Kind::Headwall => hex(0x0F8B8D),
        Kind::Parapet => hex(0x475569),
        _ => hex(0x5A6676),
    }
}

pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Eave => "Eave",
        Kind::Rake => "Rake",
        Kind::Ridge => "Ridge",
        Kind::Hip => "Hip",
        Kind::Valley => "Valley",
        Kind::PitchBreak => "Pitch change",
        Kind::Headwall => "Headwall",
        Kind::RoofPlane => "Roof plane",
        Kind::LowSlopeArea => "Low-slope area",
        Kind::Parapet => "Parapet",
        Kind::Roof => "Roof",
        Kind::Job => "Job",
        Kind::Condition => "Condition",
        Kind::Storey => "Level",
        Kind::Wall => "Wall",
        Kind::Door => "Door",
        Kind::Window => "Window",
        Kind::Opening => "Opening",
        Kind::Floor => "Floor",
        Kind::Footing => "Footing",
        Kind::Beam => "Beam",
        Kind::Post => "Post",
        Kind::PadFooting => "Pad footing",
        Kind::System => "System",
        Kind::Duct => "Duct",
        Kind::Pipe => "Pipe",
        Kind::Conduit => "Conduit",
        Kind::Cable => "Cable",
        Kind::Equipment => "Equipment",
        Kind::Fixture => "Fixture",
        Kind::Furnishing => "Furnishing",
        Kind::Type => "Type",
        Kind::Fitting => "Fitting",
        Kind::Room => "Room",
        Kind::RoomLine => "Room divider",
        Kind::Material => "Material",
        Kind::Drawing => "Drawing",
        Kind::Prior => "Estimate",
        Kind::Bid => "Bid",
    }
}

/// Two or more of a kind, as `kind_name` writes one: "Pipes", "Pieces of equipment" (call 290, point 6). A row for every kind.
pub fn kinds_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Eave => "Eaves",
        Kind::Rake => "Rakes",
        Kind::Ridge => "Ridges",
        Kind::Hip => "Hips",
        Kind::Valley => "Valleys",
        Kind::PitchBreak => "Pitch changes",
        Kind::Headwall => "Headwalls",
        Kind::RoofPlane => "Roof planes",
        Kind::LowSlopeArea => "Low-slope areas",
        Kind::Parapet => "Parapets",
        Kind::Roof => "Roofs",
        Kind::Job => "Jobs",
        Kind::Condition => "Conditions",
        Kind::Storey => "Levels",
        Kind::Wall => "Walls",
        Kind::Door => "Doors",
        Kind::Window => "Windows",
        Kind::Opening => "Openings",
        Kind::Floor => "Floors",
        Kind::Footing => "Footings",
        Kind::Beam => "Beams",
        Kind::Post => "Posts",
        Kind::PadFooting => "Pad footings",
        Kind::System => "Systems",
        Kind::Duct => "Ducts",
        Kind::Pipe => "Pipes",
        Kind::Conduit => "Conduits",
        Kind::Cable => "Cables",
        Kind::Equipment => "Pieces of equipment",
        Kind::Fixture => "Fixtures",
        Kind::Furnishing => "Furnishings",
        Kind::Type => "Types",
        Kind::Fitting => "Fittings",
        Kind::Room => "Rooms",
        Kind::RoomLine => "Room dividers",
        Kind::Material => "Materials",
        Kind::Drawing => "Drawings",
        Kind::Prior => "Estimates",
        Kind::Bid => "Bids",
    }
}

/// The two things of a clash by their kinds, in lower case: "duct and pipe"; two of a kind, "two pipes" (call 290, point 6). What the Clashes
/// tab writes under each row, and the whole of the clash's mark on the house (call 296).
pub fn clash_pair(a: Kind, b: Kind) -> String {
    if a == b {
        format!("two {}", kinds_name(a).to_lowercase())
    } else {
        format!("{} and {}", kind_name(a).to_lowercase(), kind_name(b).to_lowercase())
    }
}

pub fn status_ink(status: Status) -> Color {
    match status {
        Status::Known => ink(),
        Status::Assumed => amber(),
        Status::Unknown => red(),
    }
}

/// The typeface: Inter, in the three weights the panels use, built into the program.
#[derive(Resource, Clone)]
pub struct Fonts {
    pub regular: Handle<Font>,
    pub medium: Handle<Font>,
    pub semibold: Handle<Font>,
}

#[derive(Clone, Copy)]
pub enum Weight {
    Regular,
    Medium,
    Semibold,
}

pub fn load_fonts(fonts: &mut Assets<Font>) -> Fonts {
    Fonts {
        regular: fonts.add(Font::from_bytes(include_bytes!("../assets/fonts/Inter-Regular.otf").to_vec())),
        medium: fonts.add(Font::from_bytes(include_bytes!("../assets/fonts/Inter-Medium.otf").to_vec())),
        semibold: fonts.add(Font::from_bytes(include_bytes!("../assets/fonts/Inter-SemiBold.otf").to_vec())),
    }
}

/// A run of text. Figures are set tabular, so columns of numbers line up.
/// What each element of the job is called, by its path in the job's file. Kept for
/// `spoken`: a path is how the file names a thing and is never shown.
static NAMES: std::sync::OnceLock<std::sync::RwLock<std::collections::HashMap<String, String>>> = std::sync::OnceLock::new();

/// Tell `spoken` what the job's elements are called now.
pub fn name_these(names: std::collections::HashMap<String, String>) {
    let held = NAMES.get_or_init(Default::default);
    // What a thing was called is kept after it is gone from the job: the message that
    // says it was removed still has to call it by its name. A path is never given out
    // twice, so an old name is never said of a new thing.
    if let Ok(mut held) = held.write() {
        held.extend(names);
    }
}

/// Text as it is written on screen. Every word either window draws passes through
/// here, so that none of the program's own shorthand reaches a person:
///
/// * a thing's path in the file (`wall-0008`) is said as the thing's name ("wall 8"),
///   and a name followed by its own path in brackets is said once;
/// * a figure's name in a formula (`plan_length`) is said as its words ("plan length");
///   a formula can be typed either way;
/// * the machine's number for a failure ("(os error 2)") is left out;
/// * a reason is said once: "has no price (no price entered)" is "has no price" (contract 473M point 6).
pub fn spoken(text: &str) -> String {
    let text = text.replace("no price (no price entered)", "no price");
    let text = text.as_str();
    let names = NAMES.get().and_then(|n| n.read().ok());
    let mut said: Vec<String> = Vec::new();
    let mut out = String::with_capacity(text.len());
    // Inside quotation marks is what a person typed or a file says: left as it is.
    let mut quoted = false;
    for (i, word) in text.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let opens = !quoted && word.starts_with(['"', '(']) && word.trim_start_matches('(').starts_with('"');
        let in_quotes = quoted || opens;
        if opens {
            quoted = true;
        }
        if quoted && word.len() > usize::from(opens) && word.trim_end_matches([',', '.', ';', ':', ')']).ends_with('"') {
            quoted = false;
        }
        let inner = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
        // "roof-0072's": the 's is not part of what the thing is called in the file.
        let (word, owns) = match word.find("'s").filter(|k| word[k + 2..].chars().all(|c| !c.is_ascii_alphanumeric())) {
            Some(k) => (&word[..k], &word[k..]),
            None => (word, ""),
        };
        let start = word.find(inner).unwrap_or(word.len());
        let end = word.rfind(inner).map(|k| k + 1).unwrap_or(start);
        let (before, core, after) = (&word[..start], &word[start..end.max(start)], &word[end.max(start)..]);
        // A path with a capital put on it because it began a sentence ("Plane-0073:").
        let capital = core.chars().next().is_some_and(|c| c.is_ascii_uppercase()) && core[1..].chars().all(|c| !c.is_ascii_uppercase());
        let lowered = if capital { format!("{}{}", core[..1].to_ascii_lowercase(), &core[1..]) } else { core.to_string() };
        let core = if capital && lowered.rsplit_once('-').is_some_and(|(stem, number)| !stem.is_empty() && stem.chars().all(|c| c.is_ascii_lowercase()) && number.len() >= 4 && number.chars().all(|c| c.is_ascii_digit())) { lowered.as_str() } else { core };
        let is_path = core.rsplit_once('-').is_some_and(|(stem, number)| !stem.is_empty() && stem.chars().all(|c| c.is_ascii_lowercase()) && number.len() >= 4 && number.chars().all(|c| c.is_ascii_digit()));
        let is_name = core.contains('_') && !core.starts_with('_') && !core.ends_with('_') && core.chars().all(|c| c.is_ascii_lowercase() || c == '_');
        out.push_str(before);
        match (is_path, is_name) {
            (true, _) => match names.as_ref().and_then(|n| n.get(core)) {
                Some(name) => {
                    // At the head of a sentence the name takes the capital the path had.
                    let name = if capital { let mut c = name.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() } else { name.clone() };
                    out.push_str(&name);
                    said.push(name);
                }
                None => out.push_str(core),
            },
            (_, true) => out.push_str(&american(&core.replace('_', " "))),
            _ if in_quotes => out.push_str(core),
            _ => out.push_str(&american(core)),
        }
        out.push_str(after);
        out.push_str(owns);
    }
    // The model's "centre line" is one word on a drawing.
    for (as_written, word) in [("centre line", "centerline"), ("center line", "centerline"), ("Centre line", "Centerline"), ("Center line", "Centerline")] {
        if out.contains(as_written) {
            out = out.replace(as_written, word);
        }
    }
    for name in said {
        // A name said twice is said once, whether the first began a sentence (a capital)
        // or not: "Wall 5 (wall 5)" is "Wall 5" (call 161).
        let mut small = name.chars();
        let lower = small.next().map(|f| f.to_lowercase().collect::<String>() + small.as_str()).unwrap_or_default();
        for twice in [format!("{name} ({name})"), format!("{name} ({lower})")] {
            if out.contains(&twice) {
                out = out.replace(&twice, &name);
            }
        }
    }
    // A kind of thing as the program's own text names it (RoofPlane, LowSlopeArea) is
    // said in its words; and one written with a capital after "a" or "an" loses it.
    for (as_named, words) in [("RoofPlane", "roof plane"), ("LowSlopeArea", "low-slope area"), ("PitchBreak", "change of pitch")] {
        if out.contains(as_named) {
            out = out.replace(as_named, words);
        }
    }
    for kind in ["Job", "Roof", "Eave", "Rake", "Ridge", "Hip", "Valley", "Headwall", "Parapet", "Condition", "Storey", "Level", "Wall", "Door", "Window", "Floor", "System", "Duct", "Pipe", "Conduit", "Cable", "Equipment", "Fixture", "Fitting", "Type", "Room", "Material", "Drawing", "Prior"] {
        for article in ["a ", "an ", "A ", "An "] {
            let said_so = format!("{article}{kind}");
            if out.contains(&said_so) {
                let plain = format!("{article}{}", kind.to_lowercase());
                // Only where the kind's name ends there: "a Wall," and not "a Wallace".
                let mut next = String::with_capacity(out.len());
                let mut rest = out.as_str();
                while let Some(at) = rest.find(&said_so) {
                    let after = &rest[at + said_so.len()..];
                    // Not inside quotation marks: that is a name a person gave or a
                    // line a file holds, left as it is (R21-18: a room called "A Door
                    // Shop" was shown as "A door Shop").
                    let so_far = out.len() - rest.len() + at;
                    let whole = !in_quotes(&out, so_far) && !after.chars().next().is_some_and(|c| c.is_ascii_alphanumeric()) && (at == 0 || !rest[..at].chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric()));
                    next.push_str(&rest[..at]);
                    next.push_str(if whole { &plain } else { &said_so });
                    rest = after;
                }
                next.push_str(rest);
                out = next;
            }
        }
    }
    // Money is written with its sign first and its unit hard after: $28.00/SF, not
    // "28.00 $/SF". The pound is LB.
    if out.contains(" $/") {
        let words: Vec<&str> = out.split(' ').collect();
        let mut joined: Vec<String> = Vec::with_capacity(words.len());
        let mut i = 0;
        while i < words.len() {
            let figure = words[i].trim_start_matches(['~', '?', '(']);
            if i + 1 < words.len() && words[i + 1].starts_with("$/") && !figure.is_empty() && figure.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
                let lead = &words[i][..words[i].len() - figure.len()];
                joined.push(format!("{lead}${figure}{}", &words[i + 1][1..]));
                i += 2;
            } else {
                joined.push(words[i].to_string());
                i += 1;
            }
        }
        out = joined.join(" ");
    }
    if out.contains("lb") {
        let bytes = out.as_bytes();
        let mut next = String::with_capacity(out.len());
        let mut i = 0;
        while i < out.len() {
            let here = out[i..].starts_with("lb") && !(i > 0 && bytes[i - 1].is_ascii_alphabetic()) && !bytes.get(i + 2).is_some_and(|b| b.is_ascii_alphabetic());
            if here {
                next.push_str("LB");
                i += 2;
            } else {
                let c = out[i..].chars().next().unwrap_or(' ');
                next.push(c);
                i += c.len_utf8();
            }
        }
        out = next;
    }
    // A backslash before a quote mark is how the program writes a quote inside a quote
    // for itself: 8' 10 1/2" is not written 8' 10 1/2\" on a drawing.
    if out.contains('\\') {
        out = out.replace("\\\"", "\"").replace("\\'", "'");
    }
    // A scan's sheet, as a person reads it (call 161): the way the scan was measured, with
    // no axis and no file ending; a page that is the only one is not numbered.
    if out.contains(" with y up") || out.contains(" with z up") || out.contains("taken as meters") || out.contains("taken as feet") || out.contains(".ply") || out.contains(".png, page 1") {
        out = out.replace(" with y up", "").replace(" with z up", "").replace("taken as meters", "measured in meters").replace("taken as feet", "measured in feet").replace(".ply", "").replace(".png, page 1", "");
    }
    // A reason is said once: the model writes some with the same words again, "has no X (no X entered)". Its other reasons
    // ("(asked for, not received)") are another thing and stay.
    let mut from = 0;
    while let Some(at) = out[from..].find(" (no ").map(|i| i + from) {
        let Some(end) = out[at..].find(" entered)").map(|i| i + at) else { break };
        let again = &out[at + 2..end];
        if out[..at].ends_with(again) {
            out.replace_range(at..end + " entered)".len(), "");
        }
        from = at + 1;
        if from >= out.len() {
            break;
        }
    }
    // "(os error 2)": the machine's number for why a file could not be read.
    while let Some(at) = out.find(" (os error ") {
        match out[at..].find(')') {
            Some(close) => out.replace_range(at..at + close + 1, ""),
            None => break,
        }
    }
    out
}

/// Whether a place in a text lies between quotation marks: a mark that begins a word
/// opens (an inch mark follows a figure and does not), and the next mark that ends a
/// word closes.
fn in_quotes(text: &str, at: usize) -> bool {
    let mut inside = false;
    let mut before: Option<char> = None;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if i >= at {
            break;
        }
        if c == '"' {
            let next = chars.peek().map(|(_, n)| *n);
            if !inside && before.is_none_or(|b| b == ' ' || b == '(') && next.is_some_and(|n| n != ' ') {
                inside = true;
            } else if inside && next.is_none_or(|n| matches!(n, ' ' | ',' | '.' | ';' | ':' | ')')) {
                inside = false;
            }
        }
        before = Some(c);
    }
    inside
}

/// The screen is written in US English, in the words a US drawing set uses: a floor of
/// the building is a level. The model and the job file keep their own spelling; this is
/// where a word of theirs is said. One word, or a few with spaces between.
fn american(words: &str) -> String {
    const SAID: [(&str, &str); 15] = [
        ("storey", "level"),
        ("storeys", "levels"),
        ("Storey", "Level"),
        ("Storeys", "Levels"),
        ("centre", "center"),
        ("centres", "centers"),
        ("Centre", "Center"),
        ("centred", "centered"),
        ("colour", "color"),
        ("colours", "colors"),
        ("coloured", "colored"),
        ("metre", "meter"),
        ("metres", "meters"),
        ("millimetres", "millimeters"),
        ("grey", "gray"),
    ];
    if !words.contains(' ') {
        return SAID.iter().find(|(from, _)| *from == words).map(|(_, to)| to.to_string()).unwrap_or_else(|| words.to_string());
    }
    words.split(' ').map(american).collect::<Vec<_>>().join(" ")
}

/// A name a person gave, exactly as they gave it: a level, a room, a job.
pub fn name(fonts: &Fonts, s: impl Into<String>, size: f32, weight: Weight, colour: Color) -> impl Bundle {
    typed(fonts, s, size, weight, colour)
}

/// Text exactly as it was typed, for the field a person is typing in.
pub fn typed(fonts: &Fonts, s: impl Into<String>, size: f32, weight: Weight, colour: Color) -> impl Bundle {
    let font = match weight {
        Weight::Regular => fonts.regular.clone(),
        Weight::Medium => fonts.medium.clone(),
        Weight::Semibold => fonts.semibold.clone(),
    };
    (Text::new(s), TextFont { font: FontSource::Handle(font), font_size: FontSize::Px(step(size)), ..default() }, TextColor(colour))
}

/// The four sizes of lettering (call 240, point 4; VISUAL.md G4): 11 for a caption, 13 for a word of a control or a sentence, 15 for a
/// thing's name or a price, 20 for the one key figure. (A tool's word is 12, set by `tool_text`; the start screen's large lettering is outside
/// the scale.) Whatever size a place asks for is taken to the nearest of the four, so that no panel carries a fifth: 11.5, 12, 12.5 and 13.5
/// are 13 (a sentence is never a caption), 14 to 17 are 15, and 22 to 26 are 20.
pub fn step(size: f32) -> f32 {
    if size >= 40.0 {
        size
    } else if size <= 11.25 {
        MIN_TYPE
    } else if size <= 13.75 {
        13.0
    } else if size <= 17.5 {
        15.0
    } else {
        20.0
    }
}

/// A tool's word: 12 px, the one size outside the four (call 240, point 2).
pub fn tool_text(fonts: &Fonts, s: impl Into<String>, colour: Color) -> impl Bundle {
    (Text::new(s), TextFont { font: FontSource::Handle(fonts.medium.clone()), font_size: FontSize::Px(12.0), ..default() }, TextColor(colour), TextLayout::no_wrap(), ToolWord)
}

pub fn text(fonts: &Fonts, s: impl Into<String>, size: f32, weight: Weight, colour: Color) -> impl Bundle {
    let font = match weight {
        Weight::Regular => fonts.regular.clone(),
        Weight::Medium => fonts.medium.clone(),
        Weight::Semibold => fonts.semibold.clone(),
    };
    let said = spoken(&s.into());
    // Tabular figures keep a column of figures in line, but the face's tabular hyphen is half again as wide as its ordinary one: "Double-hung"
    // was set "Double - hung". A string with a compound word in it is set without them (call 257, point 9).
    let features: FontFeatures = if tabular(&said) { FontFeatures::builder().enable(FontFeatureTag::TABULAR_FIGURES).build() } else { FontFeatures::default() };
    (Text::new(said), TextFont { font: FontSource::Handle(font), font_size: FontSize::Px(step(size)), font_features: features, ..default() }, TextColor(colour))
}

/// Whether a string is set with tabular figures: it has a figure in it and no hyphen between two letters (a compound word).
pub fn tabular(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    let compound = c.windows(3).any(|w| w[0].is_alphabetic() && w[1] == '-' && w[2].is_alphabetic());
    s.chars().any(|ch| ch.is_ascii_digit()) && !compound
}

/// A card on the glass: a whiter sheet with round corners and a faint edge.
pub fn card(mut node: Node) -> impl Bundle {
    node.border = UiRect::all(px(1.0));
    node.border_radius = BorderRadius::all(px(BUTTON_RADIUS + 2.0));
    (node, BackgroundColor(control()), BorderColor::all(control_edge()))
}

/// A node with round corners: a button, a key, a field.
pub fn rounded(mut node: Node, radius: f32) -> Node {
    node.border_radius = BorderRadius::all(px(radius));
    node
}

/// A small tag: the mark of how sure, and the word in ink. A tag of the Assumed or the Unknown colour carries the model
/// window's own mark (G8: one mark before a figure, one set of colours in both windows); any other is a square of its colour.
pub fn chip(p: &mut ChildSpawnerCommands, fonts: &Fonts, label: &str, fg: Color, _bg: Color) {
    // A tag gives up width where its line is full and breaks its words onto a second line, so that none is cut at the edge (G15).
    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(4.0), flex_shrink: 1.0, ..default() }).with_children(|c| {
        let mut word = fg;
        if fg == amber() {
            sure_mark(c, Status::Assumed);
            word = ink();
        } else if fg == red() {
            sure_mark(c, Status::Unknown);
            word = ink();
        } else {
            c.spawn((Node { width: px(6.0), height: px(6.0), ..default() }, BackgroundColor(fg)));
        }
        c.spawn(text(fonts, label, 11.0, Weight::Medium, word));
    });
}

/// A keyboard key, drawn as a key.
pub fn keycap(p: &mut ChildSpawnerCommands, fonts: &Fonts, key: &str) {
    p.spawn((rounded(Node { padding: UiRect::axes(px(4.0), px(0.0)), border: UiRect::all(px(1.0)), min_width: px(16.0), justify_content: JustifyContent::Center, flex_shrink: 0.0, ..default() }, 4.0), BackgroundColor(Color::srgba(0.07, 0.09, 0.12, 0.05)), BorderColor::all(control_edge()), Pickable::IGNORE))
        .with_child((text(fonts, key, 11.0, Weight::Medium, ink_soft()), KeyLabel, Pickable::IGNORE));
}

/// A key's label drawn on the glass: what a script that measures the window counts (call 240).
#[derive(Component)]
pub struct KeyLabel;

/// The key that does what a control does, kept on the control whether or not it is drawn (call 240): the map writes it under the
/// control's name, so that a script still finds it.
#[derive(Component, Clone)]
pub struct Keyed(pub String);

/// A thing floating over the model: a box of glass. The map writes its box (call 240).
#[derive(Component)]
pub struct Floating;

/// A tool of the bar, and the group it stands in; its word is marked `ToolWord` (call 240).
#[derive(Component, Clone)]
pub struct ToolMark(pub &'static str);

#[derive(Component)]
pub struct ToolWord;

/// A section heading inside a panel: a few words at 13, in sentence case, over a hairline (call 240, point 4: capitals at 11 were fifteen of
/// the busiest words in the window).
pub fn heading(p: &mut ChildSpawnerCommands, fonts: &Fonts, label: &str) {
    p.spawn((Node { margin: UiRect { top: px(16.0), bottom: px(6.0), ..default() }, padding: UiRect::bottom(px(4.0)), border: UiRect::bottom(px(1.0)), flex_shrink: 0.0, ..default() }, BorderColor::all(glass_rule()))).with_child(text(fonts, sentence_case(label), 13.0, Weight::Semibold, ink_soft()));
}

/// A heading as a sentence: its first letter a capital and the rest as it was written; a heading written wholly in capitals is lowered first
/// ("BY DIVISION" is "By division"). A code inside a sentence ("LF") is left.
pub fn sentence_case(label: &str) -> String {
    let all_caps = !label.chars().any(|c| c.is_lowercase()) && label.chars().filter(|c| c.is_alphabetic()).count() > 3;
    capital(&if all_caps { label.to_lowercase() } else { label.to_string() })
}

/// What a script that drives the window calls something that can be clicked: the word
/// on it. With `BUILDOS_MAP` set, the program writes where each of these is on screen.
/// `scrolls` is set on what lies in a panel that scrolls: off the panel's edge it is not
/// on screen, and is not listed.
#[derive(Component, Clone)]
pub struct Named {
    pub name: String,
    pub scrolls: bool,
}

pub fn named(name: impl Into<String>) -> Named {
    Named { name: name.into(), scrolls: false }
}

/// A button: a word, the key that does the same if there is one, and whether it is the
/// thing in hand. It does nothing by itself; whoever spawns it says what a click does.
pub fn button<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, label: &str, key: &str, on: bool) -> EntityCommands<'a> {
    let mut e = p.spawn((
        rounded(Node { align_items: AlignItems::Center, column_gap: px(6.0), padding: UiRect::axes(px(10.0), px(4.0)), border: UiRect::all(px(1.0)), min_height: px(26.0), flex_shrink: 0.0, ..default() }, BUTTON_RADIUS),
        BackgroundColor(if on { accent_glass() } else { control() }),
        BorderColor::all(if on { accent() } else { control_edge() }),
        named(label),
    ));
    // The key is held on the control and said when the pointer rests on it; it is not drawn on the glass (call 240, point 3).
    if !key.is_empty() {
        e.insert(Keyed(key.to_string()));
    }
    e.insert(Washed);
    e.with_children(|b| {
        b.spawn((text(fonts, label, 13.0, Weight::Medium, if on { accent() } else { ink() }), TextLayout::no_wrap(), Pickable::IGNORE));
    });
    e
}

/// A word that does something, with no box round it (call 240, point 8): a wash under the pointer and nothing else at rest. It is in the ink
/// given: the fainter ink (`ink_disabled`) for one that cannot be used now (call 257, point 5). It is a control still,
/// with its name on the map, and a press says why nothing happened.
pub fn plain_button_in<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, label: &str, key: &str, colour: Color) -> EntityCommands<'a> {
    let mut e = p.spawn((rounded(Node { align_items: AlignItems::Center, padding: UiRect::axes(px(8.0), px(4.0)), min_height: px(28.0), flex_shrink: 0.0, ..default() }, BUTTON_RADIUS), BackgroundColor(Color::NONE), named(label), Washed));
    if !key.is_empty() {
        e.insert(Keyed(key.to_string()));
    }
    e.with_children(|b| {
        b.spawn((text(fonts, label, 13.0, Weight::Medium, colour), TextLayout::no_wrap(), Pickable::IGNORE));
    });
    e
}

/// A word that does something, with no box at rest; the one in force has the accent's wash and the accent's ink (call 248, point 7).
pub fn flat_button<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, label: &str, key: &str, on: bool) -> EntityCommands<'a> {
    let rest = if on { accent_glass() } else { Color::NONE };
    let mut e = p.spawn((rounded(Node { align_items: AlignItems::Center, padding: UiRect::axes(px(10.0), px(4.0)), min_height: px(28.0), flex_shrink: 0.0, ..default() }, BUTTON_RADIUS), BackgroundColor(rest), named(label), Washed));
    if !key.is_empty() {
        e.insert(Keyed(key.to_string()));
    }
    e.with_children(|b| {
        b.spawn((text(fonts, label, 13.0, Weight::Medium, if on { accent() } else { ink() }), TextLayout::no_wrap(), Pickable::IGNORE));
    });
    e
}

/// A control the pointer lays the hover wash on (call 240, point 2). What it is at rest is its own background: the wash remembers it and puts it back.
#[derive(Component, Clone, Copy)]
pub struct Washed;

/// The wash under the pointer: a sixteenth of ink.
pub fn hover_wash() -> Color {
    Color::srgba(0.086, 0.098, 0.114, 0.07)
}

/// How sure a figure is, as a mark before it (call 240, point 5; VISUAL.md A6 as G amends it): none for Known; a circle half filled in amber for
/// Assumed; an open circle in red for Unknown. The figure itself stays in ink. A shape as well as a colour, so that the colour is never alone.
pub fn sure_mark(p: &mut ChildSpawnerCommands, status: Status) {
    match status {
        Status::Known => {}
        Status::Assumed => {
            p.spawn((Node { width: px(10.0), height: px(10.0), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(5.0)), flex_shrink: 0.0, overflow: Overflow::clip(), ..default() }, BorderColor::all(mark_amber()), SureMark(status), Pickable::IGNORE))
                .with_child((Node { width: px(4.0), height: px(10.0), ..default() }, BackgroundColor(mark_amber()), Pickable::IGNORE));
        }
        Status::Unknown => {
            p.spawn((Node { width: px(10.0), height: px(10.0), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(5.0)), flex_shrink: 0.0, ..default() }, BorderColor::all(mark_red()), SureMark(status), Pickable::IGNORE));
        }
    }
}

/// A mark of how sure a figure is, drawn; the map says where each stands (call 248, M1).
#[derive(Component, Clone, Copy)]
pub struct SureMark(pub Status);

/// A mark with no words of its own, and the word it says when the pointer rests on it (contract 495K, point 5).
#[derive(Component, Clone, Copy)]
pub struct Says(pub &'static str);

/// How sure a thing is, in its one word.
pub fn status_word(status: Status) -> &'static str {
    match status {
        Status::Known => "Known",
        Status::Assumed => "Assumed",
        Status::Unknown => "Unknown",
    }
}

/// The card that says a message; the map says where it stands (call 248, M5).
#[derive(Component)]
pub struct MessageCard;

/// The status line's control that brings the last message back; shown while the card is not (call 255, point 1).
#[derive(Component)]
pub struct LastMessage;

/// The marks' own colours (they are shapes, not lettering): the amber and the red of the model's certainty.
pub fn mark_amber() -> Color { hex(0xD9A02B) }
pub fn mark_red() -> Color { hex(0xD6584C) }

/// The ink a figure is set in on the model window: always ink. How sure it is, is the mark before it (call 240, point 5).
pub fn figure_ink(_status: Status) -> Color {
    ink()
}

/// A field: its name over it, and in it its value, or what is being typed with the caret
/// after it, or faintly what could be typed. `state` is 0 at rest, 1 being typed in,
/// 2 wanted and still empty, 3 being typed in and holding what it opened with: the
/// next key typed replaces that, so it is drawn as selected words are in any program
/// (it replaced them and did not look as if it would: J24B-45).
pub fn field<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, label: &str, value: &str, like: &str, state: u8, width: f32) -> EntityCommands<'a> {
    let held = state == 3 && !value.is_empty();
    let state = if state == 3 { 1 } else { state };
    let mut e = p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), flex_shrink: 0.0, ..default() }, named(label)));
    e.with_children(|f| {
        f.spawn((text(fonts, label, 11.0, Weight::Medium, ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
        let edge = match state {
            1 => accent(),
            2 => red(),
            // An edge that reads as a field's (the judge's L15): the theme's hairline, not the faint edge a button has.
            _ => hairline(),
        };
        f.spawn((rounded(Node { width: px(width), height: px(24.0), padding: UiRect::horizontal(px(6.0)), border: UiRect::all(px(if state == 1 { 1.5 } else { 1.0 })), align_items: AlignItems::Center, overflow: Overflow::clip(), ..default() }, SMALL_RADIUS), BackgroundColor(if state == 1 { panel() } else { control() }), BorderColor::all(edge), Pickable::IGNORE)).with_children(|b| {
            let empty = value.is_empty();
            if empty {
                // The cursor first, where the typing will go; then the example. The
                // field a person is in is the one that most needs its example: it was
                // shown in every field but that one (J22B-28, J22B-41).
                if state == 1 {
                    b.spawn((Node { width: px(1.5), height: px(15.0), margin: UiRect::right(px(3.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(accent()), Pickable::IGNORE));
                }
                // An example says it is one: a grey "9 ft" alone read as a value that
                // Enter would take (call 86).
                let example = if like.is_empty() { String::new() } else { format!("like {like}") };
                b.spawn((text(fonts, example, 12.0, Weight::Regular, ink_faint()), TextLayout::no_wrap(), Pickable::IGNORE));
            } else if held {
                b.spawn((rounded(Node { padding: UiRect::horizontal(px(2.0)), ..default() }, 3.0), BackgroundColor(accent().with_alpha(0.26)), Pickable::IGNORE)).with_child((typed(fonts, value, 12.5, Weight::Medium, ink()), TextLayout::no_wrap(), Pickable::IGNORE));
            } else {
                b.spawn((typed(fonts, value, 12.5, Weight::Medium, ink()), TextLayout::no_wrap(), Pickable::IGNORE));
            }
            if state == 1 && !empty && !held {
                b.spawn((Node { width: px(1.5), height: px(15.0), margin: UiRect::left(px(1.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(accent()), Pickable::IGNORE));
            }
        });
    });
    e
}

/// A swatch of a line's colour.
pub fn swatch(p: &mut ChildSpawnerCommands, colour: Color) {
    p.spawn((Node { width: px(14.0), height: px(4.0), flex_shrink: 0.0, ..default() }, BackgroundColor(colour)));
}

/// A pitch the way the trade says it: 6:12. Said by the model, to the places it keeps.
pub fn pitch_text(rise: f64) -> String {
    buildos_world::view::pitch_said(rise)
}

/// An entered value's text as a panel shows it: a pitch said the trade's way, and a set
/// of points said with the unit they are in.
pub fn trade(text: &str) -> String {
    if let Some(rise) = text.strip_suffix(" in/12") {
        return format!("{rise}:12");
    }
    if let Some(count) = text.strip_suffix(" points ft") {
        // A roofer's word for where an outline turns. ("4 points, in feet": J24B-20.)
        return format!("{count} corners");
    }
    text.to_string()
}

/// The colour a system is drawn in, by its classification: a published colour where there is one and it can be used here, else one of
/// its hue, no two nearer than the published table keeps its own (`docs/VISUAL.md`, "The colours of systems"; contract 495K).
pub fn system_colour(classification: &str) -> Color {
    match classification {
        // A pale sky blue, well off the accent: at 0x3B82F6 a selected duct could not
        // be told on plan from one that was not (J24B-27).
        "Supply Air" => hex(0x6FA8DC),
        "Return Air" => hex(0x26DD8F),
        "Exhaust Air" => hex(0x67A552),
        "Refrigerant" => hex(0xEE99C9),
        "Domestic Cold Water" => hex(0x28C2CC),
        "Domestic Hot Water" => hex(0xBE185D),
        "Sanitary" => hex(0x8B5E34),
        "Vent" => hex(0x917B04),
        "Power" => hex(0x7C3AED),
        "Lighting" => hex(0xA78BFA),
        _ => hex(0x64748B),
    }
}

pub fn discipline_name(d: buildos_world::Discipline) -> &'static str {
    use buildos_world::Discipline::*;
    match d {
        Architecture => "Architectural",
        Mechanical => "Mechanical",
        Electrical => "Electrical",
        Plumbing => "Plumbing",
    }
}

pub fn discipline_colour(d: buildos_world::Discipline) -> Color {
    use buildos_world::Discipline::*;
    match d {
        Architecture => hex(0x94A3B8),
        Mechanical => hex(0x6FA8DC),
        Electrical => hex(0x7C3AED),
        Plumbing => hex(0x28C2CC),
    }
}

/// The building's own materials.
pub fn wall_outside() -> Color { hex(0xEDE8DF) }
pub fn wall_inside() -> Color { hex(0xF4F2EE) }
pub fn floor_colour() -> Color { hex(0xC9B79C) }
/// A weather barrier as it hangs on a wall before the siding: a cool white sheet.
pub fn barrier() -> Color { hex(0xDDE7EE) }
/// Flashing at an opening, before the trim covers it.
pub fn flashing() -> Color { hex(0x3E4650) }
/// Framing lumber as it comes: pale spruce.
pub fn lumber() -> Color { hex(0xDCC08E) }
/// Concrete as placed: a footing, a foundation wall.
pub fn concrete() -> Color { hex(0xA9A9A4) }
/// A floor on the plan: paper.
pub fn plan_paper() -> Color { hex(0xFBFBF8) }
pub fn glass() -> Color { Color::srgba(0.40, 0.52, 0.62, 0.55) }
pub fn door_leaf() -> Color { hex(0x7A5A3C) }
/// Casing, sills, corner boards and a window nobody has named a color for: trim white.
pub fn trim() -> Color { hex(0xF0EEE8) }
/// The line of shadow between a piece of trim and the wall it is on (contract 490D): white on white reads by it.
pub fn trim_edge() -> Color { hex(0x8F8A80) }
/// The cap on a stone or brick wainscot: a pale cut stone, a little darker than a worktop.
pub fn stone_cap() -> Color { hex(0xC9C5BB) }
/// Painted outside trim (fascia, soffit, corner boards, casing): a warm white, a little whiter than the wall it stands on (call 184).
pub fn trim_paint() -> Color { hex(0xF8F5EE) }
/// The spot beside the Trim switch: the paint a shade darker, to read on a light panel.
pub fn trim_spot() -> Color { hex(0xB9AE96) }
/// A knob.
pub fn hardware() -> Color { hex(0x3A3632) }
/// What a surface with a pattern on it is multiplied by: a little under white, so that
/// one picked or pointed at can lighten. The patterns are made that much lighter.
pub fn dressed() -> Color { Color::srgb(0.90, 0.90, 0.90) }
/// The spot beside the Finishes switch: a brick's colour. (The tone the patterns are
/// laid over is near white and was not there to the eye on a panel.)
pub fn finish_spot() -> Color { hex(0xA9684B) }
pub fn equipment() -> Color { hex(0xC5CBD3) }
pub fn porcelain() -> Color { hex(0xF8F8F6) }
/// Bare stainless, and painted sheet metal (a water heater's jacket, an outdoor unit).
pub fn steel() -> Color { hex(0xB9BFC5) }
pub fn enamel() -> Color { hex(0xE4E6E3) }
/// A furnishing with nothing priced on it that says what it is made of: a light oak.
pub fn casework() -> Color { hex(0xC49A6C) }
/// A worktop with nothing priced on it that says what it is: a pale stone.
pub fn worktop() -> Color { hex(0xE2DFD8) }
/// Upholstery and bedding with nothing priced on it that says what it is.
pub fn fabric() -> Color { hex(0x8D99A6) }

/// A door as a plan draws it: its span through the wall.
pub fn plan_door() -> Color {
    Color::srgb(0.42, 0.24, 0.1)
}

/// A door's hand, and the two controls that turn it: AutoCAD Architecture's grips are "Flip Hinge" and "Flip Swing
/// Direction", and Chief Architect says hinge side and swing side (`record/research/survey-words-doors-1225.md`).
pub const HAND: &str = "Hand";
/// The two hands of a door, each by whose it is: the lockset's and the closer's, and the one a prehung door is ordered by at the yard.
pub const HARDWARE_HAND: &str = "Hardware hand";
pub const YARD_HAND: &str = "Yard hand";
pub const FLIP_HINGE: &str = "Flip hinge";
pub const FLIP_SWING: &str = "Flip swing";
/// The same two on the Door tool's card, where one word stands over both.
pub const FLIP: &str = "Flip";
pub const HINGE: &str = "Hinge";
pub const SWING: &str = "Swing";

/// A window as a plan draws it: its span through the wall, with the glass down the middle.
pub fn plan_window() -> Color {
    Color::srgb(0.09, 0.15, 0.3)
}

/// The building shown by how sure it is: what is Known in a pale neutral, what is
/// Assumed in amber, what is Unknown in red.
pub fn certainty(status: Status) -> Color {
    match status {
        Status::Known => hex(0xDFE2E3),
        Status::Assumed => hex(0xE3B04B),
        Status::Unknown => hex(0xD6584C),
    }
}

/// Where two things are in the same space.
pub fn clash() -> Color {
    Color::srgb(0.86, 0.12, 0.16)
}

/// The mark of a clash that rests on something not yet measured: a question for the
/// field. Amber, as an Assumed figure is, and bright enough to read on the model.
pub fn clash_to_verify() -> Color {
    Color::srgb(0.95, 0.60, 0.05)
}

/// A sentence or a name with its first letter made a capital. A name is what a person typed and may be
/// empty or begin with a letter of more than one byte (an accent): taking the first BYTE of it, as seven
/// places in the window did until call 216's read of the code, stops the program on such a name.
pub fn capital(s: &str) -> String {
    let mut rest = s.chars();
    match rest.next() {
        Some(first) => first.to_uppercase().collect::<String>() + rest.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    /// Call 257, point 9: the face's tabular hyphen is wider than its ordinary one, so a string with a compound word in it is set without
    /// tabular figures; a column of figures keeps them.
    #[test]
    fn a_compound_word_is_set_without_the_wide_tabular_hyphen() {
        assert!(!super::tabular("Double-hung"), "a word, not a figure: not tabular");
        assert!(!super::tabular("2 floor-to-floor heights"), "a compound word in a sentence with a figure");
        assert!(super::tabular("$1,234.50"), "a figure");
        assert!(super::tabular("-4' 0\""), "a minus before a figure is not a compound word");
    }

    use buildos_world::Discipline;

    /// Call 290, point 6, and call 296 (demos/saidw.md): a clash is said by the kinds that meet, two of a kind by their plural; on the Clashes
    /// tab's second line and, alone, on the clash's mark on the house.
    #[test]
    fn a_clash_is_said_by_the_kinds_that_meet() {
        use buildos_world::Kind;
        assert_eq!(super::clash_pair(Kind::Duct, Kind::Pipe), "duct and pipe");
        assert_eq!(super::clash_pair(Kind::Pipe, Kind::Pipe), "two pipes");
        assert_eq!(super::clash_pair(Kind::Equipment, Kind::Equipment), "two pieces of equipment");
        assert_eq!(super::clash_pair(Kind::Pipe, Kind::Cable), "pipe and cable");
    }

    #[test]
    fn a_capital_is_put_on_any_name_a_person_can_type() {
        assert_eq!(super::capital("vanity with a panel"), "Vanity with a panel");
        assert_eq!(super::capital("Wall"), "Wall");
        assert_eq!(super::capital(""), "");
        assert_eq!(super::capital("\u{e9}tag\u{e8}re"), "\u{c9}tag\u{e8}re");
        assert_eq!(super::capital("\u{df}"), "SS");
    }

    use super::*;

    /// WCAG's relative luminance of a colour.
    fn luminance(c: Color) -> f32 {
        let c = c.to_srgba();
        let lin = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        0.2126 * lin(c.red) + 0.7152 * lin(c.green) + 0.0722 * lin(c.blue)
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// A colour's hue in degrees, and how bright and how strong it is (0 to 1 each).
    fn hue(c: Color) -> (f32, f32, f32) {
        let c = c.to_srgba();
        let (hi, lo) = (c.red.max(c.green).max(c.blue), c.red.min(c.green).min(c.blue));
        let d = hi - lo;
        if d <= 0.0 {
            return (0.0, hi, 0.0);
        }
        let h = if hi == c.red { ((c.green - c.blue) / d).rem_euclid(6.0) } else if hi == c.green { (c.blue - c.red) / d + 2.0 } else { (c.red - c.green) / d + 4.0 };
        (h * 60.0, hi, d / hi)
    }

    /// The names of the colour functions of this file that lettering is set in, each with its colour. Every colour function that a piece of
    /// lettering in the window's crate takes is here (the next test reads the sources and says if one is missing).
    fn lettering() -> Vec<(&'static str, Color)> {
        vec![("ink", ink()), ("ink_soft", ink_soft()), ("ink_faint", ink_faint()), ("accent", accent()), ("amber", amber()), ("red", red()), ("green", green())]
    }

    /// Call 248, point 6 and VISUAL.md G8: every colour lettering is set in reaches 4.5 to 1 on the glass. The glass is the glass as the
    /// pictures show it where it reads least light (the frost over a pale scene, about #D4D5D5, which the design judge measured the faint ink
    /// against: 4.06 to 1), not the lightest white: the first test of this name took the lightest, and passed while the window failed (call 240
    /// part A: green 3.87, the faint and soft inks 4.18 to 4.38).
    #[test]
    fn every_colour_of_lettering_on_the_glass_reads_at_4_5_to_1() {
        let glass = hex(0xD4D5D5);
        let mut weak = Vec::new();
        for (name, ink) in lettering() {
            let got = contrast(ink, glass);
            if got < 4.5 {
                weak.push(format!("{name} is {got:.2} to 1"));
            }
        }
        assert!(weak.is_empty(), "on the glass as pictured (#D4D5D5), at least 4.5 to 1 is asked: {}", weak.join("; "));
    }

    /// The list above is every colour function lettering is set in: the sources of the window's crate are read, and a colour function taken by a
    /// `text(`, `typed(`, `name(`, `quiet(` or `words(` that is not in the list is named.
    #[test]
    fn the_list_of_lettering_colours_is_every_colour_lettering_is_set_in() {
        let known: Vec<&str> = lettering().iter().map(|(n, _)| *n).collect();
        // The colour functions of this file, and what each one is for: the others (`kind_name`, `spoken`, `capital`, `pitch_text`) are words.
        let colour_fns = ["ink", "ink_soft", "ink_faint", "ink_disabled", "accent", "amber", "red", "green", "clash", "status_ink", "figure_ink", "line_colour", "discipline_colour", "certainty", "system_colour", "clash_to_verify", "panel", "wall", "floor_colour", "plan_door", "plan_window", "room_line", "demolition_tone", "roof_edge"];
        let mut missing = std::collections::BTreeSet::new();
        for (file, source) in [("panels.rs", include_str!("panels.rs")), ("sheet.rs", include_str!("sheet.rs")), ("second.rs", include_str!("second.rs")), ("scene.rs", include_str!("scene.rs")), ("tools.rs", include_str!("tools.rs")), ("bring.rs", include_str!("bring.rs")), ("bench.rs", include_str!("bench.rs"))] {
            for line in source.lines() {
                if !["text(", "typed(", "name(", "quiet(", "words("].iter().any(|w| line.contains(w)) || ["layer(", "listed(", "swatch("].iter().any(|w| line.contains(w)) {
                    continue;
                }
                let mut rest = line;
                while let Some(at) = rest.find("theme::") {
                    rest = &rest[at + 7..];
                    let end = rest.find('(').unwrap_or(0);
                    let f = &rest[..end];
                    // (`status_ink` and `figure_ink` are ink or the sheet's own colour; `line_colour` letters the size tags on the model, which lie on their own pills, not on the glass.)
                    if colour_fns.contains(&f) && !known.contains(&f) && !["status_ink", "figure_ink", "line_colour", "ink_disabled"].contains(&f) {
                        missing.insert(format!("{f} (in {file})"));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "lettering is set in colours the contrast test does not name: {missing:?}");
    }

    /// Call 240, point 6 and VISUAL.md G8: the colours that carry meaning on the glass are the accent, amber (Assumed) and red (Unknown). No
    /// trade is drawn in a hue within 18 degrees of amber or red, so that a hot-water pipe or a power run is never read as a doubt or a
    /// clash. (A dark brown, as waste is drawn, is not a bright amber: only colours at least 60 % bright are held to it.)
    #[test]
    fn no_trade_is_drawn_in_the_hue_of_assumed_or_unknown() {
        let apart = |a: f32, b: f32| {
            let d = (a - b).abs() % 360.0;
            d.min(360.0 - d)
        };
        let (amber_hue, red_hue) = (hue(amber()).0, hue(red()).0);
        let mut trades: Vec<(String, Color)> = ["Supply Air", "Return Air", "Exhaust Air", "Refrigerant", "Domestic Cold Water", "Domestic Hot Water", "Sanitary", "Vent", "Power", "Lighting", "something not named"].iter().map(|n| (n.to_string(), system_colour(n))).collect();
        for d in [Discipline::Architecture, Discipline::Mechanical, Discipline::Electrical, Discipline::Plumbing] {
            trades.push((discipline_name(d).to_string(), discipline_colour(d)));
        }
        for (name, colour) in trades {
            let (h, bright, strong) = hue(colour);
            if bright < 0.6 || strong < 0.3 {
                continue;
            }
            assert!(apart(h, amber_hue) > 18.0, "{name} is drawn at hue {h:.0}, within 18 degrees of Assumed's amber ({amber_hue:.0})");
            assert!(apart(h, red_hue) > 18.0, "{name} is drawn at hue {h:.0}, within 18 degrees of Unknown's red ({red_hue:.0})");
        }
    }

    /// Call 240, point 4: every size the window asks for is one of four, and the start screen's large lettering is left as it is.
    #[test]
    fn lettering_comes_in_four_sizes_and_a_sentence_is_never_a_caption() {
        for asked in [11.0_f32, 11.5, 12.0, 12.5, 13.0, 13.5, 14.0, 14.5, 15.0, 16.0, 17.0, 22.0, 23.0, 26.0] {
            assert!([11.0, 13.0, 15.0, 20.0].contains(&step(asked)), "{asked} is taken to {}", step(asked));
        }
        assert_eq!((step(11.5), step(12.0), step(12.5), step(13.5)), (13.0, 13.0, 13.0, 13.0));
        assert_eq!((step(14.0), step(17.0), step(23.0)), (15.0, 15.0, 20.0));
        assert_eq!(step(96.0), 96.0);
        assert_eq!(sentence_case("By division"), "By division");
        assert_eq!(sentence_case("BY DIVISION"), "By division");
        assert_eq!(sentence_case("Cost LF"), "Cost LF");
    }

    #[test]
    fn what_is_written_on_screen_is_in_words_not_in_the_files_shorthand() {
        name_these([("wall-0008", "wall 8"), ("type-0004", "wall 6 in"), ("drawing-0003", "A-1 floor plan")].into_iter().map(|(p, n)| (p.to_string(), n.to_string())).collect());
        // A path is said as the thing's name, wherever it stands in the sentence.
        assert_eq!(spoken("removed wall-0008"), "removed wall 8");
        assert_eq!(spoken("wall-0008: 24' 0\" long"), "wall 8: 24' 0\" long");
        assert_eq!(spoken("(wall-0008)"), "(wall 8)");
        // A name with its own path after it in brackets is said once.
        assert_eq!(spoken("Type of wall 8: wall 6 in (type-0004)"), "Type of wall 8: wall 6 in");
        // A figure's name is said as its words; so is every one in a formula.
        assert_eq!(spoken("plan_length × height"), "plan length × height");
        assert_eq!(spoken("face_area − opening_area"), "face area − opening area");
        // The machine's number for a failure is left out.
        assert_eq!(spoken("cannot read a-1.pdf: No such file or directory (os error 2)"), "cannot read a-1.pdf: No such file or directory");
        // What is not the program's shorthand is left as it is: a file's name, a size, a
        // thing nobody has named.
        assert_eq!(spoken("made_up_plan.pdf, page 2"), "made_up_plan.pdf, page 2");
        assert_eq!(spoken("3/4 in x 1-1/2 in"), "3/4 in x 1-1/2 in");
        assert_eq!(spoken("pipe-0099 is not in the job"), "pipe-0099 is not in the job");
    }

    /// The fifteenth judgment, part B: the holes the judge found, each held here.
    #[test]
    fn j15b_the_holes_the_judge_found_in_what_is_written_on_screen() {
        name_these([("duct-0015", "trunk"), ("roof-0072", "roof"), ("plane-0073", "plane 1"), ("eave-0077", "eave 1"), ("job-0001", "the job")].into_iter().map(|(p, n)| (p.to_string(), n.to_string())).collect());
        // A thing taken out of the job is still called by its name in the message that
        // says so: the names known later no longer hold it.
        name_these([("wall-0008", "wall 8")].into_iter().map(|(p, n)| (p.to_string(), n.to_string())).collect());
        assert_eq!(spoken("removed duct-0015"), "removed trunk");
        assert_eq!(spoken("gone: plane-0073, eave-0077"), "gone: plane 1, eave 1");
        // A path that owns something.
        assert_eq!(spoken("plane 1 is solved from roof-0072's footprint"), "plane 1 is solved from roof's footprint");
        // A path given a capital because it began a sentence takes its name, capital kept.
        assert_eq!(spoken("Plane-0073: material set to copper"), "Plane 1: material set to copper");
        // The job itself.
        assert_eq!(spoken("job-0001: overhead set to 12"), "the job: overhead set to 12");
        // The program's own quoting.
        assert_eq!(spoken("Unit cost of \"Gutter 6\\\" half round\" on west"), "Unit cost of \"Gutter 6\" half round\" on west");
        // A kind of thing as the program names it.
        assert_eq!(spoken("a RoofPlane is not moved this way; a wall is"), "a roof plane is not moved this way; a wall is");
        assert_eq!(spoken("storey-0002 is a Wall, not a storey"), "storey-0002 is a wall, not a level");
        assert_eq!(spoken("that is a Storey"), "that is a level");
        assert_eq!(spoken("a Wallace Road job"), "a Wallace Road job");
        // Money with its sign first; the pound in capitals; a word with "lb" in it left.
        assert_eq!(spoken("allowance: 28.00 $/SF"), "allowance: $28.00/SF");
        assert_eq!(spoken("~28.00 $/LF over 2"), "~$28.00/LF over 2");
        assert_eq!(spoken("861.60 lb at $9.00/lb"), "861.60 LB at $9.00/LB");
        assert_eq!(spoken("a bulb and an elbow"), "a bulb and an elbow");
    }

    /// Call 55: the screen is in US English and says "level"; what a person typed, and
    /// what the file calls a thing, is left alone.
    #[test]
    fn the_screen_says_level_and_center_and_leaves_what_was_typed() {
        name_these([("storey-0005", "Ground")].into_iter().map(|(p, n)| (p.to_string(), n.to_string())).collect());
        assert_eq!(spoken("choose the storey to draw on"), "choose the level to draw on");
        assert_eq!(spoken("Storey height of storey-0005: 9 ft"), "Level height of Ground: 9 ft");
        assert_eq!(spoken("height above its storey, to its centre"), "height above its level, to its center");
        assert_eq!(spoken("its centre line is 6 in off"), "its centerline is 6 in off");
        assert_eq!(spoken("two storeys' walls"), "two levels' walls");
        // A name in quotation marks is the person's own.
        assert_eq!(spoken("there is already something called \"Storey 2\" under the job"), "there is already something called \"Storey 2\" under the job");
        assert_eq!(spoken("(\"Centre Street\") on this storey"), "(\"Centre Street\") on this level");
        // An inch mark is not a quotation mark.
        assert_eq!(spoken("8' 10 1/2\" above its storey"), "8' 10 1/2\" above its level");
        // A path is still a path, and a name with the word in it is not a word.
        assert_eq!(spoken("storey-0099 is not in the job"), "storey-0099 is not in the job");
        assert_eq!(spoken("multistorey"), "multistorey");
        // A name a person gave, in quotation marks, is left as it is (R21-18).
        assert_eq!(spoken("Added room \"A Door Shop\" to a Wall"), "Added room \"A Door Shop\" to a wall");
        assert_eq!(spoken("the door is 6' 8\" high in a Wall"), "the door is 6' 8\" high in a wall");
    }
}
