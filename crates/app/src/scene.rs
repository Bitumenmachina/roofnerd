//! The building in space, lit as a place (call 68): a sun that casts shadows and a sky
//! that lights what the sun does not reach, physically based surfaces, a ground with a
//! grid under a soft sky and horizon, and a camera that eases instead of jumping. No
//! grass, trees or scenery.
//!
//! Everything drawn is an element of the job, placed by `buildos-world`: walls with their
//! openings cut, floors, the roof's planes and lines, ducts, pipes, conduit and cable at
//! their own size along their own centre lines, equipment and fixtures. A click on any of
//! it selects that element. The ground is the only thing here that is not
//! in the job; on a job with no walls a fascia and a wall are still drawn under the roof's
//! edge, for the eye only.

use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::ScalingMode;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster};
use bevy::mesh::Indices;
use bevy::pbr::ScreenSpaceAmbientOcclusion;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use bevy::window::PrimaryWindow;

use crate::dress;
use crate::model::{to_view, Doc, Snapshot, Tone};
use crate::theme;
use buildos_world::finish::Outside;
use buildos_world::building::hand::Opens;
use buildos_world::building::Shape;
use buildos_world::trim::{Piece, PieceKind};
use buildos_world::{Discipline, Kind};

/// The main window's layout: a bar along the top, a panel down each side, the build bar
/// over a line of status along the bottom. The model shows in what is left.
pub const TOP_H: f32 = 44.0;
pub const STATUS_H: f32 = 26.0;
pub const LEFT_W: f32 = 252.0;
pub const RIGHT_W: f32 = 320.0;
/// How much of a scan's cut shows over the plan paper: light, so a traced wall reads over it (call 193, G).
pub const SCAN_CUT_ALPHA: f32 = 0.35;
/// How deep the roof's own edge is, in feet: the roof is not a sheet of paper (call 193, A). It is the roof, drawn as the
/// roof, and is not fascia: a fascia board is drawn only where a line prices one (`trim::lay`). For the eye only.
const ROOF_EDGE_FT: f32 = 0.7;
/// The 3D view's angle of view, top to bottom, in radians: 40 degrees.
pub(crate) const LENS: f32 = 0.698_131_7;
/// The angle of view on foot: 68 degrees.
const WALK_LENS: f32 = 1.186_823_9;
/// Eye height on foot, in feet.
pub const EYE_FT: f32 = 5.5;
/// A run thinner than this is also drawn as a line, so it can be seen from far off.
pub const THIN_FT: f32 = 0.17;

#[derive(Component)]
pub struct SceneMesh;
#[derive(Component)]
pub struct MainCamera;
#[derive(Component)]
pub struct Ground;
/// The light that casts the shadows. On plan it casts none.
#[derive(Component)]
pub struct KeyLight;
/// The sun as it is seen in the sky: a small bright disc where the light comes from.
#[derive(Component)]
pub struct SunDisc;

/// Where the site is, north of the equator, in degrees, for a sun study. A job holds no
/// site yet, so the sun is worked for a middle latitude and the card says so.
pub const SITE_LATITUDE: f32 = 40.0;

/// Where the sun is: the way to it in the view's own axes (east is x, north is against z,
/// up is y) and how high it stands above the horizon, in degrees. Plan north is up the
/// plan. The standard sun position: the day's declination from the month (the middle of
/// it), the hour angle from the hour, and the height and the bearing from those and the
/// latitude. `hour` is sun time: the sun is due south at 12.
pub fn sun_at(hour: u32, month: u32) -> (Vec3, f32) {
    let rad = std::f32::consts::PI / 180.0;
    const DAYS_BEFORE: [f32; 12] = [0.0, 31.0, 59.0, 90.0, 120.0, 151.0, 181.0, 212.0, 243.0, 273.0, 304.0, 334.0];
    let day = DAYS_BEFORE[(month.clamp(1, 12) - 1) as usize] + 15.0;
    let declination = 23.44 * rad * (2.0 * std::f32::consts::PI * (284.0 + day) / 365.0).sin();
    let hour_angle = (hour as f32 - 12.0) * 15.0 * rad;
    let latitude = SITE_LATITUDE * rad;
    let up = (latitude.sin() * declination.sin() + latitude.cos() * declination.cos() * hour_angle.cos()).clamp(-1.0, 1.0);
    let height = up.asin();
    // The bearing from north, turning east: due east in the morning, west in the afternoon.
    let toward = ((declination.sin() - up * latitude.sin()) / (height.cos() * latitude.cos()).max(1e-4)).clamp(-1.0, 1.0).acos();
    let bearing = if hour_angle <= 0.0 { toward } else { 2.0 * std::f32::consts::PI - toward };
    let level = height.cos();
    (Vec3::new(bearing.sin() * level, up, -bearing.cos() * level), height / rad)
}

/// Whether the full picture is drawn (ambient occlusion, edges steadied over several
/// frames) or the plain one. The plain one is for a machine with no graphics card; ask
/// for it with BUILDOS_GRAPHICS=plain. The light and the ground are the same in both.
#[derive(Resource, Clone, Copy)]
pub struct Graphics {
    pub full: bool,
}

/// Where the camera is going, and where it is now. Every frame it moves part of the way,
/// so a change of view is a movement, not a cut.
#[derive(Resource)]
pub struct Orbit {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub now: (Vec3, f32, f32, f32),
    /// Where F brings the view back to.
    pub home: (Vec3, f32),
    /// The tilt the person chose: coming back out, the view rights itself no further than this (call 218, point 3).
    pub wish: f32,
    /// A flight in the air: the view is carried from one pose to another and a hand takes it over (point 6).
    pub flight: Option<crate::nav::Flight>,
    /// When the north arrow was last clicked (real seconds), for telling a double-click.
    pub arrow_click: f32,
    /// The window's height and the lettering's scale, kept by `track_view`: what a fit to the free part of the window needs (call 248, point 5).
    pub view_h: f32,
    pub k: f32,
    /// What the view was framing before the glass was allowed for: the middle of the job (or of the sheet under it), for the plan to centre on.
    pub fit_centre: Vec3,
    /// What the view was carried over by for the plan (the house brought to the free middle, the card of fields made room for): taken back when
    /// the plan is left, so that going to the plan and back does not move the 3D view (call 255: what is asked changes only what is asked).
    pub plan_delta: Vec3,
    /// On a small window the plan is fitted to its room, nearer or farther than the 3D view was (`small_fit`): the view as it was, and the plan's as it
    /// was set. Leaving the plan gives the 3D view back as it was, where the plan has not been moved by hand.
    pub before_plan: Option<(crate::nav::Pose, crate::nav::Pose)>,
}

pub const HOME_YAW: f32 = -0.66;
pub const HOME_PITCH: f32 = 0.27;

impl Orbit {
    pub fn new() -> Orbit {
        Orbit { target: Vec3::ZERO, yaw: HOME_YAW, pitch: HOME_PITCH, distance: 120.0, now: (Vec3::ZERO, HOME_YAW, HOME_PITCH, 120.0), home: (Vec3::ZERO, 120.0), wish: HOME_PITCH, flight: None, arrow_click: -10.0, view_h: 960.0, k: 1.0, fit_centre: Vec3::ZERO, plan_delta: Vec3::ZERO, before_plan: None }
    }
    /// Where the view is going, as a pose.
    pub fn pose(&self) -> crate::nav::Pose {
        crate::nav::Pose { target: self.target, yaw: self.yaw, pitch: self.pitch, distance: self.distance }
    }
    /// Where the view is now, as a pose.
    pub fn pose_now(&self) -> crate::nav::Pose {
        crate::nav::Pose { target: self.now.0, yaw: self.now.1, pitch: self.now.2, distance: self.now.3 }
    }
    /// Fly to a pose: timed by how far it goes, eased in and out (call 218, point 6). A hand takes it over.
    pub fn fly(&mut self, to: crate::nav::Pose) {
        // The goals stay where they are until the flight has carried the view: set to the end at once, the ease in `place_camera`
        // would run the view a quarter of the way on the first frame, and the flight would then take it back.
        self.flight = Some(crate::nav::Flight::new(self.pose_now(), to));
        self.wish = to.pitch;
    }
    /// Fly to a thing and end with it in the middle of the free part of the window: the glass stands at the edges, the panel for the thing at
    /// the right (call 248, point 5). The middle of the view stays the middle of the window (the pointer's ray, the wheel and a drag all
    /// rest on that); it is the pose that is carried over by what the glass takes.
    pub fn fly_to_thing(&mut self, to: crate::nav::Pose, plan: bool, off: Vec2) {
        self.fly(shift_pose(to, off, self.view_h, plan));
    }
    /// The home, as a pose: what F gives back, from the side the job is first seen from.
    pub fn pose_home(&self) -> crate::nav::Pose {
        crate::nav::Pose { target: self.home.0, yaw: HOME_YAW, pitch: HOME_PITCH, distance: self.home.1 }
    }
    /// The view set to a plan fitted to its room, with the 3D view it is to give back (`small_fit`).
    pub fn set_plan(&mut self, before: crate::nav::Pose, plan: crate::nav::Pose) {
        self.target = plan.target;
        self.distance = plan.distance;
        self.plan_delta = Vec3::ZERO;
        self.before_plan = Some((before, plan));
    }
    /// Leaving a plan fitted to its room: the 3D view as it was, where the plan stands as it was set (or is on its way there); where a hand has moved
    /// it, the place it was moved to, carried back by what the plan was carried over by. False where the plan was not so fitted.
    pub fn leave_plan(&mut self, on_foot: bool) -> bool {
        let Some((before, plan)) = self.before_plan.take() else { return false };
        // Gone on foot, the eye is already where the walk begins.
        if on_foot {
            return true;
        }
        let at = self.flight.map_or(self.pose(), |f| f.to);
        if at.target.distance(plan.target) < 0.05 && (at.distance - plan.distance).abs() < 0.05 {
            self.flight = None;
            self.target = before.target;
            self.distance = before.distance;
        } else {
            self.target += (before.target - plan.target).with_y(0.0);
        }
        true
    }
    pub fn go_home(&mut self) {
        self.target = self.home.0;
        self.distance = self.home.1;
        self.yaw = HOME_YAW;
        self.pitch = HOME_PITCH;
    }
}

/// One surface of one element, so it can be lit up when it is pointed at or selected.
pub struct Surface {
    pub path: String,
    pub system: Option<String>,
    pub handle: Handle<StandardMaterial>,
    pub colour: Color,
    /// The light a surface carries of its own (existing work in its pattern, washed pale):
    /// kept when it is pointed at or selected.
    pub lift: LinearRgba,
}

/// On plan the view is this much of the camera's distance tall, in feet.
pub const PLAN_HEIGHT: f32 = 0.62;

/// What is drawn as lines every frame, in view coordinates.
#[derive(Resource, Default)]
pub struct Drawing {
    /// Where a run is cut at the top of the last level on show: the mark on each cut (contract 490D, point 8).
    pub cuts: Vec<(Vec3, Vec3)>,
    /// The roof's lines: ends, colour, and whether it is drawn broken (no length).
    pub lines: Vec<(Vec3, Vec3, Color, bool)>,
    /// The dashes of what is drawn broken in 3D where it stands, hidden by what is in front of it: the edges of a wall that comes
    /// down, and the line of a run with no size (contract 495K, point 4). `lines` shows a little through what it lies on, and
    /// the house in front of such a wall then read as marked.
    pub behind: Vec<(Vec3, Vec3, Color)>,
    /// The roof's eaves, rakes, hips, valleys and ridges in their takeoff colours.
    /// Drawn over a roof that is dressed in what is priced on it only on plan or
    /// while something of the roof is selected (call 96).
    pub roof_lines: Vec<(Vec3, Vec3, Color)>,
    /// Every roof plane on show is dressed, and the finishes are on show as they are.
    pub roof_dressed: bool,
    /// The centre lines of thin runs, and of runs with no size (drawn broken).
    pub runs: Vec<(Vec3, Vec3, Color, bool)>,
    /// Each room line's two ends: drawn dashed, in dark blue, over what it lies on.
    pub room_lines: Vec<(Vec3, Vec3)>,
    /// Each element's outline, by path: drawn when it is selected.
    pub frames: Vec<(String, Vec<(Vec3, Vec3)>)>,
    pub surfaces: Vec<Surface>,
    /// The outlines of what is drawn as glass, by path, so the building keeps its shape.
    pub ghosts: Vec<String>,
    /// The fittings, by path. When a system is picked out its runs are drawn over in its
    /// colour; an elbow's twelve edges drawn over at that size are a blot, so they are not.
    pub fittings: Vec<String>,
    /// Each door and window as a plan draws it: what it is, and the four corners of its
    /// span through the wall, just over the wall's top.
    pub openings: Vec<(String, Kind, [Vec3; 4])>,
    /// How each door, and each opening with no door, is drawn on a plan, by path (contract 485O).
    pub on_plan: std::collections::HashMap<String, PlanOpening>,
    /// Each wall as a plan draws it: the four corners of its top.
    pub walls: Vec<[Vec3; 4]>,
    /// The ink of those walls, joined at their corners into one outline (`joined`).
    pub wall_ink: Vec<(Vec3, Vec3)>,
    /// How far from the middle the ground's grid reaches, in feet.
    pub reach: f32,
    /// What was on show, and whether it was a plan, when this was drawn: what is listed above is the picture only while it is what is on show now.
    pub drawn_for: Option<(crate::model::Show, bool)>,
    /// The job's geometry it was drawn for (a thing placed since is not in it yet).
    pub drawn_geometry: u64,
}

/// The few solids everything round or square is made of.
#[derive(Resource)]
pub struct Solids {
    cube: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    ball: Handle<Mesh>,
}

/// The sky's dome.
#[derive(Component)]
pub struct Sky;

/// The sky's light, kept so that the small picture behind the frosted panels is lit as
/// the window is.
#[derive(Resource, Clone)]
pub struct SkyLight(pub EnvironmentMapLight);

#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct RoofLines;
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct BrokenLines;
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct RunLines;
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct GridLines;
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct Highlight;
/// A room line: dashed, in its own ink, over whatever it lies on (call 161).
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct RoomLines;

/// The pens of half `S` of the second window: one group of each kind (`K`: 0 roof and walls, 1 runs, 2 broken, 3 grid, 4 outline of what is
/// selected, 5 room lines), each on the half's own render layer, drawn as the model window's are.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct Pen<const K: u8, const S: u8>;

/// How much brighter than paper white the sky and the far haze are drawn, before the
/// camera folds the range of light to the screen.
pub const SKY_GLOW: f32 = 1.7;
/// The sky at the horizon as it is drawn: the horizon's pale with half of the blue
/// overhead in it, lifted. (The pale alone folded to a neutral grey; with a fifth of
/// the blue it was still read as "a grey fog, no sky colour and no horizon": J22B-2,
/// J22B-33. The far ground fades into this, so distance reads blue, as it does.)
/// The colour the far ground fades into. Set by measuring the screen, so that it
/// meets the sky at the horizon without a line: the sky's own horizon colour, given to
/// the haze as it stands, came out a deeper blue than the sky above it ((171, 196,
/// 222) under (184, 196, 211)), a hard band across every view (J27B-1; call 127).
const HAZE: LinearRgba = LinearRgba::rgb(0.910, 1.024, 1.235);

fn sky_low() -> LinearRgba {
    let (pale, blue) = (theme::sky_horizon().to_linear(), theme::sky_overhead().to_linear());
    let mixed = |a: f32, b: f32| a + (b - a) * 0.5;
    LinearRgba::rgb(mixed(pale.red, blue.red), mixed(pale.green, blue.green), mixed(pale.blue, blue.blue)) * SKY_GLOW
}
/// How bright the sky's light is and how bright the sun, in the engine's measures (the
/// sky in candela to the square metre, the sun in lux), for the camera's standing
/// exposure. Set by eye on the made-up whole house: the sun about three times what the
/// sky gives a wall, so that a wall in the sun and a wall out of it are plainly two
/// walls and neither is white.
pub const SKY_LIGHT: f32 = 1150.0;
pub const SUN_LIGHT: f32 = 3600.0;
/// The sun is a little warm, as sunlight is beside the sky's fill.
pub const SUN_COLOUR: Color = Color::srgb(1.0, 0.955, 0.89);

/// How the range of light is folded to the screen in 3D. On plan nothing is folded: a
/// plan is a drawing, and its paper and its inks are the colours they are given.
pub const FOLD: Tonemapping = Tonemapping::TonyMcMapface;

pub fn setup(mut commands: Commands, mut store: ResMut<GizmoConfigStore>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, graphics: Res<Graphics>) {
    commands.insert_resource(Solids { cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)), cylinder: meshes.add(Cylinder::new(0.5, 1.0)), ball: meshes.add(Sphere::new(0.5).mesh().ico(3).expect("a sphere")) });
    commands.insert_resource(DirectionalLightShadowMap { size: 4096 });
    let cascades = CascadeShadowConfigBuilder { first_cascade_far_bound: 180.0, maximum_distance: 1600.0, ..default() }.build();
    // The light of a place: one sun, to the viewer's left and forty degrees up, which
    // casts the shadows; and the sky, which lights every surface by how much of the sky
    // and how much of the ground it faces, and which glass and metal reflect
    // (`skylight`). There is no second lamp and no flat light from everywhere.
    // (Where the sun is comes from the sun study, `sun_at`: a mid-morning in spring to begin
    // with. `sun_study` moves it when the study changes.)
    let key_at = Transform::from_translation(sun_at(10, 4).0 * 100.0).looking_at(Vec3::ZERO, Vec3::Y);
    let linear = |c: Color| { let l = c.to_linear(); [l.red, l.green, l.blue] };
    let (falls, reflects) = crate::skylight::light(linear(theme::sky_horizon()), linear(theme::sky_overhead()), linear(theme::yard()));
    let sky_light = EnvironmentMapLight { diffuse_map: images.add(falls), specular_map: images.add(reflects), intensity: SKY_LIGHT, ..default() };
    commands.insert_resource(SkyLight(sky_light.clone()));
    let camera_at = Transform::from_xyz(0.0, 40.0, 80.0).looking_at(Vec3::ZERO, Vec3::Y);
    // The sky: a dome round the eye, pale at the horizon and blue overhead, that nothing
    // lights and nothing shades. It goes where the eye goes, so it is never reached.
    let mut dome = Sphere::new(1.0).mesh().uv(48, 24);
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) = dome.attribute(Mesh::ATTRIBUTE_POSITION) {
        // The sky is as bright as a sky is beside a sunlit house: its colours are
        // lifted past white before the camera folds the light to the screen, or the
        // pale horizon comes out a flat grey haze and the place reads as a studio
        // (J22B-2).
        let (low, high) = (sky_low(), theme::sky_overhead().to_linear() * SKY_GLOW);
        let colours: Vec<[f32; 4]> = at.iter().map(|p| { let t = p[1].clamp(0.0, 1.0).powf(0.4); [low.red + (high.red - low.red) * t, low.green + (high.green - low.green) * t, low.blue + (high.blue - low.blue) * t, 1.0] }).collect();
        dome.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    }
    let over = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, cull_mode: None, fog_enabled: false, ..default() });
    // The sun in the sky: a small disc, brighter than the sky, where the light comes from. It
    // is a child of the dome, so it goes where the dome goes and is hidden with it on plan.
    let sun_face = materials.add(StandardMaterial { base_color: Color::LinearRgba(LinearRgba::rgb(14.0, 12.4, 9.6)), unlit: true, fog_enabled: false, ..default() });
    let sun_ball = meshes.add(Sphere::new(0.5).mesh().ico(2).expect("a sphere"));
    commands.spawn((Mesh3d(meshes.add(dome)), MeshMaterial3d(over), Transform::from_scale(Vec3::splat(15_000.0)), bevy::light::NotShadowCaster, Pickable::IGNORE, Sky)).with_children(|d| {
        d.spawn((Mesh3d(sun_ball), MeshMaterial3d(sun_face), Transform::from_translation(sun_at(10, 4).0 * 0.97).with_scale(Vec3::splat(0.03)), bevy::light::NotShadowCaster, Pickable::IGNORE, SunDisc));
    });
    // The ground far off fades into the sky at the horizon, in the horizon's own light.
    // BUILDOS_FOG="r,g,b" (linear) tries another colour for the far haze, for setting it by eye.
    let haze = std::env::var("BUILDOS_FOG").ok().and_then(|v| { let f: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect(); (f.len() == 3).then(|| LinearRgba::rgb(f[0], f[1], f[2])) }).unwrap_or(HAZE);
    let fog = DistanceFog { color: Color::from(haze), falloff: FogFalloff::Linear { start: 4000.0, end: 9000.0 }, ..default() };
    if graphics.full {
        // Ambient occlusion darkens where surfaces meet, and the picture is steadied over
        // several frames instead of being left jagged.
        // The camera takes in a range of light and folds it to the screen, as a camera does.
        commands.spawn((Camera3d::default(), Camera { order: 0, ..default() }, bevy::camera::Hdr, Msaa::Off, FOLD, DebandDither::Enabled, TemporalAntiAliasing::default(), ScreenSpaceAmbientOcclusion::default(), fog, sky_light, IsDefaultUiCamera, MainCamera, camera_at));
    } else {
        commands.spawn((Camera3d::default(), Camera { order: 0, ..default() }, bevy::camera::Hdr, Msaa::Sample4, FOLD, DebandDither::Enabled, fog, sky_light, IsDefaultUiCamera, MainCamera, camera_at));
    }
    commands.spawn((DirectionalLight { illuminance: SUN_LIGHT, color: SUN_COLOUR, shadow_maps_enabled: true, ..default() }, cascades, key_at, KeyLight));
    commands.insert_resource(GlobalAmbientLight { brightness: 0.0, ..default() });

    let (lines, _) = store.config_mut::<RoofLines>();
    lines.line.width = 3.0;
    lines.depth_bias = -0.004;
    // The centre lines of thin runs sit exactly where the run is: behind a wall they are hidden.
    let (runs, _) = store.config_mut::<RunLines>();
    // Three dots wide: a cable or a 1/2 in pipe is thinner than a dot at the size a
    // house is seen at, and at two its line was lost against the ground with the
    // house seen through (seen in the electrical and plumbing snapshots).
    runs.line.width = 3.0;
    runs.render_layers = RenderLayers::layer(0);
    let (lines, _) = store.config_mut::<RoofLines>();
    lines.render_layers = RenderLayers::layer(0);
    let (broken, _) = store.config_mut::<BrokenLines>();
    broken.line.width = 3.0;
    broken.line.style = GizmoLineStyle::Dashed { gap_scale: 2.5, line_scale: 3.0 };
    broken.depth_bias = -0.004;
    broken.render_layers = RenderLayers::layer(0);
    let (grid, _) = store.config_mut::<GridLines>();
    // Over two dots: the picture is steadied over frames each half a dot off the last, and a level line under two has no dot that
    // is its own in all of them. At 1.6 a window's glass on plan faded away near by (contract 496D).
    grid.line.width = 2.2;
    grid.render_layers = RenderLayers::layer(0);
    // A room line is not a wall and not a run: dashed, in dark blue, in front of whatever
    // it lies on (it was lost over the pink of a demolished wall).
    let (room, _) = store.config_mut::<RoomLines>();
    room.line.width = 3.0;
    room.line.style = GizmoLineStyle::Dashed { gap_scale: 2.5, line_scale: 3.0 };
    room.depth_bias = -0.5;
    room.render_layers = RenderLayers::layer(0);
    let (highlight, _) = store.config_mut::<Highlight>();
    // What is selected is outlined finely: a heavy wire hid what it was round.
    highlight.line.width = 2.5;
    highlight.depth_bias = -0.2;
    highlight.render_layers = RenderLayers::layer(0);
    pens::<0>(&mut store);
    pens::<1>(&mut store);
}

/// The pens of half `S` of the second window set as the model window's are, each on the half's own layer.
fn pens<const S: u8>(store: &mut GizmoConfigStore) {
    let layers = RenderLayers::layer(View::layer_of(S));
    let (c, _) = store.config_mut::<Pen<0, S>>();
    c.line.width = 3.0;
    c.depth_bias = -0.004;
    c.render_layers = layers.clone();
    let (c, _) = store.config_mut::<Pen<1, S>>();
    c.line.width = 3.0;
    c.render_layers = layers.clone();
    let (c, _) = store.config_mut::<Pen<2, S>>();
    c.line.width = 3.0;
    c.line.style = GizmoLineStyle::Dashed { gap_scale: 2.5, line_scale: 3.0 };
    c.depth_bias = -0.004;
    c.render_layers = layers.clone();
    let (c, _) = store.config_mut::<Pen<3, S>>();
    c.line.width = 1.6;
    c.render_layers = layers.clone();
    let (c, _) = store.config_mut::<Pen<4, S>>();
    c.line.width = 2.5;
    c.depth_bias = -0.2;
    c.render_layers = layers.clone();
    let (c, _) = store.config_mut::<Pen<5, S>>();
    c.line.width = 3.0;
    c.line.style = GizmoLineStyle::Dashed { gap_scale: 2.5, line_scale: 3.0 };
    c.depth_bias = -0.5;
    c.render_layers = layers;
}

/// How far back from the outside face a floor's edge is drawn: a 7/16 in sheet, as the starter's wall sheathing is.
const BEHIND_THE_SHEATHING: f64 = 7.0 / 16.0 / 12.0;

/// An outline `by` ft inside itself, each edge moved square to its own line. For drawing only: no figure is taken from it.
fn pulled_in(ring: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    let n = ring.len();
    let turn: f64 = (0..n).map(|i| (ring[i], ring[(i + 1) % n])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>().signum();
    // Toward the inside of the edge that leaves corner `i`.
    let inward = |i: usize| {
        let (a, b) = (ring[i % n], ring[(i + 1) % n]);
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let long = x.hypot(y).max(1.0e-9);
        [-y / long * turn, x / long * turn]
    };
    (0..n)
        .map(|i| {
            let (a, b) = (inward(i + n - 1), inward(i));
            // At a very sharp corner (30 degrees or less) it goes no farther than at one of 30.
            let k = by / (1.0 + a[0] * b[0] + a[1] * b[1]).max(0.13);
            [ring[i][0] + (a[0] + b[0]) * k, ring[i][1] + (a[1] + b[1]) * k]
        })
        .collect()
}

/// Cut a simple outline into triangles, for drawing: the core's cut, taken as it comes
/// even where an outline was too thin to cut cleanly.
fn triangles(pts: &[[f64; 2]]) -> Vec<[u32; 3]> {
    buildos_world::geom::triangles(pts).0.into_iter().map(|t| [t[0] as u32, t[1] as u32, t[2] as u32]).collect()
}

/// Surfaces, each flat and each lit on the side its normal points to.
struct Faces {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

impl Faces {
    fn new() -> Faces {
        Faces { positions: Vec::new(), normals: Vec::new(), indices: Vec::new() }
    }
    fn add(&mut self, points: &[Vec3], tris: &[[u32; 3]], normal: Vec3) {
        let base = self.positions.len() as u32;
        self.positions.extend(points.iter().map(|p| [p.x, p.y, p.z]));
        self.normals.extend(points.iter().map(|_| [normal.x, normal.y, normal.z]));
        for t in tris {
            let (a, b, c) = (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
            let wound = if (b - a).cross(c - a).dot(normal) < 0.0 { [t[0], t[2], t[1]] } else { *t };
            self.indices.extend(wound.iter().map(|i| base + i));
        }
    }
    fn quad(&mut self, corners: [Vec3; 4], normal: Vec3) {
        self.add(&corners, &[[0, 1, 2], [0, 2, 3]], normal);
    }
    fn mesh(self) -> Mesh {
        let n = self.positions.len();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; n])
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// What a box set down is drawn with: None where it is the box it is.
pub(crate) fn parts_of(snap: &Snapshot, p: &buildos_world::building::Placement, at: [f64; 3], size: [f64; 3], angle: f64) -> Option<Vec<buildos_world::building::forms::Part>> {
    use buildos_world::building::forms::{self, Paint, Part};
    let plain = |b: forms::Block| Part { block: b, paint: Paint::Made(b.made), plan: true };
    match snap.shaped.get(&p.path) {
        Some(own) => match snap.kept.get(&p.path) {
            Some(kept) => Some(kept.iter().copied().chain(own_faucet(snap, p, at, size, angle)).collect()),
            None => Some(own.iter().copied().map(plain).collect()),
        },
        None if p.kind == Kind::Furnishing && forms::is_countertop(&p.name) => {
            let sinks = sinks_under(snap, at, size, angle);
            let over = sinks.iter().filter(|open| !sink_set_in(snap, at, size, angle, **open)).flat_map(|open| forms::faucet(size, *open));
            Some(forms::countertop(size, &sinks).into_iter().chain(over).collect())
        }
        None if forms::is_tall_cabinet(p.form, &p.name) => {
            let ovens = snap.drawn.iter().filter(|o| forms::is_wall_oven(&o.name)).filter_map(|o| match &o.shape {
                Shape::Box { at: its, size: of, angle: turned } => forms::niche_in((at, angle, size), (*its, *turned, *of)),
                _ => None,
            });
            Some(forms::tall_cabinet(size, &ovens.collect::<Vec<_>>()))
        }
        None if p.form == Some(forms::Form::BaseCabinet) && forms::sink_opening(p.form, &p.name, size).is_some() => {
            forms::dressed(p.form, &p.name, size).map(|parts| parts.into_iter().chain(own_faucet(snap, p, at, size, angle)).collect())
        }
        None => forms::dressed(p.form, &p.name, size).or_else(|| p.form.map(|form| forms::blocks(form, size).into_iter().map(plain).collect())),
    }
}

/// Which side of a receptacle or a switch is on a wall's face: its back (true) or its front; None where no wall's face is there. It is
/// asked of the job as the model holds it: one that stands off its wall there stands off it on the screen.
fn device_on_wall(drawn: &[buildos_world::building::Placement], p: &buildos_world::building::Placement) -> Option<bool> {
    use buildos_world::building::forms::Form;
    let device = matches!(p.form, Some(Form::Receptacle | Form::Switch)) || (p.form.is_none() && p.name.to_ascii_lowercase().contains("receptacle"));
    let Shape::Box { at, size, angle } = &p.shape else { return None };
    if !device {
        return None;
    }
    // Its own way from front to back, on plan.
    let (sin, cos) = angle.to_radians().sin_cos();
    let deep = [-sin, cos];
    [true, false].into_iter().find(|back| {
        let way = if *back { 1.0 } else { -1.0 };
        let face = [at[0] + deep[0] * way * size[1] / 2.0, at[1] + deep[1] * way * size[1] / 2.0];
        drawn.iter().filter(|w| w.kind == Kind::Wall && w.storey == p.storey).any(|w| {
            let Shape::Wall { a, b, base, height, thickness, .. } = &w.shape else { return false };
            let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
            let along = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
            let from = [face[0] - a[0], face[1] - a[1]];
            let on = from[0] * along[0] + from[1] * along[1];
            // How far the wall's line lies past the thing's own face, the way that face looks.
            let past = -(from[0] - on * along[0]) * deep[0] * way - (from[1] - on * along[1]) * deep[1] * way;
            (along[0] * deep[0] + along[1] * deep[1]).abs() < 0.02
                && (past - thickness / 2.0).abs() <= ON_THE_FACE_FT
                && (0.0..=long).contains(&on)
                && at[2] >= base - 0.01
                && at[2] + size[2] <= base + height + 0.01
        })
    })
}

/// How near a wall's face a device's own is to be on it (a quarter inch).
const ON_THE_FACE_FT: f64 = 0.25 / 12.0;

/// The openings of the sink bases under a countertop set at `at` (contract 472T), in the countertop's own frame: each
/// sink base whose top the countertop lies on.
fn sinks_under(snap: &Snapshot, at: [f64; 3], size: [f64; 3], angle: f64) -> Vec<buildos_world::building::forms::Opening> {
    use buildos_world::building::forms;
    snap.drawn
        .iter()
        .filter_map(|p| {
            let Shape::Box { at: under, size: of, angle: turned } = &p.shape else { return None };
            if (under[2] + of[2] - at[2]).abs() > 0.02 {
                return None;
            }
            // A sink base whose shape was kept from the starter's is a sink base still (contract 472T3).
            let form = p.form.or_else(|| snap.kept.contains_key(&p.path).then_some(forms::Form::BaseCabinet));
            let open = forms::sink_opening(form, &p.name, *of)?;
            forms::opening_in([at[0], at[1]], angle, size, [under[0], under[1]], *turned, open)
        })
        .collect()
}

/// Whether a sink of its own is set in an opening of a top at `at`: it has its own faucet.
fn sink_set_in(snap: &Snapshot, at: [f64; 3], size: [f64; 3], angle: f64, open: buildos_world::building::forms::Opening) -> bool {
    use buildos_world::building::forms;
    snap.drawn.iter().filter(|p| p.form == Some(forms::Form::Sink)).any(|p| {
        let Shape::Box { at: its, size: of, angle: turned } = &p.shape else { return false };
        its[2] < at[2] + size[2] + 0.5
            && its[2] + of[2] > at[2]
            && forms::opening_in([at[0], at[1]], angle, size, [its[0], its[1]], *turned, [0.0; 4]).is_some_and(|m| (m[0] - open[0]).abs() <= open[2] / 2.0 && (m[1] - open[1]).abs() <= open[3] / 2.0)
    })
}

/// The faucet over a sink base's own top (contract 490D): none where a countertop lies over it, which has the faucet then.
fn own_faucet(snap: &Snapshot, p: &buildos_world::building::Placement, at: [f64; 3], size: [f64; 3], angle: f64) -> Vec<buildos_world::building::forms::Part> {
    use buildos_world::building::forms;
    let Some(open) = forms::sink_opening(Some(forms::Form::BaseCabinet), &p.name, size) else { return Vec::new() };
    let covered = snap.drawn.iter().filter(|c| c.kind == Kind::Furnishing && forms::is_countertop(&c.name)).any(|c| match &c.shape {
        Shape::Box { at: over, size: of, angle: turned } => (at[2] + size[2] - over[2]).abs() <= 0.02 && forms::opening_in([over[0], over[1]], *turned, *of, [at[0], at[1]], angle, open).is_some(),
        _ => false,
    });
    if covered || sink_set_in(snap, at, size, angle, open) {
        return Vec::new();
    }
    forms::faucet(size, open)
}

/// The roof's planes as they are seen from outside: none on a plan, on the bench, with the roof off or the house seen through.
fn roof_seen(view: &View, snap: &Snapshot, on_bench: bool) -> Vec<buildos_world::roof::SolidPlane> {
    let show = &view.show;
    if !show.roof || show.ghost || view.plan || on_bench {
        return Vec::new();
    }
    let top = snap.storeys.iter().filter(|s| s.elevation.is_some()).max_by(|a, b| a.elevation.unwrap_or(0.0).total_cmp(&b.elevation.unwrap_or(0.0))).map(|s| s.path.clone());
    if show.storey.is_some() && show.storey != top {
        return Vec::new();
    }
    snap.planes.iter().filter_map(|p| p.solid.clone()).collect()
}

/// A pipe's boot and a duct's hood where a run comes out of the roof (contract 490D): drawings, picked as the run they are on.
fn draw_through_roof(build: &mut Builder, solids: &Solids, origin: [f64; 3], p: &buildos_world::building::Placement, planes: &[buildos_world::roof::SolidPlane]) {
    use buildos_world::building::through_roof::{closed_round, through_roof, Closes};
    let Some(out) = through_roof(planes, &p.shape) else { return };
    for piece in closed_round(p.kind, &p.shape, &out) {
        let [wide, deep, thick] = piece.size.map(|v| v as f32);
        let (ink, rough, metal) = match (piece.what, p.kind) {
            (Closes::Collar, _) => (mix(theme::ink(), theme::steel(), 0.25), 0.85, 0.0),
            // A pipe over the roof is the pipe itself, white; a duct is sheet metal.
            (Closes::Stub, Kind::Pipe) => (theme::porcelain(), 0.5, 0.0),
            _ => (theme::steel(), 0.45, 0.5),
        };
        let at = to_view(origin, piece.at);
        let transform = if piece.on_slope {
            let up = Vec3::new(out.uphill[0] as f32, out.slope as f32, -out.uphill[1] as f32).normalize();
            let across = Vec3::Y.cross(up).normalize_or(Vec3::X);
            let off = up.cross(across);
            Transform { translation: at + off * (thick / 2.0), rotation: Quat::from_mat3(&Mat3::from_cols(across, off, up)), scale: Vec3::new(wide, thick, deep) }
        } else {
            Transform { translation: at, rotation: Quat::IDENTITY, scale: Vec3::new(wide, thick, deep) }
        };
        let solid = if piece.round { solids.cylinder.clone() } else { solids.cube.clone() };
        build.piece(&p.path, p.system.as_ref(), solid, transform, ink, rough, metal, false);
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (a.to_srgba(), b.to_srgba());
    Color::srgba(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t, a.alpha)
}

/// The twelve edges of a box, given its eight corners (bottom four, then top four).
fn box_edges(c: [Vec3; 8]) -> Vec<(Vec3, Vec3)> {
    let mut out = Vec::new();
    for i in 0..4 {
        out.push((c[i], c[(i + 1) % 4]));
        out.push((c[i + 4], c[(i + 1) % 4 + 4]));
        out.push((c[i], c[i + 4]));
    }
    out
}

/// Spawns one piece of one element and remembers it, so a click on it selects the element
/// and the element can be lit up.
struct Builder<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    materials: &'a mut Assets<StandardMaterial>,
    drawing: &'a mut Drawing,
    ghost: bool,
    /// With the building shown by how sure it is: the colour everything of the thing
    /// being built is drawn in, whatever it is made of.
    wash: Option<Color>,
    /// Set while the wall over and under an opening is built: on plan those pieces are
    /// the opening, as a plan draws it, and a click on them selects it rather than the wall.
    on_plan: Option<String>,
    /// The pattern the next piece is dressed in. Taken by that piece.
    pattern: Option<dress::Pattern>,
    /// The view is a plan: everything is drawn in its colour as given, with no light
    /// on it. A plan is a drawing; lit, a roof on plan was pale on the planes that
    /// faced the sun and dark on the others (J24B-15, E1).
    flat: bool,
    /// What the work does to the thing being built (call 149): existing is drawn light,
    /// what comes down as a faint red ghost; new and temporary as they are.
    work: Option<buildos_world::WorkStatus>,
    /// Existing work drawn pale (the switch "Existing, shown pale", call 178): off, it is
    /// drawn as new work is.
    pale: bool,
    /// On a plan with work marked: the fill of the wall being built, by its path. New work
    /// is filled solid, existing in light gray, and what comes down not at all (call 178).
    plan_fill: Option<(String, Color)>,
    /// A run, or a thing set down (a register), with the house seen through: it casts no shadow, which would lie on the ground and read as a
    /// duct in the yard (contract 490D, point 9).
    unshaded: bool,
    /// The piece spawned last, so that a caller can add to it.
    last: Option<Entity>,
    /// The view being built: its mark, its layer, its level, whether it is a plan (call 222, part C).
    view: View,
}

impl Builder<'_, '_, '_> {
    /// `ghosted` says whether this piece turns to glass when the building is ghosted.
    #[allow(clippy::too_many_arguments)]
    fn piece(&mut self, path: &str, system: Option<&String>, mesh: Handle<Mesh>, at: Transform, colour: Color, roughness: f32, metallic: f32, ghosted: bool) {
        let see_through = ghosted && self.ghost;
        // Shown by how sure it is, a thing is one flat color whatever it is dressed in.
        use buildos_world::WorkStatus;
        let (existing, coming_down) = (self.work == Some(WorkStatus::Existing) && self.pale, self.work == Some(WorkStatus::Demolish));
        let fill = self.plan_fill.as_ref().filter(|f| f.0 == path).map(|f| f.1);
        // Existing work keeps its pattern, washed pale: brick still reads as brick (call 161).
        let pattern = self.pattern.take().filter(|_| self.wash.is_none() && !coming_down && fill.is_none());
        let colour = self.wash.map(|w| w.with_alpha(colour.alpha())).unwrap_or(colour);
        let (roughness, metallic) = if self.wash.is_some() || existing || coming_down { (0.95, 0.0) } else { (roughness, metallic) };
        // Existing work is its own colours washed toward pale gray: the house that is
        // there. Work to demolish is a faint red ghost, seen through.
        let colour = if let Some(f) = fill {
            // On a plan with work marked: a wall is filled as drafting fills it.
            f.with_alpha(if f.alpha() < 0.01 { 0.0 } else { colour.alpha() })
        } else if existing && pattern.is_some() {
            // In its pattern it keeps its own colour: the pattern itself was mixed half-way
            // to pale gray where it was made (call 178).
            colour
        } else if existing {
            mix(colour, theme::existing_tone(), 0.5)
        } else if coming_down {
            theme::demolition_tone()
        } else {
            colour
        };
        let colour = if see_through { colour.with_alpha(colour.alpha().min(0.06)) } else { colour };
        // A pattern is the light it reflects times its colour: it can only be darkened by
        // a base colour. Existing work in its pattern is washed pale by a light of its own
        // added over it, so brick reads as pale brick and not as gray (call 161).
        let emissive = LinearRgba::BLACK;
        let blend = colour.alpha() < 0.999;
        let handle = self.materials.add(StandardMaterial {
            base_color: colour,
            perceptual_roughness: roughness,
            metallic,
            reflectance: 0.3,
            double_sided: true,
            cull_mode: None,
            alpha_mode: if blend { AlphaMode::Blend } else { AlphaMode::Opaque },
            emissive,
            base_color_texture: pattern.as_ref().map(|p| p.colour.clone()),
            normal_map_texture: pattern.as_ref().map(|p| p.relief.clone()),
            unlit: self.flat,
            ..default()
        });
        self.drawing.surfaces.push(Surface { path: path.to_string(), system: system.cloned(), handle: handle.clone(), colour, lift: emissive });
        if see_through && !self.drawing.ghosts.iter().any(|g| g == path) {
            self.drawing.ghosts.push(path.to_string());
        }
        let mut e = self.view.tag(self.commands.spawn((Mesh3d(mesh), MeshMaterial3d(handle), at)));
        self.last = Some(e.id());
        if blend || self.unshaded {
            // What is drawn as glass does not darken what is inside it.
            e.insert(NotShadowCaster);
        }
        if coming_down {
            // A ghost is evenly lit: the sun through a window behind it stood on each of its two faces as a red spike.
            e.insert(bevy::light::NotShadowReceiver);
        }
        if see_through {
            // And a click goes through it, to what runs inside.
            e.insert(Pickable::IGNORE);
            return;
        }
        let (click, over, out) = (path.to_string(), path.to_string(), path.to_string());
        let on_plan = self.on_plan.clone();
        let (plan, shown) = (self.view.plan, self.view.show.clone());
        e.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>, snap: Res<Snapshot>, keys: Res<ButtonInput<KeyCode>>, eyes: Query<(&GlobalTransform, &Projection), With<Camera>>| {
            // With a drawing tool in hand a click is a pick, not a selection.
            if press.button == PointerButton::Primary && doc.draw.tool.is_none() && !doc.draw.swallow && !dragged() && !doc.field_in_the_way() {
                let mut path = on_plan.as_ref().filter(|_| plan).unwrap_or(&click).clone();
                // On plan the roof lies over the walls. A click on a wall's own
                // thickness is for the wall: the roof plane over it is picked anywhere
                // else on it, and by its label (J22A-5: "click a wall" picked the roof).
                if plan && snap.planes.iter().any(|p| p.path == path) {
                    if let Some(under) = press.hit.position.and_then(|p| wall_under(&shown, &snap, [doc.origin[0] + f64::from(p.x), doc.origin[1] - f64::from(p.z)])) {
                        path = under;
                    }
                }
                // A tee as wide as its run is drawn wholly inside it: a click on both is for the tee (contract 496T).
                if let (Some(p), Ok((eye, lens))) = (press.hit.position, eyes.get(press.hit.camera)) {
                    let way = if matches!(lens, Projection::Orthographic(_)) { eye.forward().as_vec3() } else { p - eye.translation() };
                    let o = doc.origin;
                    let at = [o[0] + f64::from(p.x), o[1] - f64::from(p.z), o[2] + f64::from(p.y)];
                    if let Some(on) = fitting_on(&shown, &snap, &path, at, [f64::from(way.x), -f64::from(way.z), f64::from(way.y)]) {
                        path = on;
                    }
                }
                // Shift and a click adds to what is selected, or takes out of it (call 169).
                if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
                    doc.select_also(&path);
                } else {
                    doc.select(&path);
                }
            }
        })
        .observe(|moved: On<PointerMove>, mut doc: ResMut<Doc>| {
            if let Some(p) = moved.hit.position {
                let o = doc.origin;
                doc.pointer = Some([o[0] + f64::from(p.x), o[1] - f64::from(p.z), o[2] + f64::from(p.y)]);
            }
        })
        .observe(move |_: On<PointerOver>, mut doc: ResMut<Doc>| doc.hover = Some(over.clone()))
        .observe(move |_: On<PointerOut>, mut doc: ResMut<Doc>| {
            if doc.hover.as_deref() == Some(out.as_str()) {
                doc.hover = None;
                doc.pointer = None;
            }
        });
    }
}

