//! The architect's walls come in (call 461 point 1, contract 461A; the files judge's A1 and A2). The model is made up and written
//! here as the text of a small IFC4 file: eight walls 10 m long, 200 mm thick and 3 m high, a door and two windows, once with each
//! way of giving a wall's profile. Worked by hand (0.3048 m to the foot):
//!
//! * a wall's length: 10 / 0.3048 = 32.8084 ft; its thickness 200 / 25.4 = 7.8740 in;
//! * its face: 10 x 3 = 30 m2, 30 x 10.763910 = 322.917 SF;
//! * the door 0.9 x 2.1 = 1.89 m2 = 20.344 SF, so wall 1 is 302.573 SF net;
//! * a window 1.2 x 1.5 = 1.80 m2 = 19.375 SF, so walls 2 and 3 are 303.542 SF net;
//! * a cased opening 1.0 x 2.1 = 2.10 m2 = 22.604 SF.

use buildos_ifc::{import, Brought};
use buildos_world::building;
use buildos_world::editing::Entered;
use buildos_world::value::Status;
use buildos_world::*;

const HOW: Entered = Entered { status: Status::Assumed, source: "the architect's model (made up)" };

/// How the file gives a wall's profile.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drawn {
    /// IfcRectangleProfileDef: what is read today, and what the others are held to.
    Rectangle,
    /// IfcPolyline, its first corner given again at the end.
    Closed,
    /// IfcPolyline of the four corners alone.
    Open,
    /// IfcPolyline going round the other way and from another corner.
    Backwards,
    /// IfcIndexedPolyCurve with no segments given: straight through its points.
    Indexed,
    /// IfcIndexedPolyCurve with its sides given one at a time, as IfcOpenShell writes it.
    Sides,
    /// IfcIndexedPolyCurve with a point in the middle of a long side, all in one line index.
    MidPoint,
}

/// The file, a thing a line.
#[derive(Default)]
struct Text {
    lines: Vec<String>,
}

