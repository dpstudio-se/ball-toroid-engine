# Hertz FEM Meshing Checklist — Ball-Toroid

**Locked starting value:** \( k_c = 1.04 \)

## Pre-FEM
- [ ] Calculate analytical Hertz a, b, p₀ for 15.9 kN load with k_c = 1.04
- [ ] Note expected contact semi-axes

## Mesh Requirements
- [ ] Contact zone mesh size ≤ a/4 to a/10
- [ ] Quadratic elements (SOLID186 / C3D20 or equivalent)
- [ ] At least 4–6 elements across contact width
- [ ] Fine mesh also in subsurface zone (depth ≈ 0.5·a)
- [ ] Gradual transition to coarser mesh

## Contact Setup
- [ ] Surface-to-surface contact
- [ ] Frictionless or μ ≤ 0.05 for first validation
- [ ] Proper contact stiffness (Augmented Lagrange recommended)

## Validation
- [ ] Computed p₀ within 5–10 % of analytical Hertz value
- [ ] Only then trust subsurface von Mises / Tresca
- [ ] Document results and close [B2] for Hertz if validated

## AMB Unloading
- [ ] Repeat with reduced effective load (target < 10 kN) to show pressure reduction

## Tools
Recommended: ANSYS, Abaqus, or open-source equivalents with quadratic contact capability.