/// A run of duct, pipe, conduit or cable as one solid piece, kept so that it can be drawn
/// no thinner than two dots on the screen however far off the eye is (call 177). `scale`
/// is its true size; `cross` says which two axes of it are its section (0 x, 1 y, 2 z).
/// A stack (a vertical drain of 3 in and over) is drawn at its true size.
#[derive(Component, Clone)]
pub struct RunPiece {
    pub scale: Vec3,
    pub cross: [usize; 2],
    pub stack: bool,
}

/// The fewest dots across a run is drawn. BUILDOS_RUN_DOTS=0 draws every run at its true
/// size, as before call 177, to see what the two dots change.
pub const RUN_DOTS: f32 = 2.0;

fn run_dots() -> f32 {
    static DOTS: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *DOTS.get_or_init(|| std::env::var("BUILDOS_RUN_DOTS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(RUN_DOTS))
}

/// Widen each run piece that would be thinner than `RUN_DOTS` on the screen to that
/// many. How it is drawn only: the piece's size in the model, and every figure, stay as
/// they are.
pub fn widen_runs(camera: Query<(&Camera, &GlobalTransform, &Projection), With<MainCamera>>, mut pieces: Query<(&RunPiece, &mut Transform)>) {
    let Ok((camera, eye, projection)) = camera.single() else { return };
    let Some(size) = camera.logical_viewport_size() else { return };
    for (piece, mut t) in &mut pieces {
        // Dots to a foot of the model at this piece: with the lens, by how far it is.
        let per_foot = match projection {
            Projection::Perspective(p) => {
                let away = eye.translation().distance(t.translation).max(0.01);
                size.y / (2.0 * away * (p.fov / 2.0).tan())
            }
            Projection::Orthographic(o) => match o.scaling_mode {
                ScalingMode::FixedVertical { viewport_height } => size.y / viewport_height.max(0.01),
                _ => continue,
            },
            _ => continue,
        };
        let least = run_dots() / per_foot.max(1.0e-6);
        let mut scale = piece.scale;
        if !piece.stack {
            for axis in piece.cross {
                scale[axis] = scale[axis].max(least);
            }
        }
        if (t.scale - scale).abs().max_element() > 1.0e-5 {
            t.scale = scale;
        }
    }
}

/// Whether a placement's trade, level and system are on show: the one rule (`panels::show_in`), here and wherever a window asks whether a thing is drawn.
fn panels_show(show: &crate::model::Show, p: &buildos_world::building::Placement) -> bool {
    crate::panels::show_in(show, p)
}

/// Draw the building again from the snapshot whenever what is drawn has changed.
#[allow(clippy::too_many_arguments)]
/// How far under the roof's surface the top of a gable's wall is drawn, in feet (a half inch).
const GABLE_UNDER_ROOF: f32 = 0.04;

/// How much higher (or lower) than the line over a wall's middle one face of the wall stops under the roof: nothing where the roof runs
/// level across the wall, as under a rake. `mid` is on the wall's line at the height `z` the model gives, `face` beside it on the face.
fn roof_leans(planes: &[&buildos_world::roof::SolidPlane], mid: [f64; 2], face: [f64; 2], z: f64) -> f64 {
    let lean = |p: &buildos_world::roof::SolidPlane| p.height_at(face) - p.height_at(mid);
    // The plane the line lies on: the roof there, and not one that is far below it or beside it.
    planes
        .iter()
        .filter(|p| (p.height_at(mid) - z).abs() < 0.01 && inside(&p.points, face))
        .map(|p| lean(p))
        .min_by(f64::total_cmp)
        .filter(|l| l.abs() > 1e-3)
        .map_or(0.0, |l| l - f64::from(GABLE_UNDER_ROOF))
}

pub fn rebuild(
    mut commands: Commands,
    mut doc: ResMut<Doc>,
    snap: Res<Snapshot>,
    mut drawn: Local<u64>,
    mut framed_about: Local<Option<[f64; 3]>>,
    mut orbit: ResMut<Orbit>,
    mut drawing: ResMut<Drawing>,
    solids: Res<Solids>,
    plans: Res<crate::plans::Plans>,
    old: Query<Entity, With<SceneMesh>>,
    ground: Query<Entity, With<Ground>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut patterns: ResMut<dress::Patterns>,
) {
    if *drawn == doc.geometry || snap.revision != doc.revision {
        return;
    }
    *drawn = doc.geometry;
    for e in &old {
        commands.entity(e).despawn();
    }
    let origin = doc.origin;

    // Frame the building once, and lay the ground under it.
    if !doc.framed {
        // A job with nothing in it yet is framed as a plot to draw on: sixty feet by
        // forty about the origin, so there is ground and a grid before the first wall.
        if let Some((lo, hi, top)) = snap.extent.or(Some(([-30.0, -20.0], [30.0, 20.0], 10.0))) {
            doc.framed = true;
            // A sheet just brought in is what the view eases onto (call 153): its
            // middle, at the floor, and far enough back to see all of it.
            let sheet = doc.frame_on.take();
            // (The ground and its grid are laid for the whole job all the same.)
            let whole = {
                let (w, d) = ((hi[0] - lo[0]) as f32, (hi[1] - lo[1]) as f32);
                (w * w + d * d + (top as f32).powi(2)).sqrt()
            };
            let (lo, hi, top) = match sheet {
                Some([a, b]) => ([a[0].min(b[0]), a[1].min(b[1])], [a[0].max(b[0]), a[1].max(b[1])], 0.0),
                None => (lo, hi, top),
            };
            let (w, d) = ((hi[0] - lo[0]) as f32, (hi[1] - lo[1]) as f32);
            let size = (w * w + d * d + (top as f32).powi(2)).sqrt();
            orbit.distance = size * 1.6;
            orbit.target = match sheet {
                Some(_) => to_view(origin, [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, 0.0]),
                None => Vec3::new(0.0, top as f32 * 0.42, 0.0),
            };
            // The house is framed in the free part of the window, not the whole of it (call 248, point 5).
            orbit.fit_centre = orbit.target;
            let carried = shift_pose(crate::nav::Pose { target: orbit.target, yaw: HOME_YAW, pitch: HOME_PITCH, distance: orbit.distance }, free_offset(&*doc, orbit.k, false), orbit.view_h, false);
            orbit.target = carried.target;
            orbit.home = (orbit.target, orbit.distance);
            // On a small window the job is fitted to the room its panels leave, both ways (contract 498S, point 1).
            if let (None, Some(fit)) = (sheet, small_fit(&*doc, &snap, orbit.pose_home(), false)) {
                orbit.target = fit.target;
                orbit.distance = fit.distance;
                orbit.home = (fit.target, fit.distance);
            }
            // On the plan the same framing is made for the plan: the middle of the sheet or the house in what the glass leaves free, with room for the
            // card of a tool's fields; and leaving the plan takes the view back to the 3D framing (`plan_delta`).
            if doc.plan && !doc.walk {
                let on_plan = shift_pose(crate::nav::Pose { target: orbit.fit_centre, yaw: 0.0, pitch: crate::nav::STRAIGHT_DOWN, distance: orbit.distance }, free_offset(&*doc, orbit.k, true), orbit.view_h, true);
                orbit.plan_delta = Vec3::new(on_plan.target.x - orbit.home.0.x, 0.0, on_plan.target.z - orbit.home.0.z);
                orbit.target.x = on_plan.target.x;
                orbit.target.z = on_plan.target.z;
                let before = orbit.pose_home();
                if let (None, Some(fit)) = (sheet, small_fit(&*doc, &snap, before, true)) {
                    orbit.set_plan(before, fit);
                }
            }
            // As the job opens the eye is set where it frames it. After that no view
            // jumps (R21-21: a file brought in, a drawing added or a scale set cut to
            // the new framing): the eye keeps its place in the building, carried
            // across the move of the view's origin, and eases to the new framing.
            match *framed_about {
                None => orbit.now = (orbit.target, orbit.yaw, orbit.pitch, orbit.distance * 1.25),
                Some(before) => orbit.now.0 += to_view(origin, before),
            }
            *framed_about = Some(origin);
            drawing.reach = (whole * 4.0 / 10.0).ceil() * 10.0;
            for e in &ground {
                commands.entity(e).despawn();
            }
            let material = StandardMaterial { base_color: if doc.plan { theme::ground() } else { theme::yard() }, perceptual_roughness: 1.0, reflectance: 0.0, ..default() };
            commands
                .spawn((Mesh3d(meshes.add(Plane3d::default().mesh().size(24000.0, 24000.0))), MeshMaterial3d(materials.add(material)), Transform::from_xyz(0.0, -0.04, 0.0), Ground))
                .observe(|press: On<PointerClick>, mut doc: ResMut<Doc>, snap: Res<Snapshot>| {
                    if press.button != PointerButton::Primary || doc.entry.is_some() || doc.draw.tool.is_some() || doc.draw.swallow || dragged() || doc.bench.is_some() {
                        return;
                    }
                    // On the plan of the level a roof sits on, the roof is its lines,
                    // broken, and there is nothing of it to click: a click inside a
                    // plane's outline that lands on nothing else picks the plane
                    // (J25A-8: it said "Nothing selected." and a plane could only be
                    // picked in 3D, with nothing to say so).
                    let over = press.hit.position.and_then(|p| plane_over(&doc, &snap, [doc.origin[0] + f64::from(p.x), doc.origin[1] - f64::from(p.z)]));
                    if let Some(plane) = over {
                        doc.select(&plane);
                        return;
                    }
                    // A click on the ground lets go of the selection.
                    if doc.selected.is_some() {
                        doc.selected = None;
                        doc.together.clear();
                        doc.say(Tone::Done, "Nothing selected.");
                        doc.touch();
                    }
                });
        }
    }

    let view = View { slot: None, show: doc.show.clone(), plan: doc.plan, walk: doc.walk, bench: true, only_sheet: None };
    build_house(&mut commands, &mut doc, &snap, &plans, &solids, &mut meshes, &mut materials, &mut images, &mut patterns, &mut drawing, &view);
}

/// How the house is built for one view of it: the model window's own, or one half of the second window (call 222, part C). A half
/// has its own layers (`show`), always looks from straight above, and puts what it builds on its own render layer, so that its
/// camera sees it and no other camera does.
#[derive(Clone)]
pub struct View {
    /// None: the model window's own. Some(n): half n of the second window.
    pub slot: Option<u8>,
    /// What is on show in it.
    pub show: crate::model::Show,
    pub plan: bool,
    pub walk: bool,
    /// The item on the bench is drawn (the model window only).
    pub bench: bool,
    /// A drawing sheet alone, by path: the house is not drawn.
    pub only_sheet: Option<String>,
}

/// What marks an entity as part of the second window's half n.
#[derive(Component)]
pub struct SlotMesh(pub u8);

impl View {
    /// The render layer of half n of the second window (layers 0 and 1 are the model window's and the sheet's).
    pub fn layer_of(slot: u8) -> usize {
        2 + slot as usize
    }
    /// The mark an entity built for this view carries: the model window's scene, or a half's own layer.
    pub fn tag<'a>(&self, mut e: EntityCommands<'a>) -> EntityCommands<'a> {
        match self.slot {
            None => {
                e.insert(SceneMesh);
            }
            Some(n) => {
                e.insert((SlotMesh(n), RenderLayers::layer(Self::layer_of(n))));
            }
        }
        e
    }
}

