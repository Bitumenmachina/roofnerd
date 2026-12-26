//! What the window draws of a job, piece by piece, with no window: the job is worked and the house built by the very systems
//! that do it in the program (`model::refresh`, `scene::rebuild`), and each piece is read back in the job's own feet, so that a
//! part's place and size are measured and not looked for in a picture (contract 490D, points 4 to 9).

use bevy::ecs::system::RunSystemOnce;
use buildos_world::editing::{self as ed, Entered};
use buildos_world::value::Status;
use buildos_world::Job;

use super::*;

/// One piece as it is drawn: what it is of, where its corners are (east, north, up, in the job's feet), its colour, and
/// whether it casts a shadow.
struct Drawn {
    of: String,
    at: Vec<[f64; 3]>,
    colour: Color,
    casts: bool,
}

impl Drawn {
    fn lo(&self, k: usize) -> f64 {
        self.at.iter().map(|p| p[k]).fold(f64::MAX, f64::min)
    }
    fn hi(&self, k: usize) -> f64 {
        self.at.iter().map(|p| p[k]).fold(f64::MIN, f64::max)
    }
}

struct Seen {
    pieces: Vec<Drawn>,
    world: World,
}

impl Seen {
    fn of<'a>(&'a self, path: &'a str) -> impl Iterator<Item = &'a Drawn> {
        self.pieces.iter().filter(move |d| d.of == path)
    }
    fn snap(&self) -> &Snapshot {
        self.world.resource::<Snapshot>()
    }
    /// A line's or a mark's end in the job's feet.
    fn feet(&self, v: Vec3) -> [f64; 3] {
        back(self.world.resource::<Doc>().origin, v)
    }
}

fn back(o: [f64; 3], v: Vec3) -> [f64; 3] {
    [o[0] + f64::from(v.x), o[1] - f64::from(v.z), o[2] + f64::from(v.y)]
}

/// The job drawn, with the view set as `set` leaves it.
fn seen(job: &mut Job, set: impl FnOnce(&mut Doc)) -> Seen {
    let text = buildos_world::file::save(job);
    let mut doc = crate::build_doc_with("/nonexistent/drawn.json".to_string(), None, Some(text)).expect("the job opens");
    set(&mut doc);
    let mut world = World::new();
    world.insert_resource(doc);
    world.init_resource::<Snapshot>();
    world.init_resource::<Drawing>();
    world.init_resource::<dress::Patterns>();
    world.init_resource::<crate::plans::Plans>();
    world.insert_resource(Orbit::new());
    world.init_resource::<Assets<StandardMaterial>>();
    world.init_resource::<Assets<Image>>();
    let mut meshes = Assets::<Mesh>::default();
    let solids = Solids { cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)), cylinder: meshes.add(Cylinder::new(0.5, 1.0)), ball: meshes.add(Sphere::new(0.5).mesh().ico(3).expect("a sphere")) };
    world.insert_resource(meshes);
    world.insert_resource(solids);
    world.run_system_once(crate::model::refresh).expect("worked");
    world.run_system_once(rebuild).expect("drawn");
    let mut q = world.query::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &Transform, Has<NotShadowCaster>)>();
    let (drawing, meshes, origin) = (world.resource::<Drawing>(), world.resource::<Assets<Mesh>>(), world.resource::<Doc>().origin);
    let of: std::collections::HashMap<_, _> = drawing.surfaces.iter().map(|s| (s.handle.id(), (s.path.clone(), s.colour))).collect();
    let pieces = q
        .iter(&world)
        .filter_map(|(mesh, material, at, unshaded)| {
            let (path, colour) = of.get(&material.0.id())?.clone();
            let points = meshes.get(&mesh.0)?.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
            Some(Drawn { of: path, at: points.iter().map(|p| back(origin, at.transform_point(Vec3::from(*p)))).collect(), colour, casts: !unshaded })
        })
        .collect();
    Seen { pieces, world }
}

fn how() -> Entered<'static> {
    Entered { status: Status::Known, source: "made-up plan" }
}

const T: f64 = 0.75 / 12.0;
const NEAR: f64 = 1.0 / 192.0;

