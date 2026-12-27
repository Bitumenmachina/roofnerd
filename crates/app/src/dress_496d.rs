//! Contract 496D: what a roof of asphalt shingles reads as from far off.

use super::*;

/// Contract 496D point 2: with a shingle roof far enough off that a course is about six dots high, what is left of the
/// pattern differs from course to course (its rows) at least twice as much as from tab to tab (its columns).
#[test]
fn asphalt_shingles_read_as_courses_from_far_off() {
    let [w, _] = Look::Asphalt.tile();
    let courses: Vec<Vec<f32>> = (0..8).map(|c| cuts(w * 12.0, 3.5, 9.0, c, 60)).collect();
    // Each dot the mean of 10 by 10 places: 48 dots across the repeat and 48 up it, six to a course.
    let n = 48;
    let dot = |i: usize, j: usize| (0..100).map(|k| at(Look::Asphalt, (i as f32 + ((k % 10) as f32 + 0.5) / 10.0) / n as f32, (j as f32 + ((k / 10) as f32 + 0.5) / 10.0) / n as f32, &courses).0[0]).sum::<f32>() / 100.0;
    let seen: Vec<Vec<f32>> = (0..n).map(|j| (0..n).map(|i| dot(i, j)).collect()).collect();
    let spread = |means: Vec<f32>| {
        let m = means.iter().sum::<f32>() / n as f32;
        (means.iter().map(|x| (x - m).powi(2)).sum::<f32>() / n as f32).sqrt()
    };
    let rows = spread(seen.iter().map(|r| r.iter().sum::<f32>() / n as f32).collect());
    let columns = spread((0..n).map(|i| seen.iter().map(|r| r[i]).sum::<f32>() / n as f32).collect());
    assert!(rows >= 2.0 * columns, "rows differ by {rows}, columns by {columns}");
}