/// The building, its sheets and its lines for one view of it: built whole into `drawing`.
#[allow(clippy::too_many_arguments)]
pub fn build_house(
    commands: &mut Commands,
    doc: &mut Doc,
    snap: &Snapshot,
    plans: &crate::plans::Plans,
    solids: &Solids,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    patterns: &mut dress::Patterns,
    drawing: &mut Drawing,
    view: &View,
) {
    let origin = doc.origin;
    let show = view.show.clone();
    // On the bench (call 195): one item alone. The house, its sheets, its runs and its clashes are not
    // drawn; the item is drawn by the same code a thing set down is, from the same kind of record.
    let bench_item = if view.bench { doc.bench.as_ref().map(|b| b.item.clone()) } else { None };
    let on_bench = bench_item.is_some();
    let bench_drawn: Vec<buildos_world::building::Placement> = bench_item.as_ref().and_then(|item| crate::bench::placement(&mut doc.job, item, origin).ok()).into_iter().collect();
    let bench_floor: Option<[f32; 2]> = bench_item.as_ref().map(|_| snap.bench.as_ref().map(|l| l.half).unwrap_or([3.0, 3.0]));
    // On the plan a floor is paper, as a drawing leaves it: what is drawn on it reads.
    let on_plan_view = view.plan && !on_bench;
    // ---- The drawings laid under the storeys: each sheet flat at its storey's floor ----
    // On the plan the sheet is over the floor, to be traced; in 3D it is under it. It is
    // shown as it is, unlit, and takes no click: what is picked is the place on the floor.
    for l in snap.drawings.iter().filter(|_| !on_bench) {
        if let Some(only) = &view.only_sheet {
            if l.path != *only {
                continue;
            }
        } else if show.storey.as_ref().is_some_and(|s| *s != l.storey) || show.off_levels.contains(&l.storey) {
            continue;
        }
        let Some(read) = plans.read.get(&l.path) else { continue };
        let floor = snap.storeys.iter().find(|s| s.path == l.storey).and_then(|s| s.elevation).unwrap_or(0.0) + if view.plan { 0.02 } else { -0.02 };
        let [w, h] = l.drawing.size;
        let corner = |x: f64, y: f64| {
            let p = l.on_plan([x, y]);
            let v = to_view(origin, [p[0], p[1], floor]);
            [v.x, v.y, v.z]
        };
        let sheet = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![corner(0.0, 0.0), corner(w, 0.0), corner(w, h), corner(0.0, h)])
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; 4])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]])
            .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
        // A scan's cut is drawn light, so that the walls traced over it and the faces a click lands on can be
        // told from it (call 193, G): it is seen through, as a scan is, not a drawing to be matched in black.
        let scan = crate::plans::is_scan(l);
        let paper = StandardMaterial { base_color: if scan { Color::srgba(1.0, 1.0, 1.0, SCAN_CUT_ALPHA) } else { Color::WHITE }, base_color_texture: Some(read.image.clone()), alpha_mode: if scan { AlphaMode::Blend } else { AlphaMode::Opaque }, unlit: true, double_sided: true, cull_mode: None, ..default() };
        view.tag(commands.spawn((Mesh3d(meshes.add(sheet)), MeshMaterial3d(materials.add(paper)), Transform::IDENTITY, NotShadowCaster, Pickable::IGNORE)));
    }

    // A sheet alone (a half of the second window set to a drawing): no house, no ground lines of the house.
    if view.only_sheet.is_some() {
        return;
    }
    // The bench's floor: its own, a little larger than the item, lined every foot (the lines are `draw_lines`'). It takes no click.
    if let Some([hx, hz]) = bench_floor {
        let floor = materials.add(StandardMaterial { base_color: theme::bench_floor(), perceptual_roughness: 0.92, reflectance: 0.12, ..default() });
        view.tag(commands.spawn((Mesh3d(meshes.add(Plane3d::default().mesh().size(hx * 2.0, hz * 2.0))), MeshMaterial3d(floor), Transform::from_xyz(0.0, -0.03, 0.0), Pickable::IGNORE)));
        // What hangs on a wall is shown against the wall's face, lined every foot as the floor is: its size is read by it (contract 490D).
        if let Some((l, high)) = snap.bench.as_ref().and_then(|l| Some((l, l.wall?))) {
            let face = materials.add(StandardMaterial { base_color: theme::wall_inside(), perceptual_roughness: 0.9, reflectance: 0.12, ..default() });
            let thick = 0.375;
            let place = Transform::from_xyz(0.0, high / 2.0, -l.size[1] as f32 / 2.0 - thick / 2.0 - 0.004);
            view.tag(commands.spawn((Mesh3d(meshes.add(Cuboid::new(hx * 2.0, high, thick))), MeshMaterial3d(face), place, Pickable::IGNORE)));
        }
    }
    drawing.lines.clear();
    drawing.behind.clear();
    drawing.roof_lines.clear();
    drawing.roof_dressed = false;
    drawing.runs.clear();
    drawing.cuts.clear();
    drawing.room_lines.clear();
    drawing.ghosts.clear();
    drawing.fittings.clear();
    drawing.openings.clear();
    drawing.on_plan.clear();
    drawing.drawn_for = Some((show.clone(), view.plan));
    drawing.drawn_geometry = doc.geometry;
    drawing.walls.clear();
    drawing.wall_ink.clear();
    drawing.frames.clear();
    drawing.surfaces.clear();
    let drawing = &mut *drawing;
    let mut build = Builder { commands: commands, materials: materials, drawing, ghost: show.ghost, wash: None, on_plan: None, pattern: None, flat: on_plan_view, work: None, pale: show.existing, plan_fill: None, unshaded: false, last: None, view: view.clone() };
    let has_walls = snap.drawn.iter().any(|p| p.kind == Kind::Wall);
    // How each door opens is the model's (call 485): its hinge jamb and the way it opens are read here and worked nowhere else.
    let hands = if has_walls && !on_bench { buildos_world::building::hand::hands(&mut doc.job) } else { Default::default() };

    // Outside trim (call 184, call 193 A). The house is dressed in what the estimate prices: a fascia, a soffit, corner boards
    // and casing are the boards of the model's own where a line prices them, and nowhere else (the casing goes with the Trim
    // switch, inside and out: call 472). With the Trim switch off, or where nothing is priced, there are none: the roof has its own edge, a wall its
    // siding to the corner, an opening its unit.
    let trim_on = show.trim && !on_plan_view && !on_bench;
    let edges_of = |a: PieceKind, b: PieceKind| -> std::collections::HashSet<String> {
        if trim_on { snap.trim.pieces.iter().filter(|p| p.kind == a || p.kind == b).map(|p| p.of.clone()).collect() } else { Default::default() }
    };
    let trimmed_fascia = edges_of(PieceKind::Fascia, PieceKind::RakeFascia);
    let trimmed_casing = edges_of(PieceKind::Casing, PieceKind::Casing);

    // ---- Interior woodwork: the base in each room that has base priced on it ----
    // A board 5 1/4 in high and 5/8 in thick at the foot of the room's walls, along
    // the room's own outline (the faces of its walls), left out across each door.
    // It is finish: off with Finishes, and with its level. With the house seen through
    // it is glass like the walls it is on (drawn solid, it swamped the runs inside).
    if show.finishes && show.architecture && !on_plan_view && !on_bench {
        let (tall, thick) = (5.25_f32 / 12.0, 0.625_f32 / 12.0);
        for (room, base) in &snap.dress.base {
            let storey = &base.storey;
            if show.storey.as_ref().is_some_and(|s| storey.as_ref() != Some(s)) || storey.as_ref().is_some_and(|s| show.off_levels.contains(s)) {
                continue;
            }
            let floor = storey.as_ref().and_then(|s| snap.storeys.iter().find(|x| x.path == *s)).and_then(|s| s.elevation).unwrap_or(0.0);
            // Each length of base is the model's (`finish::base_runs`): along the
            // room's outline, with none across a door. Only where it stands is worked
            // here: inside the room, which is to the left of an outline that runs
            // counter-clockwise.
            for [from, to] in &base.runs {
                let len = (to[0] - from[0]).hypot(to[1] - from[1]);
                if len < 1.0e-6 {
                    continue;
                }
                let d = [(to[0] - from[0]) / len, (to[1] - from[1]) / len];
                let turn = Quat::from_rotation_y(d[1].atan2(d[0]) as f32);
                let on_plan = [(from[0] + to[0]) / 2.0 - d[1] * f64::from(thick) / 2.0, (from[1] + to[1]) / 2.0 + d[0] * f64::from(thick) / 2.0];
                let middle = to_view(origin, [on_plan[0], on_plan[1], floor]) + Vec3::Y * (tall / 2.0);
                build.piece(room, None, solids.cube.clone(), Transform { translation: middle, rotation: turn, scale: Vec3::new(len as f32, tall, thick) }, theme::casework(), 0.6, 0.0, true);
            }
        }
    }

    // ---- Room lines (call 153): on plan only, dashed, in the ink the rooms are named in ----
    // A room line parts two rooms where no wall stands. It is not built, so it has no
    // shape in 3D. Over it lies a thin invisible strip, so that a click can pick it.
    if on_plan_view && !view.walk && show.architecture {
        build.work = None;
        build.wash = None;
        for (path, storey, ends) in &snap.room_lines {
            if show.storey.as_ref().is_some_and(|s| s != storey) || show.off_levels.contains(storey) {
                continue;
            }
            let floor = snap.storeys.iter().find(|s| &s.path == storey).and_then(|s| s.elevation).unwrap_or(0.0) + 0.1;
            let (va, vb) = (to_view(origin, [ends[0][0], ends[0][1], floor]), to_view(origin, [ends[1][0], ends[1][1], floor]));
            let length = va.distance(vb);
            if length < 1e-4 {
                continue;
            }
            build.drawing.room_lines.push((va, vb));
            build.drawing.frames.push((path.clone(), vec![(va, vb)]));
            let turn = Quat::from_rotation_arc(Vec3::X, ((vb - va) / length).with_y(0.0).normalize_or(Vec3::X));
            build.piece(path, None, solids.cube.clone(), Transform { translation: (va + vb) / 2.0, rotation: turn, scale: Vec3::new(length, 0.05, 0.6) }, Color::NONE, 0.9, 0.0, false);
            // Not tinted when it is pointed at or selected: the strip is only to click on,
            // and the line itself is what is seen (and outlined when it is selected).
            build.drawing.surfaces.pop();
        }
    }

    // ---- The rest of the building ----
    // The foundation's view (call 177): the house as glass and the ground away leaves
    // what is under it solid.
    let under_solid = show.ghost && !show.ground;
    let marked = snap.work.values().any(|w| matches!(w, buildos_world::WorkStatus::Existing | buildos_world::WorkStatus::Demolish));
    let on_show_list: &[buildos_world::building::Placement] = if on_bench { &bench_drawn } else { &snap.drawn };
    let roof_out = roof_seen(view, snap, on_bench);
    for p in on_show_list {
        // Its trade's switch, the level on show, its level's own switch, its system's. (On the bench the item
        // stands alone and none of them is its own.)
        if !on_bench && !panels_show(&show, p) {
            continue;
        }
        // A beam and a post are the frame's: drawn with Framing (call 177). A pad footing
        // is under the ground, as a footing is.
        if matches!(p.kind, Kind::Beam | Kind::Post) && !show.framing {
            continue;
        }
        // What the work takes down is drawn as a ghost while Demolition is on, and not
        // at all when it is off: the house as the work leaves it (call 149).
        build.work = snap.work.get(&p.path).copied();
        if build.work == Some(buildos_world::WorkStatus::Demolish) && !show.demolition {
            continue;
        }
        // On a plan with work marked a wall is filled as drafting fills it (call 178): new
        // work solid, existing in light gray, what comes down not at all (its outline is
        // red and dashed).
        build.plan_fill = None;
        // Over a scan's cut a wall is filled as new work is (call 193, G): the traced wall is heavier than the cut.
        let over_a_scan = on_plan_view && p.kind == Kind::Wall && snap.drawings.iter().any(|l| p.storey.as_ref() == Some(&l.storey) && crate::plans::is_scan(l));
        if on_plan_view && (marked || over_a_scan) && p.kind == Kind::Wall {
            use buildos_world::WorkStatus as W;
            let fill = match build.work {
                Some(W::Demolish) => Color::srgba(0.0, 0.0, 0.0, 0.0),
                Some(W::Existing) if show.existing => theme::plan_existing_fill(),
                _ => theme::plan_new_fill(),
            };
            build.plan_fill = Some((p.path.clone(), fill));
        }
        let colour = theme::system_colour(snap.classification(p.system.as_ref()));
        build.wash = show.certainty.then(|| theme::certainty(p.status));
        build.unshaded = (p.kind.is_segment() || p.kind.is_placed()) && show.ghost && !on_bench;
        // With the level over it off, a run is cut at the top of its own, and marked where it is cut.
        let shape = match if on_plan_view || on_bench { Left::Whole } else { left_of(snap, &show, p) } {
            Left::Whole => p.shape.clone(),
            Left::Nothing => continue,
            Left::Cut(shape, at) => {
                build.drawing.cuts.extend(cut_mark(&shape, to_view(origin, at)));
                shape
            }
        };
        match &shape {
            Shape::Wall { a, b, base, height, thickness, holes } => {
                let below_ground = p.storey.as_ref().and_then(|st| snap.storeys.iter().find(|x| &x.path == st)).and_then(|x| x.elevation).is_some_and(|e| e < -0.5);
                let (va, vb) = (to_view(origin, [a[0], a[1], *base]), to_view(origin, [b[0], b[1], *base]));
                let length = va.distance(vb);
                let along = (vb - va) / length.max(1e-6);
                let turn = Quat::from_rotation_y((b[1] - a[1]).atan2(b[0] - a[0]) as f32);
                let (h, t) = (*height as f32, *thickness as f32);
                // A strip footing: concrete, as wide and as deep as it is, and nothing
                // else. Where another footing ends at one of its ends it is carried on
                // half its width, so the corner closes instead of leaving a notch.
                if p.kind == Kind::Footing {
                    // Its top is at the floor's own height, and a face drawn there fought the floor's: right after a wall was
                    // moved the footing won, and read as a wide grey band inside the walls. It is drawn 1/4 in under it.
                    let h = h - FOOTING_UNDER;
                    let meets = |at: &[f64; 2]| snap.drawn.iter().any(|q| q.kind == Kind::Footing && q.path != p.path && matches!(&q.shape, Shape::Wall { a: qa, b: qb, .. } if [qa, qb].iter().any(|e| (e[0] - at[0]).abs() < 0.01 && (e[1] - at[1]).abs() < 0.01)));
                    let (back, on) = (if meets(a) { t / 2.0 } else { 0.0 }, if meets(b) { t / 2.0 } else { 0.0 });
                    let middle = va + along * ((length + on - back) / 2.0) + Vec3::Y * (h / 2.0);
                    build.piece(&p.path, None, solids.cube.clone(), Transform { translation: middle, rotation: turn, scale: Vec3::new(length + back + on, h, t) }, theme::concrete(), 0.92, 0.0, !under_solid);
                    // Its edges, to be outlined when it is selected: a footing had
                    // none, and a selected one showed only its tag (J24B-26, C5).
                    let (half, up) = (turn * Vec3::Z * (t / 2.0), Vec3::Y * h);
                    let (fa, fb) = (va - along * back, vb + along * on);
                    build.drawing.frames.push((p.path.clone(), box_edges([fa - half, fb - half, fb + half, fa + half, fa - half + up, fb - half + up, fb + half + up, fa + half + up])));
                    continue;
                }
                let half_t = t / 2.0;
                // What it is dressed in, read from what is priced on it (call 58): which
                // face is outside, the cladding on that face, a wainscot under it, and
                // how far past its ends it runs to close its corners.
                let wd = snap.dress.walls.get(&p.path);
                // With Framing switched on, a wall whose framing is priced is drawn as
                // its frame and nothing else: the plates, the studs on their centres,
                // and round each opening its kings, jacks, header, sill and cripples
                // (`building::framing`). On plan a wall stays a wall.
                if let (true, false, Some((deep, spacing))) = (show.framing, on_plan_view, wd.and_then(|d| d.framing)) {
                    let spans: Vec<[f64; 4]> = holes.iter().map(|hole| hole.2).collect();
                    for m in buildos_world::building::framing::frame(f64::from(length), *height, &spans, spacing) {
                        let (x0, x1, y0, y1) = (m.along[0] as f32, m.along[1] as f32, m.up[0] as f32, m.up[1] as f32);
                        let middle = va + along * ((x0 + x1) / 2.0) + Vec3::Y * ((y0 + y1) / 2.0);
                        build.piece(&p.path, None, solids.cube.clone(), Transform { translation: middle, rotation: turn, scale: Vec3::new(x1 - x0, y1 - y0, deep as f32) }, theme::lumber(), 0.85, 0.0, false);
                    }
                    // The wall is still one thing to pick: a clear body the size of the
                    // wall takes the click, the pointer and a double-click, so that a
                    // click between two studs picks the wall and does not go through to
                    // whatever is behind it (J21-21: a double-click between studs flew
                    // into the lumber of the far wall).
                    let whole = va + along * (length / 2.0) + Vec3::Y * (*height as f32 / 2.0);
                    build.piece(&p.path, None, solids.cube.clone(), Transform { translation: whole, rotation: turn, scale: Vec3::new(length, *height as f32, deep as f32) }, theme::lumber().with_alpha(0.0), 0.85, 0.0, false);
                    continue;
                }
                let outside = wd.map(|d| d.outside).unwrap_or(Outside::NotKnown);
                let has_out = matches!(outside, Outside::Left | Outside::Right);
                let out = wd.and_then(|d| d.out).map(|o| Vec3::new(o[0] as f32, 0.0, -(o[1] as f32))).unwrap_or(turn * Vec3::Z);
                let past = wd.map(|d| [d.past[0] as f32, d.past[1] as f32]).unwrap_or([0.0; 2]);
                // With Finishes switched off the cladding and the wainscot are taken off,
                // and the wall's outside face is its weather barrier where one is priced.
                let clad = wd.and_then(|d| d.cladding.as_ref()).filter(|_| outside != Outside::Neither && show.finishes);
                let low = wd.and_then(|d| d.wainscot.as_ref()).filter(|_| outside != Outside::Neither && show.finishes);
                let wrapped = !show.finishes && wd.is_some_and(|d| d.barrier);
                // A wall with both faces outdoors, or with no outline to say which face is
                // out, is dressed on both.
                let both = wd.is_some_and(|d| d.both()) && (clad.is_some() || low.is_some());
                let halftone = show.existing && build.work == Some(buildos_world::WorkStatus::Existing);
                let upper = clad.map(|c| patterns.of(images, dress::Look::of_cladding(c.what), c.tone.map(|t| t.rgb), halftone));
                let lower = low.map(|(c, to, _)| (patterns.of(images, dress::Look::of_cladding(c.what), c.tone.map(|t| t.rgb), halftone), *to as f32));
                let masonry = clad.is_some_and(|c| c.what.masonry());
                let part = dress::Part { o: va, x: along, y: Vec3::Y, z: out };
                // The wall round its doors and windows: the same pieces the clash test
                // uses, so what is drawn solid is what is tested as solid. On plan a piece
                // over or under an opening is the opening, and a click on it selects it.
                let spans: Vec<[f64; 4]> = holes.iter().map(|hole| hole.2).collect();
                let wall_fill = build.plan_fill.clone();
                for [x0, x1, y0, y1] in buildos_world::geom::face_less_holes(f64::from(length), *height, &spans) {
                    build.on_plan = holes.iter().find(|hole| hole.2[0] <= x0 + 1e-6 && hole.2[1] >= x1 - 1e-6).map(|hole| hole.0.clone());
                    // A wall filled as drafting fills it is left paper across a window, or the window is lost in the fill.
                    build.plan_fill = wall_fill.clone().filter(|_| !build.on_plan.as_ref().is_some_and(|o| holes.iter().any(|h| h.0 == *o && h.1 == Kind::Window)));
                    let (x0, x1, y0, y1) = (x0 as f32, x1 as f32, y0 as f32, y1 as f32);
                    if x1 - x0 < 0.005 || y1 - y0 < 0.005 {
                        continue;
                    }
                    let (x0, x1) = (if x0 <= 1e-4 { -past[0] } else { x0 }, if x1 >= length - 1e-4 { length + past[1] } else { x1 });
                    // Four skins: the plain inside and edges, a bare outside face, the
                    // cladding, and the wainscot under it.
                    let (mut plain, mut bare, mut over, mut under) = (dress::Skin::default(), dress::Skin::default(), dress::Skin::default(), dress::Skin::default());
                    let mut face = |z: f32, normal: Vec3, dressed: bool| {
                        let quad = |ya: f32, yb: f32| [part.at(x0, ya, z), part.at(x1, ya, z), part.at(x1, yb, z), part.at(x0, yb, z)];
                        if !dressed {
                            plain.quad(quad(y0, y1), normal, None);
                            return;
                        }
                        let split = lower.as_ref().map(|l| l.1.clamp(y0, y1)).unwrap_or(y0);
                        if let Some((pattern, _)) = lower.as_ref().filter(|_| split > y0 + 1e-4) {
                            under.quad(quad(y0, split), normal, Some(dress::Lay { across: along, up: Vec3::Y, tile: pattern.tile }));
                        }
                        if y1 > split + 1e-4 {
                            match &upper {
                                Some(pattern) => over.quad(quad(split, y1), normal, Some(dress::Lay { across: along, up: Vec3::Y, tile: pattern.tile })),
                                None => bare.quad(quad(split, y1), normal, None),
                            }
                        }
                    };
                    face(half_t, out, has_out || both);
                    face(-half_t, -out, both);
                    let p4 = |x: f32, y: f32, z: f32| part.at(x, y, z);
                    plain.quad([p4(x0, y1, -half_t), p4(x1, y1, -half_t), p4(x1, y1, half_t), p4(x0, y1, half_t)], Vec3::Y, None);
                    plain.quad([p4(x0, y0, -half_t), p4(x1, y0, -half_t), p4(x1, y0, half_t), p4(x0, y0, half_t)], Vec3::NEG_Y, None);
                    // An end that runs past its corner is closed by the wall it corners
                    // with: its own end would lie in that wall's face and fight it.
                    if !(x0 < -1e-4 && past[0] > 1e-4) {
                        plain.quad([p4(x0, y0, -half_t), p4(x0, y0, half_t), p4(x0, y1, half_t), p4(x0, y1, -half_t)], -along, None);
                    }
                    if !(x1 > length + 1e-4 && past[1] > 1e-4) {
                        plain.quad([p4(x1, y0, -half_t), p4(x1, y0, half_t), p4(x1, y1, half_t), p4(x1, y1, -half_t)], along, None);
                    }
                    // A wall priced as concrete (a foundation wall) is concrete on every face.
                    let cast = wd.is_some_and(|d| d.concrete);
                    // With the house seen through and the ground away (the foundation's view)
                    // what stands below the ground, and what is cast, stays solid (call 177).
                    let stays = under_solid && (cast || below_ground);
                    build.piece(&p.path, None, meshes.add(plain.mesh()), Transform::IDENTITY, if cast { theme::concrete() } else { theme::wall_inside() }, 0.92, 0.0, !stays);
                    if !bare.is_empty() {
                        build.piece(&p.path, None, meshes.add(bare.mesh()), Transform::IDENTITY, if wrapped { theme::barrier() } else if cast { theme::concrete() } else { theme::wall_outside() }, if wrapped { 0.55 } else { 0.92 }, 0.0, !stays);
                    }
                    if let (false, Some(pattern)) = (over.is_empty(), &upper) {
                        build.pattern = Some(pattern.clone());
                        build.piece(&p.path, None, meshes.add(over.mesh()), Transform::IDENTITY, theme::dressed(), pattern.rough, pattern.metal, true);
                    }
                    if let (false, Some((pattern, _))) = (under.is_empty(), &lower) {
                        build.pattern = Some(pattern.clone());
                        build.piece(&p.path, None, meshes.add(under.mesh()), Transform::IDENTITY, theme::dressed(), pattern.rough, pattern.metal, true);
                    }
                }
                build.on_plan = None;
                build.plan_fill = wall_fill;
                // Brick and stone turn the corner onto a next wall that is finished in something else, by the
                // length of one brick: without it the veneer stopped flat against its neighbor (call 472).
                let lower_is = low.map(|(c, to, _)| (c.what, (*to as f32).clamp(0.0, h)));
                for (end, at, x_end, toward) in [(0, *a, -past[0], -1.0_f32), (1, *b, length + past[1], 1.0)] {
                    if on_plan_view || past[end] <= 1e-4 || !(has_out || both) {
                        continue;
                    }
                    let Some(next) = corner_neighbor(&snap.drawn, p, at) else { continue };
                    let theirs = snap.dress.walls.get(&next.path);
                    // What this wall is dressed in, from the floor up, and what the next one is at the same height.
                    let split = lower_is.map_or(0.0, |l| l.1);
                    let bands = [(lower_is.map(|l| l.0), 0.0, split, &lower.as_ref().map(|l| l.0.clone())), (clad.map(|c| c.what), split, h, &upper)];
                    for (mine, y0, y1, pattern) in bands {
                        let Some(mine) = mine.filter(|c| dress::turns_the_corner(*c) && y1 - y0 > 1e-3) else { continue };
                        let other = theirs.and_then(|d| match &d.wainscot {
                            Some((w, to, _)) if f64::from(y0) < *to => Some(w.what),
                            _ => d.cladding.as_ref().map(|c| c.what),
                        });
                        let Some(pattern) = pattern.as_ref().filter(|_| other != Some(mine)) else { continue };
                        let corners = dress::return_face(&part, x_end, toward, half_t, [y0, y1]);
                        let mut skin = dress::Skin::default();
                        skin.quad(corners, along * toward, Some(dress::Lay { across: out, up: Vec3::Y, tile: pattern.tile }));
                        // This wall's own face, carried the hair the turn stands clear, so that no slit shows between them.
                        let (from, to) = (x_end, x_end + dress::PROUD * toward);
                        skin.quad([part.at(from, y0, half_t), part.at(to, y0, half_t), part.at(to, y1, half_t), part.at(from, y1, half_t)], out, Some(dress::Lay { across: along, up: Vec3::Y, tile: pattern.tile }));
                        build.pattern = Some(pattern.clone());
                        build.piece(&p.path, None, meshes.add(skin.mesh()), Transform::IDENTITY, theme::dressed(), pattern.rough, pattern.metal, true);
                    }
                }
                // The cap on a stone or brick wainscot (contract 490D, point 6): along the top of the stone, left out where a door or
                // a window and its casing stand in its way, and round the corner as far as the stone turns. For the eye only.
                if let (false, Some((what, foot)), true) = (on_plan_view, lower_is.filter(|l| l.0.masonry() && l.1 > 0.1 && l.1 < h - 0.5), has_out || both) {
                    let band = [foot, foot + dress::CAP_THICK];
                    let mut stops: Vec<[f32; 2]> = holes
                        .iter()
                        .filter(|hole| (hole.2[2] as f32) < band[1] && (hole.2[3] as f32) > band[0])
                        .map(|(path, _, [from, to, ..])| {
                            let laid = snap.trim.pieces.iter().filter(|t| trim_on && t.kind == PieceKind::Casing && t.of == *path).map(|t| t.width as f32).fold(0.0, f32::max);
                            let side = if laid > 0.0 { laid } else if show.trim && snap.cased.contains(path) { 3.5 / 12.0 } else { 0.0 };
                            [*from as f32 - side, *to as f32 + side]
                        })
                        .collect();
                    stops.sort_by(|a, b| a[0].total_cmp(&b[0]));
                    let turns = |end: usize, at: [f64; 2]| past[end] > 1e-4 && corner_neighbor(&snap.drawn, p, at).is_some();
                    let (start, stop) = (if turns(0, *a) { -past[0] - dress::CAP_OUT } else { -past[0] }, if turns(1, *b) { length + past[1] + dress::CAP_OUT } else { length + past[1] });
                    let mut cap = dress::Skin::default();
                    for toward in if both { vec![1.0_f32, -1.0] } else { vec![1.0] } {
                        let mut x = start;
                        for [from, to] in stops.iter().copied().chain([[stop, stop]]) {
                            let z = [toward * (half_t - 0.02), toward * (half_t + dress::CAP_OUT)];
                            cap.block(&part, [x, from], band, [z[0].min(z[1]), z[0].max(z[1])]);
                            x = x.max(to);
                        }
                    }
                    for (end, at, x_end, toward) in [(0, *a, -past[0], -1.0_f32), (1, *b, length + past[1], 1.0)] {
                        let bare = corner_neighbor(&snap.drawn, p, at).is_some_and(|n| snap.dress.walls.get(&n.path).and_then(|d| d.wainscot.as_ref()).is_none_or(|w| w.0.what != what));
                        if past[end] > 1e-4 && bare && dress::turns_the_corner(what) {
                            let x = [x_end, x_end + toward * dress::CAP_OUT];
                            cap.block(&part, [x[0].min(x[1]), x[0].max(x[1])], band, [half_t - dress::TURN, half_t]);
                        }
                    }
                    build.on_plan = None;
                    build.piece(&p.path, None, meshes.add(cap.mesh()), Transform::IDENTITY, theme::stone_cap(), 0.85, 0.0, true);
                }
                // The gable (call 192): where a rake or the high edge of a shed roof lies over the wall, the wall is carried up
                // from its top to the line the model gives (`gable::figures`: feet along the wall, feet above the datum), and
                // what the wall is dressed in on its outside is carried up with it. The window works out no height and no area;
                // inside finishes stop at the wall's own top, and the gable's frame is not drawn. A wall with no gable is
                // drawn as it was. On a plan the wall is its outline: nothing rises.
                if let (false, Some(g)) = (on_plan_view, snap.gables.get(&p.path).filter(|g| g.top.len() >= 2)) {
                    let mut top: Vec<(f32, f32)> = g.top.iter().map(|&(s, z)| (s as f32, (z - *base) as f32)).collect();
                    // Run past a corner as the wall below does, along the slope of the first or the last stretch.
                    let (lo, hi) = (top[0], top[top.len() - 1]);
                    if lo.0 <= 1e-4 && past[0] > 1e-4 {
                        let slope = (top[1].1 - lo.1) / (top[1].0 - lo.0).max(1e-6);
                        top.insert(0, (-past[0], (lo.1 - slope * past[0]).max(h)));
                    }
                    if hi.0 >= length - 1e-4 && past[1] > 1e-4 {
                        let before = top[top.len() - 2];
                        let slope = (hi.1 - before.1) / (hi.0 - before.0).max(1e-6);
                        top.push((length + past[1], (hi.1 + slope * past[1]).max(h)));
                    }
                    let (mut plain, mut bare, mut over) = (dress::Skin::default(), dress::Skin::default(), dress::Skin::default());
                    let p4 = |x: f32, y: f32, z: f32| part.at(x, y, z);
                    let lay = Some(dress::Lay { across: along, up: Vec3::Y, tile: upper.as_ref().map(|u| u.tile).unwrap_or([1.0, 1.0]) });
                    let tris = [[0u32, 1, 2], [0, 2, 3]];
                    // The model's line is the roof's height over the wall's middle. Where the roof slopes across the wall (the high side of a
                    // shed roof) each face stops under the roof at its own place: level, the inside came through it as a white line.
                    let planes: Vec<_> = snap.planes.iter().filter_map(|p| p.solid.as_ref()).collect();
                    let lean = |(x, z): (f32, f32), side: f32| {
                        let feet = |v: Vec3| [f64::from(v.x) + origin[0], origin[1] - f64::from(v.z)];
                        let (mid, face) = (feet(p4(x, 0.0, 0.0)), feet(p4(x, 0.0, side)));
                        roof_leans(&planes, mid, face, f64::from(z) + *base) as f32
                    };
                    for pair in top.windows(2) {
                        let ((xa, za), (xb, zb)) = (pair[0], pair[1]);
                        if xb - xa < 1e-4 {
                            continue;
                        }
                        // The outside face, in whatever skin the wall's own outside is in below it; the inside face plain.
                        let strip = |z: f32| [p4(xa, h, z), p4(xb, h, z), p4(xb, zb + lean(pair[1], z), z), p4(xa, za + lean(pair[0], z), z)];
                        if has_out || both {
                            if upper.is_some() { over.add(&strip(half_t), &tris, out, lay) } else { bare.add(&strip(half_t), &tris, out, None) }
                        } else {
                            plain.add(&strip(half_t), &tris, out, None);
                        }
                        if both && upper.is_some() {
                            over.add(&strip(-half_t), &tris, -out, lay);
                        } else {
                            plain.add(&strip(-half_t), &tris, -out, None);
                        }
                        // The top, under the roof.
                        // A hair under the roof's surface: the roof is that very plane, and a face on it fights the roof's own (a strip of
                        // sparkle along the rake in the first picture taken).
                        let under = |at: (f32, f32), z: f32| {
                            let l = lean(at, z);
                            p4(at.0, at.1 + if l == 0.0 { -GABLE_UNDER_ROOF } else { l }, z)
                        };
                        plain.add(&[under(pair[0], -half_t), under(pair[1], -half_t), under(pair[1], half_t), under(pair[0], half_t)], &tris, Vec3::Y, None);
                    }
                    // The two ends, above the top of what is beside them.
                    let (first, last) = (top[0], top[top.len() - 1]);
                    if !(first.0 < -1e-4 && past[0] > 1e-4) {
                        plain.add(&[p4(first.0, h, -half_t), p4(first.0, h, half_t), p4(first.0, first.1 + lean(first, half_t), half_t), p4(first.0, first.1 + lean(first, -half_t), -half_t)], &tris, -along, None);
                    }
                    if !(last.0 > length + 1e-4 && past[1] > 1e-4) {
                        plain.add(&[p4(last.0, h, -half_t), p4(last.0, h, half_t), p4(last.0, last.1 + lean(last, half_t), half_t), p4(last.0, last.1 + lean(last, -half_t), -half_t)], &tris, along, None);
                    }
                    let stays = under_solid && below_ground;
                    build.on_plan = None;
                    build.pattern = None;
                    build.piece(&p.path, None, meshes.add(plain.mesh()), Transform::IDENTITY, theme::wall_inside(), 0.92, 0.0, !stays);
                    if !bare.is_empty() {
                        build.piece(&p.path, None, meshes.add(bare.mesh()), Transform::IDENTITY, if wrapped { theme::barrier() } else { theme::wall_outside() }, if wrapped { 0.55 } else { 0.92 }, 0.0, !stays);
                    }
                    if let (false, Some(pattern)) = (over.is_empty(), &upper) {
                        build.pattern = Some(pattern.clone());
                        build.piece(&p.path, None, meshes.add(over.mesh()), Transform::IDENTITY, theme::dressed(), pattern.rough, pattern.metal, true);
                    }
                }
                for (hole_path, kind, [from, to, sill, head]) in holes {
                    let (from, to, sill, head) = (*from as f32, *to as f32, *sill as f32, *head as f32);
                    // What fills the opening: a window or a door, built of its parts.
                    let od = snap.dress.openings.get(hole_path);
                    // With the finish off, the flashing round an opening that has it
                    // priced: a strip at the head, down each side and under the sill, on
                    // the wall's outside face, as it goes on before the siding.
                    if !show.finishes && has_out && od.is_some_and(|d| d.flashed) {
                        let w = 4.0 / 12.0;
                        let mut strips = vec![(from - w, to + w, head, head + w), (from - w, from, sill, head), (to, to + w, sill, head)];
                        if sill > 0.1 {
                            strips.push((from - w, to + w, sill - w, sill));
                        }
                        for (x0, x1, y0, y1) in strips {
                            let middle = va + along * ((x0 + x1) / 2.0) + Vec3::Y * ((y0 + y1) / 2.0) + out * (half_t + 0.02);
                            build.piece(hole_path, None, solids.cube.clone(), Transform { translation: middle, rotation: turn, scale: Vec3::new(x1 - x0, y1 - y0, 0.03) }, theme::flashing(), 0.4, 0.3, true);
                        }
                    }
                    let stood = dress::Part { o: va + along * from + Vec3::Y * sill, x: along, y: Vec3::Y, z: out };
                    let sides = [has_out || both, both];
                    // An opening with no door is the hole, cased where a line on it prices casing (call 479).
                    let cased = *kind == Kind::Opening && buildos_world::view::called(&mut doc.job, hole_path) == Some("cased opening");
                    let plan_as = match (*kind, hands.get(hole_path)) {
                        (Kind::Opening, _) => Some(PlanOpening::Open { to_floor: f64::from(sill) <= buildos_world::check::FIT_TOLERANCE_FT, cased }),
                        (Kind::Door, Some(Opens::Swings(hand))) => Some(PlanOpening::Swings { first: hand.hinge == buildos_world::building::Hinge::First, opens: Vec3::new(hand.opens[0] as f32, 0.0, -(hand.opens[1] as f32)) }),
                        (Kind::Door, Some(Opens::NotSaid(_))) => Some(PlanOpening::NotSaid),
                        (Kind::Door, _) => Some(PlanOpening::Shut),
                        (Kind::Window, _) => Some(PlanOpening::Window),
                        _ => None,
                    };
                    let mut unit = match *kind {
                        Kind::Window => dress::window(&stood, to - from, head - sill, t, od, sides, masonry),
                        Kind::Opening => opening_unit(&stood, to - from, head - sill, t, sides, masonry, f64::from(sill) <= buildos_world::check::FIT_TOLERANCE_FT, cased),
                        _ => dress::door(&stood, to - from, head - sill, t, od, sides, masonry),
                    };
                    // A pull on one stile says which jamb the door hangs from. Where nobody has said, it has its leaf and no pull (call 516).
                    if plan_as == Some(PlanOpening::NotSaid) {
                        unit.knobs.clear();
                    }
                    if let Some(PlanOpening::Swings { first, opens }) = plan_as {
                        for (at, turned) in hang(&mut unit.knobs, &stood, to - from, head - sill, first, opens) {
                            build.piece(hole_path, None, solids.cylinder.clone(), Transform { translation: at, rotation: turned, scale: KNUCKLE }, theme::hardware(), 0.4, 0.7, true);
                        }
                    }
                    let named = od.and_then(|d| d.tone).map(|t| Color::srgb_u8(t.rgb[0], t.rgb[1], t.rgb[2]));
                    // A window is the color named for it, or trim white; an entry door
                    // nobody has named a color for is wood, and an inside door is painted.
                    let made = named.unwrap_or(if *kind == Kind::Door && has_out { theme::door_leaf() } else { theme::trim() });
                    if !unit.unit.is_empty() {
                        build.piece(hole_path, None, meshes.add(unit.unit.mesh()), Transform::IDENTITY, made, 0.6, 0.0, true);
                    }
                    // The casing and sill are finish: with Finishes off they are off too,
                    // and the flashing they cover is seen.
                    if !unit.trim.is_empty() && show.finishes {
                        build.piece(hole_path, None, meshes.add(unit.trim.mesh()), Transform::IDENTITY, theme::trim(), 0.8, 0.0, true);
                    }
                    // Casing is trim as well: off with the Trim switch, on the inside face and the outside (call 472).
                    if !unit.casing.is_empty() && show.finishes && show.trim {
                        build.piece(hole_path, None, meshes.add(unit.casing.mesh()), Transform::IDENTITY, theme::trim(), 0.8, 0.0, true);
                        build.piece(hole_path, None, meshes.add(unit.casing_edge.mesh()), Transform::IDENTITY, theme::trim_edge(), 0.95, 0.0, true);
                    }
                    // The casing and sill on the outside face: the window's own standard casing, a drawing and in no quantity, where
                    // a line prices casing by the each; where the model lays the casing a length prices (below) it is that, and where
                    // no line prices casing the opening is its unit alone (call 193, A).
                    if !unit.outer.is_empty() && show.finishes && show.trim && (cased || snap.cased.contains(hole_path)) && !trimmed_casing.contains(hole_path) {
                        build.piece(hole_path, None, meshes.add(unit.outer.mesh()), Transform::IDENTITY, theme::trim(), 0.8, 0.0, true);
                        build.piece(hole_path, None, meshes.add(unit.outer_edge.mesh()), Transform::IDENTITY, theme::trim_edge(), 0.95, 0.0, true);
                    }
                    // Where the frame meets the wall outside: under the casing where there is one.
                    if !unit.frame_edge.is_empty() && show.finishes {
                        build.piece(hole_path, None, meshes.add(unit.frame_edge.mesh()), Transform::IDENTITY, theme::trim_edge(), 0.95, 0.0, true);
                    }
                    if !unit.glass.is_empty() {
                        build.piece(hole_path, None, meshes.add(unit.glass.mesh()), Transform::IDENTITY, theme::glass(), 0.08, 0.0, true);
                    }
                    for knob in &unit.knobs {
                        build.piece(hole_path, None, solids.ball.clone(), Transform { translation: *knob, scale: Vec3::splat(2.25 / 12.0), ..default() }, theme::hardware(), 0.4, 0.7, true);
                    }
                    let half = turn * Vec3::Z * (t / 2.0);
                    let (c0, c1) = (va + along * from + Vec3::Y * sill, va + along * to + Vec3::Y * sill);
                    let up = Vec3::Y * (head - sill);
                    build.drawing.frames.push((hole_path.clone(), opening_outline(c0, c1, up, out * (t / 2.0), has_out)));
                    let over = Vec3::Y * (h + 0.06);
                    let (j0, j1) = (va + along * from + over, va + along * to + over);
                    build.drawing.openings.push((hole_path.clone(), *kind, [j0 - half, j1 - half, j1 + half, j0 + half]));
                    if let Some(plan_as) = plan_as {
                        build.drawing.on_plan.insert(hole_path.clone(), plan_as);
                    }
                }
                let half = turn * Vec3::Z * (t / 2.0);
                let up = Vec3::Y * h;
                let mut edges = box_edges([va - half, vb - half, vb + half, va + half, va - half + up, vb - half + up, vb + half + up, va + half + up]);
                // A wall that rises to a roof's rake is outlined up to its top as well (call 192).
                if let (false, Some(g)) = (on_plan_view, snap.gables.get(&p.path).filter(|g| g.top.len() >= 2)) {
                    let top: Vec<Vec3> = g.top.iter().map(|&(s, z)| va + along * s as f32 + Vec3::Y * (z - *base) as f32).collect();
                    for side in [-half, half] {
                        edges.extend(top.windows(2).map(|w| (w[0] + side, w[1] + side)));
                        for q in [top[0], top[top.len() - 1]] {
                            edges.push((q + side, q.with_y(va.y + h) + side));
                        }
                    }
                    edges.extend(top.windows(2).flat_map(|w| [(w[0] - half, w[0] + half), (w[1] - half, w[1] + half)]).collect::<Vec<_>>());
                }
                build.drawing.frames.push((p.path.clone(), edges.clone()));
                // On plan a wall is its two faces and its ends, in ink: a wall traced over
                // a drawing has to read against the sheet.
                let over = up + Vec3::Y * 0.05;
                let outline = [va - half + over, vb - half + over, vb + half + over, va + half + over];
                if build.work == Some(buildos_world::WorkStatus::Demolish) {
                    // What comes down is dashed in red, as drafting draws it (call 178): on
                    // the plan its outline, in 3D the edges of its body.
                    if on_plan_view {
                        for i in 0..4 {
                            build.drawing.lines.push((outline[i], outline[(i + 1) % 4], theme::drawn_red(), true));
                        }
                    } else {
                        for (a, b) in edges {
                            build.drawing.behind.extend(dashes(a, b).map(|(a, b)| (a, b, theme::drawn_red())));
                        }
                    }
                } else {
                    build.drawing.walls.push(outline);
                }
            }
            Shape::Floor { boundary, top, thickness } => {
                let tris = triangles(boundary);
                let edge: Vec<Vec3> = boundary.iter().map(|q| to_view(origin, [q[0], q[1], *top])).collect();
                // Drawn a sheet's thickness back from its edge. Laid by its walls it ends on their outside face, and the two drawn in
                // one plane flickered in a band across the siding.
                let high: Vec<Vec3> = pulled_in(boundary, BEHIND_THE_SHEATHING).iter().map(|q| to_view(origin, [q[0], q[1], *top])).collect();
                let low: Vec<Vec3> = high.iter().map(|q| *q - Vec3::Y * *thickness as f32).collect();
                let mut faces = Faces::new();
                faces.add(&high, &tris, Vec3::Y);
                // Its underside is the ceiling of what is under it, and is drawn as a
                // wall's inside face is until something is priced on it: in the
                // floor's own tan it read from below as raw wood (J24B-16).
                let mut under = Faces::new();
                under.add(&low, &tris, Vec3::NEG_Y);
                build.piece(&p.path, None, meshes.add(under.mesh()), Transform::IDENTITY, if on_plan_view { theme::plan_paper() } else { theme::wall_inside() }, 0.9, 0.0, true);
                let middle = high.iter().copied().sum::<Vec3>() / high.len().max(1) as f32;
                let mut frame = Vec::new();
                for i in 0..high.len() {
                    let j = (i + 1) % high.len();
                    let mut normal = (high[j] - high[i]).cross(Vec3::Y).normalize_or_zero();
                    if normal.dot(((high[i] + high[j]) / 2.0 - middle).with_y(0.0)) < 0.0 {
                        normal = -normal;
                    }
                    faces.quad([high[i], high[j], low[j], low[i]], normal);
                    frame.push((edge[i], edge[j]));
                }
                build.piece(&p.path, None, meshes.add(faces.mesh()), Transform::IDENTITY, if on_plan_view { theme::plan_paper() } else { theme::floor_colour() }, 0.75, 0.0, true);
                build.drawing.frames.push((p.path.clone(), frame));
            }
            Shape::Run { a, b, round, rect } => {
                // One straight piece. Where it meets the next, the fitting there closes the corner.
                let pts: Vec<Vec3> = [a, b].iter().map(|q| to_view(origin, **q)).collect();
                let frame: Vec<(Vec3, Vec3)> = pts.windows(2).map(|s| (s[0], s[1])).collect();
                let metal = if matches!(p.kind, Kind::Duct | Kind::Conduit) { 0.55 } else { 0.15 };
                // On plan a run with any width to it is its two edges in its system's
                // colour over a light wash of the same: a duct was a solid bar of
                // colour across the walls and the room names under it (J24B-14, E4).
                // In 3D it is the solid thing it is.
                let (fill, edges) = if on_plan_view { (colour.with_alpha(0.28), true) } else { (colour, false) };
                let edge = |build: &mut Builder, from: Vec3, to: Vec3, half: f32, lift: f32| {
                    let dir = (to - from).normalize_or(Vec3::X);
                    if !edges || dir.y.abs() > 0.99 {
                        return;
                    }
                    let side = dir.cross(Vec3::Y).normalize() * half;
                    let up = Vec3::Y * (lift + 0.02);
                    build.drawing.runs.push((from + side + up, to + side + up, colour, false));
                    build.drawing.runs.push((from - side + up, to - side + up, colour, false));
                };
                match (round, rect) {
                    (Some(d), _) => {
                        let d = *d as f32;
                        for s in pts.windows(2) {
                            let turn = Quat::from_rotation_arc(Vec3::Y, (s[1] - s[0]).normalize_or(Vec3::Y));
                            build.piece(&p.path, p.system.as_ref(), solids.cylinder.clone(), Transform { translation: (s[0] + s[1]) / 2.0, rotation: turn, scale: Vec3::new(d, s[0].distance(s[1]), d) }, if d < THIN_FT { colour } else { fill }, 0.45, metal, false);
                            if let (true, Some(id)) = (p.kind.is_segment(), build.last) {
                                build.commands.entity(id).insert(RunPiece { scale: Vec3::new(d, s[0].distance(s[1]), d), cross: [0, 2], stack: p.stack });
                            }
                            if d >= THIN_FT {
                                edge(&mut build, s[0], s[1], d / 2.0, d / 2.0);
                            }
                        }
                        if d < THIN_FT {
                            build.drawing.runs.extend(frame.iter().map(|(a, b)| (*a, *b, colour, false)));
                        }
                    }
                    (None, Some((w, d))) => {
                        let (w, d) = (*w as f32, *d as f32);
                        for s in pts.windows(2) {
                            let dir = (s[1] - s[0]).normalize_or(Vec3::X);
                            // Lying flat, the depth is up and down; standing, the width runs east-west.
                            let side = if dir.y.abs() > 0.99 { Vec3::X } else { dir.cross(Vec3::Y).normalize() };
                            // The three have to be a right-handed set (side × upward = dir)
                            // or they are a mirror and not a turn: a riser drawn with a
                            // mirror for its turn is not drawn where it stands.
                            let upward = dir.cross(side).normalize();
                            let turn = Quat::from_mat3(&Mat3::from_cols(side, upward, dir));
                            let (from, to) = (s[0], s[1]);
                            build.piece(&p.path, p.system.as_ref(), solids.cube.clone(), Transform { translation: (from + to) / 2.0, rotation: turn, scale: Vec3::new(w, d, from.distance(to)) }, fill, 0.5, metal, false);
                            if let (true, Some(id)) = (p.kind.is_segment(), build.last) {
                                build.commands.entity(id).insert(RunPiece { scale: Vec3::new(w, d, from.distance(to)), cross: [0, 1], stack: p.stack });
                            }
                            edge(&mut build, from, to, w / 2.0, d / 2.0);
                        }
                    }
                    // No size: there is nothing to draw it as but its centre line, broken. In quiet ink, where its trade's switch
                    // has it on; in red, the mark of what is Unknown, only under "Known, Assumed, Unknown" (call 209 point 6: a red
                    // dashed line that no switch owned and no word explained; red is also what a hot water system is drawn in). With
                    // Sizes on it wears the model's words, "hot water, size not known" (`panels::size_tags`), and the sheet lists it so.
                    (None, None) => {
                        let ink = if show.certainty { theme::drawn_red() } else { theme::ink_soft() };
                        if on_plan_view {
                            build.drawing.runs.extend(frame.iter().map(|(a, b)| (*a, *b, ink, true)));
                        } else {
                            build.drawing.behind.extend(frame.iter().flat_map(|(a, b)| dashes(*a, *b)).map(|(a, b)| (a, b, ink)));
                        }
                    }
                }
                draw_through_roof(&mut build, solids, origin, p, &roof_out);
                build.drawing.frames.push((p.path.clone(), frame));
            }
            Shape::Box { at, size, angle } => {
                let centre = to_view(origin, [at[0], at[1], at[2] + size[2] / 2.0]);
                let scale = Vec3::new(size[0] as f32, size[2] as f32, size[1] as f32);
                // Turned counter-clockwise from east, seen from above: about the upright axis.
                let turn = Quat::from_rotation_y((*angle as f32).to_radians());
                if p.kind == Kind::Fitting {
                    build.drawing.fittings.push(p.path.clone());
                    // A fitting is drawn in its system's colour, like the runs it joins: a
                    // ball where its section is round, a block where it is not.
                    let metal = if p.discipline == Discipline::Plumbing { 0.15 } else { 0.55 };
                    let solid = if size[0] == size[2] { solids.ball.clone() } else { solids.cube.clone() };
                    build.piece(&p.path, p.system.as_ref(), solid, Transform { translation: centre, rotation: turn, scale }, colour, 0.45, metal, false);
                } else {
                    let (paint, rough, metal) = match (p.kind, p.discipline) {
                        (Kind::Equipment, _) => (mix(theme::equipment(), colour, 0.18), 0.4, 0.6),
                        // Casework and furniture: wood, until a thing is drawn as what it is.
                        (Kind::Furnishing, _) => (theme::casework(), 0.6, 0.0),
                        (_, Discipline::Plumbing) => (theme::porcelain(), 0.2, 0.0),
                        _ => (mix(theme::porcelain(), colour, 0.35), 0.5, 0.1),
                    };
                    // Drawn as what it is, where its name says what that is: a vanity as a
                    // cabinet on its plinth under a worktop, a water closet as a cistern
                    // and a bowl (`building::forms`: eleven are BIMCraft's, sixteen ours). Every block
                    // is inside the box, which is still what is tested for clashes and
                    // what is outlined when the thing is selected. A thing whose name
                    // names no form is the box it is.
                    // A thing drawn as a shape of the job's own is drawn from that shape's rows, worked by the model
                    // (`bench::own_blocks`, call 205); a starter's from its form.
                    // Beside its shape, what a person knows the thing by (contract 472T): doors and drawer fronts, a bowl and a
                    // tap, an oven's window (`forms::dressed`; a countertop is open over the sink bases under it). A shape of
                    // the job's own is drawn from its rows, and with these too where it was kept from a starter (contract 472T3).
                    use buildos_world::building::forms::{self, Made, Paint, Part};
                    let mut parts = parts_of(snap, p, *at, *size, *angle);
                    // A receptacle or a switch on a wall's face: its plate is drawn on the face and stands out no more than a device does.
                    let on_wall = if on_bench { None } else { device_on_wall(&snap.drawn, p) };
                    if let (Some(back), Some(shaped)) = (on_wall, parts.as_mut()) {
                        forms::flush(shaped, size[1], back);
                        build.unshaded = true;
                    }
                    match parts {
                        Some(shaped) => {
                            // A countertop is lined on a plan as the one slab it is.
                            if on_plan_view && forms::is_countertop(&p.name) {
                                outline_on_plan(&mut build.drawing.lines, centre, turn, scale, false);
                            }
                            for Part { block: b, paint: look, plan } in shaped {
                                // The thing's own frame: x along its width, y from front to
                                // back, z up. The view's: x east, y up, z south.
                                let mid = [(b.lo[0] + b.hi[0]) / 2.0, (b.lo[1] + b.hi[1]) / 2.0, (b.lo[2] + b.hi[2]) / 2.0];
                                let at = centre + turn * Vec3::new(mid[0] as f32, (mid[2] - size[2] / 2.0) as f32, -mid[1] as f32);
                                let big = Vec3::new((b.hi[0] - b.lo[0]) as f32, (b.hi[2] - b.lo[2]) as f32, (b.hi[1] - b.lo[1]) as f32);
                                let (ink, rough, metal) = match look {
                                    Paint::Made(Made::Timber) => (theme::casework(), 0.6, 0.0),
                                    Paint::Made(Made::Worktop) => (theme::worktop(), 0.35, 0.0),
                                    Paint::Made(Made::Porcelain) => (theme::porcelain(), 0.2, 0.0),
                                    Paint::Made(Made::Fabric) => (theme::fabric(), 0.95, 0.0),
                                    Paint::Made(Made::Steel) => (theme::steel(), 0.32, 0.85),
                                    Paint::Made(Made::Enamel) => (theme::enamel(), 0.45, 0.1),
                                    Paint::Front => (mix(theme::casework(), theme::porcelain(), 0.2), 0.55, 0.0),
                                    Paint::Shade => (mix(theme::casework(), theme::ink(), 0.75), 0.9, 0.0),
                                    Paint::Pull => (theme::ink_soft(), 0.35, 0.6),
                                    Paint::Tap => (mix(theme::steel(), theme::ink(), 0.45), 0.25, 0.8),
                                    Paint::Glass => (theme::ink(), 0.15, 0.2),
                                    Paint::Stone => (mix(theme::worktop(), theme::ink(), 0.25), 0.35, 0.0),
                                    Paint::Copper => (Color::srgb(0.72, 0.43, 0.24), 0.35, 0.7),
                                };
                                let solid = if b.round { solids.cylinder.clone() } else { solids.cube.clone() };
                                build.piece(&p.path, p.system.as_ref(), solid, Transform { translation: at, rotation: turn, scale: big }, ink, rough, metal, false);
                                if on_plan_view && plan {
                                    outline_on_plan(&mut build.drawing.lines, at, turn, big, b.round);
                                }
                            }
                        }
                        None => {
                            build.piece(&p.path, p.system.as_ref(), solids.cube.clone(), Transform { translation: centre, rotation: turn, scale }, paint, rough, metal, false);
                            if on_plan_view {
                                outline_on_plan(&mut build.drawing.lines, centre, turn, scale, false);
                            }
                        }
                    }
                }
                let h = scale / 2.0;
                let corner = |x: f32, y: f32, z: f32| centre + turn * Vec3::new(x * h.x, y * h.y, z * h.z);
                build.drawing.frames.push((
                    p.path.clone(),
                    box_edges([corner(-1.0, -1.0, -1.0), corner(1.0, -1.0, -1.0), corner(1.0, -1.0, 1.0), corner(-1.0, -1.0, 1.0), corner(-1.0, 1.0, -1.0), corner(1.0, 1.0, -1.0), corner(1.0, 1.0, 1.0), corner(-1.0, 1.0, 1.0)]),
                ));
                // Seen through the house a white panelboard and a white receptacle were lost in white glass: what is set down and
                // stands solid there is lined in its own trade's color, as the runs are colored by theirs.
                if show.ghost && !on_plan_view && !on_bench && matches!(p.kind, Kind::Equipment | Kind::Fixture) {
                    let edges = build.drawing.frames.last().map(|(_, e)| e.clone()).unwrap_or_default();
                    build.drawing.lines.extend(edges.into_iter().map(|(a, b)| (a, b, colour, false)));
                }
            }
        }
    }

    build.unshaded = false;

    // ---- The floors' joists (call 177) ----
    // Where a priced line names them and the way they run is said: the members the model
    // lays out (`building::frames`), each a board 1 1/2 in thick and as deep as the line
    // says, hung from the top of its floor; and the rim at their ends. Under Framing, with
    // the floor as it is (glass, when the house is seen through).
    build.wash = None;
    build.work = None;
    if show.framing && show.architecture && !on_plan_view && !on_bench {
        for frame in snap.frames.iter().filter(|f| f.kind == Kind::Floor && f.said) {
            let Some(floor) = snap.drawn.iter().find(|p| p.path == frame.path) else { continue };
            let Shape::Floor { top, .. } = &floor.shape else { continue };
            if !panels_show(&show, floor) {
                continue;
            }
            build.work = snap.work.get(&frame.path).copied();
            if build.work == Some(buildos_world::WorkStatus::Demolish) && !show.demolition {
                continue;
            }
            let depth = frame.depth as f32;
            let thick = buildos_world::building::members::MEMBER_THICKNESS_FT as f32;
            for [a, b] in frame.members.iter().chain(frame.rim.iter()) {
                let (va, vb) = (to_view(origin, [a[0], a[1], *top]), to_view(origin, [b[0], b[1], *top]));
                let length = va.distance(vb);
                if length < 1.0e-4 {
                    continue;
                }
                let turn = Quat::from_rotation_y((b[1] - a[1]).atan2(b[0] - a[0]) as f32);
                build.piece(&frame.path, None, solids.cube.clone(), Transform { translation: (va + vb) / 2.0 - Vec3::Y * (depth / 2.0), rotation: turn, scale: Vec3::new(length, depth, thick) }, theme::lumber(), 0.85, 0.0, false);
            }
        }
    }

    // ---- The roof ----
    build.wash = None;
    build.work = None;
    // In 3D the roof is drawn with every level on show, and with the top level alone on
    // show: it sits on that one. (It was drawn only with every level showing, and a job
    // with one level has no such choice: its roof was never drawn.) On the plan of one
    // level it is its lines, broken, further down.
    let top_level = snap.storeys.iter().filter(|s| s.elevation.is_some()).max_by(|a, b| a.elevation.unwrap_or(0.0).total_cmp(&b.elevation.unwrap_or(0.0))).map(|s| s.path.clone());
    let roof_in_3d = show.storey.is_none() || (!on_plan_view && show.storey == top_level);
    if show.roof && roof_in_3d && !on_bench {
        build.drawing.roof_dressed = !show.certainty && !snap.planes.is_empty() && snap.planes.iter().all(|p| p.area.is_some() && snap.dress.roofs.contains_key(&p.path));
        for info in &snap.planes {
            build.wash = show.certainty.then(|| theme::certainty(info.worst()));
            // A plane is as its roof is, unless it is marked itself.
            build.work = snap.work.get(&info.path).or_else(|| snap.work.get(&snap.roof_path)).copied();
            if build.work == Some(buildos_world::WorkStatus::Demolish) && !show.demolition {
                continue;
            }
            let Some(plane) = &info.solid else { continue };
            let positions: Vec<Vec3> = plane.points.iter().map(|p| to_view(origin, [p[0], p[1], plane.height_at(*p)])).collect();
            let tris = triangles(&plane.points);
            if tris.is_empty() {
                continue;
            }
            let normal = facing(&positions);
            // What it is covered with, when anything priced on it says (call 58). A
            // plane with no area is a fault; one nothing names a roofing for is bare.
            let said = snap.dress.roofs.get(&info.path).filter(|_| info.area.is_some());
            match said {
                Some(r) => {
                    let pattern = patterns.of(images, dress::Look::of_roofing(r.what), r.tone.map(|t| t.rgb), show.existing && build.work == Some(buildos_world::WorkStatus::Existing));
                    // Its courses run level, along the plane's own eave, the first one at the eave, at the exposure its line gives.
                    let exposure = snap.dress.exposures.get(&info.path).map(|x| x.feet as f32);
                    let (lay, foot) = dress::on_the_slope(&positions, normal, dress::Look::of_roofing(r.what), exposure);
                    let mut skin = dress::Skin::default();
                    skin.add_from(&positions, &tris, normal, Some(lay), foot);
                    build.pattern = Some(pattern.clone());
                    build.piece(&info.path, None, meshes.add(skin.mesh()), Transform::IDENTITY, theme::dressed(), pattern.rough, pattern.metal, true);
                }
                None => {
                    let paint = if info.area.is_some() { theme::roof_bare() } else { theme::hex(0xE2A9A2) };
                    let mut faces = Faces::new();
                    faces.add(&positions, &tris, normal);
                    build.piece(&info.path, None, meshes.add(faces.mesh()), Transform::IDENTITY, paint, 0.8, 0.0, true);
                }
            }
            build.wash = None;
            build.work = None;
            let lifted: Vec<Vec3> = positions.iter().map(|p| *p + normal * 0.06).collect();
            build.drawing.frames.push((info.path.clone(), (0..lifted.len()).map(|i| (lifted[i], lifted[(i + 1) % lifted.len()])).collect()));
            // The rafters of this plane, where a priced line names them (call 177): laid by
            // the model on the plan, lifted onto the plane's own slope, each a board 1 1/2 in
            // thick and as deep as the line says, under the plane's surface.
            if let (true, Some(frame)) = (show.framing && !on_plan_view, snap.frames.iter().find(|f| f.kind == Kind::RoofPlane && f.path == info.path)) {
                let depth = frame.depth as f32;
                let thick = buildos_world::building::members::MEMBER_THICKNESS_FT as f32;
                for [a, b] in &frame.members {
                    let (pa, pb) = (to_view(origin, [a[0], a[1], plane.height_at(*a)]), to_view(origin, [b[0], b[1], plane.height_at(*b)]));
                    let length = pa.distance(pb);
                    if length < 1.0e-4 {
                        continue;
                    }
                    let dir = (pb - pa) / length;
                    // Its section square to the slope: across it level, and its depth under the surface.
                    let side = dir.cross(Vec3::Y).normalize_or(Vec3::X);
                    let upward = dir.cross(side).normalize_or(Vec3::Y);
                    // Whichever way up it comes, the three stay a right-handed set: turned
                    // together (side and up both reversed), never one of them alone.
                    let (side, upward) = if upward.y < 0.0 { (-side, -upward) } else { (side, upward) };
                    let turn = Quat::from_mat3(&Mat3::from_cols(side, upward, dir));
                    build.piece(&info.path, None, solids.cube.clone(), Transform { translation: (pa + pb) / 2.0 - upward * (depth / 2.0), rotation: turn, scale: Vec3::new(thick, depth, length) }, theme::lumber(), 0.85, 0.0, false);
                }
            }
        }
        // The gutters are hung when every one is known, so that two that meet can be joined.
        let mut gutters: Vec<(String, Vec3, Vec3, Vec3, Color, f32)> = Vec::new();
        for line in &snap.lines {
            let Some([a, b]) = line.ends else { continue };
            let (a, b) = (to_view(origin, a), to_view(origin, b));
            let lift = Vec3::new(0.0, 0.05, 0.0);
            // No length: drawn broken and red, which no kind of line is.
            // A line with no length is a fault, and is always drawn.
            // In the view of how sure each thing is, a line says how sure it is and not
            // what it is: an orange hip read as Assumed there (J25B-15).
            let (colour, broken) = if line.length.is_none() {
                (theme::drawn_red(), true)
            } else if show.certainty {
                (theme::status_ink(line.status), false)
            } else {
                (theme::line_colour(line.kind), false)
            };
            if !show.ghost && broken {
                build.drawing.lines.push((a + lift, b + lift, colour, broken));
            } else if !show.ghost {
                build.drawing.roof_lines.push((a + lift, b + lift, colour));
            }
            build.drawing.frames.push((line.path.clone(), vec![(a + lift, b + lift)]));
            // Under each outer edge of the roof, the roof's own edge; and where the job has no walls
            // of its own, a wall down to the datum. Both are for the eye only.
            if matches!(line.kind, Kind::Eave | Kind::Rake) && a.y > ROOF_EDGE_FT + 0.5 && b.y > ROOF_EDGE_FT + 0.5 {
                let mut normal = (b - a).with_y(0.0).cross(Vec3::Y).normalize_or_zero();
                let inside = line.planes.iter().find_map(|p| snap.planes.iter().find(|x| x.path == *p)).and_then(|p| p.solid.as_ref()).map(|solid| {
                    let n = solid.points.len().max(1) as f64;
                    to_view(origin, [solid.points.iter().map(|q| q[0]).sum::<f64>() / n, solid.points.iter().map(|q| q[1]).sum::<f64>() / n, 0.0])
                });
                if inside.is_some_and(|c| normal.dot(((a + b) / 2.0 - c).with_y(0.0)) < 0.0) {
                    normal = -normal;
                }
                let (fa, fb) = (a - Vec3::Y * ROOF_EDGE_FT, b - Vec3::Y * ROOF_EDGE_FT);
                let mut edge = Faces::new();
                edge.quad([a, b, fb, fa], normal);
                let alpha = if show.ghost { 0.06 } else { 1.0 };
                let blend = if show.ghost { AlphaMode::Blend } else { AlphaMode::Opaque };
                let roof_edge = build.materials.add(StandardMaterial { base_color: theme::roof_edge().with_alpha(alpha), perceptual_roughness: 0.8, double_sided: true, cull_mode: None, alpha_mode: blend, ..default() });
                if !trimmed_fascia.contains(&line.path) {
                    view.tag(build.commands.spawn((Mesh3d(meshes.add(edge.mesh())), MeshMaterial3d(roof_edge), NotShadowCaster)));
                }
                // A gutter where one is priced on the eave: hung on the fascia, 5 in out.
                if let Some(g) = snap.dress.gutters.get(&line.path).filter(|_| line.kind == Kind::Eave) {
                    let paint = g.tone.map(|t| Color::srgb_u8(t.rgb[0], t.rgb[1], t.rgb[2])).unwrap_or(theme::trim());
                    gutters.push((line.path.clone(), a, b, normal, paint, if g.tone.is_some_and(|t| t.word == "copper") { 0.7 } else { 0.0 }));
                }
                if !has_walls {
                    let mut face = Faces::new();
                    face.quad([fa, fb, fb.with_y(0.0), fa.with_y(0.0)], normal);
                    let wall = build.materials.add(StandardMaterial { base_color: theme::wall().with_alpha(alpha), perceptual_roughness: 0.95, double_sided: true, cull_mode: None, alpha_mode: blend, ..default() });
                    view.tag(build.commands.spawn((Mesh3d(meshes.add(face.mesh())), MeshMaterial3d(wall))));
                }
            }
        }
        let runs: Vec<(Vec3, Vec3, Vec3)> = gutters.iter().map(|g| (g.1, g.2, g.3)).collect();
        for ((path, a, b, normal, paint, metal), mitre) in gutters.into_iter().zip(gutter_mitres(&runs)) {
            let hung = dress::Part { o: a, x: (b - a).normalize_or(Vec3::X), y: Vec3::Y, z: normal };
            let mut gutter = dress::Skin::default();
            gutter.run(&hung, a.distance(b), [-4.5 / 12.0, -0.6 / 12.0], [0.02, 5.0 / 12.0], mitre);
            build.wash = None;
            build.work = None;
            build.piece(&path, None, meshes.add(gutter.mesh()), Transform::IDENTITY, paint, 0.6, metal, true);
        }
        // ---- Hip and ridge caps, where the estimate prices them ----
        let capped = capped_lines(&mut doc.job, &snap.lines);
        for line in &snap.lines {
            let (Some([a, b]), true) = (line.ends, capped.contains(&line.path)) else { continue };
            build.work = snap.work.get(&line.path).or_else(|| snap.work.get(&snap.roof_path)).copied();
            if build.work == Some(buildos_world::WorkStatus::Demolish) && !show.demolition {
                continue;
            }
            build.wash = show.certainty.then(|| theme::certainty(line.status));
            for info in snap.planes.iter().filter(|p| line.planes.contains(&p.path)) {
                let Some(solid) = &info.solid else { continue };
                let paint = snap.dress.roofs.get(&info.path).map(|r| dress::cap_colour(r.what, r.tone.map(|t| t.rgb))).unwrap_or_else(theme::roof_edge);
                let q = cap_past_eave(cap_strip(a, b, solid), solid).map(|p| to_view(origin, p));
                let mut normal = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y);
                if normal.y < 0.0 {
                    normal = -normal;
                }
                let mut skin = dress::Skin::default();
                skin.quad(q, normal, None);
                // The cap's lower edge, which is what reads against the slope.
                let drop = Vec3::Y * CAP_PROUD_FT as f32;
                // Each plumb face takes the light of the way it faces, square to itself: at the foot of a hip the end lies along the eave,
                // and lit as if it looked down the hip the sunny side was a black block on a white fascia.
                let mut plumb = |top: Vec3, low: Vec3, deep: f32, out: Vec3| {
                    let square = (low - top).with_y(0.0).cross(Vec3::Y).normalize_or(out);
                    skin.quad([top, low, low - drop * deep, top - drop * deep], if square.dot(out) < 0.0 { -square } else { square }, None);
                };
                plumb(q[3], q[2], 1.0, ((q[2] + q[3]) / 2.0 - (q[0] + q[1]) / 2.0).with_y(0.0).normalize_or(Vec3::X));
                // And its two ends, closed down into the roof: an open one showed dark under it.
                let along = (q[1] - q[0]).with_y(0.0).normalize_or(Vec3::X);
                plumb(q[0], q[3], 1.3, -along);
                plumb(q[1], q[2], 1.3, along);
                build.piece(&line.path, None, meshes.add(skin.mesh()), Transform::IDENTITY, paint, 0.85, 0.0, true);
            }
        }
        build.wash = None;
        build.work = None;
    }
    // ---- The outside trim (call 184): each piece the model lays, drawn as a board ----
    // Fascia, soffit, rake fascia and rake soffit hang from the roof's edges; corner boards and casing stand 3/4 in
    // proud of a wall's outside face. Each piece is where `trim::lay` puts it, its size the model's; only its ends are
    // dressed here, for the eye (`trim_boards`). A click on one is a click on what it trims. It casts and takes shadow as the
    // rest of the house does. The roof's trim goes with the roof, the wall's with the wall's level and the finishes.
    if trim_on {
        let boards = trim_boards(&snap.trim.pieces);
        let fascia = fascia_ends(&snap.trim.pieces, &boards);
        let to_dir = |v: [f64; 3]| Vec3::new(v[0] as f32, v[2] as f32, -v[1] as f32);
        for ((piece, board), ends) in snap.trim.pieces.iter().zip(&boards).zip(&fascia) {
            let Some(b) = board else { continue };
            if matches!(piece.kind, PieceKind::Fascia | PieceKind::RakeFascia | PieceKind::Soffit | PieceKind::RakeSoffit) {
                if !(show.roof && roof_in_3d) {
                    continue;
                }
            } else {
                let on = snap.trim_on.get(&piece.of);
                if !show.architecture || !show.finishes || show.storey.as_ref().is_some_and(|s| on != Some(s)) || on.is_some_and(|s| show.off_levels.contains(s)) {
                    continue;
                }
            }
            build.work = snap.work.get(&piece.of).copied();
            if build.work == Some(buildos_world::WorkStatus::Demolish) && !show.demolition {
                continue;
            }
            build.wash = show.certainty.then(|| theme::certainty(piece.status));
            let turn = Quat::from_mat3(&Mat3::from_cols(to_dir(b.along), to_dir(b.across), to_dir(b.out)));
            let scale = Vec3::new(b.size[0] as f32, b.size[1] as f32, b.size[2] as f32);
            // Casing has its line of shadow on the wall behind it, as the casing of `dress` has (contract 490D, point 5).
            if piece.kind == PieceKind::Casing {
                let edge = f64::from(dress::EDGE);
                let behind = v_add(b.centre, v_mul(b.out, 0.03125 / 12.0 - b.size[2] / 2.0));
                let scale = Vec3::new((b.size[0] + 2.0 * edge) as f32, (b.size[1] + 2.0 * edge) as f32, 0.0625 / 12.0);
                build.piece(&piece.of, None, solids.cube.clone(), Transform { translation: to_view(origin, behind), rotation: turn, scale }, theme::trim_edge(), 0.95, 0.0, true);
            }
            // A corner board stops under the roof: the model takes it to the wall's top at the
            // wall's center line, and its face stands out past that, where the roof is lower.
            let under: Vec<buildos_world::roof::SolidPlane> = if show.roof && roof_in_3d && piece.kind == PieceKind::CornerBoard { snap.planes.iter().filter_map(|p| p.solid.clone()).collect() } else { Vec::new() };
            if let Some(cut) = ends.or_else(|| cut_under(b, &under)) {
                let at = cut.map(|c| to_view(origin, c));
                build.piece(&piece.of, None, meshes.add(board_skin(&at).mesh()), Transform::IDENTITY, theme::trim_paint(), 0.55, 0.0, true);
                continue;
            }
            build.piece(&piece.of, None, solids.cube.clone(), Transform { translation: to_view(origin, b.centre), rotation: turn, scale }, theme::trim_paint(), 0.55, 0.0, true);
        }
        build.wash = None;
        build.work = None;
    }
    // On the plan of one level the roof over it is drawn as a plan draws what is
    // overhead: its lines, broken. (With every level on show the roof itself is drawn.)
    // Only over the level the roof sits on: the roof's hips on a foundation plan are
    // not a drawing anyone reads, and the Roof switch reads off there (J21-19).
    if show.roof && show.storey.is_some() && show.storey == top_level && on_plan_view && !show.ghost {
        for line in &snap.lines {
            let Some([a, b]) = line.ends else { continue };
            let (a, b) = (to_view(origin, a), to_view(origin, b));
            build.drawing.lines.push((a, b, theme::ink_soft(), true));
        }
        // A plane has its outline here too, so that one picked on the plan (a click
        // inside it) is marked as anything selected is: it was picked and its panel
        // opened, with nothing on the plan to say which plane it was.
        for info in &snap.planes {
            let Some(plane) = &info.solid else { continue };
            let at: Vec<Vec3> = plane.points.iter().map(|p| to_view(origin, [p[0], p[1], plane.height_at(*p)]) + Vec3::Y * 0.06).collect();
            build.drawing.frames.push((info.path.clone(), (0..at.len()).map(|i| (at[i], at[(i + 1) % at.len()])).collect()));
        }
    }
    // A wall's two faces stop at a door's jambs, at a window's (which has them in its own fine line) and at those of an
    // opening that goes to the floor.
    let breaks_it = |o: &&(String, Kind, [Vec3; 4])| matches!(o.1, Kind::Door | Kind::Window) || matches!(build.drawing.on_plan.get(&o.0), Some(PlanOpening::Open { to_floor: true, .. }));
    let gaps: Vec<[Vec3; 4]> = build.drawing.openings.iter().filter(breaks_it).map(|o| o.2).collect();
    build.drawing.wall_ink = opened(joined(&build.drawing.walls), &gaps);
}