/// Four 6 in walls, 9 ft high, on center lines 24 by 16 ft (south, east, north, west), on one level.
fn four_walls(job: &mut Job) -> (String, Vec<String>) {
    let level = ed::storey(job, "Ground", "0 ft", "9 ft", how()).expect("a level");
    let t = ed::wall_type(job, "wall 6 in", "6 in", how()).expect("a type");
    let walls = ed::walls(job, &level, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), how()).expect("walls");
    (level, walls)
}

#[test]
fn a_footing_is_drawn_under_the_floor_on_it_and_never_through_it() {
    let mut job = Job::new("Drawn", "buildos", "test");
    let (level, _) = four_walls(&mut job);
    let ft = ed::footing_type(&mut job, "footing 24 in", "24 in", how()).expect("a type");
    let footings = ed::footings(&mut job, &level, &ft, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, "12 in", how()).expect("footings");
    let fl = ed::floor_type(&mut job, "floor 10 in", "10 in", how()).expect("a type");
    let floor = ed::floor(&mut job, &level, &fl, ed::FloorBy::Walls, how()).expect("a floor").path;
    for plan in [true, false] {
        let s = seen(&mut job, |d| {
            d.plan = plan;
            d.show.storey = plan.then(|| level.clone());
        });
        let top_of_floor = s.of(&floor).map(|d| d.hi(2)).fold(f64::MIN, f64::max);
        assert!(top_of_floor.abs() < 1e-6, "{top_of_floor}");
        for f in &footings {
            // The two tops are one height in the model; drawn at one height, whichever was drawn last showed.
            let top = s.of(f).map(|d| d.hi(2)).fold(f64::MIN, f64::max);
            assert!(top < top_of_floor - 0.01 && top > top_of_floor - 0.05, "plan {plan}: a footing's top at {top}, the floor's at {top_of_floor}");
        }
    }
}

/// A roof over the four walls, its outline 1 ft outside their lines, 6 in 12, its eave at 9 ft.
fn roof_over(job: &mut Job, gables: bool) {
    use buildos_world::{units, Footprint, Len, Rise, Val};
    let known = |r: Rise| Val { value: Some(r), unit: if matches!(r, Rise::Gable) { String::new() } else { units::PITCH.into() }, status: Status::Known, source: "made-up plan".into() };
    let side = if gables { Rise::Gable } else { Rise::Pitch(6.0) };
    let points = vec![[-1.0, -1.0], [25.0, -1.0], [25.0, 17.0], [-1.0, 17.0]];
    let footprint = Footprint {
        points: Val { value: Some(points), unit: units::FT.into(), status: Status::Known, source: "made-up plan".into() },
        eave_height: Val { value: Some(Len::One(9.0)), unit: units::FT.into(), status: Status::Known, source: "made-up plan".into() },
        edges: vec![known(Rise::Pitch(6.0)), known(side.clone()), known(Rise::Pitch(6.0)), known(side)],
    };
    buildos_world::solve::new_roof(job, "Main roof", footprint).expect("a roof");
}

/// Every thing of these kinds priced by one line of these words.
fn priced(job: &mut Job, kinds: &[Kind], words: &str, by: &str) {
    job.derive();
    let all: Vec<String> = job.order.iter().filter(|e| job.world.get::<Kind>(**e).is_some_and(|k| kinds.contains(k))).filter_map(|e| job.world.get::<buildos_world::Node>(*e)).map(|n| n.path.clone()).collect();
    assert!(!all.is_empty(), "nothing to price as {words}");
    for path in all {
        job.add_line(&path, words, by, None, false).expect("a line");
    }
}

/// How light a colour is, 0 to 1.
fn light(c: Color) -> f32 {
    let c = c.to_srgba();
    (c.red + c.green + c.blue) / 3.0
}

