//! Call 490 (contract 490C): an issue of the BCF file says where its clash is in the clash list's own sentence, and the program never writes
//! "outside any room". What another program tells an issue by (its id) rests on the two things and the place, not on these words.

use buildos_ifc::bcf;
use buildos_world::building::clash;
use buildos_world::sample;

#[test]
fn an_issue_says_where_as_the_clash_list_does() {
    let mut job = sample::house_priced();
    let found = clash::clashes(&mut job, None).unwrap();
    let (at, _) = clash::places_of(&mut job, &found);
    let w = bcf::export(&mut job, true, "2026-12-26T09:30:00").unwrap();
    let same = found.in_the_same_space();
    assert_eq!(same.len(), 5); // 11 before contract 488F2
    for (c, issue) in same.iter().zip(&w.issues) {
        let i = found.found.iter().position(|x| std::ptr::eq(x, *c)).unwrap();
        assert!(issue.description.contains(&format!("Where: {}.", at[i].said())), "{}", issue.description);
    }
    // By hand, the first: the trunk and the stack at (18.5, 22, 8.4), the bath's inside corner at (14.1875, 16.1875).
    assert!(w.issues[0].description.contains("Where: first floor, in the wall of bath, 4' 4\" E, 5' 10\" N of the SW corner, 8' 5\" up."), "{}", w.issues[0].description);
    // The holes as well: every issue has the one kind of sentence.
    assert!(w.issues.iter().all(|i| i.description.contains("SW corner, ") && !i.description.contains("outside any room")));
}
