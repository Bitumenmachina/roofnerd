//! A thing priced as its type or its kind is (call 363). A wall type, a floor type, a door's or a window's type may say
//! what what is drawn of it is priced as; the job may say what every one of a kind that has no type (a room, a roof plane,
//! an eave) is priced as. It is the item's rule (`items.rs`, `item_priced_as`; calls 107, 196, 199) and no new one: what
//! is drawn of it takes the assembly, what has it follows when it changes, what a person gave another is left and named.
//! The lines go onto a thing by the one road `apply` on that thing takes (`Job::apply_as`, `Job::change_assembly_in`).
//!
//! Ours: BIMCraft has no assembly and no cost line, so nothing priced as anything (`PORTMAP.md`).

use super::*;
use crate::components::{priced_by_kind, PricedAs};

/// Every kind of thing, for reading a kind a person types ("roof planes", "eaves").
const KINDS: [Kind; 37] = [
    Kind::Job, Kind::Roof, Kind::RoofPlane, Kind::LowSlopeArea, Kind::Eave, Kind::Rake, Kind::Ridge, Kind::Hip, Kind::Valley, Kind::Headwall, Kind::PitchBreak, Kind::Parapet, Kind::Condition, Kind::Storey, Kind::Wall, Kind::Door, Kind::Window, Kind::Floor, Kind::Footing, Kind::Beam, Kind::Post, Kind::PadFooting, Kind::System, Kind::Duct, Kind::Pipe, Kind::Conduit, Kind::Cable, Kind::Equipment, Kind::Fixture, Kind::Furnishing, Kind::Type,
    Kind::Fitting, Kind::Room, Kind::RoomLine, Kind::Material, Kind::Drawing, Kind::Prior,
];

/// The kind a person names by its word, one or many, in any capitals: "rooms", "roof planes", "a hip", "eave". None
/// where it names no kind.
pub fn kind_said(typed: &str) -> Option<Kind> {
    let said = typed.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let said = said.strip_prefix("every ").or_else(|| said.strip_prefix("all ")).unwrap_or(&said).to_string();
    KINDS.into_iter().find(|k| said == k.plural() || said == k.said() || said == k.a())
}

/// A wall type, a floor type or a door's or a window's type, by its path or its name in any capitals: its path, its
/// name, and the kind of what is drawn of it. None where the words name no such type; two of one name are refused with
/// both, as two items are.
pub fn type_named(job: &mut Job, typed: &str) -> Result<Option<(String, String, Kind)>, String> {
    let mut found: Vec<(String, String, Kind)> = Vec::new();
    let mut q = job.world.query::<(&Node, Option<&WallType>, Option<&crate::FloorType>, Option<&OpeningType>)>();
    for (n, w, f, o) in q.iter(&job.world) {
        let of = match (w, f, o) {
            (Some(w), _, _) => Some(if w.footing { Kind::Footing } else { Kind::Wall }),
            (_, Some(_), _) => Some(Kind::Floor),
            (_, _, Some(o)) => Some(o.category),
            _ => None,
        };
        if let Some(of) = of {
            if n.path == typed || n.name.eq_ignore_ascii_case(typed.trim()) {
                found.push((n.path.clone(), n.name.clone(), of));
            }
        }
    }
    found.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    // A wall type that strip footings were drawn on in a job written before types said so is a footing's.
    let fix = |job: &mut Job, mut t: (String, String, Kind)| {
        if t.2 == Kind::Wall && !things_of(job, &PricedBy::Type(t.0.clone()), Kind::Footing).is_empty() {
            t.2 = Kind::Footing;
        }
        t
    };
    if let Some(one) = found.iter().find(|f| f.0 == typed).cloned() {
        return Ok(Some(fix(job, one)));
    }
    match found.len() {
        0 => Ok(None),
        1 => Ok(Some(fix(job, found.remove(0)))),
        n => Err(format!("{n} types are called {:?}: {}; give the one by its number", typed.trim(), found.iter().map(|(p, name, _)| format!("{name} ({p})")).collect::<Vec<_>>().join(", "))),
    }
}

/// What a "priced as" is said of: a type, by its path, or a kind that has no type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PricedBy {
    Type(String),
    Kind(Kind),
}