#[test]
fn a_hip_cap_runs_over_the_fascias_corner_and_its_end_is_closed() {
    let mut job = Job::new("Drawn", "buildos", "test");
    four_walls(&mut job);
    roof_over(&mut job, false);
    priced(&mut job, &[Kind::Eave], "Fascia, 1x8", "true_length");
    priced(&mut job, &[Kind::Hip], "Hip cap, metal", "true_length");
    let s = seen(&mut job, |_| ());
    // The roof's corner is 1 ft out both ways and the fascia's outside corner 3/4 in more: -1.0625, -1.0625.
    let hip = s.snap().lines.iter().find(|l| l.kind == Kind::Hip && l.ends.is_some_and(|e| e.iter().any(|p| p[0] < 0.0 && p[1] < 0.0))).expect("the southwest hip").path.clone();
    let caps: Vec<&Drawn> = s.of(&hip).collect();
    assert_eq!(caps.len(), 2, "one strip down each slope");
    for c in &caps {
        assert!(c.lo(0).max(c.lo(1)) <= -1.0 - T + NEAR || c.lo(0).min(c.lo(1)) <= -1.0 - T + NEAR, "a cap ends at {} east, {} north", c.lo(0), c.lo(1));
    }
    let at_corner = |c: &Drawn| c.at.iter().filter(|p| p[0] <= -1.0 - T + NEAR && p[1] <= -1.0 - T + NEAR).map(|p| p[2]).fold((f64::MAX, f64::MIN), |(l, h), z| (l.min(z), h.max(z)));
    for c in &caps {
        let (low, high) = at_corner(c);
        assert!(high > low + 0.06, "the cap's end at the corner is open: {low} to {high}");
        assert!(low <= s.snap().planes[0].solid.as_ref().expect("a plane").eave_height, "a gap under the end: {low}");
    }
}

#[test]
fn no_end_of_a_rakes_fascia_hangs_under_the_eaves() {
    let mut job = Job::new("Drawn", "buildos", "test");
    four_walls(&mut job);
    roof_over(&mut job, true);
    priced(&mut job, &[Kind::Eave, Kind::Rake], "Fascia, 1x8", "true_length");
    let s = seen(&mut job, |_| ());
    let of = |k: Kind| s.snap().lines.iter().filter(|l| l.kind == k).map(|l| l.path.clone()).collect::<Vec<_>>();
    // The rake's own line is drawn as nothing else; the lowest of an eave's board is the board's bottom edge.
    let lowest = |paths: &[String]| paths.iter().flat_map(|p| s.of(p)).map(|d| d.lo(2)).fold(f64::MAX, f64::min);
    let (eave, rake) = (lowest(&of(Kind::Eave)), lowest(&of(Kind::Rake)));
    assert!(rake >= eave - 1e-4, "the rake hangs {:.3} in under the eave's fascia", (eave - rake) * 12.0);
}

fn with_openings(cased: Option<&str>) -> (Seen, String, String) {
    let mut job = Job::new("Drawn", "buildos", "test");
    let (_, walls) = four_walls(&mut job);
    let window = ed::opening_type(&mut job, "window 3 ft", Kind::Window, "3 ft", "5 ft", how()).expect("a type");
    let door = ed::opening_type(&mut job, "door 3 ft", Kind::Door, "3 ft", "7 ft", how()).expect("a type");
    let w = ed::opening(&mut job, &walls[0], Kind::Window, &window, ed::OnWall::Offset("18 ft"), "2.5 ft", how()).expect("a window");
    let d = ed::opening(&mut job, &walls[0], Kind::Door, &door, ed::OnWall::Offset("6 ft"), "0 ft", how()).expect("a door");
    if let Some(by) = cased {
        priced(&mut job, &[Kind::Window, Kind::Door], "Casing, 1x4 primed", by);
    }
    (seen(&mut job, |_| ()), w, d)
}

