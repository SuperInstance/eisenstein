# Changelog

## 0.4.2 — 2026-12-30

Documentation and packaging only: **no API change, no behaviour change, no
new dependency, no `unsafe`**. The published 0.4.1 source was already
rustfmt- and clippy-clean, so this release carries no mechanical code
changes.

### Fixed

- **The README's two images resolve now.** The README referenced its
  pictures by relative path (`assets/images/…`), which cannot resolve
  where the README is rendered as a crate page rather than inside the
  package. The links now point at the repository's raw files, which answer
  200 [measured]. The images are not placeholders: both ship inside the
  published 0.4.1 package — `assets/images/gallery-eisenstein.jpg`
  (270,677 B, a 1024×1024 JPEG) and `assets/images/hex-room-map.png`
  (1,111,278 B, an 832×832 PNG) — and both decode as real images
  [proved]. The earlier audit note that the assets directory shipped
  empty does not hold for 0.4.1.
- **`snap_from_angle` states its magnitude.** The rustdoc and the README
  now say that the snapped point is a *direction*, not a unit vector: its
  magnitude is the norm of the winning candidate (norm ≤ 100), e.g.
  `snap_from_angle(π/2)` is `(1, 2)`, of norm 3. For a unit direction
  take the closest of `E12::directions()`.
- **The coordinate convention is stated.** `E12::from_axial(q, r)` is an
  alias for `E12::new(q, r)` and is *not* the common axial `(q, r)`
  layout: here the point is `q + rω`, the six neighbours are ±(1, 0),
  ±(0, 1) and ±(1, 1), and `hex_distance` is `max(|a|, |b|, |a - b|)`.
  The rustdoc says so now. The convention itself is unchanged (ob-05 F11 is
  a documentation fix, not a behaviour fix).
- **The dangling `[workspace]` table is gone.** The published manifest
  ended with an empty `[workspace]` section with no members; the manifest
  shipped in this release has none.

### Added

- `documentation = "https://docs.rs/eisenstein"` and `homepage` in the
  manifest, so crates.io shows the API docs instead of
  `documentation: None`.
- `from_norm` carries a worked example: `from_norm(49)` gives the triple
  `(7, 0, 7)`, which is what the documented order (smallest `a`, then
  smallest `b`, with `a >= b >= 0`) gives. The order and the numbers are
  unchanged (ob-05 F10 is by design).

### Documentation

- **ob-05 F12 — the `snap` feature's dependency is stated.** `snap` is on
  by default, so the default build pulls `libm`; `default-features =
  false` gives a build with no dependency at all. The crate-level docs and
  the README now say this. The default itself is unchanged (ob-05 F12 is
  by design).
- The README's install line, the "Latest release" link and the version
  history table now name 0.4.2.

### Compatibility

- **No public API break.** Every type, function and number is unchanged:
  `E12`, `HexDisk`, `EisensteinTriple` and `HexRoomMap` keep their
  signatures and their results.

## 0.4.1

- Licence: MIT, everywhere and only MIT.
- Visitor-facing README: install, latest release, version history.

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