impl Text {
    fn add(&mut self, what: &str) -> usize {
        self.lines.push(format!("#{}={what};", self.lines.len() + 1));
        self.lines.len()
    }
    fn point(&mut self, p: [f64; 3]) -> usize {
        self.add(&format!("IFCCARTESIANPOINT(({:?},{:?},{:?}))", p[0], p[1], p[2]))
    }
    /// A place inside another, its x turned so many degrees on plan.
    fn place(&mut self, inside: Option<usize>, p: [f64; 3], turned: f64) -> usize {
        let (o, z) = (self.point(p), self.add("IFCDIRECTION((0.,0.,1.))"));
        let (s, c) = turned.to_radians().sin_cos();
        let x = self.add(&format!("IFCDIRECTION(({c:?},{s:?},0.))"));
        let axes = self.add(&format!("IFCAXIS2PLACEMENT3D(#{o},#{z},#{x})"));
        self.add(&format!("IFCLOCALPLACEMENT({},#{axes})", inside.map_or("$".into(), |i| format!("#{i}"))))
    }
    fn polyline(&mut self, points: &[[f64; 2]]) -> usize {
        let ids: Vec<String> = points.iter().map(|p| format!("#{}", self.add(&format!("IFCCARTESIANPOINT(({:?},{:?}))", p[0], p[1])))).collect();
        self.add(&format!("IFCPOLYLINE(({}))", ids.join(",")))
    }
    fn indexed(&mut self, points: &[[f64; 2]], segments: &str) -> usize {
        let list = points.iter().map(|p| format!("({:?},{:?})", p[0], p[1])).collect::<Vec<_>>().join(",");
        let list = self.add(&format!("IFCCARTESIANPOINTLIST2D(({list}),$)"));
        self.add(&format!("IFCINDEXEDPOLYCURVE(#{list},{segments},.F.)"))
    }
    fn closed(&mut self, curve: usize) -> usize {
        self.add(&format!("IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,$,#{curve})"))
    }
    /// A profile so long and so thick, its long sides from 0 to `long` along x and `thick` across, about the x axis.
    fn profile(&mut self, drawn: Drawn, long: f64, thick: f64) -> usize {
        let h = thick / 2.0;
        let (a, b, c, d) = ([0.0, -h], [long, -h], [long, h], [0.0, h]);
        let curve = match drawn {
            Drawn::Rectangle => {
                let o = self.add(&format!("IFCCARTESIANPOINT(({:?},0.))", long / 2.0));
                let at = self.add(&format!("IFCAXIS2PLACEMENT2D(#{o},$)"));
                return self.add(&format!("IFCRECTANGLEPROFILEDEF(.AREA.,$,#{at},{long:?},{thick:?})"));
            }
            Drawn::Closed => self.polyline(&[a, b, c, d, a]),
            Drawn::Open => self.polyline(&[a, b, c, d]),
            Drawn::Backwards => self.polyline(&[c, b, a, d, c]),
            Drawn::Indexed => self.indexed(&[a, b, c, d, a], "$"),
            Drawn::Sides => self.indexed(&[a, b, c, d], "(IFCLINEINDEX((1,2)),IFCLINEINDEX((2,3)),IFCLINEINDEX((3,4)),IFCLINEINDEX((4,1)))"),
            Drawn::MidPoint => self.indexed(&[a, [long / 2.0, -h], b, c, d], "(IFCLINEINDEX((1,2,3,4,5,1)))"),
        };
        self.closed(curve)
    }
    /// A body: a profile pushed so far, from a place inside the thing's own (its z, its x), and the shape that holds it.
    fn body(&mut self, profile: usize, depth: f64, at: [f64; 3], z: &str, x: &str) -> usize {
        let (o, z, x) = (self.point(at), self.add(&format!("IFCDIRECTION({z})")), self.add(&format!("IFCDIRECTION({x})")));
        let axes = self.add(&format!("IFCAXIS2PLACEMENT3D(#{o},#{z},#{x})"));
        let up = self.add("IFCDIRECTION((0.,0.,1.))");
        let solid = self.add(&format!("IFCEXTRUDEDAREASOLID(#{profile},#{axes},#{up},{depth:?})"));
        self.shape(solid)
    }
    fn shape(&mut self, item: usize) -> usize {
        let rep = self.add(&format!("IFCSHAPEREPRESENTATION($,'Body','SweptSolid',(#{item}))"));
        self.add(&format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{rep}))"))
    }
    fn wall(&mut self, storey_at: usize, name: &str, at: [f64; 2], turned: f64, shape: usize) -> (usize, usize) {
        let place = self.place(Some(storey_at), [at[0], at[1], 0.0], turned);
        (self.add(&format!("IFCWALL('w{name}',$,'{name}',$,$,#{place},#{shape},$,.SOLIDWALL.)")), place)
    }
    /// A hole in a wall, `from` along it, its sill so high, so wide and so tall, drawn as a rectangle on the wall's face pushed
    /// through it. What fills it is another thing's to say.
    fn hole(&mut self, wall: (usize, usize), from: f64, sill: f64, wide: f64, tall: f64, sort: &str) -> (usize, usize) {
        let place = self.place(Some(wall.1), [from, 0.0, sill], 0.0);
        let o = self.add(&format!("IFCCARTESIANPOINT(({:?},{:?}))", wide / 2.0, tall / 2.0));
        let at = self.add(&format!("IFCAXIS2PLACEMENT2D(#{o},$)"));
        let profile = self.add(&format!("IFCRECTANGLEPROFILEDEF(.AREA.,$,#{at},{wide:?},{tall:?})"));
        // Its own x along the wall and its own y up, so it is pushed across the wall: from 200 one side to 200 the other.
        let shape = self.body(profile, 400.0, [0.0, 200.0, 0.0], "(0.,-1.,0.)", "(1.,0.,0.)");
        let hole = self.add(&format!("IFCOPENINGELEMENT('h{}',$,'Hole',$,$,#{place},#{shape},$,.{sort}.)", self.lines.len()));
        self.add(&format!("IFCRELVOIDSELEMENT('v{}',$,$,$,#{},#{hole})", self.lines.len(), wall.0));
        (hole, place)
    }
    fn filled(&mut self, wall: (usize, usize), class: &str, name: &str, from: f64, sill: f64, wide: f64, tall: f64) {
        let (hole, place) = self.hole(wall, from, sill, wide, tall, "OPENING");
        let at = self.place(Some(place), [0.0; 3], 0.0);
        let filling = self.add(&format!("{class}('{name}',$,'{name}',$,$,#{at},$,$,{tall:?},{wide:?},$,$,$)"));
        self.add(&format!("IFCRELFILLSELEMENT('f{name}',$,$,$,#{hole},#{filling})"));
    }
    fn done(self) -> Vec<u8> {
        format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n", self.lines.join("\n")).into_bytes()
    }
}