/// White on white, a window or a door is told from its wall by the line of shadow round it: a line 1/4 in wide, darker than
/// the trim by a fifth at least, on each side and over the head, on the wall's face.
#[test]
fn trim_on_a_white_wall_has_a_shadow_line_round_it() {
    for cased in [None, Some("1"), Some("casing_length")] {
        let (s, window, door) = with_openings(cased);
        for (path, middle, head, half) in [(&window, 18.0, 7.5, 1.5), (&door, 6.0, 7.0, 1.5)] {
            // The south wall's outside face is at -0.25: what is drawn at it or out from it.
            let out: Vec<&Drawn> = s.of(path).filter(|d| d.lo(1) < -0.25 - 1e-4).collect();
            let dark: Vec<&Drawn> = out.iter().copied().filter(|d| light(d.colour) < light(theme::trim()) - 0.2 && d.hi(1) <= -0.2).collect();
            assert!(!dark.is_empty(), "{path}, casing {cased:?}: no line of shadow on the outside face");
            let (west, east, top) = (dark.iter().map(|d| d.lo(0)).fold(f64::MAX, f64::min), dark.iter().map(|d| d.hi(0)).fold(f64::MIN, f64::max), dark.iter().map(|d| d.hi(2)).fold(f64::MIN, f64::max));
            let white: Vec<&Drawn> = out.iter().copied().filter(|d| light(d.colour) >= light(theme::trim()) - 0.05).collect();
            let edge = |k: fn(&Drawn) -> f64, start: f64, by: fn(f64, f64) -> f64| white.iter().map(|d| k(d)).fold(start, by);
            let (w_edge, e_edge, t_edge) = (edge(|d| d.lo(0), middle - half, f64::min), edge(|d| d.hi(0), middle + half, f64::max), edge(|d| d.hi(2), head, f64::max));
            for (what, gap) in [("west", w_edge - west), ("east", east - e_edge), ("over the head", top - t_edge)] {
                assert!(gap > 0.015 && gap < 0.03, "{path}, casing {cased:?}, {what}: the line stands {:.3} in clear, not 1/4 in", gap * 12.0);
            }
        }
    }
}

/// The house of `dressw`: a stone wainscot 3 ft high under shingles on the north wall, brick on the south, stucco and siding
/// on the other two.
fn dressed() -> (Seen, Vec<String>) {
    let mut job = Job::new("Drawn", "buildos", "test");
    let (_, walls) = four_walls(&mut job);
    for (wall, words) in [(0, "Brick veneer, red"), (1, "Fiber cement lap siding, white"), (2, "Stone veneer wainscot, 3 ft"), (2, "Cedar shingle siding"), (3, "Stucco, three coat")] {
        job.add_line(&walls[wall], words, "1", None, false).expect("a line");
    }
    (seen(&mut job, |_| ()), walls)
}

#[test]
fn a_stone_wainscot_has_its_cap() {
    let (s, walls) = dressed();
    // Its foot on the stone at 3 ft, 2 1/4 in thick, 1 1/2 in out from the outside face at 16.25 north.
    let cap: Vec<&Drawn> = s.of(&walls[2]).filter(|d| (d.lo(2) - 3.0).abs() < 1e-4 && (d.hi(2) - 3.0 - 2.25 / 12.0).abs() < 1e-4).collect();
    assert!(!cap.is_empty(), "no cap on the stone");
    let (west, east, out) = (cap.iter().map(|d| d.lo(0)).fold(f64::MAX, f64::min), cap.iter().map(|d| d.hi(0)).fold(f64::MIN, f64::max), cap.iter().map(|d| d.hi(1)).fold(f64::MIN, f64::max));
    assert!((out - 16.25 - 1.5 / 12.0).abs() < NEAR, "{out}");
    // It turns both corners with the stone: 1 1/2 in past the outside faces at -0.25 and 24.25, and 8 in back along them.
    assert!((west + 0.25 + 1.5 / 12.0).abs() < NEAR && (east - 24.25 - 1.5 / 12.0).abs() < NEAR, "{west} to {east}");
    let back = cap.iter().map(|d| d.lo(1)).fold(f64::MAX, f64::min);
    assert!((back - (16.25 - 8.0 / 12.0)).abs() < NEAR, "{back}");
}

