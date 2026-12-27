//! A door's hand (DECISIONS.md call 485), worked in one place from the two facts the model keeps of a door: which jamb its
//! hinges are on and which side of its wall it opens to. The two ways the trade says a hand, with their sources, are in
//! `record/research/survey-door-hand-1225.md`; every case on paper is in `demos/doorhand.md`.
//!
//! Ours. BIMCraft keeps two flags, `flip_facing` and `flip_hand`, which are not taken (`docs/PORTMAP.md`, `Opening`); here the
//! two facts are said of the wall's own line, as `offset` is.

use std::collections::HashMap;

use super::{enclosed, wall_section, walls, Enclosed, Hinge, Opening, OpeningType, Operation, Swing, Tree, Wall};
use crate::components::{Kind, Node};
use crate::job::Job;
use crate::value::Status;
use crate::view::{self, Row};
use crate::P2;

/// The label a door's hand has wherever its values are listed.
pub const HAND: &str = "hand";
/// What is said of a door whose hinge or swing nobody has said.
pub const NOT_SAID: &str = "hand not said";

/// Where a person stands to say hardware's hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// A door in an outside wall: outdoors.
    Outdoors,
    /// Any other door: the side it does not open into.
    PushSide,
    /// The same, taken because which side is outdoors is not told: both are, or the level's walls close round nothing.
    NotTold,
}

/// The label of how a door that does not swing opens, on its row and on its type's.
pub const OPENS: &str = "opens";

/// What each door says of how it opens.
#[derive(Clone, Debug, PartialEq)]
pub enum Opens {
    /// It swings, and its two facts are said.
    Swings(Hand),
    /// It swings, and this is what nobody has said.
    NotSaid(String),
    /// It does not swing, by its type, and has no hand.
    Otherwise(Operation, Status),
}

/// The hand of a door whose two facts are said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    pub hinge: Hinge,
    pub swing: Swing,
    pub from: From,
    /// The hinges are on the left of a person standing at `from`.
    pub hinges_left: bool,
    /// It opens toward him: hardware's "reverse".
    pub toward: bool,
    /// Back to the hinges, it opens to the left: the yard's left hand.
    pub yard_left: bool,
    /// No surer than the less sure of the two facts, and Assumed where which side is outdoors is not told.
    pub status: Status,
    /// The way it opens on the plan, a unit vector.
    pub opens: P2,
}

impl Hand {
    /// Hardware's word: LH, RH, LHR or RHR.
    pub fn hardware(&self) -> &'static str {
        match (self.hinges_left, self.toward) {
            (true, false) => "LH",
            (false, false) => "RH",
            (true, true) => "LHR",
            (false, true) => "RHR",
        }
    }

    /// The yard's: back to the hinges.
    pub fn yard(&self) -> &'static str {
        if self.yard_left { "left hand" } else { "right hand" }
    }

    fn hinges(&self) -> String {
        format!("{} from {}", if self.hinges_left { "left" } else { "right" }, if self.from == From::Outdoors { "outside" } else { "the push side" })
    }

    fn swings(&self) -> &'static str {
        match (self.from, self.toward) {
            (From::Outdoors, true) => "swings out",
            (From::Outdoors, false) => "swings in",
            _ => "swings away",
        }
    }

    /// Both hands with the two facts, so that nobody orders from a bare word.
    pub fn said(&self) -> String {
        format!("{} (hardware), {} (yard), hinges {}, {}", self.hardware(), self.yard(), self.hinges(), self.swings())
    }

    /// How hardware's hand is read at the door, for the line under it (contract 500W): "hinges right from outside, swings out".
    pub fn hardware_read(&self) -> String {
        let why = if self.from == From::NotTold { "; its level's walls do not tell which side is outdoors, so it is said from the side it does not open into" } else { "" };
        format!("hinges {}, {}{why}", self.hinges(), self.swings())
    }

    /// How the yard's is read: "back to the hinges, it opens to the left".
    pub fn yard_read(&self) -> &'static str {
        if self.yard_left { "back to the hinges, it opens to the left" } else { "back to the hinges, it opens to the right" }
    }

    fn row(&self, path: &str) -> Row {
        let basis = if self.from == From::NotTold { "its hinge and its swing; its level's walls do not tell which side is outdoors, so it is said from the side it does not open into" } else { "its hinge and its swing" };
        worked(path, self.said(), self.status, basis, true)
    }
}