/// What is left of a thing with the level over its own off.
pub enum Left {
    Whole,
    /// A run that rises out of its level: the part below the level's top, and where it is cut.
    Cut(Shape, [f64; 3]),
    /// All of it is over the level's top.
    Nothing,
}

/// A run and its fittings are held by the level they start in and may rise through the next. With a level over theirs off,
/// they are drawn to that level's floor and no higher: a riser stood in the air above the walls (contract 490D, point 8).
/// Only what is drawn changes; the run is whole in the job and in every figure.
pub fn left_of(snap: &Snapshot, show: &crate::model::Show, p: &buildos_world::building::Placement) -> Left {
    if !(p.kind.is_segment() || p.kind == Kind::Fitting) {
        return Left::Whole;
    }
    let Some(own) = p.storey.as_ref().and_then(|s| snap.storeys.iter().find(|x| x.path == *s)).and_then(|s| s.elevation) else { return Left::Whole };
    let off = |s: &str| show.storey.as_ref().is_some_and(|alone| alone != s) || show.off_levels.contains(s);
    let top = snap.storeys.iter().filter(|s| off(&s.path)).filter_map(|s| s.elevation).filter(|e| *e > own + 1e-6).min_by(f64::total_cmp);
    let Some(top) = top else { return Left::Whole };
    match &p.shape {
        Shape::Run { a, b, round, rect } => {
            let (a_over, b_over) = (a[2] > top + 1e-6, b[2] > top + 1e-6);
            if a[2].min(b[2]) >= top - 1e-6 {
                return Left::Nothing;
            }
            if !a_over && !b_over {
                return Left::Whole;
            }
            let t = (top - a[2]) / (b[2] - a[2]);
            let at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, top];
            let (a, b) = if a_over { (at, *b) } else { (*a, at) };
            Left::Cut(Shape::Run { a, b, round: *round, rect: *rect }, at)
        }
        Shape::Box { at, size, .. } if at[2] + size[2] / 2.0 >= top - 1e-6 => Left::Nothing,
        _ => Left::Whole,
    }
}

/// The mark on a cut run: its section's outline and a cross in it, as a plan marks a riser cut through. Never under 3 in
/// across, so that a pipe's is seen.
fn cut_mark(shape: &Shape, at: Vec3) -> Vec<(Vec3, Vec3)> {
    let Shape::Run { round, rect, .. } = shape else { return Vec::new() };
    let half = |v: f64| (v as f32 / 2.0).max(0.125);
    let at = at + Vec3::Y * 0.02;
    let (x, z) = rect.map_or_else(|| (half(round.unwrap_or(0.0)), half(round.unwrap_or(0.0))), |(w, d)| (half(w), half(d)));
    let mut lines = Vec::new();
    if rect.is_some() {
        let c = [Vec3::new(-x, 0.0, -z), Vec3::new(x, 0.0, -z), Vec3::new(x, 0.0, z), Vec3::new(-x, 0.0, z)].map(|c| at + c);
        lines.extend((0..4).map(|i| (c[i], c[(i + 1) % 4])));
        lines.extend([(c[0], c[2]), (c[1], c[3])]);
    } else {
        let on = |i: usize| at + Quat::from_rotation_y(i as f32 * std::f32::consts::TAU / 16.0) * Vec3::X * x;
        lines.extend((0..16).map(|i| (on(i), on(i + 1))));
        lines.extend([(on(2), on(10)), (on(6), on(14))]);
    }
    lines
}

/// How far under its own top a footing is drawn, so that the floor on it covers it.
const FOOTING_UNDER: f32 = 0.25 / 12.0;

/// The wall that corners with this one at this end of it, on the plan.
fn corner_neighbor<'a>(drawn: &'a [buildos_world::building::Placement], wall: &buildos_world::building::Placement, at: [f64; 2]) -> Option<&'a buildos_world::building::Placement> {
    let Shape::Wall { a, b, thickness, .. } = &wall.shape else { return None };
    let way = |a: [f64; 2], b: [f64; 2]| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let mine = way(*a, *b);
    drawn.iter().find(|q| {
        let Shape::Wall { a: qa, b: qb, thickness: t, .. } = &q.shape else { return false };
        let theirs = way(*qa, *qb);
        q.kind == Kind::Wall && q.path != wall.path && q.storey == wall.storey && (mine[0] * theirs[1] - mine[1] * theirs[0]).abs() > 0.2 && [qa, qb].iter().any(|e| (e[0] - at[0]).hypot(e[1] - at[1]) <= (thickness + t) / 2.0 + 0.05)
    })
}

/// The hips and ridges a line prices a cap on: on the edge itself, or on the roof or the plane it is part of.
fn capped_lines(job: &mut buildos_world::Job, lines: &[crate::model::LineInfo]) -> std::collections::HashSet<String> {
    use buildos_world::components::{Cost, Node};
    let mut out = std::collections::HashSet::new();
    for line in lines.iter().filter(|l| matches!(l.kind, Kind::Ridge | Kind::Hip)) {
        let mut on = vec![line.path.clone()];
        for plane in &line.planes {
            on.push(plane.clone());
            on.extend(job.find(plane).and_then(|e| job.world.get::<Node>(e)).and_then(|n| n.parent.clone()));
        }
        let priced = on.iter().any(|path| {
            let Some(e) = job.find(path) else { return false };
            let Some(kind) = job.world.get::<Kind>(e).copied() else { return false };
            let Some(cost) = job.world.get::<Cost>(e) else { return false };
            cost.lines.iter().filter(|l| !l.off).any(|l| {
                let (ridge, hip) = dress::cap_in(kind, &l.description, &l.quantity);
                (line.kind == Kind::Ridge && ridge) || (line.kind == Kind::Hip && hip)
            })
        });
        if priced {
            out.insert(line.path.clone());
        }
    }
    out
}

/// A line as the dashes it is drawn in, in the job's own feet: 9 in, and 4 1/2 in between.
fn dashes(a: Vec3, b: Vec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    const DASH: f32 = 0.75;
    const STEP: f32 = 1.125;
    let length = a.distance(b);
    let way = (b - a).normalize_or_zero();
    (0..(length / STEP).ceil() as usize).map(move |i| i as f32 * STEP).map(move |from| (a + way * from, a + way * (from + DASH).min(length)))
}

/// Whether a roof's edges are drawn in their takeoff colours: on a plan, on a roof not yet dressed, and while something of the roof
/// is selected. The legend asks the same (contract 495K).
pub fn edges_in_colour(doc: &Doc, snap: &Snapshot, drawing: &Drawing, plan: bool) -> bool {
    let of_the_roof = doc.selected.as_ref().is_some_and(|s| snap.planes.iter().any(|p| p.path == *s) || snap.lines.iter().any(|l| l.path == *s) || snap.roof_path == *s);
    plan || !drawing.roof_dressed || of_the_roof
}

/// A placed thing on plan is drawn as a plan draws it: each of its blocks outlined in
/// ink, seen from above. (A white lavatory on white paper with no edge could not be
/// found: J25A-1.) `at` is the block's middle, `big` its size in the view's frame.
fn outline_on_plan(lines: &mut Vec<(Vec3, Vec3, Color, bool)>, at: Vec3, turn: Quat, big: Vec3, round: bool) {
    let top = Vec3::Y * (big.y / 2.0 + 0.03);
    let corners: Vec<Vec3> = if round {
        (0..24).map(|i| (i as f32 / 24.0 * std::f32::consts::TAU).sin_cos()).map(|(sin, cos)| at + top + turn * Vec3::new(cos * big.x / 2.0, 0.0, sin * big.z / 2.0)).collect()
    } else {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|(x, z)| at + top + turn * Vec3::new(x * big.x / 2.0, 0.0, z * big.z / 2.0)).collect()
    };
    for i in 0..corners.len() {
        // A lighter line than a wall's: on a drawing a fixture is not the heaviest thing.
        lines.push((corners[i], corners[(i + 1) % corners.len()], theme::ink_soft(), false));
    }
}

/// The way a flat outline in space faces, turned to the upper side.
pub fn facing(positions: &[Vec3]) -> Vec3 {
    let mut normal = Vec3::ZERO;
    for i in 0..positions.len() {
        let (u, v) = (positions[i], positions[(i + 1) % positions.len()]);
        normal += Vec3::new((u.y - v.y) * (u.z + v.z), (u.z - v.z) * (u.x + v.x), (u.x - v.x) * (u.y + v.y));
    }
    let normal = normal.normalize_or_zero();
    if normal.y < 0.0 {
        -normal
    } else {
        normal
    }
}

/// Light up what is pointed at and what is selected. A selected system keeps its colour
/// and glows, and everything on other systems goes grey, so the one system stands out.
pub fn tint(doc: Res<Doc>, snap: Res<Snapshot>, drawing: Res<Drawing>, mut materials: ResMut<Assets<StandardMaterial>>, mut shown: Local<(Option<String>, Option<String>, u64, u64, Vec<String>)>) {
    if shown.0 == doc.hover && shown.1 == doc.selected && shown.2 == doc.geometry && shown.3 == snap.revision && shown.4 == doc.together {
        return;
    }
    *shown = (doc.hover.clone(), doc.selected.clone(), doc.geometry, snap.revision, doc.together.clone());
    // A placed thing that is selected and in the same space as another is drawn red.
    let clashing = doc.selected.as_ref().filter(|p| snap.selected.as_ref().is_some_and(|s| stands(s.kind) && s.path == **p) && in_what(&snap, p).is_some());
    let a_system = doc.selected.as_ref().is_some_and(|s| drawing.surfaces.iter().any(|x| x.system.as_ref() == Some(s)));
    for surface in &drawing.surfaces {
        // On the bench the item is drawn as it is set down: it is not lit as a thing picked is.
        let chosen = doc.bench.is_none() && doc.is_selected(surface.path.as_str());
        let on_system = a_system && surface.system.as_ref() == doc.selected.as_ref();
        let pointed = doc.hover.as_deref() == Some(surface.path.as_str());
        let (colour, glow) = if chosen && clashing.is_some() {
            chosen_look(surface.colour, true)
        } else if chosen {
            let (colour, glow) = chosen_look(surface.colour, false);
            (colour.with_alpha(colour.alpha().max(0.55)), glow)
        } else if on_system {
            (surface.colour, LinearRgba::from(surface.colour) * 0.3)
        } else if pointed {
            (mix(surface.colour, Color::WHITE, 0.22).with_alpha(surface.colour.alpha().max(0.3)), LinearRgba::BLACK)
        } else if a_system && surface.system.is_some() {
            (mix(surface.colour, theme::hex(0xB8BEC6), 0.85), LinearRgba::BLACK)
        } else {
            (surface.colour, LinearRgba::BLACK)
        };
        let glow = LinearRgba::new(glow.red + surface.lift.red, glow.green + surface.lift.green, glow.blue + surface.lift.blue, glow.alpha);
        if let Some(mut material) = materials.get_mut(&surface.handle) {
            if material.base_color != colour || material.emissive != glow {
                material.base_color = colour;
                material.emissive = glow;
            }
        }
    }
}

/// The ground is paper on plan and a yard in 3D, whichever the view is now: it is not
/// left the colour it was drawn in when the view changes without anything being redrawn.
pub fn ground_tone(doc: Res<Doc>, ground: Query<&MeshMaterial3d<StandardMaterial>, With<Ground>>, mut seen: Query<(&mut Visibility, &mut Transform), With<Ground>>, snap: Res<Snapshot>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // The ground has a switch: off, what is under it is seen. On plan it is the paper
    // the drawing is on, and lies under the lowest thing drawn, so the plan of a
    // foundation is not hidden by the ground over it.
    let lowest = snap.drawn.iter().filter_map(|p| match &p.shape { Shape::Wall { base, .. } => Some(*base as f32), _ => None }).fold(0.0_f32, f32::min);
    let (want_seen, want_y) = (if doc.show.ground && doc.bench.is_none() { Visibility::Inherited } else { Visibility::Hidden }, if doc.plan { lowest - 0.5 } else { 0.0 } - 0.04);
    for (mut v, mut t) in &mut seen {
        if *v != want_seen {
            *v = want_seen;
        }
        if (t.translation.y - want_y).abs() > 1.0e-4 {
            t.translation.y = want_y;
        }
    }
    // On plan the paper is white as it is given, and not lit: lit, it was brighter than
    // the screen can show, and a panel's shadow laid over it was folded back to the
    // same white, so no panel had a shadow on plan (J22B-38, A2; measured 255 beside
    // every panel's edge). In 3D the yard is lit as everything is.
    let (want, as_given) = if doc.plan { (Color::WHITE, true) } else { (theme::yard(), false) };
    for handle in &ground {
        if materials.get(&handle.0).is_some_and(|m| m.base_color != want || m.unlit != as_given) {
            if let Some(mut material) = materials.get_mut(&handle.0) {
                material.base_color = want;
                material.unlit = as_given;
            }
        }
    }
}

