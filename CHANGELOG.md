## 0.4.1

- Licence: MIT, everywhere and only MIT.
- Visitor-facing README: install, latest release, version history.

# Changelog

## 0.4.0

Several results change, because the old ones were wrong.

### Fixed

- `hex_distance`, `hex_distance_to`, `HexDisk::contains` and `HexDisk::iter`
  used the formula for a different axial convention. The neighbors `(1,1)` and
  `(-1,-1)` were two steps away, and a disk was not the set of points within
  `radius` steps.
- `d6_rotations` returned 0°, 120°, 240°, 180°, 300°, 60°. It now returns the
  documented order, 0° to 300°.
- `norm` panicked in debug builds for large coordinates.
- `div_rem`, `gcd` and `divides` multiplied in `i32`, so they panicked, or
  silently wrapped in release, from coordinates of about 50,000.
- Operators, `conjugate`, `scale` and rotations wrapped silently in release on
  overflow. They now panic.
- `snap_from_angle` searched only a few points near the unit circle, not all
  points of norm up to 100.
- `HexDisk::snap_direction` could return a far point where a near one has the
  same angle, and returned a point for NaN.
- `norm_divisors` missed some large divisors. Its documentation said it returned
  one of each unit multiple; it returns all of them.
- `from_norm` missed solutions above about 46,340 and took seconds to fail.
- The `std` feature did not compile.
- The crate did not build for `thumbv7em-none-eabi` on Rust 1.75, the oldest
  version it named: `f64::abs` is not in `core` there.
- A room with NaN panic could ring. Ring coordinates were not in the documented
  order.
- `norm_distance`, `hex_distance` and `region` could panic on extreme input.
- The README example did not compile. It is now tested.

### Added

- `E12::checked_add`, `checked_sub`, `checked_mul`.
- `LICENSE-MIT`. `Cargo.toml` already said `MIT OR Apache-2.0`.