#[test]
fn brick_and_stone_that_turn_a_corner_stop_at_it() {
    let (s, walls) = dressed();
    // The outside faces: -0.25 and 24.25 east, -0.25 and 16.25 north. The turn lies 0.015 ft proud of the wall it is on.
    for (wall, foot) in [(&walls[0], -0.25), (&walls[2], 16.25)] {
        for d in s.of(wall).filter(|d| d.hi(2) <= 3.0 + 1e-4 || d.hi(2) > 4.0) {
            let past = if foot < 0.0 { foot - d.lo(1) } else { d.hi(1) - foot };
            let side = (-0.25 - d.lo(0)).max(d.hi(0) - 24.25);
            assert!(past < NEAR + 1e-4 && side < 0.0155, "{wall}: {:.3} in past the corner one way, {:.3} in the other", past * 12.0, side * 12.0);
        }
    }
    // And the turn itself is kept (call 472): 8 in of brick on the siding wall and on the stucco wall.
    for x in [-0.25, 24.25] {
        assert!(s.of(&walls[0]).any(|d| (d.lo(0) - x).abs() < 0.02 && (d.hi(0) - x).abs() < 0.02 && (d.hi(1) - d.lo(1) - 8.0 / 12.0).abs() < 0.03), "no turn at {x}");
    }
}

/// The made-up whole house, its first floor alone: the second floor stands at 10 ft.
#[test]
fn with_one_level_in_what_rises_out_of_it_is_cut_at_its_top_and_marked() {
    let mut job = buildos_world::sample::house();
    let first = job.order.iter().filter_map(|e| job.world.get::<buildos_world::Node>(*e)).find(|n| n.name == "first floor").expect("a level").path.clone();
    let all = seen(&mut job, |_| ());
    let s = seen(&mut job, |d| d.show.storey = Some(first.clone()));
    let runs: Vec<&buildos_world::building::Placement> = s.snap().drawn.iter().filter(|p| p.storey.as_ref() == Some(&first) && (p.kind.is_segment() || p.kind == Kind::Fitting)).collect();
    let through: Vec<&&buildos_world::building::Placement> = runs.iter().filter(|p| matches!(&p.shape, Shape::Run { a, b, .. } if a[2].min(b[2]) < 10.0 - 1e-6 && a[2].max(b[2]) > 10.0 + 1e-6)).collect();
    // The supply riser to the attic and the return riser, by the plan; the hot and cold risers to the second floor.
    assert!(through.len() >= 4, "{}", through.len());
    for p in &runs {
        for d in s.of(&p.path) {
            assert!(d.hi(2) <= 10.0 + 1e-3, "{} is drawn to {} ft up, over a level that ends at 10", p.name, d.hi(2));
        }
    }
    let marks: Vec<[f64; 3]> = s.world.resource::<Drawing>().cuts.iter().flat_map(|(a, b)| [s.feet(*a), s.feet(*b)]).collect();
    for p in &through {
        let Shape::Run { a, b, .. } = &p.shape else { unreachable!() };
        let t = (10.0 - a[2]) / (b[2] - a[2]);
        let at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        assert!(marks.iter().any(|m| (m[2] - 10.0).abs() < 0.05 && (m[0] - at[0]).hypot(m[1] - at[1]) < 1.2), "{} is cut with no mark", p.name);
        // With every level in it is whole, and nothing is marked.
        assert!((all.of(&p.path).map(|d| d.hi(2)).fold(f64::MIN, f64::max) - a[2].max(b[2])).abs() < 0.05, "{}", p.name);
    }
    assert!(all.world.resource::<Drawing>().cuts.is_empty());
}

#[test]
fn seen_through_the_house_a_duct_casts_no_shadow_on_the_ground() {
    let mut job = buildos_world::sample::house();
    let casting = |s: &Seen| {
        let runs: Vec<String> = s.snap().drawn.iter().filter(|p| p.kind.is_segment() || p.kind.is_placed()).map(|p| p.path.clone()).collect();
        s.pieces.iter().filter(|d| runs.contains(&d.of) && d.casts).count()
    };
    let solid = seen(&mut job, |d| d.show.ghost = false);
    let through = seen(&mut job, |d| d.show.ghost = true);
    assert!(casting(&solid) > 50, "in the solid house, and on a wall, a run casts as any thing does");
    assert_eq!(casting(&through), 0);
}