/// The sun where the sun study puts it: the light that casts the shadows comes from there,
/// and the disc in the sky is there. It changes light only. Below the horizon there is no
/// sun and no light from it (the sky's own light is not changed); within eight degrees of
/// it the sun's light is let in gradually, as a low sun is.
pub fn sun_study(doc: Res<Doc>, mut last: Local<Option<(u32, u32)>>, mut light: Query<(&mut Transform, &mut DirectionalLight), (With<KeyLight>, Without<SunDisc>)>, mut disc: Query<(&mut Transform, &mut Visibility), (With<SunDisc>, Without<KeyLight>)>) {
    let now = (doc.sun.hour, doc.sun.month);
    if *last == Some(now) {
        return;
    }
    *last = Some(now);
    let (toward, height) = sun_at(now.0, now.1);
    for (mut t, mut sun) in &mut light {
        *t = Transform::from_translation(toward * 100.0).looking_at(Vec3::ZERO, Vec3::Y);
        sun.illuminance = SUN_LIGHT * (height / 8.0).clamp(0.0, 1.0);
    }
    for (mut t, mut seen) in &mut disc {
        t.translation = toward * 0.97;
        *seen = if height > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    }
}

/// A pose carried over so that what it looks at stands `off` dots (right and down) from the middle of the window: the camera looks at a point the
/// other way by what `off` covers of the ground there (a plan: a dot covers `distance * PLAN_HEIGHT / height` feet).
pub fn shift_pose(mut p: crate::nav::Pose, off: Vec2, height: f32, plan: bool) -> crate::nav::Pose {
    let wpp = if plan { p.distance * PLAN_HEIGHT / height.max(1.0) } else { 2.0 * (LENS / 2.0).tan() * stand_off(p.pitch, p.distance) / height.max(1.0) };
    let (sy, cy) = p.yaw.sin_cos();
    let (sp, cp) = p.pitch.sin_cos();
    let back = Vec3::new(sy * cp, sp, cy * cp);
    let right = Vec3::new(cy, 0.0, -sy);
    let up = right.cross(-back);
    p.target += -right * off.x * wpp + up * off.y * wpp;
    p
}

/// How far the middle of what the glass leaves free is from the middle of the window, in dots (right and down): the glass stands at the left
/// (the Job panel), at the top (the bars) and at the foot (the tools and the card of the tool in hand); with `panel`, at the right the panel for a
/// thing as well.
pub fn free_offset(doc: &Doc, k: f32, panel: bool) -> Vec2 {
    let (left, mut top, right, mut bottom) = crate::panels::glass_edges(doc);
    // On the plan the view's row (3D, Plan, Walk ...) stands over the top right of the drawing, under the price: the drawing is fitted under its
    // foot, so that it never stands over a corner of the plan with a tool in hand (call 257, point 1).
    if panel && doc.plan {
        top = top.max(crate::panels::views_foot());
    }
    // On the plan room is always left for the card of a tool's fields, whether or not a tool is in hand yet: nothing then moves when a tool is
    // taken or put down, and no click through `at` on the framed plan lands on the card (call 250, point 3).
    if panel && !crate::panels::strip_stands(doc) {
        bottom += 46.0 + 8.0;
    }
    let right = if panel && doc.bench.is_none() { right + RIGHT_W + theme::GAP } else { right };
    Vec2::new((left - right) * k / 2.0, (top - bottom) * k / 2.0)
}

/// How far the middle of the room the panels leave is from the middle of the window, in dots, on a small window (contract 498S): None on a wider one.
fn small_offset(doc: &Doc, snap: &Snapshot) -> Option<Vec2> {
    let (w, h) = doc.fit.window?;
    if doc.fit.width <= 0.0 || doc.fit.width >= crate::nav::SMALL_BELOW || doc.bench.is_some() {
        return None;
    }
    let free = crate::panels::free_room(doc, snap.verify.questions.len(), doc.plan).map(|v| v * w / doc.fit.width);
    Some(Vec2::new(free[0] + free[2] - w, free[1] + free[3] - h) / 2.0)
}

/// The band of the window the glass leaves free for a plan, as dots from the top and from the foot: the clusters and the next step at the top, and at
/// the foot the tools with room for the card of a tool's fields, whether or not a tool is in hand yet (call 258, point 3).
pub fn free_band(doc: &Doc, k: f32) -> (f32, f32) {
    let (_, mut top, _, mut bottom) = crate::panels::glass_edges(doc);
    top = top.max(crate::panels::views_foot());
    if !crate::panels::strip_stands(doc) {
        bottom += 46.0 + 8.0;
    }
    (top * k, bottom * k)
}

/// Coming onto the plan, the view backs off until the whole job stands in the part of the window the glass leaves free: it never comes nearer than
/// it was (call 258, point 3: the south of the sample house ran under the tool's strip at 1366 by 768).
pub fn plan_back_off(doc: &Doc, orbit: &mut Orbit, snap: &Snapshot) {
    let Some((lo, hi, _)) = snap.extent else { return };
    let (top, bottom) = free_band(doc, orbit.k);
    let free = orbit.view_h - top - bottom;
    if free < 120.0 {
        return;
    }
    let depth = (hi[1] - lo[1]) as f32 * 1.1;
    let needed = depth / free * orbit.view_h / PLAN_HEIGHT;
    if needed > orbit.distance {
        orbit.distance = needed;
    }
}

/// The window's height and the lettering's scale, for the fits.
pub fn track_view(mut orbit: ResMut<Orbit>, ui: Res<UiScale>, window: Query<&Window, With<PrimaryWindow>>) {
    let Ok(window) = window.single() else { return };
    let (h, k) = (window.height().max(1.0), ui.0.max(0.1));
    if orbit.view_h != h || orbit.k != k {
        orbit.view_h = h;
        orbit.k = k;
    }
}

/// How many frames of a job that opens with a house in it are set up as a plan is, and within how many of the window's first they are.
const PLAN_FRAMES: u8 = 3;
const OPENING_FRAMES: u8 = 12;

/// The window's first frames, counted: how many there have been, and how many were set up as a plan is.
#[derive(Default)]
pub struct Opening {
    frames: u8,
    asked: u8,
}

/// Whether this frame is set up without perspective though the view is not a plan. What draws a solid thing without perspective is made
/// ready only when it is first asked for, a while after, and until it is ready the thing is a blank in the plan: pipes, wire and floors
/// stood white on the first plan of a session (contract 472F, point 9). Asked for as the job opens, it is ready by the time a plan is.
/// Only as the job opens: nothing solid shows yet in any view, so nothing is seen of it. Later the view would jump.
fn first_plan_frame(opening: &mut Opening, plan: bool, house: bool) -> bool {
    opening.frames = opening.frames.saturating_add(1);
    if plan && house {
        opening.asked = PLAN_FRAMES;
    }
    if !house || opening.asked >= PLAN_FRAMES || opening.frames > OPENING_FRAMES {
        return false;
    }
    opening.asked += 1;
    true
}

/// Ease the camera toward where it is going, and set the lens for the view it is in.
pub fn place_camera(mut orbit: ResMut<Orbit>, doc: Res<Doc>, time: Res<Time>,  mut camera: Query<(&mut Transform, &mut Projection, Option<&mut DistanceFog>, &mut Tonemapping), (With<MainCamera>, Without<Sky>)>, mut sun: Query<&mut DirectionalLight, With<KeyLight>>, mut cascades: Query<&mut bevy::light::CascadeShadowConfig, With<KeyLight>>, mut sky: Query<(&mut Transform, &mut Visibility), (With<Sky>, Without<MainCamera>)>, drawing: Res<Drawing>, mut opening: Local<Opening>) {
    // A plan is a drawing, not a view: it has no shadows to hide what is on the floor.
    for mut light in &mut sun {
        if light.shadow_maps_enabled == doc.plan {
            light.shadow_maps_enabled = !doc.plan;
        }
    }
    let Ok((mut t, mut projection, fog, mut fold)) = camera.single_mut() else { return };
    // A plan is a drawing: its paper and inks go to the screen as they are.
    let wanted = if doc.plan { Tonemapping::None } else { FOLD };
    if *fold != wanted {
        *fold = wanted;
    }
    // On plan the eye goes straight overhead before the perspective is taken out.
    let (yaw, pitch) = if doc.plan { (0.0, 1.5607) } else { (orbit.yaw, orbit.pitch) };
    let ease = ease_of(time.delta_secs());
    let (target, distance) = (orbit.target, orbit.distance);
    let now = &mut orbit.now;
    now.0 = now.0.lerp(target, ease);
    now.1 += (yaw - now.1) * ease;
    now.2 += (pitch - now.2) * ease;
    now.3 += (distance - now.3) * ease;
    let (at, yaw, pitch, distance) = *now;
    if let Some(mut fog) = fog {
        let (start, end) = if doc.plan { (50_000.0, 90_000.0) } else { (distance * 2.2, distance * 7.0) };
        if !matches!(fog.falloff, FogFalloff::Linear { start: s, end: e } if (s - start).abs() < 0.5 && (e - end).abs() < 0.5) {
            fog.falloff = FogFalloff::Linear { start, end };
        }
    }
    // The perspective is taken out only when the eye is all but overhead, and by then
    // the eye has come in to where the lens frames the ground exactly as the plan
    // will (`stand_off`): no step in size at the moment one becomes the other.
    let overhead = doc.plan && (pitch - 1.5607).abs() < 0.004 && yaw.abs() < 0.02;
    if doc.walk {
        // On foot: the eye is at the target, looking where the yaw and pitch point.
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let looking = Vec3::new(-sy * cp, -sp, -cy * cp);
        *t = Transform::from_translation(at).looking_to(looking, Vec3::Y);
        if !matches!(&*projection, Projection::Perspective(p) if (p.fov - WALK_LENS).abs() < 1e-4) {
            *projection = Projection::from(PerspectiveProjection { fov: WALK_LENS, near: 0.2, far: 20_000.0, ..default() });
        }
    } else if overhead {
        // Straight down with north up, drawn without perspective: a plan.
        *t = Transform::from_translation(at.with_y(orbit.home.0.y * 2.4 + 80.0)).looking_at(at.with_y(0.0), Vec3::NEG_Z);
        let height = distance * PLAN_HEIGHT;
        let same = matches!(&*projection, Projection::Orthographic(o) if matches!(o.scaling_mode, ScalingMode::FixedVertical { viewport_height } if (viewport_height - height).abs() < 1e-3));
        if !same {
            *projection = Projection::from(OrthographicProjection { scaling_mode: ScalingMode::FixedVertical { viewport_height: height }, far: 2000.0, ..OrthographicProjection::default_3d() });
        }
    } else {
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let (lens, back) = (LENS, stand_off(pitch, distance));
        let mut eye = at + Vec3::new(sy * cp, sp, cy * cp) * back;
        // The view never passes through the ground (call 218, point 1): the eye stays a tenth of a foot over it while the ground is shown.
        if doc.show.ground && eye.y < 0.1 {
            eye.y = 0.1;
        }
        let up = if pitch > 1.5 { Vec3::NEG_Z } else { Vec3::Y };
        *t = Transform::from_translation(eye).looking_at(at, up);
        // What is drawn near and far follows the distance: a hinge at 6 in is whole, and so is the lot at 400 ft.
        let (near, far) = crate::nav::clip_planes(back);
        if !matches!(&*projection, Projection::Perspective(p) if (p.fov - lens).abs() < 1e-4 && (p.near - near).abs() < near * 0.02 && (p.far - far).abs() < far * 0.02) {
            *projection = Projection::from(PerspectiveProjection { fov: lens, near, far, ..default() });
        }
        // The shadow's finest picture is laid over what is near the eye: close in it is over the hinge, far out over the house.
        if let Ok(mut cascade) = cascades.single_mut() {
            let first = (back * 1.5).clamp(8.0, 180.0);
            if cascade.bounds.first().is_none_or(|b| (b - first).abs() > first * 0.15) {
                *cascade = CascadeShadowConfigBuilder { minimum_distance: near, first_cascade_far_bound: first, maximum_distance: 1600.0, ..default() }.build();
            }
        }
    }
    if first_plan_frame(&mut opening, doc.plan, !drawing.surfaces.is_empty()) {
        *projection = Projection::from(OrthographicProjection { scaling_mode: ScalingMode::FixedVertical { viewport_height: distance * PLAN_HEIGHT }, far: 2000.0, ..OrthographicProjection::default_3d() });
    }
    // The sky stays round the eye; a plan has none.
    for (mut dome, mut seen) in &mut sky {
        dome.translation = Vec3::new(t.translation.x, 0.0, t.translation.z);
        let want = if overhead { Visibility::Hidden } else { Visibility::Visible };
        if *seen != want {
            *seen = want;
        }
    }
}

/// Where the view stands, every frame it moves, to `<map file>.view` when the map is written (call 218, point 10): one line a frame,
/// `view<TAB>seconds<TAB>eye x y z<TAB>target x y z<TAB>distance<TAB>tilt in degrees<TAB>turn in degrees<TAB>flying or still<TAB>real seconds`, so that a
/// demonstration reads a dive, a pan or a flight as a curve. Nothing is written without the map.
pub fn trace_view(orbit: Res<Orbit>, time: Res<Time>, real: Res<Time<Real>>, camera: Query<&Transform, With<MainCamera>>, mut last: Local<Option<[f32; 9]>>, mut file: Local<Option<Option<String>>>) {
    let file = file.get_or_insert_with(|| std::env::var("BUILDOS_MAP").ok().map(|f| format!("{f}.view")));
    let (Some(file), Ok(t)) = (file.as_ref(), camera.single()) else { return };
    let (at, yaw, pitch, distance) = orbit.now;
    let eye = t.translation;
    let now = [eye.x, eye.y, eye.z, at.x, at.y, at.z, distance, pitch, yaw];
    if last.is_some_and(|l| l.iter().zip(&now).all(|(a, b)| (a - b).abs() < 1e-5)) {
        return;
    }
    *last = Some(now);
    let turn = yaw.to_degrees().rem_euclid(360.0);
    let turn = if turn > 180.0 { turn - 360.0 } else { turn };
    use std::io::Write;
    if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
        let _ = writeln!(log, "view\t{:.3}\t{:.3} {:.3} {:.3}\t{:.3} {:.3} {:.3}\t{:.3}\t{:.2}\t{:.2}\t{}\t{:.3}", time.elapsed_secs(), eye.x, eye.y, eye.z, at.x, at.y, at.z, distance, pitch.to_degrees(), turn, if orbit.flight.is_some() { "flying" } else { "still" }, real.elapsed_secs());
    }
}

/// The place the view turns about is marked while it turns: a ring and four ticks, drawn facing the eye (call 218, point 4).
pub fn pivot_mark(feel: Res<Feel>, buttons: Res<ButtonInput<MouseButton>>, camera: Query<&Transform, With<MainCamera>>, mut mark: Gizmos<Highlight>) {
    let (Some((Hold::Turn, at)), Ok(t)) = (feel.hold, camera.single()) else { return };
    if !buttons.any_pressed([MouseButton::Left, MouseButton::Right]) {
        return;
    }
    let r = (t.translation.distance(at) * 0.014).clamp(0.01, 6.0);
    let (right, up) = (t.right().as_vec3(), t.up().as_vec3());
    let ring = |k: f32| at + (right * (k * std::f32::consts::TAU / 28.0).cos() + up * (k * std::f32::consts::TAU / 28.0).sin()) * r;
    for k in 0..28 {
        mark.line(ring(k as f32), ring(k as f32 + 1.0), theme::accent());
    }
    for (a, b) in [(right, -right), (up, -up)] {
        mark.line(at + a * r * 1.5, at + a * r * 0.6, theme::accent());
        mark.line(at + b * r * 1.5, at + b * r * 0.6, theme::accent());
    }
}

/// The north arrow's needle and disc follow the view as it turns and leans (call 218, point 7).
pub fn north_follow(orbit: Res<Orbit>, mut rotor: Query<&mut UiTransform, (With<crate::panels::NorthRotor>, Without<crate::panels::NorthDisc>)>, mut disc: Query<&mut UiTransform, With<crate::panels::NorthDisc>>) {
    let a = crate::nav::north_arrow(orbit.now.1, orbit.now.2);
    for mut t in &mut rotor {
        t.rotation = Rot2::radians(a.needle);
    }
    for mut t in &mut disc {
        t.scale = Vec2::new(1.0, a.flat);
    }
}

/// With the Cabinets tool taken in hand on the plan, its card lies over the lower part of the window (call 197, point 11:
/// the south wall of a room was under it). The view eases so that what is drawn stands in the band above the card, below the
/// top bar's row: down and up, and zoomed out when it does not fit. It does nothing when the whole building already stands
/// clear of the card, and it is one ease, as any change of view is.
pub fn room_for_card(doc: Res<Doc>, snap: Res<Snapshot>, mut orbit: ResMut<Orbit>, window: Query<&Window, With<PrimaryWindow>>, card: Query<(&crate::theme::Named, &ComputedNode)>, mut was: Local<(bool, bool)>, ui: Res<UiScale>) {
    let in_hand = doc.plan && doc.bench.is_none() && !doc.walk && (doc.draw.tool == Some(crate::tools::Tool::Cabinets) || matches!(doc.entry, Some((crate::model::Entry::Cabinets, _))));
    if !in_hand {
        *was = (false, false);
        return;
    }
    if !was.0 {
        *was = (true, true);
    }
    if !was.1 {
        return;
    }
    let (Ok(window), Some((_, node))) = (window.single(), card.iter().find(|(n, _)| n.name == "Cabinets card")) else { return };
    let card_h = node.size.y * node.inverse_scale_factor;
    if card_h <= 0.0 {
        return;
    }
    let Some((lo, hi, _)) = snap.extent else {
        was.1 = false;
        return;
    };
    was.1 = false;
    let h = window.height().max(1.0);
    // The card and the bars are drawn in units the lettering's step scales (call 222): their edges are those units times the scale.
    let k = ui.0.max(0.1);
    let top = (TOP_H + 80.0) * k;
    let bottom = h - (crate::clusters::MARGIN + crate::panels::dock_height(&doc) + 10.0) * k - card_h * k - 14.0 * k;
    if bottom - top < 120.0 {
        return;
    }
    let per_px = orbit.distance * PLAN_HEIGHT / h;
    let (north, south) = (-(hi[1] - doc.origin[1]) as f32, -(lo[1] - doc.origin[1]) as f32);
    let (y_north, y_south) = (h / 2.0 + (north - orbit.target.z) / per_px, h / 2.0 + (south - orbit.target.z) / per_px);
    if y_north >= top && y_south <= bottom {
        return;
    }
    // Far enough out that the building's depth fits the band, never closer than it was.
    let depth = (south - north).max(1.0) * 1.08;
    let distance = orbit.distance.max(depth * h / (PLAN_HEIGHT * (bottom - top)));
    let per_px = distance * PLAN_HEIGHT / h;
    orbit.distance = distance;
    orbit.target.z = (north + south) / 2.0 - ((top + bottom) / 2.0 - h / 2.0) * per_px;
}

/// Whether the pointer is over a panel, as picking sees it; and whether the left button's
/// last press became a drag (a drag is not a click). Kept where any system can ask.
pub static OVER_PANEL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static DRAGGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Did the left button's last press slide or turn the view? Then its release selects
/// nothing and lets go of nothing.
pub fn dragged() -> bool {
    DRAGGED.load(std::sync::atomic::Ordering::Relaxed)
}