/// What a type's or a kind's "priced as" came to for what is drawn of it (call 363): the shape of `ItemFollowed`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuleFollowed {
    /// What is priced: the type's name, or the kind.
    pub by: String,
    /// The kind of what is drawn of it.
    pub kind: Option<Kind>,
    /// What it was priced as, and is.
    pub was: Option<String>,
    pub now: Option<String>,
    /// Each thing that now has what the rule says, by its path.
    pub followed: Vec<String>,
    /// How many are drawn of it in all.
    pub drawn: usize,
    /// Each line that came off, on which thing, with what had been entered on it and what it came to.
    pub took: Vec<(String, crate::entered::Took)>,
    /// Things left as they were, each with its reason.
    pub left: Vec<(String, String)>,
    /// Lines a person entered on a thing itself, which stay: the thing and each line.
    pub own_lines: Vec<(String, Vec<String>)>,
    /// What each thing named is called, for saying it.
    pub names: Vec<(String, String)>,
    /// Whether it is said of a kind (so many of them) rather than of a type (one).
    pub of_kind: bool,
}

impl RuleFollowed {
    fn called(&self, path: &str) -> String {
        match self.names.iter().find(|(p, _)| p == path) {
            Some((_, name)) if name != path => format!("{name} ({path})"),
            _ => path.to_string(),
        }
    }

