//! The clashes' marks on the model (call 490, contract 490C): each says its level and room, the two things by what they are and their size, how sure
//! it is and the dollars riding on it. Marks that would fall on one another are one mark with a count, which a press opens to its rows and a
//! double-click flies to. The words are the model's (`clash::places_of`, `clash::pairs_said`), the dollars the verify-in-field list's.

use bevy::prelude::*;
use buildos_world::building::clash::{Clash, Clashes};
use buildos_world::value::Status;

use crate::model::{to_view, Doc, Snapshot, Tab, Tone};
use crate::panels::{Cameras, Label};
use crate::scene::{MainCamera, Orbit};
use crate::theme::{self, text, Fonts, Named, Weight};

/// How far over the place a mark stands, in feet: the strokes at the place are left to be seen.
const OVER_FT: f32 = 1.1;
/// A line of a mark, in the panels' units, and the room round its words.
const LINE_H: f32 = 14.0;
const ROOM: Vec2 = Vec2::new(16.0, 6.0);
/// How wide a letter of a mark is taken to be before it is laid out: a little over the face's own, so that two marks kept apart by it are apart.
const LETTER_W: f32 = 6.2;

/// What is said when Clashes sees through the house.
pub const SEEN_THROUGH: &str = "Clashes: See through is on until Clashes is off.";

/// What a mark is, as anything drawn over the model is asked about it: the wheel and the view's own buttons go through it to the model.
#[derive(Component)]
pub struct Mark;

/// The marks as they stand, taken down whole when they change.
#[derive(Component)]
pub struct MarksUi;

/// Which clashes stand as one mark, and which mark is open.
#[derive(Resource, Default)]
pub struct Marks {
    /// The clash whose count is open to its rows.
    open: Option<usize>,
    /// When a mark was last pressed, and which clashes it stood for: a second press flies to them.
    pressed: Option<(f32, Vec<usize>)>,
    /// What stands now: the panels' revision, the clashes each mark stands for, and which is open.
    drawn: Option<(u64, Vec<Vec<usize>>, Option<usize>)>,
}

impl Marks {
    /// The clashes a mark shows as rows: all it stands for where it is a count that is open, and none where it is shut or is one clash.
    fn rows<'a>(&self, group: &'a [usize]) -> &'a [usize] {
        if group.len() > 1 && self.open.is_some_and(|i| group.contains(&i)) { group } else { &[] }
    }

    /// A press on a count: open if it was shut, shut if it was open. One count is open at a time.
    fn turn(&mut self, group: &[usize]) {
        self.open = if self.rows(group).is_empty() { group.first().copied() } else { None };
    }
}

/// The sheet is on a tab that marks the clashes: the Clashes tab and the VIF list.
pub fn by_tab(doc: &Doc) -> bool {
    matches!(doc.tab, Tab::Clashes | Tab::Verify)
}

/// The clashes are marked on the model: the switch, or the sheet on a tab that lists them.
pub fn stand(doc: &Doc) -> bool {
    doc.bench.is_none() && (by_tab(doc) || doc.show.clashes)
}

/// Which marks are one, where some would fall on one another. `places` is where each stands and half its size; `count` is half the size of a mark
/// with a count. A mark of several stands where `middle` puts them, and takes in what it then falls on, until none falls on another.
/// Every mark is in one group and no more, in the order they were given.
pub fn merged(places: &[(Vec2, Vec2)], count: Vec2, middle: impl Fn(&[usize]) -> Vec2) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = (0..places.len()).map(|i| vec![i]).collect();
    loop {
        let boxes: Vec<(Vec2, Vec2)> = groups.iter().map(|g| if let [one] = g[..] { places[one] } else { (middle(g), count) }).collect();
        let on = |a: (Vec2, Vec2), b: (Vec2, Vec2)| (a.0.x - b.0.x).abs() < a.1.x + b.1.x && (a.0.y - b.0.y).abs() < a.1.y + b.1.y;
        let mut next: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
        for i in 0..groups.len() {
            // Every group already gathered that this one falls on is gathered with it.
            let (hit, mut rest): (Vec<_>, Vec<_>) = next.into_iter().partition(|(at, _)| at.iter().any(|j| on(boxes[*j], boxes[i])));
            let mut at = vec![i];
            let mut held = groups[i].clone();
            for (a, h) in hit {
                at.extend(a);
                held.extend(h);
            }
            held.sort_unstable();
            rest.push((at, held));
            next = rest;
        }
        let mut now: Vec<Vec<usize>> = next.into_iter().map(|n| n.1).collect();
        now.sort();
        if now.len() == groups.len() {
            return now;
        }
        groups = now;
    }
}