/// A hand has moved the view with the left button down: what it let go of is not a click. (The second window's plans say it too.)
pub fn mark_dragged() {
    DRAGGED.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// The distance a plan's view stands at for a thing of this radius (feet) to fill half its height.
pub fn plan_distance_for(radius: f32) -> f32 {
    (2.0 * radius / (0.5 * PLAN_HEIGHT)).max(crate::nav::MIN_DISTANCE)
}

/// The left button went down: whatever it does next, it has not dragged yet.
pub fn pressed(press: On<PointerPress>) {
    if press.button == PointerButton::Primary {
        DRAGGED.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The left button is down and the pointer has gone more than a few dots: a drag. The
/// pointer's own account of it comes before the click that ends it, even when the
/// press, the drag and the release all land in one slow frame, so a quick flick that
/// starts on a wall slides the view and selects nothing (J19-11).
pub fn dragging(drag: On<PointerDrag>) {
    if drag.button == PointerButton::Primary && drag.distance.length() > 5.0 {
        DRAGGED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Is this place in the window over the model, not over a panel? Panels float and can
/// be put away, so this is asked of what the pointer is over, not of fixed rectangles.
pub fn over_model_at(window: &Window, p: Vec2) -> bool {
    let (w, h) = (window.width(), window.height());
    p.x >= 0.0 && p.y >= 0.0 && p.x <= w && p.y <= h && !OVER_PANEL.load(std::sync::atomic::Ordering::Relaxed)
}

/// What the hand has hold of while a button is down.
#[derive(Clone, Copy, PartialEq)]
enum Hold {
    /// The ground: the place grabbed stays under the pointer.
    Ground,
    /// A turn about the place that was under the pointer at the press.
    Turn,
}

impl Feel {
    /// The place the view is turning about, while it is held.
    pub fn turning_about(&self) -> Option<Vec3> {
        self.hold.and_then(|(hold, at)| (hold == Hold::Turn).then_some(at))
    }
}

/// How the view feels under the hand: what a drag has hold of, and what carries on
/// after it is let go. (DECISIONS.md call 63 has where each figure comes from.)
#[derive(Resource, Default)]
pub struct Feel {
    hold: Option<(Hold, Vec3)>,
    /// Where the pointer was at the press, and how far it has gone since, in dots.
    pressed_at: Vec2,
    gone: f32,
    /// Carrying on after a release: the ground sliding (feet a second), and a turn
    /// (yaw and pitch, radians a second) about a place.
    slide: Vec3,
    spin: (Vec2, Vec3),
    /// When the left button last went down and where, for a double-click.
    last_press: Option<(f32, Vec2)>,
    /// Where the pointer was a frame ago.
    was: Option<Vec2>,
}

/// How far the eye stands from what it looks at. As far as the view says, until the eye
/// is nearly overhead; from there it comes in, to where the lens shows as much of the
/// ground as the plan does at that distance, so that a plan and a view from straight
/// above are the same size. (A turn in 3D stops short of where this begins.)
fn stand_off(pitch: f32, distance: f32) -> f32 {
    let t = ((pitch - 1.525) / (1.5567 - 1.525)).clamp(0.0, 1.0);
    let k = t * t * (3.0 - 2.0 * t);
    distance * (1.0 - k * (1.0 - PLAN_HEIGHT / (2.0 * (LENS / 2.0).tan())))
}

/// The height a level's z is in the view's own space.
pub fn to_height(origin: [f64; 3], z: f64) -> f32 {
    to_view(origin, [0.0, 0.0, z]).y
}

/// Where the eye stands, for where the view is going.
pub fn eye_of(orbit: &Orbit) -> Vec3 {
    let (sy, cy) = orbit.yaw.sin_cos();
    let (sp, cp) = orbit.pitch.sin_cos();
    orbit.target + Vec3::new(sy * cp, sp, cy * cp) * stand_off(orbit.pitch, orbit.distance)
}

/// The corners of a thing in the view's own space (feet), for framing it and for measuring it on the screen: its box, or
/// for a door or a window the hole it makes in its wall, or a roof plane's corners. Empty where it is not drawn.
pub fn corners_of(doc: &Doc, snap: &Snapshot, path: &str) -> Vec<Vec3> {
    let view = |p: [f64; 3]| to_view(doc.origin, p);
    let mut out: Vec<Vec3> = Vec::new();
    if let Some(p) = snap.drawn.iter().find(|p| p.path == path) {
        match &p.shape {
            Shape::Wall { a, b, base, height, thickness, .. } => {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let long = dx.hypot(dy).max(1e-9);
                let (nx, ny) = (-dy / long * thickness / 2.0, dx / long * thickness / 2.0);
                for q in [a, b] {
                    for side in [-1.0, 1.0] {
                        for z in [*base, base + height] {
                            out.push(view([q[0] + nx * side, q[1] + ny * side, z]));
                        }
                    }
                }
            }
            Shape::Floor { boundary, top, thickness } => {
                for q in boundary {
                    out.push(view([q[0], q[1], *top]));
                    out.push(view([q[0], q[1], top - thickness]));
                }
            }
            Shape::Run { a, b, round, rect } => {
                let r = round.map(|d| d / 2.0).or_else(|| rect.map(|(w, d)| w.max(d) / 2.0)).unwrap_or(0.1);
                for q in [a, b] {
                    for (dx, dy, dz) in [(r, r, r), (-r, -r, -r), (r, -r, r), (-r, r, -r)] {
                        out.push(view([q[0] + dx, q[1] + dy, q[2] + dz]));
                    }
                }
            }
            Shape::Box { at, size, angle } => {
                let (sin, cos) = angle.to_radians().sin_cos();
                for (u, v) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                    let (x, y) = (u * size[0], v * size[1]);
                    for z in [0.0, size[2]] {
                        out.push(view([at[0] + x * cos - y * sin, at[1] + x * sin + y * cos, at[2] + z]));
                    }
                }
            }
        }
        return out;
    }
    // A door or a window is a hole in a wall: [from, to] along it, [sill, head] above its base.
    for p in &snap.drawn {
        if let Shape::Wall { a, b, base, holes, .. } = &p.shape {
            if let Some((_, _, [from, to, sill, head])) = holes.iter().find(|h| h.0 == path) {
                let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
                for s in [from, to] {
                    for z in [sill, head] {
                        out.push(view([a[0] + (b[0] - a[0]) * s / long, a[1] + (b[1] - a[1]) * s / long, base + z]));
                    }
                }
                return out;
            }
        }
    }
    if let Some(solid) = snap.planes.iter().find(|p| p.path == path).and_then(|p| p.solid.as_ref()) {
        out.extend(solid.points.iter().map(|q| view([q[0], q[1], solid.height_at(*q)])));
    }
    out
}

/// A sphere round a set of corners: its middle and its radius.
pub fn sphere_of(corners: &[Vec3]) -> Option<(Vec3, f32)> {
    let first = *corners.first()?;
    let (lo, hi) = corners.iter().fold((first, first), |(lo, hi), c| (lo.min(*c), hi.max(*c)));
    Some(((lo + hi) / 2.0, (hi - lo).length() / 2.0))
}

/// Where a double-click on a thing that is selected ends: in front of the face clicked, the thing filling about half the window.
/// None where the click was not on the thing (then it closes on the place, as it did).
fn framed(doc: &Doc, snap: &Snapshot, path: &str, hit: Vec3, normal: Option<Vec3>, orbit: &Orbit) -> Option<crate::nav::Pose> {
    let (centre, radius) = sphere_of(&corners_of(doc, snap, path))?;
    if hit.distance(centre) > radius * 1.3 + 0.5 {
        return None;
    }
    let yaw = normal.filter(|n| n.x.hypot(n.z) > 0.3).map(|n| n.x.atan2(n.z)).unwrap_or(orbit.yaw);
    let distance = if doc.plan { plan_distance_for(radius) } else { crate::nav::framing_distance(radius, 0.5) };
    Some(crate::nav::Pose { target: centre, yaw, pitch: orbit.pitch.min(0.4), distance })
}

/// The view that frames what is built, by the arithmetic of the home: back 1.6 times the size of the reach, the middle on plan, 0.42 of the
/// height up. Not yet carried into the free part of the window (`shift_pose`).
pub fn built_pose(built: ([f64; 2], [f64; 2], f64), origin: [f64; 3]) -> crate::nav::Pose {
    let (lo, hi, top) = built;
    let (w, d) = ((hi[0] - lo[0]) as f32, (hi[1] - lo[1]) as f32);
    let size = (w * w + d * d + (top as f32).powi(2)).sqrt();
    let target = to_view(origin, [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, top * 0.42]);
    crate::nav::Pose { target, yaw: HOME_YAW, pitch: HOME_PITCH, distance: size * 1.6 }
}

/// The corners of what is drawn of the job over the ground, in the view's own space: the house (its walls, floors and roof), which a fit puts in the
/// middle of its room, and all the rest (a condenser on its pad, a drain run out to the street), which it holds in view. Where there is no house, what
/// there is stands for it. (What is under the ground is not seen, and does not lift the house in its room.)
fn job_points(doc: &Doc, snap: &Snapshot) -> (Vec<Vec3>, Vec<Vec3>) {
    let over = |path: &String| corners_of(doc, snap, path).into_iter().map(|p| p.with_y(p.y.max(0.0)));
    let (house, rest): (Vec<_>, Vec<_>) = snap.drawn.iter().partition(|p| matches!(p.shape, Shape::Wall { .. } | Shape::Floor { .. }));
    let mut house: Vec<Vec3> = house.iter().flat_map(|p| over(&p.path)).collect();
    house.extend(snap.planes.iter().flat_map(|p| over(&p.path)));
    let rest: Vec<Vec3> = rest.iter().flat_map(|p| over(&p.path)).collect();
    if house.is_empty() { (rest, Vec::new()) } else { (house, rest) }
}

/// The whole job fitted to the room the panels leave, on a window under `nav::SMALL_BELOW` units wide (contract 498S, point 1): `from` says which way
/// it is looked at. None on a wider window, on the bench and on a job with nothing drawn, which are framed as they were.
pub fn small_fit(doc: &Doc, snap: &Snapshot, from: crate::nav::Pose, plan: bool) -> Option<crate::nav::Pose> {
    let (w, h) = doc.fit.window?;
    if doc.fit.width <= 0.0 || doc.fit.width >= crate::nav::SMALL_BELOW || doc.bench.is_some() {
        return None;
    }
    let k = w / doc.fit.width;
    let free = crate::panels::free_room(doc, snap.verify.questions.len(), plan).map(|v| v * k);
    let (house, rest) = job_points(doc, snap);
    crate::nav::fit_in(&house, &rest, from, Vec2::new(w, h), free, plan)
}

/// F: the selected thing in view from the side the view is on, or, with nothing selected, the whole job (call 218, point 6).
/// Says what it framed.
pub fn frame(doc: &mut Doc, orbit: &mut Orbit, snap: &Snapshot) {
    let selected = doc.selected.clone().and_then(|path| sphere_of(&corners_of(doc, snap, &path)).map(|s| (path, s)));
    match selected {
        Some((path, (centre, radius))) => {
            let distance = if doc.plan { plan_distance_for(radius) } else { crate::nav::framing_distance(radius, 0.5) };
            let plan = doc.plan;
            let off = free_offset(doc, orbit.k, true);
            orbit.fly_to_thing(crate::nav::Pose { target: centre, yaw: orbit.yaw, pitch: orbit.pitch.min(0.4), distance }, plan, off);
            let name = snap.selected.as_ref().map(|e| e.name.clone()).filter(|n| !n.is_empty()).unwrap_or(path);
            doc.say(Tone::Done, format!("{} in view.", crate::panels::pretty(&name)));
        }
        None => {
            // On a small window, all that is drawn in the room the panels leave (contract 498S, point 1).
            let fit = small_fit(doc, snap, orbit.pose_home(), doc.plan);
            if let Some(fit) = fit {
                if doc.plan {
                    let before = small_fit(doc, snap, orbit.pose_home(), false).unwrap_or(orbit.pose_home());
                    orbit.plan_delta = Vec3::ZERO;
                    orbit.before_plan = Some((before, fit));
                }
                orbit.fly(fit);
                doc.say(Tone::Done, "The whole job, in view.");
                return;
            }
            // Where a drawing is laid in the job and something is built, the whole job is what is built (call 349); else it is the home.
            let to = match (snap.built, snap.drawings.is_empty()) {
                (Some(built), false) => {
                    let off = free_offset(doc, orbit.k, false);
                    shift_pose(built_pose(built, doc.origin), off, orbit.view_h, false)
                }
                _ => crate::nav::Pose { target: orbit.home.0, yaw: HOME_YAW, pitch: HOME_PITCH, distance: orbit.home.1 },
            };
            orbit.fly(to);
            doc.say(Tone::Done, "The whole job, in view.");
        }
    }
}

/// The ray under a place in the window, from where the view is going (not where it has
/// got to): its eye and its way.
fn ray_at(orbit: &Orbit, window: &Window, cursor: Vec2) -> (Vec3, Vec3) {
    let (sy, cy) = orbit.yaw.sin_cos();
    let (sp, cp) = orbit.pitch.sin_cos();
    let back = Vec3::new(sy * cp, sp, cy * cp);
    let eye = orbit.target + back * stand_off(orbit.pitch, orbit.distance);
    let right = Vec3::new(cy, 0.0, -sy);
    let up = right.cross(-back);
    let (w, h) = (window.width().max(1.0), window.height().max(1.0));
    let half = (LENS / 2.0).tan();
    let (nx, ny) = (cursor.x / w * 2.0 - 1.0, 1.0 - cursor.y / h * 2.0);
    (eye, (-back + right * (nx * half * w / h) + up * (ny * half)).normalize())
}

/// How far the view must slide for the place grabbed on the ground to be under the pointer again.
fn ground_shift(orbit: &Orbit, window: &Window, cursor: Vec2, grabbed: Vec3) -> Option<Vec3> {
    let (eye, way) = ray_at(orbit, window, cursor);
    on_level(eye, way, grabbed.y).map(|now| grabbed - now).filter(|s| s.length() < orbit.distance * 4.0)
}

/// One notch (or part of one) of the wheel closing on `place`, which stays under the pointer:
/// the eye and what it looks at come nearer by a tenth of what is left, and the view leans over
/// as it comes down (call 218, points 1 and 3). `tilt` is the switch "Tilt as I dive".
pub fn notch(orbit: &mut Orbit, place: Vec3, notches: f32, tilt: bool) {
    let was = orbit.distance;
    orbit.distance = (was * crate::nav::NOTCH.powf(notches)).clamp(crate::nav::MIN_DISTANCE, crate::nav::furthest(orbit.home.1, was));
    let by = orbit.distance / was;
    orbit.target = place + (orbit.target - place) * by;
    if tilt {
        let to = crate::nav::tilt_after(orbit.pitch, orbit.wish, orbit.distance, notches > 0.0);
        if to != orbit.pitch {
            turn_about(orbit, place, 0.0, to - orbit.pitch);
        }
    }
}

/// On plan a dot covers the same ground everywhere: how far the view slides, in feet, when a hand has hold of the ground and goes `moved`
/// dots, in a view `height` dots tall. The model window's drag and each half of the second window's are this one figure.
pub fn plan_drag(orbit: &Orbit, moved: Vec2, height: f32) -> Vec3 {
    let per_px = orbit.distance * PLAN_HEIGHT / height.max(1.0);
    Vec3::X * (-moved.x * per_px) + Vec3::Z * (-moved.y * per_px)
}

/// What a dot covers of the ground on plan, in feet, at a distance, in a view `height` dots tall.
pub fn plan_feet_per_dot(distance: f32, height: f32) -> f32 {
    distance * PLAN_HEIGHT / height.max(1.0)
}

/// The place on the ground a point `off` dots from the middle of a plan view is at, the view standing at `target`.
pub fn plan_place(target: Vec3, distance: f32, off: Vec2, height: f32) -> Vec3 {
    let per_px = plan_feet_per_dot(distance, height);
    target + Vec3::X * (off.x * per_px) + Vec3::Z * (off.y * per_px)
}

/// A notch (or part of one) of the wheel on a plan: nearer by a tenth of what is left, or further, within the same bounds as the model
/// window's wheel; the place `off` dots from the middle (where the pointer is) stays under the pointer. The model window's wheel and
/// each half of the second window's are this one figure.
pub fn plan_wheel(orbit: &mut Orbit, notches: f32, off: Option<Vec2>, height: f32) {
    let was = orbit.distance;
    let furthest = crate::nav::furthest(orbit.home.1, was);
    orbit.distance = (was * crate::nav::NOTCH.powf(notches)).clamp(crate::nav::MIN_DISTANCE, furthest);
    let by = orbit.distance / was;
    if let Some(off) = off {
        let place = plan_place(orbit.target, was, off, height);
        orbit.target = place + (orbit.target - place) * by;
    }
}

/// How far a flight has carried a plan's view after `dt` seconds, as `orbit_input` carries the model window's: the goals follow it and the
/// eye is where it is. The view's turn and tilt are not a plan's.
pub fn plan_flight(orbit: &mut Orbit, dt: f32) {
    if let Some(mut flight) = orbit.flight {
        let p = flight.step(dt.min(0.25));
        orbit.target = p.target;
        orbit.distance = p.distance;
        orbit.now.0 = p.target;
        orbit.now.3 = p.distance;
        orbit.flight = if flight.landed() { None } else { Some(flight) };
    }
}

/// How much of what is left a frame of `dt` seconds carries the view: nine to the second.
pub fn ease_of(dt: f32) -> f32 {
    1.0 - (-dt * 9.0).exp()
}

/// The view eases toward where it is going, by the same ease `place_camera` gives the model window's.
pub fn plan_ease(orbit: &mut Orbit, dt: f32) {
    let ease = ease_of(dt);
    let (target, distance) = (orbit.target, orbit.distance);
    orbit.now.0 = orbit.now.0.lerp(target, ease);
    orbit.now.3 += (distance - orbit.now.3) * ease;
}

/// Where a ray meets the level plane at a height; none when it runs away from it or
/// nearly along it.
fn on_level(eye: Vec3, way: Vec3, height: f32) -> Option<Vec3> {
    if way.y.abs() < 0.035 {
        return None;
    }
    let t = (height - eye.y) / way.y;
    (t > 0.0 && t < 50_000.0).then(|| eye + way * t)
}

/// Turn the view about a place: the place stays where it is on the screen.
fn turn_about(orbit: &mut Orbit, pivot: Vec3, yaw: f32, pitch: f32) {
    let frame = |yaw: f32, pitch: f32| {
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let back = Vec3::new(sy * cp, sp, cy * cp);
        let right = Vec3::new(cy, 0.0, -sy);
        (right, right.cross(-back), back)
    };
    let to = (orbit.pitch + pitch).clamp(0.06, 1.52);
    let (r0, u0, b0) = frame(orbit.yaw, orbit.pitch);
    let (r1, u1, b1) = frame(orbit.yaw + yaw, to);
    // The target, as the view sees it from the pivot, is carried round with the view.
    let v = orbit.target - pivot;
    orbit.target = pivot + r1 * v.dot(r0) + u1 * v.dot(u0) + b1 * v.dot(b0);
    orbit.yaw += yaw;
    orbit.pitch = to;
}

/// Whether a placed thing is in the hand: then the left button's drag moves it, not the view.
static CARRYING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A placed thing picked up: which, where on it the hand took hold, and how far it has
/// been carried from where it stood (feet east and north).
#[derive(Resource, Default)]
pub struct Carry {
    path: Option<String>,
    grabbed: Vec3,
    gone: [f64; 2],
    said: String,
    /// Whether the clashes were marked on the model before it was picked up: they are
    /// marked while it is carried, and put back as they were when it is let go (J19-28).
    marked: bool,
}

/// Is this a thing that stands where it is put and can be picked up?
fn stands(kind: Kind) -> bool {
    matches!(kind, Kind::Equipment | Kind::Fixture | Kind::Furnishing)
}

/// A short distance as a tape reads it: inches to the sixteenth under a foot ("1 11/16
/// in"), feet and inches from there up.
fn near(feet: f64) -> String {
    if feet.abs() < 1.0 {
        buildos_world::units::show_length(&buildos_world::units::Len::One((feet * 12.0 * 16.0).round() / 16.0), "in")
    } else {
        buildos_world::units::feet_as_ft_in(feet, 16)
    }
}

/// What a thing is in the same space as, as the line along the bottom says it.
fn in_what(snap: &Snapshot, path: &str) -> Option<String> {
    let Some(Ok(found)) = &snap.clashes else { return None };
    said_in(found, path)
}

/// The same, worked out from the job as it stands now: the picture the window holds is
/// a frame behind a thing just set down or turned.
pub fn in_what_now(doc: &mut Doc, path: &str) -> Option<String> {
    let found = buildos_world::building::clash::clashes(&mut doc.job, None).ok()?;
    said_in(&found, path)
}

/// How far a thing was carried by hand, to the inch: a hand is no finer than that (contract 490S point 12). The place it stands at is kept whole.
pub(crate) fn went_said(east: f64, north: f64) -> String {
    let way = |x: f64, plus: &str, minus: &str| ((x * 12.0).round() != 0.0).then(|| format!("{} {}", buildos_world::units::feet_as_ft_in(x.abs(), 1), if x > 0.0 { plus } else { minus }));
    let ways: Vec<String> = [way(east, "east", "west"), way(north, "north", "south")].into_iter().flatten().collect();
    if ways.is_empty() { "less than an inch".to_string() } else { ways.join(", ") }
}

/// Each thing `path` is in, with how far in brackets after its name: "Bathtub, 5 ft by
/// 1' 4"" read as a size (J25A-5).
fn said_in(found: &buildos_world::building::clash::Clashes, path: &str) -> Option<String> {
    let with: Vec<String> = found
        .in_the_same_space()
        .into_iter()
        .filter(|c| c.a == path || c.b == path)
        .map(|c| format!("{}{}", if c.a == path { &c.b_name } else { &c.a_name }, c.by.map(|by| format!(" ({} into each other)", near(by))).unwrap_or_default()))
        .collect();
    (!with.is_empty()).then(|| with.join(", and "))
}

/// The roof plane whose outline a point of the plan lies in, where the roof is drawn on
/// plan as its broken lines: on the plan of the level it sits on, with the roof on show.
fn plane_over(doc: &Doc, snap: &Snapshot, at: [f64; 2]) -> Option<String> {
    let top = snap.storeys.iter().filter(|s| s.elevation.is_some()).max_by(|a, b| a.elevation.unwrap_or(0.0).total_cmp(&b.elevation.unwrap_or(0.0))).map(|s| &s.path);
    if !doc.plan || !doc.show.roof || doc.show.ghost || doc.show.storey.is_none() || doc.show.storey.as_ref() != top {
        return None;
    }
    snap.planes.iter().find(|p| p.solid.as_ref().is_some_and(|solid| inside(&solid.points, at))).map(|p| p.path.clone())
}

/// Whether a point lies inside an outline on plan (a ray cast east crosses it an odd
/// number of times).
fn inside(outline: &[[f64; 2]], at: [f64; 2]) -> bool {
    let mut odd = false;
    for i in 0..outline.len() {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        if (a[1] > at[1]) != (b[1] > at[1]) && at[0] < a[0] + (at[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
    }
    odd
}

/// The wall of a level on show whose thickness a point of the plan lies in, if any:
/// the nearest to its line, and of those the highest.
fn wall_under(show: &crate::model::Show, snap: &Snapshot, at: [f64; 2]) -> Option<String> {
    if !show.architecture {
        return None;
    }
    let mut best: Option<(f64, f64, &str)> = None;
    for p in &snap.drawn {
        let Shape::Wall { a, b, base, thickness, .. } = &p.shape else { continue };
        let on_show = p.storey.as_ref().is_none_or(|s| !show.off_levels.contains(s) && show.storey.as_ref().is_none_or(|alone| alone == s));
        if p.kind != Kind::Wall || !on_show {
            continue;
        }
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let along = if dx == 0.0 && dy == 0.0 { 0.0 } else { (((at[0] - a[0]) * dx + (at[1] - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0) };
        let off = (at[0] - a[0] - along * dx).hypot(at[1] - a[1] - along * dy);
        // A little past its faces: a wall is a thin thing to hit on a whole plan.
        if off <= thickness / 2.0 + 0.2 && best.is_none_or(|(d, h, _)| off < d - 0.05 || ((off - d).abs() <= 0.05 && *base > h)) {
            best = Some((off, *base, p.path.as_str()));
        }
    }
    best.map(|b| b.2.to_string())
}

/// The fitting on this run that a click is on too, if any: of those on show whose middle is on the run's line, the nearest to the
/// eye that the line of sight meets as it is drawn, a ball where its section is round and a block where it is not (contract
/// 496T). `at` is a point of the line of sight and `way` the way it goes, in the job's feet: east, north and up.
fn fitting_on(show: &crate::model::Show, snap: &Snapshot, run: &str, at: [f64; 3], way: [f64; 3]) -> Option<String> {
    use bevy::math::DVec3;
    let (at, way) = (DVec3::from(at), DVec3::from(way).try_normalize()?);
    let Shape::Run { a, b, .. } = &snap.drawn.iter().find(|p| p.path == run)?.shape else { return None };
    let (a, b) = (DVec3::from(*a), DVec3::from(*b));
    let mut best: Option<(f64, &str)> = None;
    for p in snap.drawn.iter().filter(|p| p.kind == Kind::Fitting && panels_show(show, p)) {
        let Shape::Box { at: base, size, angle } = &p.shape else { continue };
        let size = DVec3::from(*size);
        if size.min_element() <= 0.0 {
            continue;
        }
        let middle = DVec3::from(*base) + DVec3::Z * size.z / 2.0;
        let along = if a == b { 0.0 } else { ((middle - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0) };
        if middle.distance(a + (b - a) * along) > buildos_world::building::network::MAX_TOLERANCE_FT {
            continue;
        }
        // In the fitting's own axes, where it is one across each way.
        let turn = bevy::math::DQuat::from_rotation_z(-angle.to_radians());
        let (from, go) = (turn * (at - middle) / size, turn * way / size);
        let met = if size.x == size.z {
            // The ball: where the line comes within a half of its middle.
            let (half, off) = (from.dot(go), from.length_squared() - 0.25);
            let under = half * half - go.length_squared() * off;
            (under >= 0.0).then(|| (-half - under.sqrt()) / go.length_squared())
        } else {
            // The block: past the last of its near faces before the first of its far ones.
            let (mut near, mut far) = (f64::NEG_INFINITY, f64::INFINITY);
            for k in 0..3 {
                let (one, other) = ((-0.5 - from[k]) / go[k], (0.5 - from[k]) / go[k]);
                if go[k].abs() > 1.0e-12 {
                    (near, far) = (near.max(one.min(other)), far.min(one.max(other)));
                } else if from[k].abs() > 0.5 {
                    far = f64::NEG_INFINITY;
                }
            }
            (near <= far).then_some(near)
        };
        if let Some(t) = met.filter(|t| best.is_none_or(|b| *t < b.0)) {
            best = Some((t, p.path.as_str()));
        }
    }
    best.map(|b| b.1.to_string())
}

/// Picking a placed thing up and carrying it. Press the left button on the thing that
/// is selected (a fixture, a piece of equipment, a furnishing) and it goes with the
/// hand over the floor: the place on it that was grabbed stays under the pointer. What
/// it is in the same space as is said and marked as it goes, and clears as it clears.
/// Let go and it stands there; the whole carry is one step to undo. Where it stands is
/// then Assumed: a hand in a picture is not a tape.
#[allow(clippy::too_many_arguments)]
pub fn carry(mut carry: ResMut<Carry>, mut doc: ResMut<Doc>, snap: Res<Snapshot>, orbit: Res<Orbit>, buttons: Res<ButtonInput<MouseButton>>, window: Query<&Window, With<PrimaryWindow>>, hover: Res<bevy::picking::hover::HoverMap>, panels: Query<(), With<Node>>) {
    use std::sync::atomic::Ordering::Relaxed;
    let Ok(window) = window.single() else { return };
    let cursor = window.cursor_position();
    let hits = hover.get(&bevy::picking::pointer::PointerId::Mouse);
    let on_panel = hits.is_some_and(|h| h.keys().any(|e| panels.contains(*e)));
    let free = doc.entry.is_none() && doc.draw.tool.is_none() && !doc.choosing && !doc.walk && doc.bench.is_none();
    // An item in hand: a click on the model sets one down there, on the level on show.
    if let (true, Some(item), false) = (buttons.just_pressed(MouseButton::Left) && free && !on_panel, doc.placing.clone(), carry.path.is_some()) {
        let at = hits.and_then(|h| h.values().filter_map(|hit| hit.position.map(|p| (hit.depth, p))).min_by(|a, b| a.0.total_cmp(&b.0))).map(|(_, p)| p);
        // The level on show alone; with every level on show, the level whose floor is
        // under what was clicked (a click on the upper floor stands it on the upper
        // floor: it stood on the lowest level whatever was clicked, R21-25); under
        // every floor, the lowest.
        let levels = buildos_world::building::storey_totals(&mut doc.job);
        let height = at.map(|p| f64::from(p.y) + doc.origin[2]);
        let under = height.and_then(|h| levels.iter().filter(|s| s.elevation.is_some_and(|e| e <= h + 0.5)).max_by(|a, b| a.elevation.unwrap_or(f64::MIN).total_cmp(&b.elevation.unwrap_or(f64::MIN))).map(|s| s.path.clone()));
        let lowest = levels.iter().min_by(|a, b| a.elevation.unwrap_or(f64::MAX).total_cmp(&b.elevation.unwrap_or(f64::MAX))).map(|s| s.path.clone());
        let level = doc.show.storey.clone().or(under).or(lowest);
        let level_name = level.as_ref().and_then(|l| levels.iter().find(|s| &s.path == l)).map(|s| crate::panels::pretty(&s.name)).unwrap_or_default();
        let tidy = |x: f64| (x * 1000.0).round() / 1000.0;
        let made = match (at, level) {
            (None, _) => Err("click on the floor or the ground, where it is to stand".to_string()),
            (_, None) => Err("there is no level to stand it on: add a level first".to_string()),
            (Some(p), Some(level)) => {
                let o = doc.origin;
                buildos_world::editing::place_item(&mut doc.job, &level, &item, [tidy(o[0] + f64::from(p.x)), tidy(o[1] - f64::from(p.z))], "", buildos_world::editing::Entered { status: buildos_world::value::Status::Assumed, source: "placed by hand in the model" })
            }
        };
        match made {
            Ok(path) => {
                doc.edit("placed a thing");
                doc.placing = None;
                doc.selected = Some(path.clone());
                // One with a size that is not all known has no shape: that is said at
                // the moment it is set down, not left to be found (J19-25, J19-26).
                let shapeless = doc.job.find(&path).and_then(|e| doc.job.world.get::<buildos_world::Placed>(e)).filter(|p| p.size_ft().is_none()).map(|p| p.size.source.clone());
                match shapeless {
                    Some(why) => doc.say(Tone::Warned, format!("Placed, but it cannot be drawn or tested for clashes yet: {why}. Select it under Items and measure what is missing; this one will follow.")),
                    // Set down into a wall or another thing, it says so, as a move does
                    // (J25A-4: only a move did).
                    None => match in_what_now(&mut doc, &path) {
                        Some(what) => doc.say(Tone::Warned, format!("Placed on {level_name}. It is in the same space as {what}. Pick it up to move it: press on it and carry it. Q turns it a quarter.")),
                        None => doc.say(Tone::Done, format!("Placed on {level_name}. Pick it up to move it: press on it and carry it. Q turns it a quarter.")),
                    },
                }
            }
            Err(why) => crate::tools::cant(&mut doc, "place it", why),
        }
        // This press was the setting down: it selects nothing else and lets go of nothing.
        DRAGGED.store(true, Relaxed);
        doc.redraw();
        return;
    }
    if buttons.just_pressed(MouseButton::Left) && carry.path.is_none() && free && !on_panel {
        // The thing under the pointer, if it is one that stands where it is put. It need
        // not have been selected first: a person reaching for the vanity takes hold of
        // the vanity, and does not slide the world (J19-34). The press selects it.
        let under = doc.hover.clone().filter(|path| {
            let kind = doc.job.find(path).and_then(|e| doc.job.world.get::<Kind>(e).copied());
            kind.is_some_and(stands)
        });
        let hold = hits.and_then(|h| h.values().filter_map(|hit| hit.position.map(|p| (hit.depth, p))).min_by(|a, b| a.0.total_cmp(&b.0))).map(|(_, p)| p);
        if let (Some(path), Some(at)) = (under, hold) {
            if doc.selected.as_deref() != Some(path.as_str()) {
                doc.select(&path);
            }
            *carry = Carry { path: Some(path), grabbed: at, gone: [0.0, 0.0], said: String::new(), marked: doc.show.clashes };
            CARRYING.store(true, Relaxed);
            // What it is in is marked on the model while it is carried, and after.
            if !doc.show.clashes {
                doc.show.clashes = true;
                doc.touch();
            }
        }
    }
    let Some(path) = carry.path.clone() else { return };
    // (What it is called: the panel's own account of it, once the panel has caught up.)
    let name = snap.selected.as_ref().filter(|s| s.path == path).map(|s| s.name.clone()).or_else(|| doc.job.find(&path).and_then(|e| doc.job.world.get::<buildos_world::Node>(e).map(|n| n.name.clone()))).unwrap_or_else(|| path.clone());
    if buttons.pressed(MouseButton::Left) {
        // Where the place grabbed should be now: under the pointer, at the height it was.
        // On plan a dot covers the same ground everywhere. In 3D it is where the ray
        // under the pointer meets that height; unless something stands in the way
        // first (the pointer is on a wall's face, above that height): then it is where
        // the hand is, at the foot of what it is on, and not on the floor far behind
        // it (J19-32).
        let under = if doc.plan {
            cursor.map(|c| {
                let per_px = orbit.distance * PLAN_HEIGHT / window.height().max(1.0);
                let off = c - Vec2::new(window.width(), window.height()) / 2.0;
                Vec3::new(orbit.target.x + off.x * per_px, carry.grabbed.y, orbit.target.z + off.y * per_px)
            })
        } else {
            let in_the_way = doc.hover.as_deref().filter(|h| *h != path.as_str()).and(doc.pointer).map(|p| to_view(doc.origin, p)).filter(|p| p.y > carry.grabbed.y + 0.25);
            in_the_way.map(|p| Vec3::new(p.x, carry.grabbed.y, p.z)).or_else(|| cursor.and_then(|c| { let (eye, way) = ray_at(&orbit, window, c); on_level(eye, way, carry.grabbed.y) }))
        };
        if let Some(to) = under {
            // East is the view's x; north is against its z.
            // (To the thousandth of a foot: a hand in a picture is no finer than that.)
            let tidy = |x: f32| (f64::from(x) * 1000.0).round() / 1000.0;
            let want = [tidy(to.x - carry.grabbed.x), -tidy(to.z - carry.grabbed.z)];
            let step = [want[0] - carry.gone[0], want[1] - carry.gone[1]];
            if step[0].hypot(step[1]) > 0.01 && want[0].hypot(want[1]) < 500.0 {
                match buildos_world::editing::move_by(&mut doc.job, &path, step[0], step[1], buildos_world::editing::Entered { status: buildos_world::value::Status::Assumed, source: "by hand in the model" }) {
                    Ok(()) => {
                        carry.gone = want;
                        DRAGGED.store(true, Relaxed);
                        doc.redraw();
                    }
                    Err(why) => {
                        crate::tools::cant(&mut doc, &format!("move {name}"), why);
                        doc.touch();
                    }
                }
            }
        }
        // What it is in now, said as it changes.
        let said = match in_what(&snap, &path) {
            Some(what) => format!("{name}: in the same space as {what}. Keep going, or let go and it stands here."),
            None => format!("{name}: clear of everything. Let go and it stands here."),
        };
        if said != carry.said && carry.gone != [0.0, 0.0] {
            doc.say(if said.contains("in the same space") { Tone::Refused } else { Tone::Done }, said.clone());
            doc.touch();
            carry.said = said;
        }
    } else {
        // Let go: one step, however far it was carried.
        if carry.gone != [0.0, 0.0] {
            doc.edit("moved it");
            let (east, north) = (carry.gone[0], carry.gone[1]);
            let went = went_said(east, north);
            let said = match in_what(&snap, &path) {
                Some(what) => format!("Moved {name} {went}. It is in the same space as {what}."),
                None => format!("Moved {name} {went}. It is clear of everything."),
            };
            doc.say(if said.contains("in the same space") { Tone::Refused } else { Tone::Done }, said);
            doc.redraw();
        }
        // The clash marks go back to how they were, unless it was left in something.
        // (A press that carried it nowhere changes nothing: the marks go back as they
        // were even where it already stood in something. R21-24.)
        if !carry.marked && doc.show.clashes && (carry.gone == [0.0, 0.0] || in_what(&snap, &path).is_none()) {
            doc.show.clashes = false;
            doc.redraw();
        }
        *carry = Carry::default();
        CARRYING.store(false, Relaxed);
    }
}

/// Moving round the model. The wheel dives at what is under the pointer. A drag with
/// the left button (when no tool is in hand) or the middle one slides the ground with
/// the hand: the place grabbed stays under the pointer. A drag with the right button
/// turns the view about the place under the pointer. Let go while moving and it
/// carries on and eases to a stop. A double-click flies to the place clicked. On foot
/// the same keys walk and the right button looks round.
#[allow(clippy::too_many_arguments)]
pub fn orbit_input(mut orbit: ResMut<Orbit>, mut feel: ResMut<Feel>, buttons: Res<ButtonInput<MouseButton>>, scroll: Res<AccumulatedMouseScroll>, keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, doc: Res<Doc>, window: Query<&Window, With<PrimaryWindow>>, hover: Res<bevy::picking::hover::HoverMap>, panels: Query<(), With<Node>>, mut presses: MessageReader<bevy::input::mouse::MouseButtonInput>, mut ray_cast: MeshRayCast, snap: Res<Snapshot>, model_meshes: Query<Option<&Pickable>, With<SceneMesh>>, slot_meshes: Query<(), With<SlotMesh>>, marks: Query<(), With<crate::clashmarks::Mark>>) {
    use std::sync::atomic::Ordering::Relaxed;
    // How many times the left button went down since the last frame: on a slow machine
    // both presses of a double-click can land in one frame.
    let downs = presses.read().filter(|p| p.button == MouseButton::Left && p.state == bevy::input::ButtonState::Pressed).count();
    let Ok(window) = window.single() else { return };
    // What the pointer is over: a panel, or a place on the model.
    let hits = hover.get(&bevy::picking::pointer::PointerId::Mouse);
    // A clash's mark stands on the model and is no panel: the wheel and a turn go through it, and only a press of the left button is its own (call 490).
    let on_panel = hits.is_some_and(|h| h.keys().any(|e| panels.contains(*e) && (!marks.contains(*e) || buttons.pressed(MouseButton::Left))));
    OVER_PANEL.store(on_panel, Relaxed);
    let cursor = window.cursor_position();
    // How far the pointer went since the last frame, from where it is: a pointer that
    // is put somewhere (a tablet, a remote desktop, a test rig) sends no "moved by", and
    // a drag made of such moves is still a drag.
    let moved = match (cursor, feel.was) {
        (Some(now), Some(then)) => now - then,
        _ => Vec2::ZERO,
    };
    // On the frame a button goes down, what the pointer did up to then was getting
    // there, not a drag: on a slow frame the whole way to the place came in with the
    // press, and a turn begun there also tilted and slid the view by that much
    // (the demonstration pictures of 5be55e3, read by a worker: a half turn ended
    // with the eye in the roof; call 121).
    let moved = if buttons.any_just_pressed([MouseButton::Left, MouseButton::Middle, MouseButton::Right]) { Vec2::ZERO } else { moved };
    feel.was = cursor;
    let inside = cursor.is_some() && !on_panel;
    // Whether what `under` found last is part of the model (a wall, a roof, a thing set down) and not the ground (call 197, point 14).
    let on_model = std::cell::Cell::new(false);
    // The way the face under the pointer looks, where the pointer's ray found one: a double-click ends in front of it.
    let hit_normal = std::cell::Cell::new(None::<Vec3>);
    let is_model = |e: Entity| model_meshes.get(e).is_ok_and(|pick| pick.is_none_or(|p| p.is_hoverable));
    let under = |orbit: &Orbit, ray_cast: &mut MeshRayCast| -> Option<Vec3> {
        on_model.set(false);
        hit_normal.set(None);
        let sight = cursor.map(|c| ray_at(orbit, window, c)).map(|(eye, way)| (eye, way.normalize_or_zero()));
        // What the pointer was over when that was last worked out is under it now
        // only if it lies on the line of sight from where the pointer is: on a slow
        // frame the pointer can have come a long way since, and a view turned about
        // the place it had left swung the house off the screen (call 121).
        let in_sight = |p: &Vec3| {
            sight.is_some_and(|(eye, way)| {
                let v = *p - eye;
                let along = v.dot(way);
                along > 0.0 && (v - way * along).length() < along * 0.01 + 0.05
            })
        };
        let nearest = hits.and_then(|h| h.iter().filter_map(|(e, hit)| hit.position.map(|p| (hit.depth, p, *e, hit.normal))).min_by(|a, b| a.0.total_cmp(&b.0))).filter(|(_, p, _, _)| in_sight(p));
        if let Some((_, _, e, n)) = &nearest {
            on_model.set(is_model(*e));
            hit_normal.set(*n);
        }
        let nearest = nearest.map(|(_, p, _, _)| p);
        // Where the pointer has moved on since, what is under it is found afresh
        // along that line of sight; failing anything there, the ground under it.
        let afresh = || {
            let (eye, way) = sight?;
            let ray = Ray3d::new(eye, Dir3::new(way).ok()?);
            // Every thing along the line, and the nearest of them: left to stop at
            // the first it met, the search stopped at the ground (whose bounds the eye
            // stands inside) and the view turned about a place far behind the house
            // (`dressw` on the full run of aa5084c: its measured check failed on it).
            // The sky's dome is not a place to turn about.
            let apart = |e: Entity| !slot_meshes.contains(e);
            let all = MeshRayCastSettings::default().never_early_exit().with_filter(&apart);
            let found = ray_cast.cast_ray(ray, &all).iter().filter(|(_, hit)| hit.distance < 5000.0).min_by(|a, b| a.1.distance.total_cmp(&b.1.distance)).map(|(e, hit)| (*e, hit.point, hit.normal));
            on_model.set(found.is_some_and(|(e, _, _)| is_model(e)));
            hit_normal.set(found.map(|(_, _, n)| n));
            found.map(|(_, point, _)| point)
        };
        nearest.or_else(afresh).or_else(|| sight.and_then(|(eye, way)| on_level(eye, way, 0.0)))
    };
    let dt = time.delta_secs().min(0.1);
    // A speed is what moved over how long the frame really took, however slow the frame.
    let took = time.delta_secs().max(1.0e-3);
    let free = doc.entry.is_none() && doc.draw.tool.is_none() && !doc.choosing && doc.placing.is_none();
    let left = MouseButton::Left;

    // A flight in the air carries the view until a hand takes it over: a press or the wheel over the model, or a key that
    // moves the view. The view then stays where the flight had got to (never a frame back) and the hand goes on from there.
    if let Some(mut flight) = orbit.flight {
        // (With the Cabinets tool in hand and no run started the letters are a box being typed, call 305: only the arrows move the view.)
        let letters = !doc.boxes_in_hand() && keys.any_pressed([KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD, KeyCode::KeyE, KeyCode::KeyQ]);
        let keyed = doc.entry.is_none() && (letters || keys.any_pressed([KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight]));
        let by_hand = (inside && (buttons.any_just_pressed([left, MouseButton::Middle, MouseButton::Right]) || scroll.delta.y != 0.0)) || keyed;
        if by_hand {
            let now = orbit.pose_now();
            orbit.target = now.target;
            orbit.distance = now.distance;
            if !doc.plan {
                orbit.yaw = now.yaw;
                orbit.pitch = now.pitch;
            }
            orbit.wish = orbit.pitch;
            orbit.flight = None;
        } else {
            let p = flight.step(time.delta_secs().min(0.25));
            orbit.target = p.target;
            orbit.distance = p.distance;
            orbit.yaw = p.yaw;
            orbit.pitch = p.pitch;
            orbit.now.0 = p.target;
            orbit.now.3 = p.distance;
            if !doc.plan {
                orbit.now.1 = p.yaw;
                orbit.now.2 = p.pitch;
            }
            orbit.flight = if flight.landed() { None } else { Some(flight) };
        }
    }
    // A press takes hold; any press stops what was carrying on.
    if buttons.any_just_pressed([left, MouseButton::Middle, MouseButton::Right]) {
        feel.slide = Vec3::ZERO;
        feel.spin = (Vec2::ZERO, Vec3::ZERO);
        feel.pressed_at = cursor.unwrap_or_default();
        feel.gone = 0.0;
        feel.hold = None;
        if inside && !doc.walk {
            let grab = under(&orbit, &mut ray_cast);
            let grabbed_model = on_model.get();
            let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            // The right button turns the view; so does Shift and the left (Google Earth's own, and what a machine with one button needs).
            if (buttons.just_pressed(MouseButton::Right) || (shift && buttons.just_pressed(left) && free && !CARRYING.load(Relaxed))) && !doc.plan {
                // A swing begun on the model turns about that place, which stays under the pointer; begun off it (on the ground,
                // or on the sky), about the middle of what is drawn, so that the house stays in the window (call 197, point 14).
                let middle = if doc.bench.is_some() {
                    orbit.home.0
                } else {
                    snap.extent.map(|(lo, hi, top)| to_view(doc.origin, [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, top / 2.0])).unwrap_or(orbit.home.0)
                };
                let pivot = match grab {
                    Some(g) if grabbed_model => g,
                    _ => middle,
                };
                feel.hold = Some((Hold::Turn, pivot));
            } else if buttons.just_pressed(MouseButton::Middle) || (buttons.just_pressed(MouseButton::Right) && doc.plan) || (buttons.just_pressed(left) && free && !CARRYING.load(Relaxed)) {
                feel.hold = grab.map(|g| (Hold::Ground, g));
            }
            // A second press of the left button in the same place flies to it.
            if buttons.just_pressed(left) && free && !CARRYING.load(Relaxed) {
                let now = time.elapsed_secs();
                // Within half a second (the usual double-click), or within a frame and a half where frames are slower than that: one rule for every
                // double-click (`nav::again`).
                let again = downs >= 2 || feel.last_press.is_some_and(|(then, at)| crate::nav::again(then, now, time.delta_secs()) && cursor.is_some_and(|c| c.distance(at) < 8.0));
                feel.last_press = cursor.map(|c| (now, c));
                // Only to a place where the job is: a double-click on the sky, or on
                // ground out at the horizon, flew the eye to nothing (J19-50).
                let near_the_job = |to: &Vec3| to.distance(orbit.home.0) < (orbit.home.1 * 4.0).max(120.0);
                if let (true, Some(to)) = (again, grab.filter(near_the_job)) {
                    // A thing that is selected and was clicked: the flight ends in front of the face clicked, the thing filling about half
                    // the window. Bare ground (or anything else): it closes on the place, as it did.
                    let of_a_thing = grabbed_model.then(|| doc.selected.clone()).flatten().and_then(|path| framed(&doc, &snap, &path, to, hit_normal.get(), &orbit));
                    match of_a_thing {
                        Some(pose) => {
                            let off = free_offset(&doc, orbit.k, true);
                            orbit.fly_to_thing(pose, doc.plan, off)
                        }
                        None => {
                            let close = crate::nav::Pose { target: to, yaw: orbit.yaw, pitch: orbit.pitch, distance: (orbit.distance * 0.45).clamp(10.0, 6000.0) };
                            // On a small window the place comes to the middle of the room the panels leave (contract 498S, point 1).
                            let off = small_offset(&doc, &snap).unwrap_or(Vec2::ZERO);
                            orbit.fly_to_thing(close, doc.plan, off)
                        }
                    }
                    feel.hold = None;
                    feel.last_press = None;
                }
            }
        }
    }
    let held = buttons.pressed(left) || buttons.pressed(MouseButton::Middle) || buttons.pressed(MouseButton::Right);
    // Let go this frame: what the pointer did before the button came up still counts,
    // or on a slow frame the end of a flick is lost with the flick.
    let let_go = !held && buttons.any_just_released([left, MouseButton::Middle, MouseButton::Right]);
    // What a dot on the screen covers of the ground where the view is looking.
    let dot = orbit.distance * 2.0 * (LENS / 2.0).tan() / window.height().max(1.0);
    feel.gone += moved.length();
    // The left button's drag is told from a click by how far it went.
    if buttons.pressed(left) && feel.gone > 5.0 && feel.hold.is_some() {
        DRAGGED.store(true, Relaxed);
    }
    let (sy, cy) = if doc.plan { (0.0, 1.0) } else { orbit.yaw.sin_cos() };
    let right = Vec3::new(cy, 0.0, -sy);
    let toward = Vec3::new(sy, 0.0, cy);
    if doc.walk {
        // On foot the right button looks round.
        if buttons.pressed(MouseButton::Right) {
            orbit.yaw += moved.x * 0.006;
            orbit.pitch = (orbit.pitch + moved.y * 0.006).clamp(-1.3, 1.3);
        }
    } else if let (true, Some((hold, grabbed))) = (held || let_go, feel.hold) {
        match hold {
            Hold::Turn => {
                // A full window height of drag is a full turn (three.js's rule).
                let per_px = std::f32::consts::TAU / window.height().max(1.0);
                let (yaw, pitch) = (-moved.x * per_px, moved.y * per_px);
                turn_about(&mut orbit, grabbed, yaw, pitch);
                if pitch != 0.0 {
                    orbit.wish = orbit.pitch;
                }
                if std::env::var_os("BUILDOS_TRACE").is_some() {
                    eprintln!("turn: moved {moved:?} about {grabbed:?}: target {:?} yaw {:.3} pitch {:.3} distance {:.1} (held {held}, let go {let_go})", orbit.target, orbit.yaw, orbit.pitch, orbit.distance);
                }
                feel.spin = (feel.spin.0.lerp(Vec2::new(yaw, pitch) / took, 0.5), grabbed);
            }
            Hold::Ground => {
                let shift = if doc.plan {
                    // On plan a dot covers the same ground everywhere: exact.
                    plan_drag(&orbit, moved, window.height())
                } else {
                    // The place grabbed is put back under the pointer.
                    cursor.and_then(|c| ground_shift(&orbit, window, c, grabbed)).unwrap_or(Vec3::ZERO)
                };
                orbit.target += shift;
                feel.slide = feel.slide.lerp(shift / took, 0.5);
            }
        }
    }
    if !held && !doc.walk {
        if feel.hold.take().is_some() {
            // Let go: what it was doing carries on only if it was still going, faster
            // than twenty dots a second.
            if feel.slide.length() < dot * 20.0 {
                feel.slide = Vec3::ZERO;
            }
            if feel.spin.0.length() < 0.15 {
                feel.spin.0 = Vec2::ZERO;
            }
        }
        // It dies away as Cesium's does: e to the minus t over 0.4 seconds.
        let fade = (-dt * 2.5).exp();
        if feel.slide != Vec3::ZERO {
            let step = feel.slide * dt;
            orbit.target += step;
            feel.slide *= fade;
            if feel.slide.length() < dot * 8.0 {
                feel.slide = Vec3::ZERO;
            }
        }
        if feel.spin.0 != Vec2::ZERO && !doc.plan {
            let (rate, about) = feel.spin;
            turn_about(&mut orbit, about, rate.x * dt, rate.y * dt);
            if rate.y != 0.0 {
                orbit.wish = orbit.pitch;
            }
            feel.spin.0 *= fade;
            if feel.spin.0.length() < 0.02 {
                feel.spin.0 = Vec2::ZERO;
            }
        }
    }
    // BUILDOS_TRACE=1 says what the wheel sent, for telling a mouse from a test rig.
    if scroll.delta.y != 0.0 && std::env::var_os("BUILDOS_TRACE").is_some() {
        eprintln!("wheel: {:?} {} ({} presses of the left button this frame)", scroll.unit, scroll.delta.y, downs);
    }
    if inside && scroll.delta.y != 0.0 && !doc.walk {
        // A notch of the wheel is a tenth nearer or further; a touchpad's dots are a
        // hundredth of a notch each (three.js's measure of a wheel).
        let notches = if scroll.unit == MouseScrollUnit::Pixel { scroll.delta.y / 100.0 } else { scroll.delta.y }.clamp(-3.0, 3.0);
        let was = orbit.distance;
        if doc.plan {
            // On plan the place under the pointer stays under it, which is how a
            // dimension's end on a drawing is closed in on.
            plan_wheel(&mut orbit, notches, cursor.map(|c| c - Vec2::new(window.width(), window.height()) / 2.0), window.height());
        } else {
            // In 3D the eye and what it looks at both close on the place under the pointer, so the place stays under the pointer;
            // nothing near under it (sky, or ground out at the horizon): the view goes the way the pointer points, over the ground,
            // and not at whatever happens to be in the middle (J19-49: it ran onto the roof of the house beside the pointer).
            let found = under(&orbit, &mut ray_cast).filter(|p| p.distance(orbit.target) < was * 6.0);
            let place = found.or_else(|| {
                let (eye, way) = ray_at(&orbit, window, cursor?);
                let flat = Vec3::new(way.x, 0.0, way.z).normalize_or_zero();
                Some(Vec3::new(eye.x, orbit.target.y, eye.z) + flat * was)
            });
            if let Some(place) = place {
                // Coming in, the eye does not pass through a face: the notch is cut short where one stands in its way,
                // unless See through is on (call 218, point 1).
                let mut notches = notches;
                if notches > 0.0 && !doc.show.ghost {
                    let mut trial = Orbit::new();
                    (trial.target, trial.yaw, trial.pitch, trial.distance, trial.home, trial.wish) = (orbit.target, orbit.yaw, orbit.pitch, orbit.distance, orbit.home, orbit.wish);
                    notch(&mut trial, place, notches, false);
                    let (eye0, eye1) = (eye_of(&orbit), eye_of(&trial));
                    let step = eye0.distance(eye1);
                    if step > 1e-4 {
                        if let Ok(way) = Dir3::new((eye1 - eye0) / step) {
                            let apart = |e: Entity| !slot_meshes.contains(e);
                            let all = MeshRayCastSettings::default().never_early_exit().with_filter(&apart);
                            let hit = ray_cast.cast_ray(Ray3d::new(eye0, way), &all).iter().filter(|(e, h)| h.distance < step + 0.1 && is_model(*e)).map(|(_, h)| h.distance).min_by(|a, b| a.total_cmp(b));
                            let allowed = crate::nav::stop_short(step, hit);
                            if allowed < 1.0 {
                                // The eye moves in proportion to what is closed, so the part of the notch it may have is the same part.
                                let by = 1.0 - allowed * (1.0 - crate::nav::NOTCH.powf(notches));
                                notches = if allowed <= 0.0 { 0.0 } else { by.ln() / crate::nav::NOTCH.ln() };
                            }
                        }
                    }
                }
                // And it stops while the window still shows some of the job, an edge of the wall it comes in on, or the wall a small thing
                // is on (call 487, point 3). On the bench one item is looked at alone: nothing of the house is held.
                if notches > 0.0 && doc.bench.is_none() {
                    let held = crate::nav::held_at(&snap.drawn, snap.built, doc.origin, place, eye_of(&orbit), doc.show.ghost);
                    notches = crate::nav::held_notch(&orbit, &held, place, notches, doc.tilt_dive, window.width() / window.height().max(1.0));
                }
                if notches != 0.0 {
                    crate::scene::notch(&mut orbit, place, notches, doc.tilt_dive);
                }
            }
        }
        feel.slide = Vec3::ZERO;
    }
    // While a value is typed the keys are its letters; with Ctrl held they are Save and Undo.
    if doc.entry.is_some() || crate::screen::command_held(&keys) {
        return;
    }
    // W A S D move over the ground; Q and E go down and up. Shift goes faster.
    let pace = if doc.walk { 9.0 } else { orbit.distance * 0.55 } * if keys.pressed(KeyCode::ShiftLeft) { 2.5 } else { 1.0 } * dt;
    let (ahead, across) = (-toward, if doc.walk { -right } else { right });
    let mut step = Vec3::ZERO;
    for (key, way) in [(KeyCode::KeyW, ahead), (KeyCode::KeyS, -ahead), (KeyCode::KeyD, across), (KeyCode::KeyA, -across), (KeyCode::KeyE, Vec3::Y), (KeyCode::KeyQ, Vec3::NEG_Y)] {
        // A box typed with the Cabinets tool in hand (SB36, W3030) is not a walk over the ground (call 305).
        if keys.pressed(key) && !doc.boxes_in_hand() {
            step += way;
        }
    }
    orbit.target += step * pace;
    // Held, an arrow turns the view steadily. Tapped, it turns it a step: a tap that
    // begins and ends inside one slow frame was otherwise no turn at all (the
    // twentieth judgment pressed Up three times and nothing moved).
    let turn = |key: KeyCode| if keys.pressed(key) { dt * 1.3 } else if keys.just_pressed(key) { 0.08 } else { 0.0 };
    orbit.yaw += turn(KeyCode::ArrowRight) - turn(KeyCode::ArrowLeft);
    if !doc.walk {
        let tilt = turn(KeyCode::ArrowUp) - turn(KeyCode::ArrowDown);
        if tilt != 0.0 {
            orbit.pitch = (orbit.pitch + tilt).clamp(0.06, 1.52);
            orbit.wish = orbit.pitch;
        }
    }
}

/// The ground's grid, the roof's lines, thin runs, and the outline of what is selected.
pub fn draw_lines(doc: Res<Doc>, snap: Res<Snapshot>, drawing: Res<Drawing>, mut lines: Gizmos<RoofLines>, mut runs: Gizmos<RunLines>, mut broken: Gizmos<BrokenLines>, mut grid: Gizmos<GridLines>, mut highlight: Gizmos<Highlight>, mut room: Gizmos<RoomLines>) {
    let view = View { slot: None, show: doc.show.clone(), plan: doc.plan, walk: doc.walk, bench: true, only_sheet: None };
    draw_view(&doc, &snap, &drawing, &view, &mut lines, &mut runs, &mut broken, &mut grid, &mut highlight, &mut room);
}

/// The lines of one view, in the pens it is given: the model window's own, or one half of the second window's (call 222, part C). One
/// piece of code draws a plan, whichever window it is in.
#[allow(clippy::too_many_arguments)]
pub fn draw_view<R: GizmoConfigGroup, N: GizmoConfigGroup, B: GizmoConfigGroup, G: GizmoConfigGroup, H: GizmoConfigGroup, M: GizmoConfigGroup>(doc: &Doc, snap: &Snapshot, drawing: &Drawing, view: &View, lines: &mut Gizmos<R>, runs: &mut Gizmos<N>, broken: &mut Gizmos<B>, grid: &mut Gizmos<G>, highlight: &mut Gizmos<H>, room: &mut Gizmos<M>) {
    // The grid: a line every ten feet, a stronger one every fifty, fading out with
    // distance from the building so the ground has no edge.
    let reach = drawing.reach;
    // With the ground switched off there is no ground to rule: the grid lay across the
    // face of the foundation, between it and the eye (J24B-25).
    if reach > 0.0 && !view.walk && view.show.ground && !(view.bench && doc.bench.is_some()) {
        let (minor, major) = (theme::grid_minor(), theme::grid_major());
        let fade = |x: f32, z: f32| (1.0 - (x * x + z * z).sqrt() / reach).clamp(0.0, 1.0).powf(1.4);
        // Over a very large ground (an unscaled scan laid at a tenth of a foot to the
        // dot reaches thousands of feet) the lines are further apart, so there are never
        // more than forty each way from the middle: it drew hundreds of thousands of
        // pieces a frame (R21-23).
        let spacing = [10.0_f32, 50.0, 100.0, 500.0, 1000.0, 5000.0].into_iter().find(|s| reach / s <= 40.0).unwrap_or(10000.0);
        let steps = (reach / spacing) as i32;
        for i in -steps..=steps {
            let at = i as f32 * spacing;
            let base = if i % 5 == 0 { major } else { minor };
            for j in -steps..steps {
                let (from, to) = (j as f32 * spacing, (j + 1) as f32 * spacing);
                let (a0, a1) = (fade(at, from), fade(at, to));
                if a0 <= 0.0 && a1 <= 0.0 {
                    continue;
                }
                let (c0, c1) = (base.with_alpha(base.alpha() * a0), base.with_alpha(base.alpha() * a1));
                grid.line_gradient(Vec3::new(at, 0.0, from), Vec3::new(at, 0.0, to), c0, c1);
                grid.line_gradient(Vec3::new(from, 0.0, at), Vec3::new(to, 0.0, at), c0, c1);
            }
        }
    }
    // The bench (call 195): the item's own floor, lined every foot, and its three dimensions, each a line with
    // ends in the colour of how sure the size is. (Where they stand and what they say is the bench's own: `bench::layout`.)
    if let (true, Some(_), Some(l)) = (view.bench, &doc.bench, &snap.bench) {
        let (hx, hz) = (l.half[0], l.half[1]);
        let (steps_x, steps_z) = (hx as i32, hz as i32);
        for i in -steps_x..=steps_x {
            let x = i as f32;
            grid.line(Vec3::new(x, 0.0, -hz), Vec3::new(x, 0.0, hz), if i == 0 || i.abs() == steps_x { theme::grid_major() } else { theme::grid_minor() });
        }
        for j in -steps_z..=steps_z {
            let z = j as f32;
            grid.line(Vec3::new(-hx, 0.0, z), Vec3::new(hx, 0.0, z), if j == 0 || j.abs() == steps_z { theme::grid_major() } else { theme::grid_minor() });
        }
        if let Some(high) = l.wall {
            let z = -l.size[1] as f32 / 2.0;
            for i in -steps_x..=steps_x {
                grid.line(Vec3::new(i as f32, 0.0, z), Vec3::new(i as f32, high, z), theme::grid_minor());
            }
            for j in 0..=high as i32 {
                grid.line(Vec3::new(-hx, j as f32, z), Vec3::new(hx, j as f32, z), theme::grid_minor());
            }
        }
        for dim in &l.dims {
            let colour = theme::status_ink(dim.status);
            lines.line(dim.a, dim.b, colour);
            for end in [dim.a, dim.b] {
                lines.line(end - dim.tick * 0.12, end + dim.tick * 0.12, colour);
            }
        }
        // The block of the shape picked on the panel, outlined in the accent (call 205): where the model puts it at the item's sizes.
        if let (Some(shape), Some(n)) = (&snap.bench_shape, doc.shape_block) {
            if let Some(Some(block)) = shape.worked.get(n.wrapping_sub(1)) {
                for (a, b) in crate::bench::block_edges(block) {
                    highlight.line(a, b, theme::accent());
                }
            }
        }
    }
    // Over a house dressed as it will be built, the takeoff's colours on every eave,
    // hip and ridge made it read as a diagram (J22B-19, D8). They are drawn on plan, on
    // a roof not yet dressed, and while something of the roof is selected.
    if edges_in_colour(doc, snap, drawing, view.plan) {
        for (a, b, colour) in &drawing.roof_lines {
            lines.line(*a, *b, *colour);
        }
    }
    for (a, b, colour, dashed) in &drawing.lines {
        if *dashed {
            broken.line(*a, *b, *colour);
        } else {
            lines.line(*a, *b, *colour);
        }
    }
    // What is drawn as glass keeps its edges, faintly.
    for (_, frame) in drawing.frames.iter().filter(|(p, _)| drawing.ghosts.contains(p)) {
        for (a, b) in frame {
            grid.line(*a, *b, Color::srgba(0.12, 0.16, 0.22, 0.34));
        }
    }
    // On plan a window, a door and an opening are drawn as drawings draw them (`on_plan`): looking straight down, the wall
    // over each hides it.
    if view.plan {
        for (a, b) in &drawing.wall_ink {
            lines.line(*a, *b, theme::ink());
        }
        for (path, kind, c) in &drawing.openings {
            let shape = on_plan(*c, drawing.on_plan.get(path).copied().unwrap_or(PlanOpening::Shut));
            // The mark of a hand not said keeps its colour on one that is selected.
            for (a, b) in &shape.mark {
                lines.line(*a, *b, theme::drawn_red());
            }
            // The selected one is drawn over in the accent, as anything selected is.
            if doc.is_selected(path) {
                for (a, b) in shape.solid.iter().chain(&shape.fine).chain(&shape.broken) {
                    highlight.line(*a, *b, theme::accent());
                }
                continue;
            }
            let colour = match kind {
                Kind::Window => theme::plan_window(),
                Kind::Opening => theme::ink(),
                _ => theme::plan_door(),
            };
            for (a, b) in &shape.solid {
                lines.line(*a, *b, colour);
            }
            for (a, b) in &shape.fine {
                grid.line(*a, *b, colour);
            }
            for (a, b) in &shape.broken {
                broken.line(*a, *b, colour);
            }
        }
    }
    for (a, b) in &drawing.cuts {
        lines.line(*a, *b, theme::ink());
    }
    for (a, b, colour, dashed) in &drawing.runs {
        if *dashed {
            broken.line(*a, *b, *colour);
        } else {
            runs.line(*a, *b, *colour);
        }
    }
    for (a, b, colour) in &drawing.behind {
        runs.line(*a, *b, *colour);
    }
    for (a, b) in &drawing.room_lines {
        room.line(*a, *b, theme::room_line());
    }
    // With the sheet on its Clashes tab, each place two things are in the same space is
    // marked on the model: three short strokes, seen through whatever is in front.
    if (view.slot.is_none() && matches!(doc.tab, crate::model::Tab::Clashes | crate::model::Tab::Verify)) || view.show.clashes {
        if let Some(Ok(found)) = &snap.clashes {
            for c in found.in_the_same_space() {
                let at = to_view(doc.origin, c.at);
                // How sure it is shows on the mark (J19-20: every mark was one red). Between
                // things that are Known it is a finding and is red; where either rests on
                // something not yet measured it is a question for the field, and amber.
                let colour = if c.status == buildos_world::value::Status::Known { theme::clash() } else { theme::clash_to_verify() };
                for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                    highlight.line(at - axis * 0.75, at + axis * 0.75, colour);
                }
            }
        }
    }
    for with in &doc.together {
        for (_, frame) in drawing.frames.iter().filter(|(p, _)| p == with) {
            for (a, b) in frame {
                highlight.line(*a, *b, theme::accent());
            }
        }
    }
    // (On the bench the item is drawn as it is set down, and not outlined as a thing picked.)
    if let Some(selected) = doc.selected.as_ref().filter(|_| !(view.bench && doc.bench.is_some())) {
        for (_, frame) in drawing.frames.iter().filter(|(p, _)| p == selected) {
            for (a, b) in frame {
                highlight.line(*a, *b, theme::accent());
            }
        }
        // A selected system: every run on it is drawn over in its own colour, so even a
        // half-inch pipe can be followed through the building.
        for (a, b, colour) in system_outlined(snap, drawing, selected) {
            highlight.line(a, b, colour);
        }
    }
}

/// The lines a picked system is followed by, through the walls: each run in the color it is drawn in, and what is set down on it (its water
/// heater, its panelboard) in the system's own. In the thing's own white a water heater was a wire cage at the corner of the house.
fn system_outlined(snap: &Snapshot, drawing: &Drawing, system: &str) -> Vec<(Vec3, Vec3, Color)> {
    let mut done: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for surface in drawing.surfaces.iter().filter(|s| s.system.as_deref() == Some(system)) {
        if done.contains(&surface.path.as_str()) || drawing.fittings.contains(&surface.path) {
            continue;
        }
        done.push(&surface.path);
        let set_down = snap.drawn.iter().any(|p| p.path == surface.path && p.kind.is_placed());
        let colour = if set_down { theme::system_colour(snap.classification(Some(&system.to_string()))) } else { surface.colour };
        for (_, frame) in drawing.frames.iter().filter(|(p, _)| *p == surface.path) {
            out.extend(frame.iter().map(|(a, b)| (*a, *b, colour.with_alpha(1.0))));
        }
    }
    out
}

/// A board's eight corners (bit 0 along, bit 1 across, bit 2 out, each the far end when set), cut under the roof.
pub fn cut_under(board: &Board, planes: &[buildos_world::roof::SolidPlane]) -> Option<[V3; 8]> {
    let mut corners = [[0.0; 3]; 8];
    for (i, c) in corners.iter_mut().enumerate() {
        let end = |bit: usize, size: f64| if i & bit != 0 { size / 2.0 } else { -size / 2.0 };
        *c = v_add(v_add(v_add(board.centre, v_mul(board.along, end(1, board.size[0]))), v_mul(board.across, end(2, board.size[1]))), v_mul(board.out, end(4, board.size[2])));
    }
    let mut cut = false;
    for c in &mut corners {
        if c[2] <= board.centre[2] {
            continue;
        }
        for p in planes {
            let under = p.height_at([c[0], c[1]]) - f64::from(GABLE_UNDER_ROOF);
            // Only a roof the board has just run through: a porch roof far below it is another matter.
            if inside(&p.points, [c[0], c[1]]) && under < c[2] && c[2] - under < CUT_REACH_FT {
                c[2] = under;
                cut = true;
            }
        }
    }
    cut.then_some(corners)
}

/// How far over a roof's underside a board's head can be and still be cut back to it.
const CUT_REACH_FT: f64 = 1.5;

/// The six faces of a board whose corners are given as `cut_under` gives them.
fn board_skin(c: &[Vec3; 8]) -> dress::Skin {
    let mut skin = dress::Skin::default();
    let middle = c.iter().copied().sum::<Vec3>() / 8.0;
    for f in [[0, 2, 6, 4], [1, 3, 7, 5], [0, 1, 5, 4], [2, 3, 7, 6], [0, 1, 3, 2], [4, 5, 7, 6]] {
        let q = f.map(|i| c[i]);
        let mut normal = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or_zero();
        if normal.dot((q[0] + q[2]) / 2.0 - middle) < 0.0 {
            normal = -normal;
        }
        skin.quad(q, normal, None);
    }
    skin
}

/// How far each end of each gutter runs on for every foot it stands out of the fascia, so that two that meet are one.
pub fn gutter_mitres(runs: &[(Vec3, Vec3, Vec3)]) -> Vec<[f32; 2]> {
    runs.iter()
        .enumerate()
        .map(|(i, (a, b, out))| {
            let dir = (*b - *a).normalize_or_zero();
            [(*a, -dir), (*b, dir)].map(|(end, past)| {
                runs.iter()
                    .enumerate()
                    .find(|(j, (c, d, other))| *j != i && (c.distance(end) < 0.05 || d.distance(end) < 0.05) && out.dot(*other).abs() < 0.99)
                    .map(|(_, (_, _, other))| other.dot(past) / (1.0 + out.dot(*other)))
                    .unwrap_or(0.0)
            })
        })
        .collect()
}

/// The walls of a plan as one outline: each wall's four corners in, the lines to ink out.
pub fn joined(walls: &[[Vec3; 4]]) -> Vec<(Vec3, Vec3)> {
    let flat = |v: Vec3| Vec2::new(v.x, v.z);
    let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
    // Each wall's two ends on its center line: 0 by corners 0 and 3, 1 by corners 1 and 2.
    let end = |w: &[Vec3; 4], e: usize| if e == 0 { (w[0] + w[3]) / 2.0 } else { (w[1] + w[2]) / 2.0 };
    let same = |p: Vec3, q: Vec3| flat(p).distance(flat(q)) < 0.02 && (p.y - q.y).abs() < 0.5;
    let mut shape: Vec<[Vec3; 4]> = walls.to_vec();
    let mut open = vec![[false; 2]; walls.len()];
    for i in 0..walls.len() {
        for e in 0..2 {
            let at = end(&walls[i], e);
            let meeting: Vec<(usize, usize)> = (0..walls.len()).filter(|j| *j != i).flat_map(|j| [(j, 0), (j, 1)]).filter(|(j, k)| same(end(&walls[*j], *k), at)).collect();
            let &[(j, k)] = meeting.as_slice() else { continue };
            let away = |w: usize, e: usize| (flat(end(&walls[w], 1 - e)) - flat(at)).normalize_or_zero();
            let (di, dj) = (away(i, e), away(j, k));
            // The two corners of a wall at its end, each with how far it stands off the center line.
            let at_end = |w: usize, e: usize| (if e == 0 { [0, 3] } else { [1, 2] }).map(|c| (c, flat(walls[w][c]) - flat(end(&walls[w], e))));
            let (mine, other) = (at_end(i, e), at_end(j, k));
            if cross(di, dj).abs() < 0.1 {
                // One wall running on into the next of its own thickness: no line across.
                if di.dot(dj) < 0.0 && (mine[0].1.length() - other[0].1.length()).abs() < 0.01 {
                    open[i][e] = true;
                }
                continue;
            }
            for (c, off) in mine {
                let inner = off.dot(dj) > 0.0;
                let Some(&(_, theirs)) = other.iter().find(|(_, o)| (o.dot(di) > 0.0) == inner) else { continue };
                // Where the two faces, carried on, cross.
                let s = cross(theirs - off, dj) / cross(di, dj);
                let p = flat(at) + off + di * s;
                shape[i][c] = Vec3::new(p.x, walls[i][c].y, p.y);
            }
            open[i][e] = true;
        }
    }
    // Strictly inside a wall's body: more than a hair inside each of its sides.
    let within = |w: &[Vec3; 4], p: Vec2| {
        let turn = cross(flat(w[1]) - flat(w[0]), flat(w[3]) - flat(w[0])).signum();
        (0..4).all(|k| {
            let (a, b) = (flat(w[k]), flat(w[(k + 1) % 4]));
            (b - a).length() < 1.0e-5 || cross(b - a, p - a) * turn / (b - a).length() > 0.003
        })
    };
    let mut out = Vec::new();
    for (i, w) in shape.iter().enumerate() {
        for k in 0..4 {
            // Corners 1 to 2 are the far end, 3 to 0 the near one.
            if (k == 1 && open[i][1]) || (k == 3 && open[i][0]) {
                continue;
            }
            let (a, b) = (w[k], w[(k + 1) % 4]);
            let (p, d) = (flat(a), flat(b) - flat(a));
            if d.length() < 1.0e-5 {
                continue;
            }
            let others: Vec<&[Vec3; 4]> = shape.iter().enumerate().filter(|(j, o)| *j != i && (o[0].y - a.y).abs() < 0.5).map(|(_, o)| o).collect();
            let mut cuts = vec![0.0_f32, 1.0];
            for o in &others {
                for m in 0..4 {
                    let (q, e) = (flat(o[m]), flat(o[(m + 1) % 4]) - flat(o[m]));
                    let den = cross(d, e);
                    if den.abs() > 1.0e-6 {
                        let (t, u) = (cross(q - p, e) / den, cross(q - p, d) / den);
                        if t > 0.0 && t < 1.0 && (-1.0e-4..=1.0001).contains(&u) {
                            cuts.push(t);
                        }
                    }
                }
            }
            cuts.sort_by(f32::total_cmp);
            for pair in cuts.windows(2) {
                let mid = p + d * ((pair[0] + pair[1]) / 2.0);
                if (pair[1] - pair[0]) * d.length() > 0.005 && !others.iter().any(|o| within(o, mid)) {
                    out.push((a.lerp(b, pair[0]), a.lerp(b, pair[1])));
                }
            }
        }
    }
    out
}

/// The eight corners of each fascia board as it is drawn (bit 0 along, bit 1 across, bit 2 out, each the far end when set):
/// `None` for any other piece. Two eaves' boards meet in a mitre; at a gable the eave's board ends at the roof's corner and
/// the rake is cut plumb past it by that board's thickness, over its end. Only the ends are dressed: no quantity changes.
pub fn fascia_ends(pieces: &[Piece], boards: &[Option<Board>]) -> Vec<Option<[V3; 8]>> {
    let fascia = |p: &Piece| matches!(p.kind, PieceKind::Fascia | PieceKind::RakeFascia);
    pieces
        .iter()
        .zip(boards)
        .enumerate()
        .map(|(i, (p, b))| {
            let b = b.as_ref().filter(|_| fascia(p))?;
            // The board between the model's own two ends.
            let raw = Board { centre: v_add(v_mul(v_add(p.from, p.to), 0.5), v_mul(b.out, p.thickness / 2.0)), size: [v_len(v_sub(p.to, p.from)), p.width, p.thickness], ..b.clone() };
            let mut c = corners_of_board(&raw);
            for (end, here) in [(0, p.from), (1, p.to)] {
                let past = v_mul(raw.along, if end == 1 { 1.0 } else { -1.0 });
                for (j, q) in pieces.iter().enumerate() {
                    if i == j || !fascia(q) || ![q.from, q.to].iter().any(|there| plan_gap(here, *there) < 0.05 && (here[2] - there[2]).abs() < 0.5) {
                        continue;
                    }
                    let Some(other) = boards[j].as_ref() else { continue };
                    let turn = v_dot(b.out, other.out);
                    if p.kind == PieceKind::Fascia && q.kind == PieceKind::Fascia && turn.abs() < 0.99 {
                        let run = v_dot(other.out, past) / (1.0 + turn) * p.thickness;
                        for (k, corner) in c.iter_mut().enumerate() {
                            if k & 1 == end && k & 4 != 0 {
                                *corner = v_add(*corner, v_mul(past, run));
                            }
                        }
                    } else if p.kind == PieceKind::RakeFascia && q.kind == PieceKind::Fascia {
                        let level = v_unit([past[0], past[1], 0.0]);
                        let rate = v_dot(past, level);
                        if rate < 1e-6 {
                            continue;
                        }
                        for (k, corner) in c.iter_mut().enumerate() {
                            if k & 1 == end {
                                let short = q.thickness - v_dot(v_sub(*corner, here), level);
                                *corner = v_add(*corner, v_mul(past, short / rate));
                                // Cut level with the eave's board: a board as deep as it, set to the slope, came out
                                // lower at its plumb end and hung under it as a tab (contract 490D, point 4).
                                let foot = corners_of_board(other).iter().map(|c| c[2]).fold(f64::MAX, f64::min);
                                corner[2] = corner[2].max(foot);
                            }
                        }
                    }
                }
            }
            Some(c)
        })
        .collect()
}

/// A board's eight corners, in the order `cut_under` gives them.
fn corners_of_board(board: &Board) -> [V3; 8] {
    std::array::from_fn(|i| {
        let end = |bit: usize, size: f64| if i & bit != 0 { size / 2.0 } else { -size / 2.0 };
        v_add(v_add(v_add(board.centre, v_mul(board.along, end(1, board.size[0]))), v_mul(board.across, end(2, board.size[1]))), v_mul(board.out, end(4, board.size[2])))
    })
}

/// The strip of a cap lying on one plane beside a hip or a ridge: job feet.
pub fn cap_strip(a: V3, b: V3, plane: &buildos_world::roof::SolidPlane) -> [V3; 4] {
    let along = v_unit([b[0] - a[0], b[1] - a[1], 0.0]);
    let n = plane.points.len().max(1) as f64;
    let middle = [plane.points.iter().map(|q| q[0]).sum::<f64>() / n, plane.points.iter().map(|q| q[1]).sum::<f64>() / n];
    let side = [-along[1], along[0]];
    let toward = if side[0] * (middle[0] - a[0]) + side[1] * (middle[1] - a[1]) >= 0.0 { 1.0 } else { -1.0 };
    let on = |q: V3, off: f64| {
        let p = [q[0] + side[0] * toward * off, q[1] + side[1] * toward * off];
        [p[0], p[1], plane.height_at(p) + CAP_PROUD_FT]
    };
    // The lower edge is cut where it leaves the plane, so that a cap ends at the eave and meets the next one.
    let (from, way) = ([a[0] + side[0] * toward * CAP_HALF_FT, a[1] + side[1] * toward * CAP_HALF_FT], [b[0] - a[0], b[1] - a[1]]);
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    for k in 0..plane.points.len() {
        let (q, r) = (plane.points[k], plane.points[(k + 1) % plane.points.len()]);
        let edge = [r[0] - q[0], r[1] - q[1]];
        let den = way[0] * edge[1] - way[1] * edge[0];
        if den.abs() < 1e-9 {
            continue;
        }
        let d = [q[0] - from[0], q[1] - from[1]];
        let (t, u) = ((d[0] * edge[1] - d[1] * edge[0]) / den, (d[0] * way[1] - d[1] * way[0]) / den);
        if (-1e-9..=1.0 + 1e-9).contains(&u) {
            if t < 0.5 { lo = lo.max(t) } else { hi = hi.min(t) }
        }
    }
    let low = |t: f64| on([a[0] + way[0] * t, a[1] + way[1] * t, 0.0], CAP_HALF_FT);
    [on(a, 0.0), on(b, 0.0), low(if hi.is_finite() { hi } else { 1.0 }), low(if lo.is_finite() { lo } else { 0.0 })]
}

/// A cap's strip carried on past the eave where it ends at one, along the hip, to lap the fascia's outside corner.
pub fn cap_past_eave(strip: [V3; 4], plane: &buildos_world::roof::SolidPlane) -> [V3; 4] {
    let [e0, e1] = plane.eave;
    let eave = v_unit([e1[0] - e0[0], e1[1] - e0[1], 0.0]);
    let off = |q: V3| (q[0] - e0[0]) * eave[1] - (q[1] - e0[1]) * eave[0];
    let mut out = strip;
    for (end, other) in [(0, 1), (1, 0), (2, 3), (3, 2)] {
        // Feet outside the eave's line for each foot along the cap, from its other end to this one.
        let way = v_sub(strip[end], strip[other]);
        let run = way[0].hypot(way[1]);
        let rate = (off(strip[end]) - off(strip[other])).abs() / run.max(1e-9);
        if off(strip[end]).abs() < 0.01 && rate > 0.1 {
            out[end] = v_add(strip[end], v_mul(way, CAP_LAP_FT / rate / run));
        }
    }
    out
}

/// How far a hip cap laps past the eave: the fascia's 3/4 in and 1/2 in over it.
const CAP_LAP_FT: f64 = 1.25 / 12.0;

/// How far down each slope a hip or ridge cap reaches, and how far it stands off the roof.
const CAP_HALF_FT: f64 = 0.5;
const CAP_PROUD_FT: f64 = 0.07;

#[cfg(test)]
#[path = "scene_drawn.rs"]
mod drawn_tests;

#[cfg(test)]
#[path = "scene_496t.rs"]
mod w496t_tests;

#[cfg(test)]
mod built_shape_tests {
    use super::*;
    use buildos_world::roof::SolidPlane;
    use buildos_world::value::Status;

    fn plane() -> SolidPlane {
        SolidPlane { path: "plane-0001".into(), points: vec![[-1.0, -1.0], [25.0, -1.0], [25.0, 8.0], [-1.0, 8.0]], eave: [[-1.0, -1.0], [25.0, -1.0]], pitch: 6.0, eave_height: 9.0, status: Status::Known }
    }

    fn board(to: f64) -> Board {
        let piece = Piece { kind: PieceKind::CornerBoard, of: "wall-0002".into(), line: String::new(), from: [24.25, -0.1, 0.0], to: [24.25, -0.1, to], face: [1.0, 0.0, 0.0], width: 0.3, thickness: 0.0625, sized_from: String::new(), status: Status::Known };
        trim_boards(&[piece])[0].clone().unwrap()
    }

    #[test]
    fn no_piece_of_a_corner_board_stands_above_the_roof_at_that_corner() {
        let planes = [plane()];
        let cut = cut_under(&board(9.5), &planes).expect("a board to the wall's top at its centre line is through the roof at its face");
        for p in cut {
            assert!(p[2] <= planes[0].height_at([p[0], p[1]]) - 0.04 + 1e-9, "{p:?}");
        }
        // And it is not left short: it reaches the roof's underside.
        assert!(cut.iter().any(|p| p[2] > 9.3 && (planes[0].height_at([p[0], p[1]]) - 0.04 - p[2]).abs() < 1e-9));
        // A board wholly under the roof is as it was.
        assert!(cut_under(&board(9.0), &planes).is_none());
    }

    #[test]
    fn a_head_casing_runs_over_its_legs_and_a_sill_under_them() {
        let cw = 3.5 / 12.0;
        let (at, head, foot) = (10.0, 7.5, 2.5);
        let mk = |from: V3, to: V3| Piece { kind: PieceKind::Casing, of: "window-0001".into(), line: String::new(), from, to, face: [0.0, -1.0, 0.0], width: cw, thickness: 0.0625, sized_from: String::new(), status: Status::Known };
        let pieces = [mk([at - 1.5, 0.0, head + cw / 2.0], [at + 1.5, 0.0, head + cw / 2.0]), mk([at - 1.5, 0.0, foot - cw / 2.0], [at + 1.5, 0.0, foot - cw / 2.0]), mk([at - 1.5 - cw / 2.0, 0.0, foot], [at - 1.5 - cw / 2.0, 0.0, head]), mk([at + 1.5 + cw / 2.0, 0.0, foot], [at + 1.5 + cw / 2.0, 0.0, head])];
        let boards: Vec<Board> = trim_boards(&pieces).into_iter().map(Option::unwrap).collect();
        for over in [&boards[0], &boards[1]] {
            assert!((over.size[0] - (3.0 + 2.0 * cw)).abs() < 1e-9, "the head is as wide as the legs' outsides: {}", over.size[0]);
            assert!((over.centre[0] - at).abs() < 1e-9);
        }
        for leg in [&boards[2], &boards[3]] {
            assert!((leg.centre[2] + leg.size[0] / 2.0 - head).abs() < 1e-9, "a leg stops under the head");
        }
    }

    #[test]
    fn two_gutters_that_meet_are_mitred_and_an_open_end_is_left_square() {
        let (s, e) = (Vec3::Z, Vec3::X);
        let c = Vec3::new(10.0, 9.0, 0.0);
        let out = gutter_mitres(&[(Vec3::new(0.0, 9.0, 0.0), c, s), (c, Vec3::new(10.0, 9.0, -8.0), e)]);
        assert_eq!(out, vec![[0.0, 1.0], [1.0, 0.0]]);
        // A reentrant corner: the second run goes out from the first's face, so each is cut back.
        let inward = gutter_mitres(&[(Vec3::new(0.0, 9.0, 0.0), c, s), (c, Vec3::new(10.0, 9.0, 8.0), -e)]);
        assert_eq!(inward, vec![[0.0, -1.0], [-1.0, 0.0]]);
    }

    fn close(a: V3, b: V3) -> bool {
        (0..3).all(|k| (a[k] - b[k]).abs() < 1.0 / 192.0)
    }

    fn fascia(kind: PieceKind, from: V3, to: V3, face: V3) -> Piece {
        Piece { kind, of: "x".into(), line: "x".into(), from, to, face, width: 5.5 / 12.0, thickness: 0.75 / 12.0, sized_from: String::new(), status: Status::Known }
    }

    #[test]
    fn two_fascia_boards_at_a_hip_corner_meet_in_a_mitre() {
        // The south and east eaves of a roof whose outline corners at (25, -1): 3/4 in boards, 5 1/2 in deep.
        let pieces = [fascia(PieceKind::Fascia, [-1.0, -1.0, 8.5], [25.0, -1.0, 8.5], [0.0, -1.0, 0.0]), fascia(PieceKind::Fascia, [25.0, -1.0, 8.5], [25.0, 17.0, 8.5], [1.0, 0.0, 0.0])];
        let ends = fascia_ends(&pieces, &trim_boards(&pieces));
        let (s, e) = (ends[0].unwrap(), ends[1].unwrap());
        // The outside faces meet at one point, 3/4 in out both ways, and the inside faces at the roof's corner, at the top and at the bottom.
        let t = 0.75 / 12.0;
        for want in [[25.0 + t, -1.0 - t, 8.5 - 2.75 / 12.0], [25.0 + t, -1.0 - t, 8.5 + 2.75 / 12.0], [25.0, -1.0, 8.5 - 2.75 / 12.0], [25.0, -1.0, 8.5 + 2.75 / 12.0]] {
            assert!(s.iter().any(|c| close(*c, want)), "south has no corner at {want:?}: {s:?}");
            assert!(e.iter().any(|c| close(*c, want)), "east has no corner at {want:?}: {e:?}");
        }
    }

    #[test]
    fn at_a_gable_the_fascia_runs_to_the_rake_board_and_the_rake_covers_its_end() {
        // The south eave and the west rake, 6:12, meeting at (-1, -1).
        let pieces = [fascia(PieceKind::Fascia, [-1.0, -1.0, 8.5], [25.0, -1.0, 8.5], [0.0, -1.0, 0.0]), fascia(PieceKind::RakeFascia, [-1.0, -1.0, 8.5], [-1.0, 8.0, 13.0], [-1.0, 0.0, 0.0])];
        let ends = fascia_ends(&pieces, &trim_boards(&pieces));
        let (eave, rake) = (ends[0].unwrap(), ends[1].unwrap());
        let t = 0.75 / 12.0;
        // The eave stops at the rake board's inside face.
        let west = eave.iter().map(|c| c[0]).fold(f64::MAX, f64::min);
        assert!((west + 1.0).abs() < 1.0 / 192.0, "the eave ends at {west}");
        // The rake is cut plumb, level with the eave board's outside face.
        let low: Vec<&V3> = rake.iter().enumerate().filter(|(i, _)| i & 1 == 0).map(|(_, c)| c).collect();
        assert_eq!(low.len(), 4);
        for c in &low {
            assert!((c[1] - (-1.0 - t)).abs() < 1.0 / 192.0, "the rake ends at {c:?}");
        }
        // And it is over the whole of the eave board's end, top and bottom.
        let (lo, hi) = low.iter().fold((f64::MAX, f64::MIN), |(l, h), c| (l.min(c[2]), h.max(c[2])));
        assert!(lo <= 8.5 - 2.75 / 12.0 + 1.0 / 192.0 && hi >= 8.5 + 2.75 / 12.0 - 1.0 / 192.0, "{lo} to {hi}");
    }

    fn quad(a: [f32; 2], b: [f32; 2], t: f32) -> [Vec3; 4] {
        let (va, vb) = (Vec3::new(a[0], 9.0, a[1]), Vec3::new(b[0], 9.0, b[1]));
        let half = (vb - va).normalize().cross(Vec3::Y) * (t / 2.0);
        [va - half, vb - half, vb + half, va + half]
    }

    /// No line of the plan's ink lies inside a wall's body, and none crosses another.
    fn clean(walls: &[[Vec3; 4]], lines: &[(Vec3, Vec3)]) {
        for (a, b) in lines {
            let m = (*a + *b) / 2.0;
            for w in walls {
                let (lo, hi) = w.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(l, h), p| (l.min(*p), h.max(*p)));
                assert!(!(m.x > lo.x + 0.01 && m.x < hi.x - 0.01 && m.z > lo.z + 0.01 && m.z < hi.z - 0.01), "a line inside a wall: {a} {b}");
            }
            assert!((a.x - b.x).abs() < 1e-4 || (a.z - b.z).abs() < 1e-4, "no line across the corner: {a} {b}");
        }
    }

    fn has_end(lines: &[(Vec3, Vec3)], x: f32, z: f32) -> bool {
        lines.iter().any(|(a, b)| [a, b].iter().any(|p| (p.x - x).abs() < 1e-3 && (p.z - z).abs() < 1e-3))
    }

    #[test]
    fn two_walls_at_a_corner_are_one_outline() {
        let walls = [quad([0.0, 0.0], [10.0, 0.0], 0.5), quad([10.0, 0.0], [10.0, 8.0], 0.5)];
        let lines = joined(&walls);
        clean(&walls, &lines);
        // The outside faces meet at one point, and the inside faces at one.
        assert!(has_end(&lines, 10.25, -0.25), "{lines:?}");
        assert!(has_end(&lines, 9.75, 0.25), "{lines:?}");
    }

    #[test]
    fn a_wall_that_butts_another_opens_into_it() {
        let walls = [quad([0.0, 0.0], [10.0, 0.0], 0.5), quad([5.0, 0.0], [5.0, 8.0], 0.5)];
        let lines = joined(&walls);
        clean(&walls, &lines);
        // Nothing across the mouth of the butting wall on the through wall's face.
        assert!(!lines.iter().any(|(a, b)| (a.z - 0.25).abs() < 1e-3 && (b.z - 0.25).abs() < 1e-3 && ((a.x + b.x) / 2.0 - 5.0).abs() < 0.2), "{lines:?}");
    }

    #[test]
    fn a_hip_cap_stops_at_the_eave_and_at_the_next_hip() {
        // A plane of a hip roof: the south eave, and two hips running up to a ridge.
        let p = SolidPlane { path: "plane-0001".into(), points: vec![[-1.0, -1.0], [25.0, -1.0], [17.0, 7.0], [7.0, 7.0]], eave: [[-1.0, -1.0], [25.0, -1.0]], pitch: 6.0, eave_height: 9.0, status: Status::Known };
        let strip = cap_strip([-1.0, -1.0, 9.0], [7.0, 7.0, p.height_at([7.0, 7.0])], &p);
        for q in strip {
            assert!(q[1] >= -1.0 - 1e-9 && q[1] <= 7.0 + 1e-9, "past the eave or over the ridge: {q:?}");
        }
        // And it reaches both: the lower edge runs from the eave to the ridge line.
        assert!((strip[3][1] + 1.0).abs() < 1e-9 && (strip[2][1] - 7.0).abs() < 1e-9, "{strip:?}");
    }

    #[test]
    fn a_cap_lies_six_inches_down_its_plane_and_stands_on_it() {
        let p = plane();
        let strip = cap_strip([-1.0, 8.0, p.height_at([-1.0, 8.0])], [25.0, 8.0, p.height_at([25.0, 8.0])], &p);
        for (i, q) in strip.iter().enumerate() {
            let off = if i < 2 { 0.0 } else { 0.5 };
            assert!((q[1] - (8.0 - off)).abs() < 1e-9, "{q:?}");
            assert!((q[2] - p.height_at([q[0], q[1]]) - 0.07).abs() < 1e-9, "{q:?}");
        }
    }
}

/// One piece of outside trim as a board: the middle of it, the three directions of its edges (along its length, across its face,
/// out of what it is fixed to) as unit vectors east, north, up, and its size along each. Right-handed, so that it turns a cube.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub centre: [f64; 3],
    pub along: [f64; 3],
    pub across: [f64; 3],
    pub out: [f64; 3],
    pub size: [f64; 3],
}

type V3 = [f64; 3];
fn v_sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn v_add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn v_mul(a: V3, k: f64) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
fn v_dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn v_cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn v_len(a: V3) -> f64 { v_dot(a, a).sqrt() }
fn v_unit(a: V3) -> V3 {
    let n = v_len(a);
    if n < 1e-12 { [0.0; 3] } else { v_mul(a, 1.0 / n) }
}
fn plan_gap(a: V3, b: V3) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }

/// Each piece the model lays as a board, in the model's order (`None` for a piece with no length). The sizes and places are the
/// model's; only the ends are dressed, for the look and with no quantity changed: where two corner boards meet at a corner one
/// is carried across the other's thickness so that no notch shows, and where an eave's fascia meets a rake's, or another
/// eave's, the eave's is carried past by that board's thickness so that no gap shows.
pub fn trim_boards(pieces: &[Piece]) -> Vec<Option<Board>> {
    let n = pieces.len();
    let mut from: Vec<V3> = pieces.iter().map(|p| p.from).collect();
    let mut to: Vec<V3> = pieces.iter().map(|p| p.to).collect();
    let mut width: Vec<f64> = pieces.iter().map(|p| p.width).collect();
    let flat = |v: V3| v_unit([v[0], v[1], 0.0]);
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let (pi, pj) = (&pieces[i], &pieces[j]);
            // A fascia carried past where another fascia meets it: the eave past a rake, the first eave past the second.
            let meets = (pi.kind == PieceKind::Fascia && pj.kind == PieceKind::RakeFascia) || (pi.kind == PieceKind::Fascia && pj.kind == PieceKind::Fascia && i < j);
            if meets {
                let (ai, aj) = (flat(v_sub(to[i], from[i])), flat(v_sub(pj.to, pj.from)));
                if v_dot(ai, aj).abs() < 0.5 {
                    for (mine, other) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                        let (here, there) = (if mine == 0 { from[i] } else { to[i] }, if other == 0 { pj.from } else { pj.to });
                        if plan_gap(here, there) < 0.05 && (here[2] - there[2]).abs() < 0.5 {
                            let away = v_unit(if mine == 0 { v_sub(from[i], to[i]) } else { v_sub(to[i], from[i]) });
                            let moved = v_add(here, v_mul(away, pj.thickness));
                            if mine == 0 { from[i] = moved } else { to[i] = moved }
                        }
                    }
                }
            }
            // A head casing runs over its legs, and the piece under a window runs under them (call 472).
            if pi.kind == PieceKind::Casing && pj.kind == PieceKind::Casing && pi.of == pj.of && (pi.from[2] - pi.to[2]).abs() < 1e-6 && (pj.from[2] - pj.to[2]).abs() > 1e-6 {
                for mine in [0, 1] {
                    let here = if mine == 0 { from[i] } else { to[i] };
                    if (plan_gap(here, pj.from) - pj.width / 2.0).abs() < 0.02 {
                        let away = v_unit(if mine == 0 { v_sub(from[i], to[i]) } else { v_sub(to[i], from[i]) });
                        let moved = v_add(here, v_mul(away, pj.width));
                        if mine == 0 { from[i] = moved } else { to[i] = moved }
                    }
                }
            }
            // A corner board widened toward its corner by the thickness of the one on the wall it meets: the first of the two.
            if pi.kind == PieceKind::CornerBoard && pj.kind == PieceKind::CornerBoard && i < j && v_dot(pi.face, pj.face).abs() < 0.1 && (pi.from[2] - pj.from[2]).abs() < 0.05 {
                let (wi, wj) = (flat(v_cross(pi.face, [0.0, 0.0, 1.0])), flat(v_cross(pj.face, [0.0, 0.0, 1.0])));
                for si in [-1.0, 1.0] {
                    for sj in [-1.0, 1.0] {
                        let (ci, cj) = (v_add(pi.from, v_mul(wi, si * pi.width / 2.0)), v_add(pj.from, v_mul(wj, sj * pj.width / 2.0)));
                        if plan_gap(ci, cj) < 0.02 {
                            let shift = v_mul(wi, si * pj.thickness / 2.0);
                            width[i] += pj.thickness;
                            from[i] = v_add(from[i], shift);
                            to[i] = v_add(to[i], shift);
                        }
                    }
                }
            }
        }
    }
    (0..n)
        .map(|i| {
            let p = &pieces[i];
            let run = v_sub(to[i], from[i]);
            let length = v_len(run);
            if length < 1e-9 {
                return None;
            }
            let along = v_mul(run, 1.0 / length);
            // The face square to the length (the model's is, to a rounding), then across it, so that the three turn a cube.
            let out = v_unit(v_sub(p.face, v_mul(along, v_dot(p.face, along))));
            let across = v_unit(v_cross(out, along));
            let centre = v_add(v_mul(v_add(from[i], to[i]), 0.5), v_mul(out, p.thickness / 2.0));
            Some(Board { centre, along, across, out, size: [length, width[i], p.thickness] })
        })
        .collect()
}

/// What a selected surface is drawn in: its own colour (the outline drawn round it says
/// it is selected, and a brown door stays brown). Red where it stands in something.
pub fn chosen_look(colour: Color, clashing: bool) -> (Color, LinearRgba) {
    if clashing {
        (mix(colour, theme::clash(), 0.72), LinearRgba::from(theme::clash()) * 0.10)
    } else {
        (colour, LinearRgba::BLACK)
    }
}

/// A selected door or window is marked by one rectangle: on the outside face of an
/// outside wall (`half` reaches toward it), in the middle of any other. A box through
/// the wall read as two wires, one inside the other.
pub fn opening_outline(c0: Vec3, c1: Vec3, up: Vec3, half: Vec3, has_out: bool) -> Vec<(Vec3, Vec3)> {
    let off = if has_out { half } else { Vec3::ZERO };
    let q = [c0 + off, c1 + off, c1 + off + up, c0 + off + up];
    (0..4).map(|i| (q[i], q[(i + 1) % 4])).collect()
}

/// How a door, a window, or an opening with nothing in it, is drawn on a plan (contracts 485O and 496D).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlanOpening {
    /// A door that swings: whether its hinges are on the jamb nearer the wall's first end, and the way it opens on the plan.
    Swings { first: bool, opens: Vec3 },
    /// A door whose hinge or swing nobody has said.
    NotSaid,
    /// A door that does not swing (a slider, an overhead door): its leaf shut, across the opening.
    Shut,
    /// A window, however it opens: a sash's swing is marked on an elevation and not on a plan.
    Window,
    /// An opening with no door.
    Open { to_floor: bool, cased: bool },
}

/// The lines of one of them: in the plan's line, in its fine line, broken (what is overhead), and in the red of what is not known.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanLines {
    pub solid: Vec<(Vec3, Vec3)>,
    pub fine: Vec<(Vec3, Vec3)>,
    pub broken: Vec<(Vec3, Vec3)>,
    pub mark: Vec<(Vec3, Vec3)>,
}