/// The hand of a door from its two facts. `outdoors`: the side of the wall's line that is outdoors, where one side is.
pub fn hand(hinge: Hinge, swing: Swing, outdoors: Option<Swing>, told: bool, status: Status, line: [P2; 2]) -> Hand {
    let stands = outdoors.unwrap_or(if swing == Swing::Left { Swing::Right } else { Swing::Left });
    // Looking across the wall from its left, the line's second end is on the left hand; from its right, its first end.
    let hinges_left = (stands == Swing::Left) == (hinge == Hinge::Second);
    // Back to the first end's jamb he looks along the line and its left is his; back to the second's, he looks the other way.
    let yard_left = (hinge == Hinge::First) == (swing == Swing::Left);
    let [a, b] = line;
    let long = crate::geom::dist(a, b);
    let left = if long > 0.0 { [-(b[1] - a[1]) / long, (b[0] - a[0]) / long] } else { [0.0, 0.0] };
    let opens = if swing == Swing::Left { left } else { [-left[0], -left[1]] };
    let from = match (outdoors, told) {
        (Some(_), _) => From::Outdoors,
        (None, true) => From::PushSide,
        (None, false) => From::NotTold,
    };
    Hand { hinge, swing, from, hinges_left, toward: stands == swing, yard_left, status: if told { status } else { status.max(Status::Assumed) }, opens }
}

/// How each door of the job opens: its hand, or what is not said of it, or how its type says it opens.
pub fn hands(job: &mut Job) -> HashMap<String, Opens> {
    let doors: Vec<(String, Option<String>, Opening)> = {
        let mut q = job.world.query::<(&Node, &Kind, &Opening)>();
        q.iter(&job.world).filter(|(_, k, _)| **k == Kind::Door).map(|(n, _, o)| (n.path.clone(), n.parent.clone(), o.clone())).collect()
    };
    let mut round: HashMap<String, Option<Enclosed>> = HashMap::new();
    let mut out = HashMap::new();
    for (path, parent, o) in doors {
        if let Some((opens, status)) = o.type_name.value.as_deref().and_then(|t| job.find(t)).and_then(|e| job.world.get::<OpeningType>(e)?.opens()) {
            out.insert(path, Opens::Otherwise(opens, status));
            continue;
        }
        let fact = |known: bool, what: &str| if known { None } else { Some(format!("its {what} is not said")) };
        let (h, s) = (o.hinge.as_ref().and_then(|v| Some((v.value?, v.status))), o.swing.as_ref().and_then(|v| Some((v.value?, v.status))));
        let (Some((hinge, hs)), Some((swing, ss))) = (h, s) else {
            let why = [fact(h.is_some(), "hinge"), fact(s.is_some(), "swing")].into_iter().flatten().collect::<Vec<_>>().join(", and ");
            out.insert(path, Opens::NotSaid(why));
            continue;
        };
        let wall = parent.as_deref().and_then(|p| job.find(p)).and_then(|e| Some((job.world.get::<Wall>(e)?.clone(), job.world.get::<Node>(e)?.parent.clone()?)));
        let Some((wall, level)) = wall else {
            out.insert(path, Opens::NotSaid("the wall it is in has no line".into()));
            continue;
        };
        let Some(line) = wall.line_ft() else {
            out.insert(path, Opens::NotSaid("its wall's line is not known".into()));
            continue;
        };
        let section = wall_section(&Tree::of(&mut job.world), &wall).ok();
        let encl = round.entry(level.clone()).or_insert_with(|| enclosed(job, &level).ok());
        // Half a foot off each face of the wall, where the door is; at the wall's middle where that is not known.
        let sides = encl.as_ref().zip(section).map(|(encl, (thick, layers, _))| {
            let long = crate::geom::dist(line[0], line[1]);
            let u = [(line[1][0] - line[0][0]) / long, (line[1][1] - line[0][1]) / long];
            let along = o.offset.feet().filter(|x| (0.0..=long).contains(x)).unwrap_or(long / 2.0);
            let (ext, int) = walls::wall_faces(thick, &layers, wall.location);
            let at = |off: f64| [line[0][0] + u[0] * along - u[1] * off, line[0][1] + u[1] * along + u[0] * off];
            (encl.indoors(at(ext + 0.5)), encl.indoors(at(int - 0.5)))
        });
        let (outdoors, told) = match sides {
            Some((false, true)) => (Some(Swing::Left), true),
            Some((true, false)) => (Some(Swing::Right), true),
            Some((true, true)) => (None, true),
            Some((false, false)) | None => (None, false),
        };
        out.insert(path, Opens::Swings(hand(hinge, swing, outdoors, told, hs.max(ss), line)));
    }
    out
}

