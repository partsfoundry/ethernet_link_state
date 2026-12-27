extern crate std;

use super::*;
use std::collections::hash_map::DefaultHasher;
use std::fmt::Debug;
use std::format;
use std::hash::{Hash, Hasher};
use std::vec::Vec;

/// The rates each test uses: zero, which a device may state, the rates Ethernet names, and the
/// edges of the range that a paravirtual device marks unknown.
const RATES: [u32; 9] = [
    0,
    1,
    10,
    100,
    1000,
    2500,
    0x7fff_ffff,
    0x8000_0000,
    u32::MAX,
];

/// Every speed an [`Up`] can hold for the rates above, unknown first.
fn speeds() -> Vec<Option<MegabitsPerSecond>> {
    let mut speeds = Vec::from([None]);
    speeds.extend(RATES.iter().map(|&rate| Some(MegabitsPerSecond::new(rate))));
    speeds
}

/// Every duplex an [`Up`] can hold, unknown first.
const DUPLEXES: [Option<Duplex>; 3] = [None, Some(Duplex::Half), Some(Duplex::Full)];

/// Every [`Up`] for every speed in [`speeds`] and every duplex in [`DUPLEXES`].
fn ups() -> Vec<Up> {
    let mut ups = Vec::new();
    for speed in speeds() {
        for duplex in DUPLEXES {
            ups.push(Up::new(speed, duplex));
        }
    }
    ups
}

/// Every [`Link`]: down first, then up with each [`Up`] in [`ups`].
fn links() -> Vec<Link> {
    let mut links = Vec::new();
    links.push(Link::Down);
    for up in ups() {
        links.push(Link::Up(up));
    }
    links
}

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

#[test]
fn megabits_per_second_hands_back_every_rate() {
    for rate in RATES {
        assert_eq!(MegabitsPerSecond::new(rate).get(), rate);
    }
}

#[test]
fn megabits_per_second_orders_as_its_number() {
    for first in RATES {
        for other in RATES {
            let ordering = MegabitsPerSecond::new(first).cmp(&MegabitsPerSecond::new(other));
            assert_eq!(ordering, first.cmp(&other), "{first} against {other}");
            assert_eq!(
                MegabitsPerSecond::new(first) == MegabitsPerSecond::new(other),
                first == other
            );
            assert_eq!(
                MegabitsPerSecond::new(first) < MegabitsPerSecond::new(other),
                first < other
            );
            assert_eq!(
                MegabitsPerSecond::new(first) <= MegabitsPerSecond::new(other),
                first <= other
            );
            assert_eq!(
                MegabitsPerSecond::new(first) > MegabitsPerSecond::new(other),
                first > other
            );
            assert_eq!(
                MegabitsPerSecond::new(first) >= MegabitsPerSecond::new(other),
                first >= other
            );
        }
    }
}

#[test]
fn up_hands_back_its_speed_and_duplex() {
    for speed in speeds() {
        for duplex in DUPLEXES {
            let up = Up::new(speed, duplex);
            assert_eq!(up.speed(), speed);
            assert_eq!(up.duplex(), duplex);
        }
    }
}

#[test]
fn a_stated_zero_is_a_known_speed() {
    let up = Up::new(Some(MegabitsPerSecond::new(0)), None);
    assert_eq!(up.speed(), Some(MegabitsPerSecond::new(0)));
    assert_ne!(up, Up::new(None, None));
}

#[test]
fn ups_are_equal_exactly_when_both_parts_are() {
    let ups = ups();
    for (first_index, first) in ups.iter().enumerate() {
        for (other_index, other) in ups.iter().enumerate() {
            assert_eq!(first == other, first_index == other_index);
            if first == other {
                assert_eq!(hash_of(first), hash_of(other));
            }
        }
    }
}

#[test]
fn a_known_speed_compares_above_an_unknown_one() {
    let gigabit = Some(MegabitsPerSecond::new(1000));
    assert!(Some(MegabitsPerSecond::new(2500)) >= gigabit);
    assert!(Some(MegabitsPerSecond::new(100)) < gigabit);
    assert!(None < gigabit);
}

#[test]
fn down_is_no_up_link() {
    assert_ne!(Link::Down, Link::Up(Up::new(None, None)));
    assert_eq!(Link::Down, Link::Down);
    let up = Up::new(Some(MegabitsPerSecond::new(100)), Some(Duplex::Half));
    assert_eq!(Link::Up(up), Link::Up(up));
    assert_ne!(
        Link::Up(up),
        Link::Up(Up::new(
            Some(MegabitsPerSecond::new(100)),
            Some(Duplex::Full)
        ))
    );
}

#[test]
fn half_and_full_differ() {
    assert_ne!(Duplex::Half, Duplex::Full);
    assert_ne!(hash_of(&Duplex::Half), hash_of(&Duplex::Full));
}

#[test]
fn every_type_derives_the_readme_traits() {
    fn derived<T: Debug + Clone + Copy + PartialEq + Eq + Hash>() {}

    derived::<Link>();
    derived::<Up>();
    derived::<MegabitsPerSecond>();
    derived::<Duplex>();
}

#[test]
fn debug_prints_each_type() {
    assert_eq!(format!("{:?}", Duplex::Half), "Half");
    assert_eq!(format!("{:?}", Duplex::Full), "Full");
    assert_eq!(
        format!("{:?}", MegabitsPerSecond::new(1000)),
        "MegabitsPerSecond(1000)"
    );
    assert_eq!(
        format!("{:?}", Up::new(None, Some(Duplex::Half))),
        "Up { speed: None, duplex: Some(Half) }"
    );
    assert_eq!(
        format!("{:?}", Up::new(Some(MegabitsPerSecond::new(2500)), None)),
        "Up { speed: Some(MegabitsPerSecond(2500)), duplex: None }"
    );
    assert_eq!(format!("{:?}", Link::Down), "Down");
    assert_eq!(
        format!(
            "{:?}",
            Link::Up(Up::new(
                Some(MegabitsPerSecond::new(100)),
                Some(Duplex::Full)
            ))
        ),
        "Up(Up { speed: Some(MegabitsPerSecond(100)), duplex: Some(Full) })"
    );
}

#[test]
fn clone_gives_an_equal_value() {
    fn assert_clones<T: Clone + PartialEq + Debug>(values: &[T]) {
        for value in values {
            assert_eq!(&value.clone(), value);
        }
    }

    assert_clones(&RATES.map(MegabitsPerSecond::new));
    assert_clones(&[Duplex::Half, Duplex::Full]);
    assert_clones(&ups());
    assert_clones(&links());
}

#[test]
fn link_and_megabits_per_second_hash_by_their_values() {
    fn check<T: Hash + PartialEq + Debug>(values: &[T]) {
        for (first_index, first) in values.iter().enumerate() {
            for (other_index, other) in values.iter().enumerate() {
                assert_eq!(first == other, first_index == other_index);
                if first == other {
                    assert_eq!(hash_of(first), hash_of(other));
                } else {
                    assert_ne!(hash_of(first), hash_of(other));
                }
            }
        }
    }

    check(&RATES.map(MegabitsPerSecond::new));
    check(&links());
}
