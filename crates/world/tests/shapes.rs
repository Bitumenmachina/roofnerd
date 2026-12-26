//! Call 198: an item's shape as data. The starter shapes are the rows of `library/shapes.csv`, and
//! a shape is worked from its rows and nowhere else.
//!
//! The holding test: each shape's rows give the blocks the code they replace gave, block for block, at
//! three sizes, each figure within a hundred-millionth of a foot. The sizes: a small thing, a few inches
//! each way, where every "no more than a share of the thing" bites; the starter 36 in vanity (3 ft wide, 21 in
//! deep, 34 1/2 in high); and a large thing, where every fixed size bites.

use buildos_world::building::forms::{Block, Form};
use buildos_world::building::shape;

const SIZES: [[f64; 3]; 3] = [[0.4, 0.3, 0.5], [3.0, 1.75, 2.875], [6.5, 3.0, 2.6]];

/// All thirteen forms are rows (call 198, ruling 1).
// call 233: the starter chest grew (Form::ALL is 27; the golden file holds the first thirteen, from the code they replaced)
const ROWS: [Form; 13] = [Form::BaseCabinet, Form::Wardrobe, Form::Wc, Form::Washbasin, Form::Bathtub, Form::Table, Form::Chair, Form::Bed, Form::Sofa, Form::Desk, Form::Sink, Form::Tank, Form::OutdoorUnit];

fn near(a: &Block, b: &Block, what: &str) {
    for i in 0..3 {
        assert!((a.lo[i] - b.lo[i]).abs() < 1.0e-8, "{what}: lo[{i}] {} against {}", a.lo[i], b.lo[i]);
        assert!((a.hi[i] - b.hi[i]).abs() < 1.0e-8, "{what}: hi[{i}] {} against {}", a.hi[i], b.hi[i]);
    }
    assert_eq!((a.round, a.made), (b.round, b.made), "{what}");
}

#[test]
fn the_starter_table_has_the_thirteen_shapes_in_the_order_of_the_forms() {
    // call 233: the starter chest grew
    let names: Vec<&str> = shape::starter().iter().take(13).map(|s| s.name.as_str()).collect();
    let want: Vec<&str> = ROWS.iter().map(|f| f.name()).collect();
    assert_eq!(names, want);
}

/// What the code gave, written once from the code before it was taken out (`shapes_golden.txt`: the form, the
/// size's number, the block's number, its two corners, whether it is round, what it is made of; to twelve places).
/// The rows give it still, block for block, at the three sizes.
#[test]
fn each_shapes_rows_give_the_blocks_the_code_gave_at_three_sizes() {
    let golden = include_str!("shapes_golden.txt");
    let (mut seen, mut blocks) = (std::collections::BTreeSet::new(), 0);
    let mut lines = golden.lines().peekable();
    let mut sizes = 0;
    for form in ROWS {
        for (s, size) in SIZES.iter().enumerate() {
            sizes += 1;
            seen.insert(form.name());
            let rows = shape::starter_blocks(form.name(), *size).unwrap();
            let mut n = 0;
            while let Some(line) = lines.next_if(|l| l.starts_with(&format!("{}|{s}|", form.name()))) {
                let f: Vec<&str> = line.split('|').collect();
                let corner = |t: &str| -> [f64; 3] {
                    let v: Vec<f64> = t.split(',').map(|x| x.parse().unwrap()).collect();
                    [v[0], v[1], v[2]]
                };
                let want = Block { lo: corner(f[3]), hi: corner(f[4]), round: f[5] == "true", made: buildos_world::building::forms::Made::named(f[6]).unwrap() };
                assert_eq!(f[2].parse::<usize>().unwrap(), n, "{line}");
                near(&rows[n], &want, &format!("{} at {size:?}, block {}", form.name(), n + 1));
                n += 1;
                blocks += 1;
            }
            assert_eq!(rows.len(), n, "{} at {size:?}: the number of blocks", form.name());
        }
    }
    assert!(lines.next().is_none(), "the golden file has a line no form takes");
    println!("held: {} shapes, {sizes} shape-and-size pairs, {blocks} blocks compared", seen.len());
    assert_eq!((seen.len(), sizes), (13, 39));
    println!("golden blocks: {blocks}");
}

/// The two conditions bite on both sides: the bed has one pillow below 1200 mm (3.937 ft) and two above; the sink has its
/// wall between two bowls from 30 in. The small size is below both, the typical (36 in) is below the bed's and above the
/// sink's, the large is above both.
#[test]
fn the_bed_and_the_sink_have_their_blocks_only_where_the_condition_holds() {
    let n = |f: Form, i: usize| shape::starter_blocks(f.name(), SIZES[i]).unwrap().len();
    assert_eq!((n(Form::Bed, 0), n(Form::Bed, 1), n(Form::Bed, 2)), (4, 4, 5), "pillows: one below 1200 mm, two above");
    assert_eq!((n(Form::Sink, 0), n(Form::Sink, 1), n(Form::Sink, 2)), (5, 6, 6), "the divider: not below 30 in");
}

/// Contract 493F: the ceiling light is BIMCraft's Ceiling Luminaire (`crates/core/src/fixtures.rs:307` to 320 at the pin), block for
/// block and in its order: a round body 300 mm across against the ceiling, from 20 to 60 mm over the lens's underside, and the lens
/// under it, 0.9 of the body across, 0 to 20 mm. It has no height of its own to set, so it is scaled to the thing. Its plaster is
/// painted metal here and its glass the white of a lens. The figures are worked by hand from BIMCraft's, at the three sizes.
#[test]
fn the_ceiling_light_is_bimcrafts_block_for_block_at_three_sizes() {
    use buildos_world::building::forms::Made;
    // The lens's half width and half depth are 135 / 300 of the thing's; the body starts 20 / 60 of its height up.
    let want: [[([f64; 3], [f64; 3]); 2]; 3] = [
        [([-0.2, -0.15, 0.5 / 3.0], [0.2, 0.15, 0.5]), ([-0.18, -0.135, 0.0], [0.18, 0.135, 0.5 / 3.0])],
        [([-1.5, -0.875, 2.875 / 3.0], [1.5, 0.875, 2.875]), ([-1.35, -0.7875, 0.0], [1.35, 0.7875, 2.875 / 3.0])],
        [([-3.25, -1.5, 2.6 / 3.0], [3.25, 1.5, 2.6]), ([-2.925, -1.35, 0.0], [2.925, 1.35, 2.6 / 3.0])],
    ];
    for (size, [body, lens]) in SIZES.iter().zip(want) {
        let rows = shape::starter_blocks(Form::CeilingLight.name(), *size).unwrap();
        assert_eq!(rows.len(), 2, "at {size:?}: a body and a lens");
        for (got, ((lo, hi), made)) in rows.iter().zip([(body, Made::Enamel), (lens, Made::Porcelain)]) {
            near(got, &Block { lo, hi, round: true, made }, &format!("ceiling light at {size:?}"));
        }
    }
}
