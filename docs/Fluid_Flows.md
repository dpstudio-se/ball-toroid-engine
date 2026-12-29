# Fluid Flows – Gas, Gasoline, Diesel

Calculated flow parameters for the Ball-Toroid geometry at design speed.
All geometry is locked (R = 198 mm, 8 × Ø60 mm Si₃N₄, v ≈ 93.3 m/s at 4500 rpm).

These are model estimates for cooling, lubrication or hypothetical fluid interaction. Not measured. [B2]

## Fluid Properties (reference)

| Fluid | Density ρ (kg/m³) | Dyn. viscosity μ (mPa·s) | Kin. viscosity ν (mm²/s) | Temp |
|-------|-------------------|------------------------|------------------------|------|
| Air (gas) | 1.20 | 0.018 | 15.0 | 20 °C |
| Gasoline | 740 | 0.60 | 0.81 | 20 °C |
| Diesel (No.2) | 830 | 2.7 | 3.25 | 40 °C |

## Characteristic Length

- Sphere diameter D = 60 mm = 0.060 m
- Gap (AMB) = 0.5 mm = 0.0005 m (secondary)
- Track circumference ≈ 1.244 m

## Reynolds Number (Re = ρ v D / μ)

At v = 93.3 m/s, D = 0.060 m:

| Fluid | Re (sphere) | Regime |
|-------|-------------|--------|
| Air | ≈ 3.7 × 10⁵ | Turbulent |
| Gasoline | ≈ 6.9 × 10⁶ | Highly turbulent |
| Diesel | ≈ 1.7 × 10⁶ | Highly turbulent |

## Volume Flow Rate Estimate (cooling / lubrication channel)

Assume a hypothetical annular channel around one sphere with radial clearance 0.5 mm and axial length 60 mm.

Cross-section A ≈ π × 0.060 × 0.0005 ≈ 9.4 × 10⁻⁵ m²

| Fluid | Velocity in channel (m/s) | Volume flow Q (L/min) | Mass flow (kg/s) |
|-------|---------------------------|-----------------------|------------------|
| Air | 20 (forced) | ≈ 0.11 | ≈ 0.002 |
| Gasoline | 5 | ≈ 0.028 | ≈ 0.021 |
| Diesel | 3 | ≈ 0.017 | ≈ 0.014 |

## Power Dissipation Estimate (viscous)

Rough order of magnitude for one sphere:

P_visc ≈ μ × (v/gap)² × volume

| Fluid | Estimated viscous power (W) |
|-------|-----------------------------|
| Air | < 1 |
| Gasoline | ≈ 5–10 |
| Diesel | ≈ 15–25 |

## Notes

- Air flow is relevant for vacuum mantle windage (already modeled as ρ v³).
- Gasoline and diesel are hypothetical lubrication or cooling media. The current design uses AMB (non-contact) so liquid contact is not required.
- All numbers are model-based [B2] until bench data exist.
- Density dependence follows the Stage 6 note in agent.md (v_θ ∝ 1/√ρ).

---

*Update this file only through the Gen4 loop when measured data become available.*