/// How thick a door's leaf is, 1 3/4 in, and casing's 3 1/2 in by 3/4 in, in feet.
const LEAF: f32 = 1.75 / 12.0;
const CASING: [f32; 2] = [3.5 / 12.0, 0.75 / 12.0];

/// A door or an opening as drawings draw it. `c`: its span through the wall, the jamb nearer the wall's first end at 0 and 3.
/// A door that swings is its leaf open at a right angle from its hinge jamb, on the face it opens to, and the arc its edge
/// runs from the other jamb.
pub fn on_plan(c: [Vec3; 4], how: PlanOpening) -> PlanLines {
    let jambs = vec![(c[0], c[3]), (c[1], c[2])];
    match how {
        PlanOpening::Shut => PlanLines { solid: door_on_plan(c), ..default() },
        PlanOpening::Window => {
            // The jambs in the wall's own weight; the wall's faces across the opening, the frame's inner edge at each jamb
            // and the glass down the middle in the fine line. (All of it heavy, a 6 in wall was one solid bar.)
            let along = c[1] - c[0];
            let frame = along.normalize_or_zero() * dress::FRAME.min(along.length() / 4.0);
            let (in0, in1) = ([c[0] + frame, c[3] + frame], [c[1] - frame, c[2] - frame]);
            let glass = ((in0[0] + in0[1]) / 2.0, (in1[0] + in1[1]) / 2.0);
            PlanLines { solid: jambs, fine: vec![(c[0], c[1]), (c[3], c[2]), glass, (in0[0], in0[1]), (in1[0], in1[1])], ..default() }
        }
        PlanOpening::Swings { first, opens } => {
            // The jambs' corners on the face it opens to, the hinge jamb's and the other's.
            let near = if (c[3] - c[0]).dot(opens) > 0.0 { [c[3], c[2]] } else { [c[0], c[1]] };
            let (pin, other) = if first { (near[0], near[1]) } else { (near[1], near[0]) };
            let across = other - pin;
            let wide = across.length();
            let out = opens.normalize_or_zero() * wide;
            let thick = across.normalize_or_zero() * LEAF.min(wide);
            let mut solid = jambs;
            solid.extend([(pin, pin + out), (pin + out, pin + out + thick), (pin + out + thick, pin + thick), (pin + thick, pin)]);
            let edge = |i: usize| {
                let (sin, cos) = (std::f32::consts::FRAC_PI_2 * i as f32 / ARC as f32).sin_cos();
                pin + across * cos + out * sin
            };
            const ARC: usize = 16;
            PlanLines { solid, fine: (0..ARC).map(|i| (edge(i), edge(i + 1))).collect(), ..default() }
        }
        PlanOpening::NotSaid => {
            // The gap, and in it a query in a ring: a drawing's own way of saying that a thing has not been told.
            let middle = (c[0] + c[1] + c[2] + c[3]) / 4.0;
            let r = ((c[1] - c[0]).length() * 0.3).min(0.8);
            let at = |x: f32, y: f32| middle + Vec3::new(x, 0.0, -y) * r;
            let mut mark: Vec<(Vec3, Vec3)> = (0..16).map(|i| {
                let on = |i: i32| (std::f32::consts::TAU * i as f32 / 16.0).sin_cos();
                let (p, q) = (on(i), on(i + 1));
                (at(p.0, p.1), at(q.0, q.1))
            }).collect();
            let query = [(-0.3, 0.3), (-0.2, 0.52), (0.0, 0.6), (0.2, 0.52), (0.3, 0.32), (0.2, 0.12), (0.0, -0.02), (0.0, -0.22)];
            mark.extend(query.windows(2).map(|w| (at(w[0].0, w[0].1), at(w[1].0, w[1].1))));
            mark.push((at(0.0, -0.42), at(0.0, -0.56)));
            PlanLines { solid: jambs, mark, ..default() }
        }
        PlanOpening::Open { to_floor, cased } => {
            let mut solid = jambs;
            if cased {
                // The casing's section at each jamb, on both faces.
                let (along, through) = ((c[1] - c[0]).normalize_or_zero(), (c[3] - c[0]).normalize_or_zero());
                for (corner, back, out) in [(c[0], -along, -through), (c[1], along, -through), (c[2], along, through), (c[3], -along, through)] {
                    let (b, o) = (back * CASING[0], out * CASING[1]);
                    solid.extend([(corner, corner + o), (corner + o, corner + o + b), (corner + o + b, corner + b)]);
                }
            }
            // The head over it, broken, as what is overhead is drawn. One with a wall under it keeps the wall's two faces.
            let broken = if to_floor { vec![(c[0], c[1]), (c[3], c[2])] } else { Vec::new() };
            PlanLines { solid, broken, ..default() }
        }
    }
}

