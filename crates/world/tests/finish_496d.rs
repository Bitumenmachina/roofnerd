//! Contract 496D: a roof plane is dressed in its surface, in the color of what it is made of, and its courses are at the
//! exposure its line, or its kind of shingle's sheet, gives (`demos/drawnw.md` has the rule). Every job here is made up.

use buildos_world::finish::{self, Roofing};
use buildos_world::value::Status;
use buildos_world::*;

/// A hip roof 26 ft by 18 ft, and its first plane.
fn roofed() -> (Job, String) {
    let mut job = Job::new("Finishes (not a real job)", "test", "test");
    let footprint = Footprint {
        points: Val::known(vec![[-1.0, -1.0], [25.0, -1.0], [25.0, 17.0], [-1.0, 17.0]], "ft", "made-up plan"),
        eave_height: Val::known(Len::One(9.0), "ft", "made-up plan"),
        edges: vec![Val::known(Rise::Pitch(6.0), units::PITCH, "made-up plan"); 4],
        overhang: None,
        height_above_plate: None,
    };
    solve::new_roof(&mut job, "Main roof", footprint).unwrap();
    let plane = job.order.iter().filter(|e| job.world.get::<Kind>(**e) == Some(&Kind::RoofPlane)).find_map(|e| job.world.get::<Node>(*e).map(|n| n.path.clone())).unwrap();
    (job, plane)
}

fn by_area(job: &mut Job, path: &str, text: &str, class: Class) {
    job.add_line(path, text, "surface_area", Some(class), false).unwrap();
}

/// Contract 496D point 1: "Standing seam panels" of the plane's material, "Copper, 16 oz", is copper.
#[test]
fn a_roof_is_the_color_of_what_its_line_is_made_of() {
    let (mut job, plane) = roofed();
    let path = plane.as_str();
    job.put(path, MadeOf(Val::known("Copper, 16 oz".to_string(), "", "made-up schedule"))).unwrap();
    job.add_line(path, "Standing seam panels", "surface_area", None, true).unwrap();
    let d = finish::dress(&mut job);
    let said = &d.roofs[path];
    assert_eq!((said.what, said.tone.map(|t| t.word)), (Roofing::StandingSeam, Some("copper")));
    assert!(said.also.is_empty(), "one roof, not two: {:?}", said.also);
    assert!(finish::report(&mut job).join("\n").contains("standing seam, copper (the line \"Standing seam panels\", of Copper, 16 oz)"), "{}", finish::report(&mut job).join("\n"));
    // The words of a line for something else are not a roofing, whatever it is made of.
    let (mut job, plane) = roofed();
    job.put(&plane, MadeOf(Val::known("Copper, 16 oz".to_string(), "", "made-up schedule"))).unwrap();
    job.add_line(&plane, "Slate roofing", "surface_area", Some(Class::Material), false).unwrap();
    job.add_line(&plane, "Valley flashing", "surface_area", None, true).unwrap();
    let d = finish::dress(&mut job);
    assert_eq!((d.roofs[&plane].what, d.roofs[&plane].tone), (Roofing::Slate, None), "slate is not copper for its flashing");
}

/// Contract 496D point 1: of two finishes on one plane, the one drawn is the surface.
#[test]
fn of_two_roofings_on_a_plane_the_surface_is_drawn() {
    for (first, second, want) in [
        (("Self-adhered membrane", "surface_area", Class::Material), ("Architectural shingles", "surface_area", Class::Material), Roofing::AsphaltShingles),
        (("Copper pans at the eave", "eave_length", Class::Material), ("Slate roofing", "surface_area", Class::Material), Roofing::Slate),
        (("Lay cedar shakes", "surface_area", Class::Labor), ("Slate roofing", "surface_area", Class::Material), Roofing::Slate),
        (("Standing seam roofing", "surface_area", Class::Material), ("Slate roofing", "surface_area", Class::Material), Roofing::StandingSeam),
    ] {
        let (mut job, plane) = roofed();
        // A strip along the eave is measured on the roof, so that pair is priced on the whole roof.
        let on = if first.1 == "eave_length" { job.order.iter().find_map(|e| job.world.get::<Node>(*e).filter(|n| n.path.starts_with("roof-")).map(|n| n.path.clone())).unwrap() } else { plane.clone() };
        for (text, quantity, class) in [first, second] {
            // Labor is in hours, so it is entered with its rate.
            match class {
                Class::Labor => job.add_line_in_hours(&on, text, quantity, class, "40 SF/hr", Status::Assumed, "made-up rate").unwrap(),
                _ => job.add_line(&on, text, quantity, Some(class), false).unwrap(),
            }
        }
        let d = finish::dress(&mut job);
        assert_eq!(d.roofs[&plane].what, want, "{} then {}", first.0, second.0);
        assert_eq!(d.roofs[&plane].also.len(), 1, "the other is said");
    }
    // A membrane alone is the roof.
    let (mut job, plane) = roofed();
    by_area(&mut job, &plane, "EPDM membrane", Class::Material);
    assert_eq!(finish::dress(&mut job).roofs[&plane].what, Roofing::Membrane);
}

/// Contract 496D point 2: the exposure is the line's own, else its kind of shingle's sheet's, Assumed and sourced; else none is said.
#[test]
fn an_exposure_is_the_lines_or_its_sheets() {
    for (text, want, says) in [
        ("Three-tab shingles, brown", Some(5.0), "Royal Sovereign"),
        ("Laminated shingles", Some(5.625), "Timberline"),
        ("Architectural shingles", Some(5.625), "Timberline"),
        ("Architectural shingles, 5 in exposure", Some(5.0), "Architectural shingles"),
        ("Slate roofing, 8 1/2 in to the weather", Some(8.5), "Slate roofing"),
        ("Cedar shakes", None, ""),
        ("Asphalt shingles", None, ""),
        ("Standing seam roofing, 16 in", None, ""),
    ] {
        let (mut job, plane) = roofed();
        by_area(&mut job, &plane, text, Class::Material);
        let d = finish::dress(&mut job);
        let got = d.exposures.get(&plane);
        assert_eq!(got.map(|e| (e.feet * 12.0 * 1000.0).round() / 1000.0), want, "{text}");
        if let Some(e) = got {
            assert_eq!(e.status, Status::Assumed);
            assert!(e.source.contains(says), "{text}: {}", e.source);
            assert!(finish::report(&mut job).iter().any(|l| l.contains("in to the weather, Assumed")));
        }
    }
}