    /// The sentences that say it, in a builder's words.
    pub fn said(&self) -> Vec<String> {
        let kind = self.kind.unwrap_or(Kind::Wall);
        let (who, is) = if self.of_kind { (capital(&kind.plural()), "are") } else { (format!("{:?}", self.by), "is") };
        if self.was == self.now {
            let what = self.now.as_deref().map(|a| format!("{a:?}")).unwrap_or_else(|| "nothing".to_string());
            return vec![format!("{who} {is} already priced as {what}; nothing changes")];
        }
        let n = self.followed.len();
        let mut out = vec![match (&self.now, self.drawn, n) {
            (Some(a), 0, _) => format!("{who} {is} now priced as {a:?}; none is drawn yet, and each drawn after takes it"),
            (Some(a), d, 0) => format!("{who} {is} now priced as {a:?}; none of the {} changed", kind.so_many(d)),
            (Some(a), _, n) => format!("{who} {is} now priced as {a:?}; {} take{} it", kind.so_many(n), if n == 1 { "s" } else { "" }),
            (None, 0, _) => format!("{who} {is} now priced as nothing; none is drawn yet"),
            (None, d, 0) => format!("{who} {is} now priced as nothing; none of the {} changed", kind.so_many(d)),
            (None, _, n) => format!("{who} {is} now priced as nothing; what it brought comes off {}", kind.so_many(n)),
        }];
        // A line that had something entered on it, or a figure, is named; the rest are counted.
        let (named, bare): (Vec<&(String, crate::entered::Took)>, Vec<&(String, crate::entered::Took)>) = self.took.iter().partition(|(_, t)| !t.entered.is_empty() || t.amount.is_some());
        for (thing, took) in named {
            out.push(format!("  {:?} came off {}{}", took.line, self.called(thing), took.tail()));
        }
        if !bare.is_empty() {
            let things: std::collections::BTreeSet<&String> = bare.iter().map(|(t, _)| t).collect();
            out.push(format!("  {} came off {}, with nothing entered on {}", if bare.len() == 1 { "1 line".to_string() } else { format!("{} lines", bare.len()) }, kind.so_many(things.len()), if bare.len() == 1 { "it" } else { "them" }));
        }
        for (thing, why) in &self.left {
            out.push(format!("  {} is left as it was: {why}", self.called(thing)));
        }
        for (thing, lines) in &self.own_lines {
            out.push(format!("  {} keeps {} entered on it: {}", self.called(thing), if lines.len() == 1 { "a line" } else { "lines" }, lines.iter().map(|l| format!("{l:?}")).collect::<Vec<_>>().join(", ")));
        }
        out
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// The assembly the job has by this name (its path or its name, then any capitals and spacing), as the job names it, if
/// it goes on `kind`.
fn assembly_for(job: &mut Job, typed: &str, kind: Kind) -> Result<(String, Recipe), String> {
    let mut q = job.world.query::<(&Node, &Recipe)>();
    let all: Vec<(String, String, Recipe)> = q.iter(&job.world).map(|(n, r)| (n.path.clone(), n.name.clone(), r.clone())).collect();
    let exact: Vec<&(String, String, Recipe)> = all.iter().filter(|a| a.0 == typed || a.1 == typed).collect();
    let found: Vec<&(String, String, Recipe)> = if exact.is_empty() { all.iter().filter(|a| check::same_name(&a.1, typed)).collect() } else { exact };
    match found.as_slice() {
        [] => Err(format!("no assembly {typed:?} in this job")),
        [one] => {
            if !one.2.applies_to.contains(&kind) {
                return Err(format!("{:?} goes on {}, not {kind:#}", one.1, one.2.applies_to.iter().map(|k| k.a()).collect::<Vec<_>>().join(" or ")));
            }
            Ok((one.1.clone(), one.2.clone()))
        }
        many => Err(format!("{typed:?} names {} assemblies ({}); use the path", many.len(), many.iter().map(|f| f.0.clone()).collect::<Vec<_>>().join(", "))),
    }
}

/// What is drawn of a type or a kind, by path, in the order drawn.
fn things_of(job: &mut Job, by: &PricedBy, kind: Kind) -> Vec<String> {
    let mut v: Vec<(u64, String)> = match by {
        PricedBy::Type(t) => {
            let mut q = job.world.query::<(&Node, &Kind, Option<&Wall>, Option<&Opening>, Option<&crate::Floor>)>();
            q.iter(&job.world)
                .filter(|(_, k, ..)| **k == kind)
                .filter(|(_, _, w, o, f)| {
                    let of = w.map(|w| &w.type_name).or(o.map(|o| &o.type_name)).or(f.map(|f| &f.type_name));
                    of.and_then(|v| v.value.as_deref()) == Some(t.as_str())
                })
                .map(|(n, ..)| n.path.clone())
                .map(|p| (p.rsplit('-').next().and_then(|x| x.parse().ok()).unwrap_or(u64::MAX), p))
                .collect()
        }
        PricedBy::Kind(k) => {
            let mut q = job.world.query::<(&Node, &Kind)>();
            q.iter(&job.world).filter(|(_, kk)| **kk == *k).map(|(n, _)| n.path.clone()).map(|p| (p.rsplit('-').next().and_then(|x| x.parse().ok()).unwrap_or(u64::MAX), p)).collect()
        }
    };
    v.sort();
    v.into_iter().map(|(_, p)| p).collect()
}

/// The source a thing's assembly carries when it came by the rule (call 363 point 6): a person said the rule.
fn rule_source(by: &PricedBy, name: &str, assembly: &str) -> String {
    match by {
        PricedBy::Type(_) => format!("the type {name}: priced as {assembly}"),
        PricedBy::Kind(k) => format!("every {}: priced as {assembly}", k.said()),
    }
}

/// What a type says it is priced as, and the kind drawn of it.
fn type_rule(job: &mut Job, path: &str) -> Option<(Option<String>, String)> {
    let e = job.find(path)?;
    let name = job.world.get::<Node>(e).map(|n| n.name.clone())?;
    if let Some(t) = job.world.get::<WallType>(e) {
        return Some((t.priced_as.clone(), name));
    }
    if let Some(t) = job.world.get::<crate::FloorType>(e) {
        return Some((t.priced_as.clone(), name));
    }
    job.world.get::<OpeningType>(e).map(|t| (t.priced_as.clone(), name))
}

/// What the job says every one of a kind is priced as.
fn kind_rule(job: &mut Job, kind: Kind) -> Option<String> {
    let root = job.root();
    job.world.get::<PricedAs>(root).and_then(|p| p.of(kind).map(str::to_string))
}

/// The rule that prices a thing, if one is said: what it is by, its name, and the assembly as said.
fn rule_for(job: &mut Job, thing: &str) -> Option<(PricedBy, String, String)> {
    let e = job.find(thing)?;
    let kind = *job.world.get::<Kind>(e)?;
    let typed = job.world.get::<Wall>(e).map(|w| w.type_name.value.clone()).or_else(|| job.world.get::<Opening>(e).map(|o| o.type_name.value.clone())).or_else(|| job.world.get::<crate::Floor>(e).map(|f| f.type_name.value.clone()));
    match typed {
        Some(Some(t)) if matches!(kind, Kind::Wall | Kind::Footing | Kind::Door | Kind::Window | Kind::Floor) => {
            let (said, name) = type_rule(job, &t)?;
            Some((PricedBy::Type(t), name, said?))
        }
        Some(_) => None,
        None if priced_by_kind(kind) => kind_rule(job, kind).map(|a| (PricedBy::Kind(kind), kind.said().to_string(), a)),
        None => None,
    }
}

/// A thing just drawn, given what its type or its kind is priced as (call 363 point 5), as Known and sourced to the rule.
/// Says whether it took one. Nothing where no rule is said, where it has an assembly already, or where the job has no such assembly that goes on it
/// (`drawn_said` says that). Called from each place a wall, a strip footing, a door, a window, a floor, a room, a roof and
/// its planes and lines, and a low-slope area are made, within a change that is all or nothing already.
pub fn price_as_drawn(job: &mut Job, thing: &str) -> Result<bool, String> {
    let Some((by, name, typed)) = rule_for(job, thing) else { return Ok(false) };
    let e = job.find(thing).ok_or_else(|| format!("no element {thing}"))?;
    if job.world.get::<Condition>(e).is_some() {
        return Ok(false);
    }
    let kind = *job.world.get::<Kind>(e).ok_or_else(|| format!("{thing} has no kind"))?;
    let Ok((assembly, _)) = assembly_for(job, &typed, kind) else { return Ok(false) };
    job.apply_as(thing, &assembly, Status::Known, &rule_source(&by, &name, &assembly))?;
    Ok(true)
}

/// What a command that drew `made` says of what they are priced as, in one line for each rule: "priced as "Window", by its
/// type "Window, 3 ft"". Nothing where no rule is said for them.
pub fn drawn_said(job: &mut Job, made: &[String]) -> Vec<String> {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for thing in made {
        let Some((by, name, typed)) = rule_for(job, thing) else { continue };
        let Some(e) = job.find(thing) else { continue };
        let kind = match job.world.get::<Kind>(e) {
            Some(k) => *k,
            None => continue,
        };
        let has = job.world.get::<Condition>(e).map(|c| (c.0.value.clone(), c.0.source.clone()));
        let said = match (&has, &by) {
            (Some((Some(a), src)), _) if *src == rule_source(&by, &name, a) => match &by {
                PricedBy::Type(_) => format!("priced as {a:?}, by {{its}} type {name:?}"),
                PricedBy::Kind(k) => format!("priced as {a:?}, as every {} is", k.said()),
            },
            (Some(_), _) => continue,
            (None, _) => match assembly_for(job, &typed, kind) {
                Ok(_) => continue,
                Err(why) => format!("not priced: {} {typed:?}, and {why}", match &by {
                    PricedBy::Type(_) => format!("{{its}} type {name:?} is priced as"),
                    PricedBy::Kind(k) => format!("every {} is priced as", k.said()),
                }),
            },
        };
        match groups.iter_mut().find(|g| g.0 == said) {
            Some(g) => g.1.push(thing.clone()),
            None => groups.push((said, vec![thing.clone()])),
        }
    }
    groups.into_iter().map(|(said, things)| if things.len() == 1 { said.replace("{its}", "its") } else { format!("{} of them {}", things.len(), said.replace("{its}", "their")) }).collect()
}

/// Where a thing's assembly came from, when it came by a rule that still says so: "by its type "Outside, 6 in"", "as every
/// room is". None otherwise.
pub fn priced_by_rule(job: &mut Job, thing: &str) -> Option<String> {
    let (by, name, _) = rule_for(job, thing)?;
    let e = job.find(thing)?;
    let c = job.world.get::<Condition>(e)?;
    let a = c.0.value.clone()?;
    (c.0.source == rule_source(&by, &name, &a)).then(|| match by {
        PricedBy::Type(_) => format!("by its type {name:?}"),
        PricedBy::Kind(k) => format!("as every {} is", k.said()),
    })
}

/// Say what a wall type, a floor type or a door's or a window's type is priced as, or that it is priced as nothing (`None`),
/// and let each thing drawn of it follow (call 363 points 1, 4 and 6).
pub fn type_priced_as(job: &mut Job, typed: &str, assembly: Option<&str>) -> Result<RuleFollowed, String> {
    let (path, _, _) = type_named(job, typed)?.ok_or_else(|| format!("{typed:?} is not a wall, floor, door or window type of this job"))?;
    priced_as(job, PricedBy::Type(path), assembly)
}

/// Say what every one of a kind that has no type is priced as, or that it is priced as nothing (`None`), and let each one
/// drawn follow (call 363 points 2, 4 and 7). A kind that has types is refused, and its types are named: one place holds the
/// rule for one thing.
pub fn kind_priced_as(job: &mut Job, kind: Kind, assembly: Option<&str>) -> Result<RuleFollowed, String> {
    if !priced_by_kind(kind) {
        return Err(not_by_kind(job, kind));
    }
    priced_as(job, PricedBy::Kind(kind), assembly)
}

/// Why a kind cannot be priced by kind, naming its types where it has them.
fn not_by_kind(job: &mut Job, kind: Kind) -> String {
    let typed = matches!(kind, Kind::Wall | Kind::Footing | Kind::Floor | Kind::Door | Kind::Window);
    if typed {
        let mut types: Vec<String> = {
            let mut q = job.world.query::<(&Node, Option<&WallType>, Option<&crate::FloorType>, Option<&OpeningType>)>();
            q.iter(&job.world)
                .filter(|(_, w, f, o)| match kind {
                    Kind::Wall => w.is_some_and(|w| !w.footing),
                    Kind::Footing => w.is_some_and(|w| w.footing),
                    Kind::Floor => f.is_some(),
                    _ => o.is_some_and(|o| o.category == kind),
                })
                .map(|(n, ..)| format!("{:?}", n.name))
                .collect()
        };
        types.sort();
        let said = match types.as_slice() {
            [] => format!("and this job has no {} type yet", kind.said()),
            [one] => format!("set {one} priced_as the assembly"),
            [most @ .., last] => format!("set {} or {last} priced_as the assembly", most.join(", ")),
        };
        return format!("{} are priced by their type: {said}", kind.plural());
    }
    if matches!(kind, Kind::Beam | Kind::Post | Kind::PadFooting | Kind::Duct | Kind::Pipe | Kind::Conduit | Kind::Cable) {
        return format!("{} are priced one by one for now: apply the assembly to each", kind.plural());
    }
    if matches!(kind, Kind::Equipment | Kind::Fixture | Kind::Furnishing) {
        return format!("{} are priced by their item: set the item priced_as the assembly", kind.plural());
    }
    format!("{} take no assembly", kind.plural())
}

fn priced_as(job: &mut Job, by: PricedBy, assembly: Option<&str>) -> Result<RuleFollowed, String> {
    all_or_nothing(job, |job| {
        // What it was priced as, its name, and the kind of what is drawn of it.
        let (was, name, kind) = match &by {
            PricedBy::Type(path) => {
                let (said, name) = type_rule(job, path).ok_or_else(|| format!("{path} is not a wall, floor, door or window type"))?;
                let (_, _, kind) = type_named(job, path)?.ok_or_else(|| format!("{path} is not a wall, floor, door or window type"))?;
                (said, name, kind)
            }
            PricedBy::Kind(k) => (kind_rule(job, *k), k.said().to_string(), *k),
        };
        let new = match assembly.map(str::trim) {
            Some(typed) => Some(assembly_for(job, typed, kind)?),
            None => None,
        };
        let now = new.as_ref().map(|n| n.0.clone());
        let mut out = RuleFollowed { by: name.clone(), kind: Some(kind), was: was.clone(), now: now.clone(), of_kind: matches!(by, PricedBy::Kind(_)), ..RuleFollowed::default() };
        let things = things_of(job, &by, kind);
        out.drawn = things.len();
        for t in &things {
            let called = job.find(t).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).unwrap_or_default();
            out.names.push((t.clone(), called));
        }
        if was == now {
            return Ok(out);
        }
        // What each line came to before, for the lines that come off to say it.
        let before_estimate = crate::view::estimate(job);
        hold(job, &by, now.clone())?;
        let old = match &was {
            Some(w) => assembly_for(job, w, kind).ok(),
            None => None,
        };
        for thing in things {
            let te = job.find(&thing).ok_or_else(|| format!("no element {thing}"))?;
            let cond = job.world.get::<Condition>(te).and_then(|c| c.0.value.clone());
            // Another assembly, chosen on the thing itself.
            let own = cond.as_ref().filter(|c| !was.as_deref().is_some_and(|w| check::same_name(c, w)) && !now.as_deref().is_some_and(|n| check::same_name(c, n)));
            if let Some(c) = own {
                out.left.push((thing.clone(), format!("it has an assembly of its own, {c:?}")));
                continue;
            }
            // It has nothing, and nothing is said: nothing to take off.
            if cond.is_none() && new.is_none() {
                continue;
            }
            let before_cost = job.world.get::<Cost>(te).cloned();
            let before_cond = job.world.get::<Condition>(te).cloned();
            let mut step = || -> Result<Vec<crate::entered::Took>, String> {
                match &new {
                    // It has the assembly already: nothing changes on it.
                    Some((assembly, _)) if cond.as_deref() == Some(assembly.as_str()) => Ok(Vec::new()),
                    Some((assembly, _)) => {
                        let source = rule_source(&by, &name, assembly);
                        Ok(job.change_assembly_in(&thing, assembly, Status::Known, &source, None)?.took)
                    }
                    None => {
                        // Priced as nothing: what the old assembly brought comes off, and nothing else.
                        let Some((_, r)) = &old else { return Ok(Vec::new()) };
                        let theirs: Vec<String> = r.cost.lines.iter().map(|l| l.description.clone()).collect();
                        let mut cost = job.world.get::<Cost>(te).cloned().unwrap_or(Cost { code: r.cost.code.clone(), lines: Vec::new() });
                        let goes: Vec<crate::components::CostLine> = cost.lines.iter().filter(|l| theirs.contains(&l.description)).cloned().collect();
                        let mut gone: Vec<crate::entered::Took> = Vec::new();
                        for l in &goes {
                            let theirs_line = r.cost.lines.iter().find(|o| o.description == l.description);
                            let fig = job.line_figure(&thing, l);
                            gone.push(crate::entered::Took { line: l.description.clone(), entered: crate::entered::entered_on_item(l, theirs_line, fig.as_deref(), None), amount: None });
                        }
                        cost.lines.retain(|l| !goes.iter().any(|g| g.description == l.description));
                        let mut ent = job.world.entity_mut(te);
                        if cost.lines.is_empty() {
                            ent.remove::<Cost>();
                        } else {
                            ent.insert(cost);
                        }
                        ent.remove::<Condition>();
                        Ok(gone)
                    }
                }
            };
            match step() {
                Ok(taken) => {
                    for mut took in taken {
                        took.amount = before_estimate.lines.iter().find(|l| l.path == thing && l.description == took.line && !l.off).and_then(|l| l.amount.value);
                        out.took.push((thing.clone(), took));
                    }
                    out.followed.push(thing.clone());
                }
                Err(why) => {
                    let mut ent = job.world.entity_mut(te);
                    match &before_cost {
                        Some(c) => {
                            ent.insert(c.clone());
                        }
                        None => {
                            ent.remove::<Cost>();
                        }
                    }
                    match &before_cond {
                        Some(c) => {
                            ent.insert(c.clone());
                        }
                        None => {
                            ent.remove::<Condition>();
                        }
                    }
                    out.left.push((thing.clone(), why));
                    continue;
                }
            }
            // Lines entered on the thing itself stay: named.
            let theirs: Vec<String> = [old.as_ref(), new.as_ref()].into_iter().flatten().flat_map(|(_, r)| r.cost.lines.iter().map(|l| l.description.clone())).collect();
            let own_lines: Vec<String> = job.world.get::<Cost>(te).map(|c| c.lines.iter().filter(|l| !theirs.contains(&l.description)).map(|l| l.description.clone()).collect()).unwrap_or_default();
            if !own_lines.is_empty() {
                out.own_lines.push((thing.clone(), own_lines));
            }
        }
        Ok(out)
    })
}

/// Write what a type or a kind is priced as where the job holds it.
fn hold(job: &mut Job, by: &PricedBy, now: Option<String>) -> Result<(), String> {
    match by {
        PricedBy::Type(path) => {
            let e = job.find(path).ok_or_else(|| format!("{path} is not in the job"))?;
            if let Some(mut t) = job.world.get::<WallType>(e).cloned() {
                t.priced_as = now;
                building::check_wall_type(path, Kind::Type, &t)?;
                job.put(path, t)
            } else if let Some(mut t) = job.world.get::<crate::FloorType>(e).cloned() {
                t.priced_as = now;
                building::check_floor_type(path, Kind::Type, &t)?;
                job.put(path, t)
            } else if let Some(mut t) = job.world.get::<OpeningType>(e).cloned() {
                t.priced_as = now;
                building::check_opening_type(path, Kind::Type, &t)?;
                job.put(path, t)
            } else {
                Err(format!("{path} is not a wall, floor, door or window type"))
            }
        }
        PricedBy::Kind(k) => {
            let root = job.root();
            let root_path = job.world.get::<Node>(root).map(|n| n.path.clone()).ok_or("the job has no root")?;
            let mut held = job.world.get::<PricedAs>(root).cloned().unwrap_or_default();
            match now {
                Some(a) => {
                    held.0.insert(PricedAs::key(*k), a);
                }
                None => {
                    held.0.remove(&PricedAs::key(*k));
                }
            }
            if held.0.is_empty() {
                job.world.entity_mut(root).remove::<PricedAs>();
                Ok(())
            } else {
                crate::components::check_priced_as(&root_path, Kind::Job, &held)?;
                job.world.entity_mut(root).insert(held);
                Ok(())
            }
        }
    }
}

/// What `apply` to every one of a kind did (call 363 point 9): once, now, on every one that had no assembly. It holds
/// nothing for what is drawn after, and changes none that had one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KindApplied {
    pub kind: Option<Kind>,
    pub assembly: String,
    /// Each that took it.
    pub took: Vec<String>,
    /// How many had it already.
    pub had_it: usize,
    /// How many had another assembly and were left.
    pub had_other: usize,
}

