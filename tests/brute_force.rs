//! Each operation against a slow, obvious version, and against the edges of
//! the integer types.

use eisenstein::{EisensteinTriple, HexDisk, HexRoomMap, RoomField, E12};
use std::collections::{HashMap, HashSet, VecDeque};

/// Number of unit steps from the origin, by breadth-first search.
fn bfs(radius: u32) -> HashMap<E12, u32> {
    let mut seen = HashMap::from([(E12::new(0, 0), 0)]);
    let mut queue = VecDeque::from([E12::new(0, 0)]);
    while let Some(z) = queue.pop_front() {
        let d = seen[&z];
        if d < radius {
            for n in z.neighbors() {
                seen.entry(n).or_insert_with(|| {
                    queue.push_back(n);
                    d + 1
                });
            }
        }
    }
    seen
}

#[test]
fn hex_distance_is_the_number_of_steps() {
    for (z, d) in bfs(12) {
        assert_eq!(z.hex_distance(), d, "{z}");
    }
}

#[test]
fn hex_disk_is_what_steps_reach() {
    for r in 0..=12 {
        let disk: HashSet<E12> = HexDisk::radius(r).iter().collect();
        assert_eq!(disk, bfs(r).into_keys().collect(), "radius {r}");
    }
}

/// Edges of the radius-36 disk, the number the README gives.
#[test]
fn edges_of_a_disk() {
    let disk = HexDisk::radius(36);
    let ends: usize = disk
        .iter()
        .map(|z| z.neighbors().iter().filter(|n| disk.contains(n)).count())
        .sum();
    assert_eq!(ends / 2, 9 * 36 * 36 + 3 * 36);
}

fn angle(z: E12) -> f64 {
    let (a, b) = (f64::from(z.a()), f64::from(z.b()));
    (b * 3f64.sqrt() / 2.0).atan2(a - b / 2.0)
}

#[test]
fn rotations_go_in_sixty_degree_steps() {
    let z = E12::new(5, -2);
    for (k, r) in z.d6_rotations().into_iter().enumerate() {
        let turn = (angle(r) - angle(z)).to_degrees().rem_euclid(360.0);
        assert!((turn - 60.0 * k as f64).abs() < 1e-9, "{k}: {turn}");
    }
}

const BIG: [i32; 9] = [
    i32::MIN,
    i32::MIN + 1,
    -50_000,
    -1,
    0,
    1,
    50_000,
    i32::MAX - 1,
    i32::MAX,
];

fn all_big() -> impl Iterator<Item = E12> {
    BIG.iter()
        .flat_map(|&a| BIG.iter().map(move |&b| E12::new(a, b)))
}

#[test]
fn norm_never_overflows() {
    for z in all_big() {
        let (a, b) = (i128::from(z.a()), i128::from(z.b()));
        assert_eq!(i128::from(z.norm()), a * a - a * b + b * b, "{z}");
    }
}

#[test]
fn operators_are_right_or_panic() {
    let mul = |x: E12, y: E12| {
        let (a, b, c, d) = (
            i128::from(x.a()),
            i128::from(x.b()),
            i128::from(y.a()),
            i128::from(y.b()),
        );
        (a * c - b * d, a * d + b * c - b * d)
    };
    for x in all_big() {
        for y in all_big() {
            let (a, b) = mul(x, y);
            let got = std::panic::catch_unwind(|| x * y).ok();
            let want = i32::try_from(a)
                .ok()
                .zip(i32::try_from(b).ok())
                .map(|(a, b)| E12::new(a, b));
            assert_eq!(got, want, "{x} * {y}");
        }
    }
}

#[test]
fn hex_distance_never_overflows() {
    for z in all_big() {
        let (a, b) = (i64::from(z.a()), i64::from(z.b()));
        let want = a.abs().max(b.abs()).max((a - b).abs());
        assert_eq!(i64::from(z.hex_distance()), want, "{z}");
    }
}

#[test]
fn gcd_of_large_values() {
    // 100003 is a prime of the form 3k+1, and 50_000 and 70_001 share nothing.
    let g = E12::new(100_003, 0);
    let a = g * E12::new(7, 2);
    let b = g * E12::new(3, 1);
    assert_eq!(a.gcd(b).norm(), g.norm());
    for x in [E12::new(60_000, 1), E12::new(2_000_000_000, -3)] {
        let (q, r) = x.div_rem(E12::new(50_000, 17)).unwrap();
        assert!(r.norm() < E12::new(50_000, 17).norm());
        assert_eq!(E12::new(50_000, 17) * q + r, x);
    }
}