/// The start of a model in millimeters: its one level, and where the level is placed.
fn started() -> (Text, usize) {
    let mut t = Text::default();
    let mm = t.add("IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.)");
    let units = t.add(&format!("IFCUNITASSIGNMENT((#{mm}))"));
    t.add(&format!("IFCPROJECT('p',$,'Made up',$,$,$,$,$,#{units})"));
    let at = t.place(None, [0.0; 3], 0.0);
    t.add(&format!("IFCBUILDINGSTOREY('s',$,'Ground',$,$,#{at},$,$,.ELEMENT.,0.)"));
    (t, at)
}

/// Eight walls, a door in the first and a window in each of the next two: four along x, three along y and one at 30 degrees.
fn eight(drawn: Drawn) -> (Text, Vec<(usize, usize)>) {
    let (mut t, at) = started();
    let places = [([0.0, 0.0], 0.0), ([0.0, 5000.0], 0.0), ([0.0, 10000.0], 0.0), ([0.0, 15000.0], 0.0), ([20000.0, 0.0], 90.0), ([25000.0, 0.0], 90.0), ([30000.0, 0.0], 90.0), ([40000.0, 0.0], 30.0)];
    let walls: Vec<(usize, usize)> = places
        .iter()
        .enumerate()
        .map(|(i, (p, turned))| {
            let profile = t.profile(drawn, 10000.0, 200.0);
            let shape = t.body(profile, 3000.0, [0.0; 3], "(0.,0.,1.)", "(1.,0.,0.)");
            t.wall(at, &format!("W{}", i + 1), *p, *turned, shape)
        })
        .collect();
    t.filled(walls[0], "IFCDOOR", "D1", 2000.0, 0.0, 900.0, 2100.0);
    t.filled(walls[1], "IFCWINDOW", "N1", 4000.0, 900.0, 1200.0, 1500.0);
    t.filled(walls[2], "IFCWINDOW", "N2", 4000.0, 900.0, 1200.0, 1500.0);
    (t, walls)
}

fn brought(text: Text) -> (Job, Brought) {
    let mut job = Job::new("brought in (not a real job)", "test", "test");
    let b = import(&mut job, &text.done(), "eight.ifc", HOW).unwrap();
    job.derive();
    (job, b)
}

type WallRead = (String, [[f64; 2]; 2], [f64; 4], String);

