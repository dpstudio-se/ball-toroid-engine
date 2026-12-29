# Physics Specification for 3D Rendering

Locked parameters and visual elements for rendering the Ball-Toroid engine.
All values are taken from the locked anchors in `docs/agent.md` and `docs/Resonance_and_Alpha.md`.

## Core Geometry (Locked)

| Parameter | Value | Unit | Notes |
|-----------|-------|------|-------|
| Sphere count | 8 | - | 45° spacing |
| Sphere diameter | 60 | mm | Si₃N₄, Grade G5 |
| Torus radius R | 198 | mm | Mean path radius |
| Angular spacing | 45 | deg | Fixed |
| AMB gap | 0.40–0.60 | mm | Hard trip < 0.30 mm |
| Gear ratio | 21/13 | - | ≈ 1.615 |
| Vacuum mantle | 0.50–0.55 | bar abs | Continuum/transition |

## Kinematics at Design Speed

| Parameter | Value | Unit | Notes |
|-----------|-------|------|-------|
| Input speed | 4500 | rpm | Design point |
| Tangential velocity | ≈ 93.3 | m/s | v = ωR |
| Centrifugal acceleration | ≈ 44 | km/s² | Per sphere |
| Centrifugal force (Si₃N₄) | ≈ 15.9 | kN | Per sphere |
| Output speed | ≈ 2786 | rpm | After 21/13 gear |
| Output torque @ 100 kW | ≈ 343 | Nm | Calculated |

## Forces and Fields (for visualization)

### Magnetic Field (AMB)
- Gap: 0.5 mm nominal
- Field lines: thin cyan (#00d4ff)
- Magnetic pressure: \( p_{mag} = B^2 / (2\mu_0) \)
- Show field lines between stator and sphere surface

### Hertz Contact
- Contact zone between sphere and track
- Conformity starting value: \( k_c = 1.04 \) [B2]
- Peak pressure formula: \( p_0 = 3F / (2\pi a b) \)
- Visualize as small high-stress region at contact point

### Centrifugal Load
- Directed radially outward from torus center
- Magnitude ≈ 15.9 kN per sphere at 4500 rpm
- Show as force arrows or stress color map on spheres

### Spiral Accumulation (Trull)
\[
\rho(\theta) = \rho_0 \cdot e^{\alpha \theta / 2\pi}
\]
- Primary: 8.00 Hz → α ≈ 0.030
- Secondary: 7.83 Hz → α ≈ 0.029
- Visualize as slight density gradient along the track

## Power Chain (Model)

| Stage | Power | Status |
|-------|-------|--------|
| Torus | 104.0 kW | Model |
| AMB Bridge | 102.5 kW | Model |
| Output Shaft | 100.0 kW | Target |
| Auxiliaries | 2–3 kW | Estimate |

## Visual Style (from Image_Generation_Schema)

- Background: dark technical (#0a0a0f to #111118)
- Spheres: matte ceramic gray (Si₃N₄)
- Metal parts: brushed / satin finish
- Magnetic field lines: cyan (#00d4ff)
- Lighting: soft directional from upper left
- Labels: white / light gray, sans-serif
- No artistic exaggeration

## Recommended Overlay Layers for 3D

1. **Geometry** – solid spheres + track + gear
2. **Magnetic field** – cyan field lines in AMB gap
3. **Centrifugal stress** – color map on spheres (blue → red)
4. **Hertz contact** – localized high-pressure markers
5. **Flow / accumulation** – subtle density gradient along track
6. **Labels** – R = 198 mm, gap = 0.5 mm, 8 × Ø60 mm

## Frequency Anchors

| Anchor | Frequency | Period | α (at 4500 rpm) |
|--------|-----------|--------|------------------|
| Primary | 8.00 Hz | 125 ms | 0.030 |
| Secondary | 7.83 Hz | 127.7 ms | 0.029 |

## Notes

- All geometry is locked. Do not vary R, sphere count, or diameter.
- Hertz contact and total efficiency are [B2] until FEM / bench data exist.
- Use this file together with `docs/Image_Generation_Schema.md` for consistent renders.

---

*This specification is derived from locked anchors. Update only through the Gen4 loop.*