#[test]
fn norm_divisors_misses_none() {
    for z in [
        E12::new(7, 0),
        E12::new(5, -3),
        E12::new(10, 5),
        E12::new(12, 5),
    ] {
        let n = z.norm();
        let mut want = Vec::new();
        for a in -40..=40 {
            for b in -40..=40 {
                let d = E12::new(a, b);
                if d.norm() > 0 && n % d.norm() == 0 {
                    want.push(d);
                }
            }
        }
        assert_eq!(z.norm_divisors(), want, "{z}");
    }
}

#[cfg(feature = "snap")]
#[test]
fn snap_is_the_closest_angle_up_to_norm_100() {
    let points: Vec<E12> = (-12..=12)
        .flat_map(|a| (-12..=12).map(move |b| E12::new(a, b)))
        .filter(|z| (1..=100).contains(&z.norm()))
        .collect();
    let apart = |z: E12, t: f64| {
        let d = (angle(z) - t).rem_euclid(std::f64::consts::TAU);
        d.min(std::f64::consts::TAU - d)
    };
    for i in 0..3600 {
        let t = f64::from(i) * std::f64::consts::TAU / 3600.0;
        let best = points.iter().map(|&z| apart(z, t)).fold(f64::MAX, f64::min);
        let got = E12::snap_from_angle(t);
        assert!(
            apart(got, t) < best + 1e-9,
            "{t} rad: got {got}, {} off, best {best}",
            apart(got, t)
        );
    }
}

#[cfg(feature = "snap")]
#[test]
fn disk_snap_takes_the_nearest_of_equal_angles() {
    let disk = HexDisk::radius(10);
    assert_eq!(
        disk.snap_direction(std::f64::consts::PI),
        Some(E12::new(-1, 0))
    );
    assert_eq!(disk.snap_direction(f64::NAN), None);
}

#[test]
fn from_norm_raw_finds_the_first_solution() {
    for t in 0..=3000i64 {
        let want = (0..=70i32)
            .flat_map(|a| (0..=a).map(move |b| (a, b)))
            .find(|&(a, b)| i64::from(E12::new(a, b).norm() as u32) == t);
        assert_eq!(EisensteinTriple::from_norm_raw(t), want, "{t}");
    }
    assert_eq!(EisensteinTriple::from_norm_raw(-1), None);
    assert_eq!(EisensteinTriple::from_norm_raw(i64::MIN), None);
}

/// `b = a` gives the norm `a²`, so this is always found.
#[test]
fn large_triples_are_found() {
    let t = EisensteinTriple::from_norm(65_521 * 65_521).unwrap();
    assert_eq!(t.norm(), 65_521 * 65_521);
}

#[test]
fn a_room_with_nan_panic_does_not_ring() {
    let mut map = HexRoomMap::new();
    for (i, panic) in [(0, f64::NAN), (5, 0.9)] {
        map.add_room((i, 0), "room").unwrap();
        map.set_field(
            (i, 0),
            RoomField {
                panic,
                ..Default::default()
            },
        )
        .unwrap();
    }
    assert_eq!(map.deadband_ring(0.9, 0.5).unwrap().coords, [(5, 0)]);
}

#[test]
fn ring_coordinates_are_in_order() {
    let mut map = HexRoomMap::new();
    for c in map.region((0, 0), 2).unwrap() {
        map.add_room(c, "room").unwrap();
        map.set_field(
            c,
            RoomField {
                panic: 0.9,
                ..Default::default()
            },
        )
        .unwrap();
    }
    let ring = map.deadband_ring(0.9, 0.5).unwrap();
    assert!(
        ring.coords.windows(2).all(|w| w[0] < w[1]),
        "{:?}",
        ring.coords
    );
}

#[test]
fn map_functions_do_not_panic_at_the_edges() {
    let far = (i64::MIN, i64::MAX);
    assert_eq!(eisenstein::norm_distance(far, (0, 0)), None);
    assert_eq!(
        eisenstein::hex_distance((i64::MIN, 0), (0, 0)),
        Some(1 << 63)
    );
    assert_eq!(HexRoomMap::new().region((0, 0), u32::MAX), None);
}

/// The counts the README compares with 158 primitive Pythagorean triples.
#[test]
fn primitive_triples_up_to_1000() {
    let eisenstein = EisensteinTriple::all_with_max_norm(1000)
        .into_iter()
        .filter(|t| t.b() > 0 && t.a() > t.b() && t.is_primitive())
        .count();
    let mut pythagorean = 0;
    for a in 1..=1000u64 {
        for b in 1..a {
            let (mut x, mut y) = (a, b);
            while y != 0 {
                (x, y) = (y, x % y);
            }
            let s = a * a + b * b;
            let c = (s as f64).sqrt().round() as u64;
            if x == 1 && c <= 1000 && c * c == s {
                pythagorean += 1;
            }
        }
    }
    assert_eq!((eisenstein, pythagorean), (274, 158));
}