/// One clash as its mark and its row say it.
struct Said {
    at: Vec3,
    wher: String,
    pair: String,
    status: Status,
    dollars: Option<(f64, Status)>,
    /// The thing a press selects: the run or the thing, as the sheet's row does.
    go: String,
    kinds: String,
}

fn said(doc: &Doc, snap: &Snapshot, found: &Clashes, c: &Clash) -> Said {
    let i = found.found.iter().position(|x| std::ptr::eq(x, c));
    let list = if c.status == Status::Known { &snap.verify.findings } else { &snap.verify.questions };
    let q = list.iter().find(|q| q.path == c.a && q.clash.as_ref().is_some_and(|b| !b.through && b.other == c.b && b.at == c.at));
    Said {
        at: to_view(doc.origin, c.at),
        wher: i.and_then(|i| snap.clash_at.0.get(i)).map(|w| w.level_and_room()).unwrap_or_default(),
        pair: i.and_then(|i| snap.clash_pairs.get(i)).cloned().unwrap_or_default(),
        status: c.status,
        dollars: q.and_then(|q| q.dollars.map(|d| (d, q.dollars_status))),
        go: c.b.clone(),
        kinds: theme::clash_pair(c.a_kind, c.b_kind),
    }
}

/// Half the size a mark's words take, before they are laid out.
fn half_of(s: &Said) -> Vec2 {
    let long = [&s.wher, &s.pair].iter().map(|w| w.chars().count()).max().unwrap_or(0) as f32;
    let lines = if s.wher.is_empty() { 2.0 } else { 3.0 };
    (Vec2::new(long * LETTER_W, lines * LINE_H) + ROOM) / 2.0
}

fn count_words(n: usize) -> String {
    format!("{n} clashes")
}