impl KindApplied {
    /// One line: "4 eaves took it ("Gutter"); 4 had it already".
    pub fn said(&self) -> String {
        let kind = self.kind.unwrap_or(Kind::Wall);
        let mut out = match self.took.len() {
            0 => format!("no {} took it ({:?})", kind.said(), self.assembly),
            n => format!("{} took it ({:?})", kind.so_many(n), self.assembly),
        };
        if self.had_it > 0 {
            out.push_str(&format!("; {} had it already", self.had_it));
        }
        if self.had_other > 0 {
            out.push_str(&format!("; {} {} an assembly and {} left: none is changed (--change is one thing's)", kind.so_many(self.had_other), if self.had_other == 1 { "has" } else { "have" }, if self.had_other == 1 { "was" } else { "were" }));
        }
        out
    }
}

/// Put an assembly on every one of a kind that has none, now and once (call 363 point 9), each by the road `apply` on it
/// takes. All of it or none.
pub fn apply_to_kind(job: &mut Job, kind: Kind, assembly: &str, source: &str) -> Result<KindApplied, String> {
    all_or_nothing(job, |job| {
        let (assembly, _) = assembly_for(job, assembly.trim(), kind)?;
        let mut out = KindApplied { kind: Some(kind), assembly: assembly.clone(), ..KindApplied::default() };
        for thing in things_of(job, &PricedBy::Kind(kind), kind) {
            let te = job.find(&thing).ok_or_else(|| format!("no element {thing}"))?;
            match job.world.get::<Condition>(te).and_then(|c| c.0.value.clone()) {
                Some(have) if have == assembly => out.had_it += 1,
                Some(_) => out.had_other += 1,
                None => {
                    job.apply_as(&thing, &assembly, Status::Known, source)?;
                    out.took.push(thing);
                }
            }
        }
        Ok(out)
    })
}