/// Each wall by its name: its line, its length, height, thickness and net area, and its line's source.
fn walls_of(job: &mut Job) -> Vec<WallRead> {
    let mut q = job.world.query::<(&Node, &building::Wall, &Measure)>();
    let mut all: Vec<_> = q
        .iter(&job.world)
        .map(|(n, w, m)| {
            let fig = |name: &str| m.0[name].value.unwrap_or(f64::NAN);
            (n.name.clone(), w.line_ft().unwrap(), [fig("plan_length"), fig("height"), fig("thickness"), fig("net_area")], w.line.source.clone())
        })
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

fn openings_of(job: &mut Job) -> Vec<(String, f64, f64)> {
    let mut q = job.world.query::<(&Node, &building::Opening)>();
    let mut all: Vec<_> = q.iter(&job.world).map(|(n, o)| (n.name.clone(), o.offset.feet().unwrap(), o.sill.feet().unwrap())).collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

fn near(a: f64, b: f64, by: f64) -> bool {
    (a - b).abs() <= by
}

const FACE: f64 = 322.917;

#[test]
fn eight_walls_come_in_the_same_by_every_way_a_rectangle_is_drawn() {
    let (mut held, _) = brought(eight(Drawn::Rectangle).0);
    let (held_walls, held_openings) = (walls_of(&mut held), openings_of(&mut held));
    for drawn in [Drawn::Rectangle, Drawn::Closed, Drawn::Open, Drawn::Backwards, Drawn::Indexed, Drawn::Sides, Drawn::MidPoint] {
        let (mut job, b) = brought(eight(drawn).0);
        assert_eq!((b.made.get("walls"), b.made.get("doors"), b.made.get("windows")), (Some(&8), Some(&1), Some(&2)), "{drawn:?}: {:?}", b.left_out);
        assert!(b.left_out.is_empty(), "{drawn:?}: {:?}", b.left_out);
        let walls = walls_of(&mut job);
        let nets = [FACE - 20.344, FACE - 19.375, FACE - 19.375, FACE, FACE, FACE, FACE, FACE];
        for ((w, net), h) in walls.iter().zip(nets).zip(&held_walls) {
            let [length, height, thick, got] = w.2;
            assert!(near(length, 32.8084, 0.0002) && near(height, 9.8425, 0.0002) && near(thick, 7.8740 / 12.0, 0.0001) && near(got, net, 0.01), "{drawn:?}: {w:?} against {net}");
            // The very line, end for end, that the rectangle's own profile gives: which end is first says which side is out.
            assert_eq!((&w.0, w.1, w.2), (&h.0, h.1, h.2), "{drawn:?}");
        }
        assert_eq!(openings_of(&mut job), held_openings, "{drawn:?}");
    }
}

/// One wall whose profile is these corners, brought in: whether it came, or the reason it did not.
fn one(profile: impl Fn(&mut Text) -> usize) -> Result<[f64; 4], String> {
    let (mut t, at) = started();
    let profile = profile(&mut t);
    let shape = t.body(profile, 3000.0, [0.0; 3], "(0.,0.,1.)", "(1.,0.,0.)");
    t.wall(at, "W", [0.0, 0.0], 0.0, shape);
    one_of_it(t)
}

fn one_of_it(t: Text) -> Result<[f64; 4], String> {
    // A model with nothing but a wall that is not read is refused whole, with the same reason: "... be brought in: 1 wall (reason)".
    let mut job = Job::new("brought in (not a real job)", "test", "test");
    let b = match import(&mut job, &t.done(), "one.ifc", HOW) {
        Ok(b) => b,
        Err(why) => return Err(why.split_once("could be brought in: ").map(|(_, w)| w.trim_end_matches(')').replacen(" (", ": ", 1)).unwrap_or(why)),
    };
    job.derive();
    match walls_of(&mut job).first() {
        Some(w) => Ok(w.2),
        None => Err(b.left_out.iter().map(|(c, n, why)| format!("{n} {c}: {why}")).collect::<Vec<_>>().join("; ")),
    }
}

#[test]
fn a_profile_drawn_at_an_angle_or_to_the_millimeter_is_still_its_rectangle() {
    // 10 m by 200 mm turned 30 degrees in its own profile, each corner rounded to the millimeter as an export writes it.
    let (s, c) = 30f64.to_radians().sin_cos();
    let turned: Vec<[f64; 2]> = [[0.0, -100.0], [10000.0, -100.0], [10000.0, 100.0], [0.0, 100.0]].iter().map(|p| [(p[0] * c - p[1] * s).round(), (p[0] * s + p[1] * c).round()]).collect();
    let got = one(|t| {
        let curve = t.indexed(&turned, "$");
        t.closed(curve)
    })
    .unwrap();
    assert!(near(got[0], 32.8084, 0.004) && near(got[2], 7.8740 / 12.0, 0.004), "{got:?}");
    // A sheet membrane 1 mm thick is thinner than the slack given to rounding, and is still so thick.
    let got = one(|t| t.profile(Drawn::Closed, 10000.0, 1.0)).unwrap();
    assert!(near(got[2] * 304.8, 1.0, 0.02), "{got:?}");
}

#[test]
fn what_is_not_a_rectangle_is_refused_by_what_it_is() {
    let outline = |points: &'static [[f64; 2]]| {
        one(move |t| {
            let curve = t.polyline(points);
            t.closed(curve)
        })
        .unwrap_err()
    };
    // An L: six corners. A wall with one end cut on a miter: four, not square. Its end tapered by 14 mm: not a rectangle either.
    assert_eq!(outline(&[[0.0, 0.0], [5000.0, 0.0], [5000.0, 200.0], [200.0, 200.0], [200.0, 3000.0], [0.0, 3000.0]]), "1 wall: its profile has 6 corners, not the 4 of a rectangle");
    assert_eq!(outline(&[[0.0, 0.0], [5000.0, 0.0], [4800.0, 200.0], [0.0, 200.0]]), "1 wall: its profile has 4 corners and they are not square");
    assert_eq!(outline(&[[0.0, 0.0], [5000.0, 0.0], [5000.0, 214.0], [0.0, 200.0]]), "1 wall: its profile has 4 corners and they are not square");
    // The same four corners crossed over.
    assert_eq!(outline(&[[0.0, 0.0], [5000.0, 200.0], [5000.0, 0.0], [0.0, 200.0]]), "1 wall: its profile has 4 corners and they are not square");
    // A curved wall drawn in short flats: 11 points a side on a 5 m rise in 10 m. No side of it is dropped as straight.
    let arc = one(|t| {
        let mut points: Vec<[f64; 2]> = (0..=10).map(|i| (std::f64::consts::PI * i as f64 / 10.0).sin_cos()).map(|(s, c)| [5000.0 * c, 5000.0 * s]).collect();
        points.extend((0..=10).rev().map(|i| (std::f64::consts::PI * i as f64 / 10.0).sin_cos()).map(|(s, c)| [4800.0 * c, 4800.0 * s]));
        let curve = t.polyline(&points);
        t.closed(curve)
    });
    assert_eq!(arc.unwrap_err(), "1 wall: its profile has 22 corners, not the 4 of a rectangle");
}

#[test]
fn a_shallow_curve_drawn_in_many_flats_is_not_taken_for_a_straight_wall() {
    // 10 m long and bowed 20 mm at its middle, a point every 100 mm: each point is a hair off the line of its neighbors, and the
    // wall all the same is not straight.
    let bow = |x: f64| 20.0 * (1.0 - ((x - 5000.0) / 5000.0).powi(2));
    let why = one(|t| {
        let mut points: Vec<[f64; 2]> = (0..=100).map(|i| i as f64 * 100.0).map(|x| [x, bow(x)]).collect();
        points.extend((0..=100).rev().map(|i| i as f64 * 100.0).map(|x| [x, bow(x) + 200.0]));
        let curve = t.polyline(&points);
        t.closed(curve)
    })
    .unwrap_err();
    assert_eq!(why, "1 wall: its profile has 202 corners, not the 4 of a rectangle");
}

#[test]
fn a_refused_body_says_what_was_found() {
    // A side that is an arc.
    let why = one(|t| {
        let curve = t.indexed(&[[0.0, 0.0], [5000.0, 0.0], [5100.0, 100.0], [5000.0, 200.0], [0.0, 200.0]], "(IFCLINEINDEX((1,2)),IFCARCINDEX((2,3,4)),IFCLINEINDEX((4,5,1)))");
        t.closed(curve)
    })
    .unwrap_err();
    assert_eq!(why, "1 wall: its profile has a curved side");
    // A round post drawn as a wall.
    let why = one(|t| {
        let o = t.add("IFCCARTESIANPOINT((0.,0.))");
        let at = t.add(&format!("IFCAXIS2PLACEMENT2D(#{o},$)"));
        t.add(&format!("IFCCIRCLEPROFILEDEF(.AREA.,$,#{at},150.)"))
    })
    .unwrap_err();
    assert_eq!(why, "1 wall: its profile is round");
    // A profile that names a thing the file does not hold.
    let why = one(|t| t.closed(90001)).unwrap_err();
    assert_eq!(why, "1 wall: its profile names #90001, which is not in the file");
    // Bodies that are not a profile pushed: a mesh, one cut by another, and none.
    let body = |item: &str| {
        let (mut t, at) = started();
        let item = t.add(item);
        let shape = t.shape(item);
        t.wall(at, "W", [0.0, 0.0], 0.0, shape);
        one_of_it(t).unwrap_err()
    };
    assert_eq!(body("IFCFACETEDBREP($)"), "1 wall: its body is a mesh");
    assert_eq!(body("IFCBOOLEANCLIPPINGRESULT(.DIFFERENCE.,$,$)"), "1 wall: its body is cut by another shape");
    let (mut t, at) = started();
    let place = t.place(Some(at), [0.0; 3], 0.0);
    t.add(&format!("IFCWALL('w',$,'W',$,$,#{place},$,$,.SOLIDWALL.)"));
    assert_eq!(one_of_it(t).unwrap_err(), "1 wall: the model gives it no body");
    // A wall drawn on its face and pushed across: a rectangle, and not one on plan.
    let (mut t, at) = started();
    let profile = t.profile(Drawn::Closed, 10000.0, 3000.0);
    let shape = t.body(profile, 200.0, [0.0; 3], "(0.,-1.,0.)", "(1.,0.,0.)");
    t.wall(at, "W", [0.0, 0.0], 0.0, shape);
    assert_eq!(one_of_it(t).unwrap_err(), "1 wall: its body is pushed sideways, not straight up");
}

#[test]
fn a_beam_and_a_floor_drawn_the_same_way_come_in() {
    // A beam 100 by 300, 4 m long, its section a rectangle drawn point by point; a floor of six corners, an L, by indexed points:
    // 6 x 4 less 3 x 2 = 18 m2, 193.750 SF.
    let (mut t, at) = started();
    let curve = t.indexed(&[[-50.0, -150.0], [50.0, -150.0], [50.0, 150.0], [-50.0, 150.0]], "$");
    let section = t.closed(curve);
    let shape = t.body(section, 4000.0, [0.0, 0.0, 2500.0], "(1.,0.,0.)", "(0.,1.,0.)");
    let place = t.place(Some(at), [0.0; 3], 0.0);
    t.add(&format!("IFCBEAM('b',$,'B1',$,$,#{place},#{shape},$,.BEAM.)"));
    let curve = t.indexed(&[[0.0, 0.0], [6000.0, 0.0], [6000.0, 2000.0], [3000.0, 2000.0], [3000.0, 4000.0], [0.0, 4000.0]], "$");
    let outline = t.closed(curve);
    let shape = t.body(outline, 200.0, [0.0, 0.0, -200.0], "(0.,0.,1.)", "(1.,0.,0.)");
    let place = t.place(Some(at), [0.0; 3], 0.0);
    t.add(&format!("IFCSLAB('f',$,'F1',$,$,#{place},#{shape},$,.FLOOR.)"));
    let (mut job, b) = brought(t);
    assert_eq!((b.made.get("beams"), b.made.get("floors")), (Some(&1), Some(&1)), "{:?}", b.left_out);
    let mut q = job.world.query::<(&Kind, &Measure)>();
    let area = q.iter(&job.world).find(|(k, _)| **k == Kind::Floor).and_then(|(_, m)| m.0["plan_area"].value).unwrap();
    assert!(near(area, 193.750, 0.01), "{area}");
    let length = q.iter(&job.world).find(|(k, _)| **k == Kind::Beam).and_then(|(_, m)| m.0["length"].value).unwrap();
    assert!(near(length, 4.0 / 0.3048, 0.001), "{length}");
}

#[test]
fn an_opening_with_nothing_in_it_is_said_by_what_its_wall_is_over() {
    // Wall 1 has the door and a cased opening 1.0 by 2.1 m; wall 4 two of them; wall 5 a recess, which is not through the wall;
    // wall 8, at 30 degrees, one 1 m by 4 m from the floor, which the 3 m wall is over by 3 m2 of, 32.292 SF.
    let (mut t, walls) = eight(Drawn::Sides);
    t.hole(walls[0], 6000.0, 0.0, 1000.0, 2100.0, "OPENING");
    t.hole(walls[3], 2000.0, 0.0, 1000.0, 2100.0, "OPENING");
    t.hole(walls[3], 6000.0, 0.0, 1000.0, 2100.0, "OPENING");
    t.hole(walls[4], 6000.0, 0.0, 1000.0, 2100.0, "RECESS");
    t.hole(walls[7], 6000.0, 0.0, 1000.0, 4000.0, "OPENING");
    let (mut job, b) = brought(t);
    let said = b.left_out_said();
    let has = |line: &str| assert!(said.iter().any(|l| l == line), "not said: {line}\n{said:#?}");
    assert_eq!(b.made.get("openings"), Some(&3), "{:?}", b.made);
    assert!(!said.iter().any(|l| l.contains("\"W1\"") || l.contains("\"W4\"")), "{said:#?}");
    has("1 opening: a recess in \"W5\", not through it: the wall's net area is not changed by it");
    has("1 opening: no door or window in it, and it is not cut here: the net area of \"W8\" is over by 32.29 SF");
    assert_eq!(b.made.get("doors"), Some(&1), "a cased opening is no door");
    assert!(b.notes.iter().any(|n| n.starts_with("1 wall has an opening in the model with no door or window in it")), "{:?}", b.notes);
    // Net by hand: wall 1, 302.573 less the opening's 22.604; wall 4, 322.917 less two, 45.208. Wall 8's is still over.
    let walls = walls_of(&mut job);
    assert!(near(walls[0].2[3], 279.969, 0.01), "{:?}", walls[0]);
    assert!(near(walls[3].2[3], 277.709, 0.01), "{:?}", walls[3]);
    assert!(walls[7].3.ends_with("; an opening in it in the model is not cut here: its net area is over by 32.29 SF"), "{}", walls[7].3);
    assert!([0, 1, 3, 4].iter().all(|i| !walls[*i].3.contains("not cut here")), "{walls:?}");
}

#[test]
fn an_opening_whose_shape_is_not_read_says_so_and_guesses_no_area() {
    let (mut t, walls) = eight(Drawn::Rectangle);
    let place = t.place(Some(walls[3].1), [2000.0, 0.0, 0.0], 0.0);
    let mesh = t.add("IFCFACETEDBREP($)");
    let shape = t.shape(mesh);
    let hole = t.add(&format!("IFCOPENINGELEMENT('h',$,'Hole',$,$,#{place},#{shape},$,.OPENING.)"));
    t.add(&format!("IFCRELVOIDSELEMENT('v',$,$,$,#{},#{hole})", walls[3].0));
    let (mut job, b) = brought(t);
    let said = b.left_out_said();
    assert!(said.iter().any(|l| l == "1 opening: no door or window in it, and it is not cut here: the net area of \"W4\" is over by an area not known (its body is a mesh)"), "{said:#?}");
    let walls = walls_of(&mut job);
    assert!(walls[3].3.ends_with("; an opening in it in the model is not cut here: its net area is over by an area not known"), "{}", walls[3].3);
}

/// The net figure of a wall by name: its value, its status and what is said of it.
fn net_of(job: &mut Job, name: &str) -> (f64, Status, String) {
    let mut q = job.world.query::<(&Node, &building::Wall, &Measure)>();
    let d = q.iter(&job.world).find(|(n, ..)| n.name == name).map(|(_, _, m)| m.0["net_area"].clone()).unwrap();
    (d.value.unwrap(), d.status, d.note)
}

#[test]
fn a_hole_left_uncut_is_said_on_the_walls_own_figures() {
    // Wall 2 has a 1 x 4 m hole from the floor, over the 3 m wall: not cut. Wall 6 a window with no size given: not brought in.
    let (mut t, walls) = eight(Drawn::Rectangle);
    t.hole(walls[1], 1000.0, 0.0, 1000.0, 4000.0, "OPENING");
    let (hole, place) = t.hole(walls[5], 4000.0, 900.0, 1200.0, 1500.0, "OPENING");
    let at = t.place(Some(place), [0.0; 3], 0.0);
    let n = t.add(&format!("IFCWINDOW('n9',$,'N9',$,$,#{at},$,$,$,$,$,$,$)"));
    t.add(&format!("IFCRELFILLSELEMENT('f9',$,$,$,#{hole},#{n})"));
    let (mut job, b) = brought(t);
    let said = b.left_out_said();
    assert!(said.iter().any(|l| l == "1 window: the model does not give its width and its height"), "{said:#?}");
    let (net, status, note) = net_of(&mut job, "W6");
    assert!(near(net, 322.917, 0.01), "{net}");
    assert_eq!((status, note.as_str()), (Status::Assumed, "an opening in it in the model is not cut here: its net area is over by 19.38 SF"));
    let (_, status, note) = net_of(&mut job, "W2");
    assert_eq!((status, note.as_str()), (Status::Assumed, "an opening in it in the model is not cut here: its net area is over by 32.29 SF"));
}

#[test]
fn an_opening_goes_out_with_nothing_in_it_and_comes_back() {
    let (mut t, walls) = eight(Drawn::Rectangle);
    t.hole(walls[3], 2000.0, 0.0, 1000.0, 2100.0, "OPENING");
    t.hole(walls[3], 6000.0, 0.0, 1000.0, 2100.0, "OPENING");
    let (mut job, b) = brought(t);
    assert_eq!((b.made.get("openings"), b.made.get("doors"), b.made.get("windows")), (Some(&2), Some(&1), Some(&2)), "{:?}", b.left_out);
    let out = buildos_ifc::write::export(&mut job, "out.ifc", "2000-01-01T00:00:00").unwrap();
    let text = out.text.clone();
    let count = |class: &str| text.lines().filter(|l| l.contains(&format!("={class}("))).count();
    assert_eq!((count("IFCOPENINGELEMENT"), count("IFCRELFILLSELEMENT"), count("IFCDOOR"), count("IFCWINDOW")), (5, 3, 1, 2));
    let mut back = Job::new("back (not a real job)", "test", "test");
    let b = import(&mut back, out.text.as_bytes(), "out.ifc", HOW).unwrap();
    back.derive();
    assert_eq!((b.made.get("openings"), b.made.get("doors"), b.made.get("windows")), (Some(&2), Some(&1), Some(&2)), "{:?}", b.left_out);
    assert!(near(net_of(&mut back, "W4").0, 277.709, 0.01));
}

#[test]
fn a_walls_axis_drawn_as_an_indexed_polycurve_is_read_as_a_polyline_is() {
    // A body 10 m long whose axis is 9 m, its middle half a meter in from each end: the axis is the wall, 29.528 ft.
    for indexed in [false, true] {
        let (mut t, at) = started();
        let profile = t.profile(Drawn::Rectangle, 10000.0, 200.0);
        let body = t.body(profile, 3000.0, [0.0; 3], "(0.,0.,1.)", "(1.,0.,0.)");
        let line = if indexed { t.indexed(&[[500.0, 0.0], [9500.0, 0.0]], "$") } else { t.polyline(&[[500.0, 0.0], [9500.0, 0.0]]) };
        let axis = t.add(&format!("IFCSHAPEREPRESENTATION($,'Axis','Curve2D',(#{line}))"));
        // `shape` adds the body's representation and then the shape that holds it: the representation is the one before.
        let shape = t.add(&format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{axis},#{}))", body - 1));
        t.wall(at, "W", [0.0, 0.0], 0.0, shape);
        let (mut job, b) = brought(t);
        assert_eq!(b.made.get("walls"), Some(&1), "{:?}", b.left_out);
        assert!(near(walls_of(&mut job)[0].2[0], 9.0 / 0.3048, 0.001), "indexed {indexed}: {:?}", walls_of(&mut job)[0]);
    }
}