/// Which marks are one is worked as the view moves; they are drawn again when that changes, when the panels are, or when one is opened.
#[allow(clippy::too_many_arguments)]
pub fn draw(mut commands: Commands, doc: Res<Doc>, snap: Res<Snapshot>, fonts: Res<Fonts>, cameras: Res<Cameras>, ui: Res<UiScale>, camera: Query<(&Camera, &GlobalTransform), With<MainCamera>>, mut marks: ResMut<Marks>, old: Query<Entity, With<MarksUi>>) {
    let clear = |commands: &mut Commands| {
        for e in &old {
            commands.entity(e).despawn();
        }
    };
    let (true, Some(Ok(found)), Ok((camera, eye))) = (stand(&doc), &snap.clashes, camera.single()) else {
        if marks.drawn.is_some() {
            *marks = Marks::default();
            clear(&mut commands);
        }
        return;
    };
    let all: Vec<Said> = found.in_the_same_space().into_iter().map(|c| said(&doc, &snap, found, c)).collect();
    let k = ui.0.max(0.1);
    let on_screen = |at: Vec3| camera.world_to_viewport(eye, at + Vec3::Y * OVER_FT).ok().map(|p| p / k);
    // One behind the eye has no place on the window, and no mark.
    let seen: Vec<(usize, Vec2, Vec2)> = all.iter().enumerate().filter_map(|(i, s)| Some((i, on_screen(s.at)?, half_of(s)))).collect();
    let places: Vec<(Vec2, Vec2)> = seen.iter().map(|s| (s.1, s.2)).collect();
    let centre = |g: &[usize]| g.iter().map(|j| all[*j].at).sum::<Vec3>() / g.len().max(1) as f32;
    let of = |g: &[usize]| g.iter().map(|j| seen[*j].0).collect::<Vec<usize>>();
    let count = (Vec2::new(count_words(all.len()).len() as f32 * LETTER_W + 10.0, LINE_H) + ROOM) / 2.0;
    let groups: Vec<Vec<usize>> = merged(&places, count, |g| on_screen(centre(&of(g))).unwrap_or(places[g[0]].0)).iter().map(|g| of(g)).collect();
    let now = Some((snap.revision, groups, marks.open));
    if marks.drawn == now {
        return;
    }
    clear(&mut commands);
    let fonts = &*fonts;
    let line = |p: &mut ChildSpawnerCommands, s: String, weight: Weight, ink: Color| {
        p.spawn((text(fonts, s, 11.0, weight, ink), TextLayout::no_wrap(), Pickable::IGNORE));
    };
    // How sure it is, and the dollars riding on it where the list has them.
    let foot = |p: &mut ChildSpawnerCommands, s: &Said| {
        p.spawn((Node { column_gap: px(4.0), align_items: AlignItems::Center, ..default() }, Pickable::IGNORE)).with_children(|l| {
            l.spawn((Node { width: px(6.0), height: px(6.0), border_radius: BorderRadius::all(px(3.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(colour(s.status)), Pickable::IGNORE));
            line(l, if s.status == Status::Known { "Known".into() } else { "VIF".into() }, Weight::Medium, theme::ink_soft());
            if let Some((dollars, sure)) = s.dollars {
                theme::sure_mark(l, sure);
                line(l, buildos_world::view::money(dollars), Weight::Medium, theme::ink());
            }
        });
    };
    let words = |p: &mut ChildSpawnerCommands, s: &Said| {
        if !s.wher.is_empty() {
            line(p, s.wher.clone(), Weight::Semibold, theme::ink());
        }
        line(p, s.pair.clone(), Weight::Medium, theme::ink());
        foot(p, s);
    };
    if let Some((_, groups, _)) = &now {
        // Under the panels, as everything written on the model is.
        commands.spawn((Node { position_type: PositionType::Absolute, width: percent(100.0), height: percent(100.0), overflow: Overflow::clip(), ..default() }, UiTargetCamera(cameras.ui), GlobalZIndex(-1), Pickable::IGNORE, MarksUi)).with_children(|o| {
            for g in groups {
                let several = g.len() > 1;
                let rows = marks.rows(g);
                let opened = !rows.is_empty();
                let name = if several { format!("Tag clashes {}", g.len()) } else { format!("Tag clash {}", all[g[0]].kinds) };
                let mut mark = o.spawn((
                    Node { position_type: PositionType::Absolute, left: px(-2000.0), top: px(-2000.0), padding: UiRect::axes(px(ROOM.x / 2.0), px(ROOM.y / 2.0)), flex_direction: FlexDirection::Column, row_gap: px(if opened { 5.0 } else { 0.0 }), border_radius: BorderRadius::all(px(8.0)), ..default() },
                    UiTransform { translation: Val2::percent(-50.0, -50.0), ..default() },
                    BackgroundColor(theme::panel().with_alpha(if opened { 0.97 } else { 0.88 })),
                    Label { at: centre(g) + Vec3::Y * OVER_FT, facing: None, rank: if opened { 0 } else { 1 } },
                    Mark,
                    Named { name, scrolls: false },
                ));
                mark.with_children(|l| {
                    if !several {
                        return words(l, &all[g[0]]);
                    }
                    l.spawn((Node { column_gap: px(4.0), align_items: AlignItems::Center, ..default() }, Pickable::IGNORE)).with_children(|l| {
                        // Red where any of them is Known, as its own mark would be.
                        let worst = if g.iter().any(|i| all[*i].status == Status::Known) { Status::Known } else { Status::Assumed };
                        l.spawn((Node { width: px(6.0), height: px(6.0), border_radius: BorderRadius::all(px(3.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(colour(worst)), Pickable::IGNORE));
                        line(l, count_words(g.len()), Weight::Semibold, theme::ink());
                    });
                    for i in rows {
                        let s = &all[*i];
                        let mut row = l.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::top(px(4.0)), border: UiRect::top(px(1.0)), ..default() }, BorderColor::all(theme::rule()), Mark, Named { name: format!("Clash row {}", s.pair), scrolls: false }));
                        row.with_children(|l| words(l, s));
                        pressed(&mut row, g.clone(), Some(s.go.clone()));
                    }
                });
                pressed(&mut mark, g.clone(), (!several).then(|| all[g[0]].go.clone()));
            }
        });
    }
    marks.drawn = now;
}

fn colour(status: Status) -> Color {
    if status == Status::Known { theme::clash() } else { theme::clash_to_verify() }
}

/// A press on a mark or on one of its rows: the thing is selected, as its row on the sheet selects it, or a count opens and shuts. A second press
/// flies to what the mark stands for. Told by presses and by the program's own clock, as the north arrow's is: the first press draws the marks again.
fn pressed(e: &mut EntityCommands, group: Vec<usize>, select: Option<String>) {
    e.observe(move |mut press: On<PointerPress>, mut doc: ResMut<Doc>, mut orbit: ResMut<Orbit>, mut marks: ResMut<Marks>, snap: Res<Snapshot>, time: Res<Time>| {
        if press.button != PointerButton::Primary {
            return;
        }
        press.propagate(false);
        let now = time.elapsed_secs();
        let twice = marks.pressed.as_ref().is_some_and(|(then, of)| *of == group && crate::nav::again(*then, now, time.delta_secs()));
        marks.pressed = (!twice).then(|| (now, group.clone()));
        if twice {
            if group.len() > 1 {
                marks.open = group.first().copied();
            }
            return fly_to(&mut doc, &mut orbit, &snap, &group);
        }
        if doc.field_in_the_way() {
            return;
        }
        match &select {
            Some(path) => doc.select(path),
            None => marks.turn(&group),
        }
    });
}

/// The view brought to the clashes a mark stands for, from the side it is on.
fn fly_to(doc: &mut Doc, orbit: &mut Orbit, snap: &Snapshot, group: &[usize]) {
    let Some(Ok(found)) = &snap.clashes else { return };
    let same = found.in_the_same_space();
    let at: Vec<Vec3> = group.iter().filter_map(|i| same.get(*i)).map(|c| to_view(doc.origin, c.at)).collect();
    if at.is_empty() || doc.walk {
        return;
    }
    let centre = at.iter().sum::<Vec3>() / at.len() as f32;
    // What is round them comes into view with them: three feet of it.
    let radius = at.iter().map(|p| p.distance(centre)).fold(0.0, f32::max) + 3.0;
    let distance = if doc.plan { crate::scene::plan_distance_for(radius) } else { crate::nav::framing_distance(radius, 0.5) };
    let off = crate::scene::free_offset(doc, orbit.k, true);
    let to = crate::nav::Pose { target: centre, yaw: orbit.yaw, pitch: orbit.pitch, distance };
    orbit.fly_to_thing(to, doc.plan, off);
    doc.say(Tone::Done, if at.len() == 1 { "Clash in view.".to_string() } else { format!("{} in view.", count_words(at.len())) });
    doc.touch();
}

/// The Clashes switch in the Show list.
pub fn switch(doc: &mut Doc) {
    doc.show.clashes = !doc.show.clashes;
    if doc.show.clashes {
        glass_on(doc);
    } else if !by_tab(doc) {
        glass_off(doc);
    }
    doc.redraw();
}

/// The sheet's Clashes tab and its VIF list are the switch on as well: going to one and leaving it see through the house and put it back. The
/// VIF list holds more than clashes: with none in the job it marks nothing, and the house stays as it is.
pub fn with_the_tab(mut doc: ResMut<Doc>, snap: Res<Snapshot>) {
    let marked = || matches!(&snap.clashes, Some(Ok(found)) if !found.in_the_same_space().is_empty());
    let held = doc.show.clash_glass.is_some();
    let on = doc.tab == Tab::Clashes || (doc.tab == Tab::Verify && (held || marked()));
    if on && !held {
        glass_on(&mut doc);
    } else if !on && held && !doc.show.clashes {
        glass_off(&mut doc);
    }
}

/// With Clashes on the house is seen through, so that a mark stands at its place inside and not on the siding. Said once.
fn glass_on(doc: &mut Doc) {
    if doc.show.clash_glass.is_some() {
        return;
    }
    doc.show.clash_glass = Some(doc.show.ghost);
    if !doc.show.ghost {
        doc.show.ghost = true;
        doc.say(Tone::Done, SEEN_THROUGH);
    }
    doc.redraw();
}

/// See through goes back as it was, unless it was switched off by hand since.
fn glass_off(doc: &mut Doc) {
    if let Some(was) = doc.show.clash_glass.take() {
        doc.show.ghost = doc.show.ghost && was;
        doc.redraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Five marks 100 wide and 20 high (half 50, 10), by hand: 0 at x 100 and 1 at x 180 are 80 apart, under 100: on one another. Their count (half
    /// 40, 10) stands between them at 140 and reaches to 180. 2 at 225 reaches back to 175: it falls on the count, though it did not fall on 0, and
    /// is taken in; the three stand at 168 1/3. 3 at 400 and 4 at (100, 50) are clear of all of them.
    #[test]
    fn marks_that_fall_on_one_another_are_one_and_what_the_count_falls_on_is_taken_in() {
        let half = Vec2::new(50.0, 10.0);
        let at = [Vec2::new(100.0, 0.0), Vec2::new(180.0, 0.0), Vec2::new(225.0, 0.0), Vec2::new(400.0, 0.0), Vec2::new(100.0, 50.0)];
        let places: Vec<(Vec2, Vec2)> = at.iter().map(|p| (*p, half)).collect();
        let middle = |g: &[usize]| g.iter().map(|i| at[*i]).sum::<Vec2>() / g.len() as f32;
        assert_eq!(merged(&places, Vec2::new(40.0, 10.0), middle), [vec![0, 1, 2], vec![3], vec![4]]);
        // Of the first two alone there is one mark of two.
        assert_eq!(merged(&places[..2], Vec2::new(40.0, 10.0), middle), [vec![0, 1]]);
        // Clear of one another by a hair they are two; and none is none.
        assert_eq!(merged(&[(at[0], half), (Vec2::new(200.0, 0.0), half)], half, middle).len(), 2);
        assert!(merged(&[], half, middle).is_empty());
    }

    /// Marks 0, 1 and 2 are one count and 3 stands alone. Pressed, the count shows its three rows; pressed again, none. With the view moved
    /// and 0 come apart from it, the count of 0 and 4 it is now in is the open one. A mark of one clash has no rows, and never opens.
    #[test]
    fn a_count_pressed_opens_to_every_clash_it_stands_for_and_shuts() {
        let mut marks = Marks::default();
        let (three, alone) = ([0, 1, 2], [3]);
        assert!(marks.rows(&three).is_empty());
        marks.turn(&three);
        assert_eq!(marks.rows(&three), [0, 1, 2]);
        assert!(marks.rows(&alone).is_empty());
        assert_eq!((marks.rows(&[1, 2]).len(), marks.rows(&[0, 4]).len()), (0, 2));
        marks.turn(&three);
        assert!(marks.rows(&three).is_empty());
        // Another count pressed is the one open.
        marks.turn(&three);
        marks.turn(&[5, 6]);
        assert_eq!((marks.rows(&three).len(), marks.rows(&[5, 6])), (0, &[5, 6][..]));
        marks.open = Some(3);
        assert!(marks.rows(&alone).is_empty());
    }

    /// Whatever falls on what, every clash is in one mark and no more.
    #[test]
    fn no_clash_is_left_out_of_the_marks_or_in_two() {
        let at: Vec<Vec2> = (0..40).map(|i| Vec2::new((i * 137 % 700) as f32, (i * 71 % 300) as f32)).collect();
        let places: Vec<(Vec2, Vec2)> = at.iter().map(|p| (*p, Vec2::new(60.0, 20.0))).collect();
        let middle = |g: &[usize]| g.iter().map(|i| at[*i]).sum::<Vec2>() / g.len() as f32;
        let mut all: Vec<usize> = merged(&places, Vec2::new(40.0, 10.0), middle).concat();
        all.sort_unstable();
        assert_eq!(all, (0..40).collect::<Vec<_>>());
    }
}