/// The way on the plan, to the nearest of eight.
fn way(v: P2) -> &'static str {
    const WAYS: [&str; 8] = ["east", "north-east", "north", "north-west", "west", "south-west", "south", "south-east"];
    WAYS[((v[1].atan2(v[0]).to_degrees() / 45.0).round() as i64).rem_euclid(8) as usize]
}

fn worked(path: &str, text: String, status: Status, basis: &str, derived: bool) -> Row {
    Row { path: path.into(), label: HAND.into(), text, status, basis: basis.into(), note: String::new(), derived, number: None, unit: String::new() }
}

/// A door's rows: each fact that is said, as a person at the door sees it and as the model holds it, then its hand.
pub(crate) fn rows(path: &str, o: &Opening, opens: Option<&Opens>) -> Vec<Row> {
    let hand = match opens {
        Some(Opens::Swings(h)) => Ok(h),
        Some(Opens::NotSaid(why)) => Err(why.as_str()),
        Some(Opens::Otherwise(how, status)) => return vec![Row { label: OPENS.into(), ..worked(path, how.door().into(), *status, "its type's", true) }],
        None => Err("it is not worked out"),
    };
    let mut rows = Vec::new();
    if let Some(v) = &o.hinge {
        rows.push(view::entered(path, "hinge", v, |h| match hand {
            Ok(it) => format!("{} (the wall's {} end)", it.hinges(), h.said()),
            Err(_) => format!("at the wall's {} end", h.said()),
        }));
    }
    if let Some(v) = &o.swing {
        rows.push(view::entered(path, "swing", v, |s| {
            let held = format!("{} of the wall's line", s.said());
            match hand {
                Ok(it) if it.from == From::Outdoors => format!("{} ({held})", if it.toward { "out" } else { "in" }),
                Ok(it) => format!("to the {} ({held})", way(it.opens)),
                Err(_) => held,
            }
        }));
    }
    rows.push(match hand {
        Ok(it) => it.row(path),
        // Where a fact is there and marked Unknown, that is the question and the hand follows from it.
        Err(why) => worked(path, NOT_SAID.into(), Status::Unknown, why, o.hinge.is_some() && o.swing.is_some()),
    });
    rows
}

/// How one door opens and its two facts, as a carpenter standing at it says them (contract 500W): for its panel. A fact nobody
/// has said is None.
#[derive(Clone, Debug, PartialEq)]
pub struct AtDoor {
    pub opens: Opens,
    /// "right from outside"; where its swing is not said, so that nobody can be stood at it, the jamb by the compass: "north jamb".
    pub hinge: Option<String>,
    /// "in", "out", or "to the west".
    pub swing: Option<String>,
}

pub fn at_door(job: &mut Job, path: &str) -> Option<AtDoor> {
    let opens = hands(job).remove(path)?;
    if let Opens::Swings(h) = &opens {
        let swing = if h.from == From::Outdoors { if h.toward { "out" } else { "in" }.to_string() } else { format!("to the {}", way(h.opens)) };
        return Some(AtDoor { hinge: Some(h.hinges()), swing: Some(swing), opens });
    }
    let e = job.find(path)?;
    let (o, wall) = (job.world.get::<Opening>(e)?.clone(), job.world.get::<Node>(e)?.parent.clone());
    let line = wall.and_then(|w| job.find(&w)).and_then(|w| job.world.get::<Wall>(w)?.line_ft());
    let placed = |said: &dyn Fn([P2; 2]) -> String| line.map_or("its wall is not placed".to_string(), said);
    let hinge = o.hinge.as_ref().and_then(|v| v.value).map(|h| {
        placed(&|line| {
            let (first, second) = crate::editing::wall_ends(line);
            if h == Hinge::First { first } else { second }.replace(" end", " jamb")
        })
    });
    let swing = o.swing.as_ref().and_then(|v| v.value).map(|s| placed(&|line| format!("to the {}", way(hand(Hinge::First, s, None, true, Status::Assumed, line).opens))));
    Some(AtDoor { opens, hinge, swing })
}

/// What is said of a door's hand, or of how it opens, on a list another trade is sent, by its path: with the mark of one that is not Known.
pub fn said(job: &mut Job) -> HashMap<String, String> {
    hands(job)
        .into_iter()
        .map(|(path, h)| {
            let (said, status) = match h {
                Opens::Swings(h) => (h.said(), h.status),
                Opens::NotSaid(_) => (NOT_SAID.to_string(), Status::Known),
                Opens::Otherwise(how, status) => (how.door().to_string(), status),
            };
            let said = if status == Status::Known { said } else { format!("{said} (Assumed)") };
            (path, said)
        })
        .collect()
}