/// An opening with no door in 3D: nothing where it is not cased; else its jambs, and the casing round it on each face, a
/// door's three sides where it goes to the floor and a window's four where it does not.
#[allow(clippy::too_many_arguments)]
fn opening_unit(f: &dress::Part, w: f32, h: f32, t: f32, outside: [bool; 2], masonry: bool, to_floor: bool, cased: bool) -> dress::Unit {
    if !cased {
        return dress::Unit::default();
    }
    let mut u = if to_floor { dress::door(f, w, h, t, None, outside, masonry) } else { dress::window(f, w, h, t, None, outside, masonry) };
    u.unit = dress::Skin::default();
    u.glass = dress::Skin::default();
    u.knobs.clear();
    if !to_floor {
        let (jamb, half) = (0.75 / 12.0, t / 2.0);
        for (x, y) in [([0.0, jamb], [0.0, h]), ([w - jamb, w], [0.0, h]), ([jamb, w - jamb], [0.0, jamb]), ([jamb, w - jamb], [h - jamb, h])] {
            u.trim.block(f, x, y, [-half, half]);
        }
    }
    u
}

/// A hinge's knuckle: 5/8 in across and 4 in tall.
const KNUCKLE: Vec3 = Vec3::new(0.625 / 12.0, 4.0 / 12.0, 0.625 / 12.0);

/// A door hung as the model says (`f`, `w`, `h`: as `dress::door` has it): its pulls on the stile away from the hinges, and
/// where its three hinges' knuckles are, at the hinge jamb on the side it opens to, 7 in from the head, 11 in from the floor
/// and half way between. A leaf that has no pull (an overhead door's) has no hinges drawn.
fn hang(pulls: &mut [Vec3], f: &dress::Part, w: f32, h: f32, first: bool, opens: Vec3) -> Vec<(Vec3, Quat)> {
    if pulls.is_empty() {
        return Vec::new();
    }
    // The pulls are made at the far stile, which is right for hinges at the near one.
    if !first {
        for p in pulls.iter_mut() {
            *p += f.x * (w - 2.0 * (*p - f.o).dot(f.x));
        }
    }
    let leaf = pulls.iter().map(|p| (*p - f.o).dot(f.z)).sum::<f32>() / pulls.len() as f32;
    let side = if opens.dot(f.z) > 0.0 { 1.0 } else { -1.0 };
    let x = 1.3125 / 12.0;
    let (low, high) = (11.0 / 12.0, h - 7.0 / 12.0);
    [low, (low + high) / 2.0, high].map(|y| (f.at(if first { x } else { w - x }, y, leaf + side * (0.875 + 0.3125) / 12.0), Quat::IDENTITY)).to_vec()
}

/// A door that does not swing, on a plan: a line across the wall at each jamb, and the leaf one line across the opening on
/// the wall's line. `c`: its span through the wall.
pub fn door_on_plan(c: [Vec3; 4]) -> Vec<(Vec3, Vec3)> {
    vec![(c[0], c[3]), (c[1], c[2]), ((c[0] + c[3]) / 2.0, (c[1] + c[2]) / 2.0)]
}

/// The walls' outlines on a plan, open where a door is: what runs along a face of the
/// wall between a door's jambs is left out.
pub fn opened(ink: Vec<(Vec3, Vec3)>, doors: &[[Vec3; 4]]) -> Vec<(Vec3, Vec3)> {
    let flat = |v: Vec3| Vec2::new(v.x, v.z);
    let mut left = ink;
    for c in doors {
        for (from, to) in [(c[0], c[1]), (c[3], c[2])] {
            let (o, way) = (flat(from), flat(to - from));
            let len = way.length();
            if len < 1e-4 {
                continue;
            }
            let way = way / len;
            left = left
                .into_iter()
                .flat_map(|(a, b)| {
                    let (pa, pb) = (flat(a) - o, flat(b) - o);
                    if pa.perp_dot(way).abs() > 0.02 || pb.perp_dot(way).abs() > 0.02 {
                        return vec![(a, b)];
                    }
                    let (sa, sb) = (pa.dot(way), pb.dot(way));
                    if sa.max(sb) <= 1e-3 || sa.min(sb) >= len - 1e-3 {
                        return vec![(a, b)];
                    }
                    let at = |s: f32| a.lerp(b, (s - sa) / (sb - sa));
                    let mut keep = Vec::new();
                    if sa.min(sb) < -1e-3 {
                        keep.push((at(sa.min(sb)), at(0.0)));
                    }
                    if sa.max(sb) > len + 1e-3 {
                        keep.push((at(len), at(sa.max(sb))));
                    }
                    keep
                })
                .collect();
        }
    }
    left
}

#[cfg(test)]
mod marked_tests {
    use super::*;

    #[test]
    fn a_selected_thing_keeps_its_own_colour() {
        let brown = Color::srgb(0.48, 0.35, 0.24);
        assert_eq!(chosen_look(brown, false), (brown, LinearRgba::BLACK));
        assert_ne!(chosen_look(brown, true).0, brown);
    }

    #[test]
    fn a_selected_door_has_one_outline_on_its_outside_face() {
        // A door 3 ft by 7 ft in a 6 in wall along x, outside toward +z.
        let (c0, c1) = (Vec3::new(2.0, 0.0, 0.0), Vec3::new(5.0, 0.0, 0.0));
        let lines = opening_outline(c0, c1, Vec3::Y * 7.0, Vec3::Z * 0.25, true);
        assert_eq!(lines.len(), 4);
        assert!(lines.iter().all(|(a, b)| (a.z - 0.25).abs() < 0.01 && (b.z - 0.25).abs() < 0.01), "{lines:?}");
        let inner = opening_outline(c0, c1, Vec3::Y * 7.0, Vec3::Z * 0.25, false);
        assert!(inner.iter().all(|(a, b)| a.z.abs() < 0.01 && b.z.abs() < 0.01), "{inner:?}");
    }

    /// A 3 ft door at x 2 to 5 in a 6 in wall, inside face at z -0.25.
    fn door() -> [Vec3; 4] {
        [Vec3::new(2.0, 0.0, -0.25), Vec3::new(5.0, 0.0, -0.25), Vec3::new(5.0, 0.0, 0.25), Vec3::new(2.0, 0.0, 0.25)]
    }

    #[test]
    fn a_door_on_a_plan_is_its_jambs_and_its_leaf_and_no_swing() {
        let lines = door_on_plan(door());
        assert_eq!(lines.len(), 3);
        let has = |a: Vec3, b: Vec3| lines.iter().any(|(p, q)| p.distance(a) < 0.005 && q.distance(b) < 0.005);
        assert!(has(door()[0], door()[3]) && has(door()[1], door()[2]), "a line across the wall at each jamb");
        assert!(has(Vec3::new(2.0, 0.0, 0.0), Vec3::new(5.0, 0.0, 0.0)), "the leaf on the wall's line");
    }

    #[test]
    fn a_walls_outline_is_open_across_a_door() {
        let ink = vec![(Vec3::new(0.0, 0.0, 0.25), Vec3::new(10.0, 0.0, 0.25)), (Vec3::new(0.0, 0.0, -0.25), Vec3::new(10.0, 0.0, -0.25)), (Vec3::new(0.0, 0.0, -0.25), Vec3::new(0.0, 0.0, 0.25))];
        let cut = opened(ink, &[door()]);
        assert_eq!(cut.len(), 5);
        for (a, b) in &cut {
            let mid = (*a + *b) / 2.0;
            assert!(!(mid.x > 2.0 && mid.x < 5.0), "{a} {b}");
        }
    }

    #[test]
    fn two_eave_fascias_cover_the_corner_square_between_them() {
        // South eave along east, east eave along north, meeting at (10, 0), 3/4 in thick.
        let t = 0.75 / 12.0;
        let board = |from: V3, to: V3, face: V3| Piece { kind: PieceKind::Fascia, of: "e".into(), line: "l".into(), from, to, face, width: 5.5 / 12.0, thickness: t, sized_from: String::new(), status: buildos_world::value::Status::Assumed };
        let boards = trim_boards(&[board([0.0, 0.0, 9.0], [10.0, 0.0, 9.0], [0.0, -1.0, 0.0]), board([10.0, 0.0, 9.0], [10.0, 8.0, 9.0], [1.0, 0.0, 0.0])]);
        let south = boards[0].as_ref().expect("a board");
        assert!((south.centre[0] + south.size[0] / 2.0 - (10.0 + t)).abs() < 1e-6, "{south:?}");
    }
}

#[cfg(test)]
mod trim_tests {
    use super::*;
    use buildos_world::value::Status;

    fn piece(kind: PieceKind, from: V3, to: V3, face: V3, width: f64, thickness: f64) -> Piece {
        Piece { kind, of: "x".into(), line: "x".into(), from, to, face, width, thickness, sized_from: String::new(), status: Status::Assumed }
    }
    fn near(a: f64, b: f64) -> bool { (a - b).abs() < 1e-9 }

    #[test]
    fn a_board_is_the_pieces_size_and_stands_out_by_its_thickness() {
        // A fascia on the south eave: along east, its face looking south, 5 1/2 in deep, 3/4 in thick.
        let (w, t) = (5.5 / 12.0, 0.75 / 12.0);
        let f = piece(PieceKind::Fascia, [-1.0, -1.0, 8.5], [25.0, -1.0, 8.5], [0.0, -1.0, 0.0], w, t);
        let b = trim_boards(&[f])[0].clone().unwrap();
        assert!(near(b.size[0], 26.0) && near(b.size[1], w) && near(b.size[2], t));
        assert!(near(b.centre[0], 12.0) && near(b.centre[1], -1.0 - t / 2.0) && near(b.centre[2], 8.5));
        // Right-handed: along x across = out.
        let r = v_cross(b.along, b.across);
        assert!(r.iter().zip(b.out).all(|(a, b)| near(*a, b)));
    }

    #[test]
    fn two_corner_boards_at_a_corner_leave_no_notch_and_one_alone_is_left_as_it_is() {
        // Outside corner at (0, 0): a board on the south wall (face south) and one on the west wall (face west), each
        // 3 1/2 in wide, 3/4 in thick, from the foot to 9 ft.
        let (w, t) = (3.5 / 12.0, 0.75 / 12.0);
        let south = piece(PieceKind::CornerBoard, [w / 2.0, 0.0, 0.0], [w / 2.0, 0.0, 9.0], [0.0, -1.0, 0.0], w, t);
        let west = piece(PieceKind::CornerBoard, [0.0, w / 2.0, 0.0], [0.0, w / 2.0, 9.0], [-1.0, 0.0, 0.0], w, t);
        let alone = trim_boards(&[south.clone()])[0].clone().unwrap();
        assert!(near(alone.size[1], w));
        let both = trim_boards(&[south, west]);
        let (a, b) = (both[0].clone().unwrap(), both[1].clone().unwrap());
        // The first is carried across the corner by the second's thickness; the second is as the model has it.
        assert!(near(a.size[1], w + t) && near(b.size[1], w));
        assert!(near(a.centre[0], w / 2.0 - t / 2.0));
        // Its west edge is now the outer face of the west board: no notch.
        assert!(near(a.centre[0] - a.size[1] / 2.0, -t));
    }

    #[test]
    fn an_eave_fascia_is_carried_past_a_rake_that_meets_it() {
        let (w, t) = (5.5 / 12.0, 0.75 / 12.0);
        let eave = piece(PieceKind::Fascia, [-1.0, -1.0, 8.5], [25.0, -1.0, 8.5], [0.0, -1.0, 0.0], w, t);
        let rake = piece(PieceKind::RakeFascia, [-1.0, -1.0, 8.5], [-1.0, 8.0, 13.0], [-1.0, 0.0, 0.0], w, t);
        let both = trim_boards(&[eave, rake]);
        let (e, r) = (both[0].clone().unwrap(), both[1].clone().unwrap());
        assert!(near(e.size[0], 26.0 + t), "the eave is a rake's thickness longer: {}", e.size[0]);
        assert!(near(e.centre[0] - e.size[0] / 2.0, -1.0 - t));
        // The rake is as the model has it.
        assert!(near(r.size[0], (81.0f64 + 20.25).sqrt()));
    }
}

#[cfg(test)]
mod move_tests {
    use super::*;
    use crate::nav;

    fn window() -> Window {
        Window { resolution: bevy::window::WindowResolution::new(1600, 900), ..default() }
    }
    fn orbit_at(distance: f32, pitch_deg: f32) -> Orbit {
        let mut o = Orbit::new();
        o.target = Vec3::new(20.0, 0.0, 14.0);
        o.distance = distance;
        o.pitch = pitch_deg.to_radians();
        o.wish = o.pitch;
        o
    }
    /// How many dots off the pointer a place is: the angle between the pointer's ray and the way to the place.
    fn dots_off(o: &Orbit, w: &Window, cursor: Vec2, place: Vec3) -> f32 {
        let (eye, way) = ray_at(o, w, cursor);
        let to = (place - eye).normalize();
        way.dot(to).clamp(-1.0, 1.0).acos() / (LENS / w.height())
    }

    #[test]
    fn the_place_under_the_pointer_stays_under_it_at_every_notch_of_a_dive_from_the_lot_to_a_hinge() {
        let w = window();
        let cursor = Vec2::new(900.0, 520.0);
        let mut o = orbit_at(400.0, 60.0);
        let (eye, way) = ray_at(&o, &w, cursor);
        let place = on_level(eye, way, 0.0).expect("the pointer is over the ground");
        let (mut worst, mut last_pitch) = (0.0_f32, o.pitch);
        for i in 0..80 {
            notch(&mut o, place, 1.0, true);
            let off = dots_off(&o, &w, cursor, place);
            worst = worst.max(off);
            assert!(off < 3.0, "notch {i}: the place is {off} dots from the pointer at {} ft", o.distance);
            assert!(o.pitch <= last_pitch + 1e-6, "the tilt went back on itself at notch {i}");
            last_pitch = o.pitch;
        }
        assert_eq!(o.distance, nav::MIN_DISTANCE);
        assert!((5.0..=25.0).contains(&o.pitch.to_degrees()), "ended at {} degrees", o.pitch.to_degrees());
        println!("worst: {worst} dots");
    }

    #[test]
    fn with_the_switch_off_the_same_dive_ends_at_the_angle_it_began() {
        let w = window();
        let cursor = Vec2::new(900.0, 520.0);
        let mut o = orbit_at(400.0, 60.0);
        let (eye, way) = ray_at(&o, &w, cursor);
        let place = on_level(eye, way, 0.0).unwrap();
        for _ in 0..80 {
            notch(&mut o, place, 1.0, false);
            assert!(dots_off(&o, &w, cursor, place) < 3.0);
        }
        assert!((o.pitch.to_degrees() - 60.0).abs() < 1e-3);
    }

    #[test]
    fn going_back_out_rights_the_view_and_the_place_stays_under_the_pointer() {
        let w = window();
        let cursor = Vec2::new(700.0, 400.0);
        let mut o = orbit_at(400.0, 60.0);
        let (eye, way) = ray_at(&o, &w, cursor);
        let place = on_level(eye, way, 0.0).unwrap();
        for _ in 0..70 {
            notch(&mut o, place, 1.0, true);
        }
        while o.distance < 299.0 {
            notch(&mut o, place, -1.0, true);
            assert!(dots_off(&o, &w, cursor, place) < 3.0);
        }
        assert!((o.pitch.to_degrees() - 60.0).abs() < 0.05, "righted to {}", o.pitch.to_degrees());
    }

    #[test]
    fn a_pan_holds_the_ground_at_a_tilt_to_the_edge_of_the_window() {
        let w = window();
        let mut o = orbit_at(60.0, 30.0);
        for (from, to) in [(Vec2::new(700.0, 500.0), Vec2::new(1000.0, 380.0)), (Vec2::new(800.0, 600.0), Vec2::new(1595.0, 880.0)), (Vec2::new(800.0, 300.0), Vec2::new(5.0, 700.0))] {
            let (eye, way) = ray_at(&o, &w, from);
            let grabbed = on_level(eye, way, 0.0).unwrap();
            let shift = ground_shift(&o, &w, to, grabbed).expect("the ground is under the pointer");
            o.target += shift;
            assert!(dots_off(&o, &w, to, grabbed) < 3.0, "the place grabbed is {} dots from the pointer", dots_off(&o, &w, to, grabbed));
        }
    }
}

#[cfg(test)]
mod built_tests {
    use super::*;

    #[test]
    fn the_whole_job_is_what_is_built_by_the_homes_arithmetic() {
        // A room 10 ft by 8 ft, walls 8 ft high, its south-west corner 5 ft east and 3 ft north of the job's zero, the view's origin elsewhere:
        // back 1.6 times the square root of 100 + 64 + 64, and the middle of it on plan, 0.42 of the height up.
        let p = built_pose(([5.0, 3.0], [15.0, 11.0], 8.0), [20.0, 10.0, 0.0]);
        assert!((p.distance - 228.0_f32.sqrt() * 1.6).abs() < 1e-4, "stands back {}", p.distance);
        assert!((p.target.x - (10.0 - 20.0)).abs() < 1e-4 && (p.target.z + (7.0 - 10.0)).abs() < 1e-4, "looks at {:?}", p.target);
        assert!((p.target.y - 8.0 * 0.42).abs() < 1e-4);
        assert!(p.yaw == HOME_YAW && p.pitch == HOME_PITCH);
    }
}

/// Contract 472F, point 9: what draws a plan's solid things is asked for as the job opens, and at no other time.
#[cfg(test)]
mod first_plan_tests {
    use super::*;

    fn frames(opening: &mut Opening, n: usize, plan: bool, house: bool) -> usize {
        (0..n).filter(|_| first_plan_frame(opening, plan, house)).count()
    }

    #[test]
    fn only_a_house_that_is_opening_is_set_up_as_a_plan() {
        let mut o = Opening::default();
        assert_eq!((frames(&mut o, 2, false, false), frames(&mut o, 3, false, true), frames(&mut o, 50, false, true)), (0, 3, 0));
        // Opened on its plan, or drawn there from nothing: it is asked for by the plan itself, and the first 3D view does not jump.
        let mut o = Opening::default();
        assert_eq!((frames(&mut o, 1, true, true), frames(&mut o, 50, false, true)), (0, 0));
        // A house brought in to an empty job that has been on the screen a while.
        let mut o = Opening::default();
        assert_eq!((frames(&mut o, 300, false, false), frames(&mut o, 50, false, true)), (0, 0));
    }
}
