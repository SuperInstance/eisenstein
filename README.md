# eisenstein


## Meta

**Domain:** constraint-theory
**Depends on:** —
**Depended by:** flux-lucid, constraint-theory-ecosystem
**Implements:** zero-drift-arithmetic, hexagonal-lattice, hex-room-maps
**Related:** eisenstein-c, eisenstein-wasm, eisenstein-bench


**Exact hexagonal coordinates. No floating point. No drift.**

![The lattice room at night — brass rings on navy, each cell an exact integer](https://raw.githubusercontent.com/SuperInstance/eisenstein/main/assets/images/gallery-eisenstein.jpg)

`#![no_std]`. Zero unsafe code. Zero dependencies without default features. Exact integer arithmetic for hexagonal lattices through Eisenstein integers — `a + bω` where `ω = (-1 + √-3)/2`. The norm `a² - ab + b²` is always an integer. No floating point, no rounding, no drift. This is the algebra of the hexagonal lattice, and it's exact all the way down. The one exception is angle snapping, which starts from a float. Coordinates are `i32`: an operation whose result does not fit panics instead of wrapping.

If you're building anything on a hex grid — games, simulations, sensor networks, safety-critical systems — this is where you start. The D₆ symmetry group is built in. Six Eisenstein units map to six hex neighbors. No lookup tables. No trigonometry. The math does the work.

## Why this exists

Floating-point hex arithmetic accumulates drift. Rotate a hex coordinate ten thousand times and your position is wrong. Not "close enough" — wrong. In a constraint system, that kills you. In a lockstep multiplayer game, it desyncs you. In a DO-178C safety-critical system, it grounds the aircraft.

Eisenstein integers solve this completely. The ring `Z[ω]` is the natural coordinate system for hexagonal lattices — the same way Gaussian integers are natural for square grids. Norm multiplicativity (`‖z₁·z₂‖ = ‖z₁‖·‖z₂‖`) gives you exact integer constraint propagation. The six units give you sixfold rotational symmetry for free. And Eisenstein triples are more common than Pythagorean triples — 274 primitive ones versus 158 with c ≤ 1000 and a > b > 0 — so you find about 1.7 times as many solutions.

This crate compiles on rustc 1.75.0+, runs on bare metal, and pulls in no dependency unless the optional angle-snapping feature is enabled — and that feature is on by default, so a dependency-free build needs `default-features = false`.

## What's inside

**`E12`** — the core Eisenstein integer type. Construct from `(a, b)`, get norm, multiplication, hex distance, and all six D₆ rotations. Each coordinate is an `i32` — 4 bytes. `norm` and `hex_distance` never overflow. The coordinates are this crate's own: the point is `a + bω`, the six neighbours are ±(1, 0), ±(0, 1) and ±(1, 1), and `hex_distance` is `max(|a|, |b|, |a - b|)`. `E12::from_axial(q, r)` is an alias for `E12::new(q, r)` — it is *not* the common axial `(q, r)` layout.

**`HexDisk`** — bounded hexagonal region of radius R. Contains `3R² + 3R + 1` vertices, accessible through iteration. A radius-36 disk gives you 3,997 vertices and 11,772 edges.

**`EisensteinTriple`** — triples with `a² - ab + b² = c²`. Find one for a given `c²`, list all up to a bound, or generate primitive ones.

**Angle snapping** — optional feature (`snap`, on by default). Snap floating-point angles to exact Eisenstein directions. Requires `libm` (still `no_std` compatible); use `default-features = false` for a build with no dependency at all. The snapped point keeps the magnitude of the closest candidate (norm ≤ 100), so it is a *direction*, not a unit vector — `E12::snap_from_angle(π/2)` is `(1, 2)`, of norm 3. For a unit direction take the closest of `E12::directions()`.

**`HexRoomMap`** — the MUD as an Eisenstein lattice. Rooms placed at hex
coordinates, six D₆ neighbors per hex, true hex distance, hex-BFS paths,
hex disks, and the elephant seam: the map's aggregate field
(`map_temperature`) and the terrain's deadband (`deadband_ring`) that rings
when a region of the map crosses a threshold — a war spreading through the
hexes. See [docs/hex-room-map.md](docs/hex-room-map.md).

## Install

```bash
cargo add eisenstein@0.4.2
```

## Quick start

```rust
use eisenstein::{E12, HexDisk, EisensteinTriple};

// Eisenstein integer
let z = E12::new(-5, 3);
assert_eq!(z.norm(), 49); // a²-ab+b² = 25+15+9 = 49

// Hex disk of radius 5
let disk = HexDisk::radius(5);
assert_eq!(disk.count(), 91); // 3·25+3·5+1

// A triple: 8² - 8·3 + 3² = 49 = 7²
let t = EisensteinTriple::new(8, 3, 7);
assert_eq!(t.norm(), 49);

// The D₆ units are the six hex neighbors
for n in E12::new(0, 0).neighbors() {
    assert_eq!(n.norm(), 1);
}
```

## Verified properties

What `cargo test` checks:

| Property | How |
|----------|-----|
| Norm multiplicativity | Exhaustive over a small range, and 10,000 pseudo-random triples |
| Hex distance and disks | Against breadth-first search over neighbors |
| D₆ rotations | Norm preserved; each step is 60° |
| Operators near the `i32` limits | Against 128-bit arithmetic: right answer or panic |
| Angle snapping | Against every point of norm ≤ 100, at 3,600 angles |

Before 0.4.0, `hex_distance` and `HexDisk` were wrong: two of the six
neighbors counted as two steps away. See the [changelog](CHANGELOG.md).

For more fuzzing, see [eisenstein-fuzz](https://github.com/SuperInstance/eisenstein-fuzz). For benchmarks on your own hardware, see [eisenstein-bench](https://github.com/SuperInstance/eisenstein-bench).

## The MUD as a lattice

A MUD world map is a hex grid, and Eisenstein integers *are* the hex grid:
 every room is a hex center `a + bω`, and the D₆ units `±1, ±ω, ±ω²` are its
 six neighbors — six neighbors, not eight. Distance on the map is the true
 hex distance (an exact integer lattice metric, never squared-Euclidean,
 never a float). The elephant reads each room's field; when a region of the
 map crosses the deadband, the terrain rings the war's region up the chain.

```mermaid
graph LR
    A[hex coordinates<br/>(a, b) = a + bω] --> B[HexRoomMap]
    B --> C[neighbors<br/>6 D₆ units]
    B --> D[distance<br/>true hex distance]
    B --> E[path<br/>hex BFS over rooms]
    B --> F[region<br/>hex disk 3R²+3R+1]
    B --> G[RoomField per room<br/>the elephant's reading]
    G --> H[map field<br/>map_temperature / map_panic]
    H --> I{deadband_ring<br/>map_field crosses threshold?}
    I -->|no| J[quiet — stable map]
    I -->|yes| K[⚡ Ring naming<br/>the region + its D₆ front]
```

![Hex room map — the honeycomb city](https://raw.githubusercontent.com/SuperInstance/eisenstein/main/assets/images/hex-room-map.png)

A room catches fire in the Alley; its field crosses the band; the ring names
the connected region the panic has reached, and the elephant's real dials
read the rooms through `bridge/hex_room_map.py`. Run it yourself:

```sh
cargo run --example hex_mud                 # the story, in the terminal
cargo run --example hex_mud -- --json | python3 bridge/hex_room_map.py --map /dev/stdin
```

The bridge needs only Python 3 (stdlib). If the elephant package is
importable — via the `ELEPHANT_ROOT` env var or a `../elephant` sibling
checkout — every room with `events` is read by the **real** `DialBank(DEFAULT_DIALS)`;
otherwise the bridge falls back to the mirrored readings the Rust map
exported (same warmth formula, documented in
[docs/hex-room-map.md](docs/hex-room-map.md)). Bridge tests run under pytest:

```sh
python3 -m pytest bridge/ -v
```

## Applications

- Hex grid constraint propagation for games and simulations
- Sensor fusion on hexagonal topologies
- Integer-only constraint checking (this crate has no DO-178C certification)
- Lattice-based cryptography with structured lattices
- Compressed sensing on hexagonal sampling grids

## License

MIT OR Apache-2.0

## Eisenstein Ecosystem

Part of the **[Eisenstein hex integer ecosystem](https://github.com/SuperInstance/eisenstein)** — exact hex arithmetic from microcontrollers to browsers to formal verification.

| Project | Description |
|---------|-------------|
| **[eisenstein](https://github.com/SuperInstance/eisenstein)** | Core Rust crate — exact hex arithmetic, zero deps |
| **[eisenstein-c](https://github.com/SuperInstance/eisenstein-c)** | Same math, for microcontrollers. 1KB `.text`. |
| **[eisenstein-wasm](https://github.com/SuperInstance/eisenstein-wasm)** | Same math, for browsers and Node.js |
| **[eisenstein-bench](https://github.com/SuperInstance/eisenstein-bench)** | Benchmark all implementations side-by-side |
| **[eisenstein-fuzz](https://github.com/SuperInstance/eisenstein-fuzz)** | Property-based fuzzing across the ecosystem |
| **[eisenstein-do178c](https://github.com/SuperInstance/eisenstein-do178c)** | DO-178C formally verified for safety-critical systems |
| **[arm-neon-eisenstein-bench](https://github.com/SuperInstance/arm-neon-eisenstein-bench)** | 4× parallel hex math on ARM NEON |
| **[hexgrid-gen](https://github.com/SuperInstance/hexgrid-gen)** | Code generation for any language in the ecosystem |
| **[constraint-theory-core](https://github.com/SuperInstance/constraint-theory-core)** | Production constraint framework built on Eisenstein math |
| **[flux-lucid](https://github.com/SuperInstance/flux-lucid)** | Unified intent-directed ecosystem orchestrator |

**Next →** Run the numbers yourself: **[eisenstein-bench](https://github.com/SuperInstance/eisenstein-bench)**

## The montage name

Sergei Eisenstein cut film so each shot *collides* with the next and the
collision produces the meaning neither shot holds alone. The hex room map
takes the same idea seriously as geometry: adjacency on the lattice is a
cut. A warm room next to a cold room is a montage cut — the sauna/plunge
gap the elephant measures — and the deadband rings when the contrast
spreads, because a fight migrating through the hexes is a montage
sequence, not a set of isolated rooms. The ring is propagation-aware: it
names the connected region the fight has reached *and* the front — the D₆
unit the region moved along since the last ring, exact integer arithmetic
from the centroid displacement between two frames of the montage.

## The elephant seam, concretely

```bash
# 1. Export the map as JSON (true state, exact arithmetic, no_std core)
cargo run --example hex_mud -- --json > map.json

# 2. The bridge reads it back, runs the REAL dial bank per room,
#    and computes the same two quantities the Rust mirror computes:
python3 bridge/hex_room_map.py map.json
#    map_temperature  — the grid's aggregate field (mean warmth)
#    deadband_ring    — when a region of the map crosses its threshold
```

Both sides compute the same numbers by design — Rust for the fleet's
hard layer, Python for the elephant's soft layer — so the elephant's
reading and the map's own arithmetic never disagree. JEPA correlates;
it never replaces. The lattice is the truth; the field is its temperature.

## Fleet context

Depended on by `flux-lucid` and `constraint-theory-ecosystem`; related
ports: `eisenstein-c`, `eisenstein-wasm`, `eisenstein-bench`. In the
fleet picture this is the *chart* — terrain renders the rooms, the
elephant reads their warmth, and eisenstein decides which rooms are
neighbors, so it decides which collisions exist to be read.

**Latest release:** [0.4.2](https://docs.rs/eisenstein/0.4.2) · [source](https://github.com/SuperInstance/eisenstein) · [changelog](https://github.com/SuperInstance/eisenstein/blob/main/CHANGELOG.md)

## Version history

| Version | Released | What changed |
|---|---|---|
| 0.4.2 | 2026-12-30 | Documentation and packaging fixes; no API change. |
| 0.4.1 | 2026-12-25 | Licence: MIT, everywhere and only MIT. Visitor-facing README. |
| 0.3.1 | 2026-05-07 | See the changelog. |
| 0.3.0 | 2026-05-07 | See the changelog. |
| 0.2.0 | 2026-05-07 | See the changelog. |
| 0.1.1 | 2026-05-07 | See the changelog. |
| 0.1.0 | 2026-05-07 | See the changelog. |
