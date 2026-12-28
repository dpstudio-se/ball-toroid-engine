---
name: self-organizing-cycle
description: "Apply the measurable 3→6→9→12 feedback cycle (Infinity Teknet) to evolve Ball-Toroid design generations. Use when iterating the engine from concept (gen1) through verification (gen2), FEM/measurement (gen3) to self-organizing adaptive design (gen4). Incorporates physics, materials (Si₃N₄, AMB, vacuum), and functional zones."
type: knowledge
lifecycle: active
---

# Self-Organizing Cycle — 3 → 6 → 9 → 12 for Ball-Toroid Generations

This skill implements the measurable feedback cycle from the Infinity Teknet diagram and the locked thresholds in `docs/agent.md`. It drives progressive self-organization of the Ball-Toroid engine by treating design iterations as a closed, evidence-based loop.

## Core Model (locked from agent.md)

\[
S = \Psi \cdot \Omega
\]

- \(\Psi\): functional input ratio (0–1)
- \(\Omega\): feedback completion ratio (0–1)
- Acceptance: \(S \ge 0.72\) (with \(\Psi \ge 0.80\), \(\Omega \ge 0.90\))

Stage 12 acceptance criteria (from diagram + agent.md):
- C₁ Data quality ≥ 95 %
- C₂ \(\Omega \ge 0.90\)
- C₃ \(\Psi \ge 0.80\)
- C₄ \(S \ge 0.72\)
- C₅ Predictive improvement \(\Delta \ge 0.50\)
- C₆ Statistical evidence: p < 0.05 and CI_low > 0.50

## Generations (Physics → Function → Self-Organization)

### Gen1 — Concept Lock (Observe)
- Geometry: 8 × Ø60 mm Si₃N₄ @ R = 198 mm, 45°
- Materials: Si₃N₄ spheres, 100Cr6 raceway, 42CrMo4 housing, M270-35A AMB
- Function: Torus expansion → AMB bridge → 21/13 gear → 100 kW shaft
- Status: Geometry, kinematics, CHI_1766 definition, S threshold locked
- Output: Parameter tables, power-chain model (104 → 102.5 → 100 kW)

### Gen2 — Cold-Rig Verification (Measure)
- Control: RPM hysteresis 3000/2800, hard trip gap_raw < 0.30 mm, 6-bit fault mask, CHI_1766
- Tools: `tools/verify_bench_csv.py`, firmware cold-rig
- Physics check: vacuum 0.50–0.55 bar, AMB gap band, windage regime
- Goal: Produce CSV logs with ≥ 95 % valid data; compute Ψ, Ω, S

### Gen3 — FEM + Measured Efficiency (Test)
- Lock conformity \(k_c\), run Hertz contact FEM (p₀, subsurface stress)
- Measure P_in,total on cold bench → close [B2] on system η (target 86–87 %)
- Validate AMB linear model and touchdown clearances
- Compare H₀ vs H₁; require Δ improvement and statistical evidence

### Gen4 — Self-Organizing Adaptive Design (Feedback → repeat)
- Closed loop: every new measurement or design change is scored with S = Ψ · Ω
- Adaptive parameters: AMB current, vacuum pump hysteresis, cooling setpoints, gear profile shift
- Material/function coupling: Si₃N₄ thermal/mechanical limits feed back into gap and speed limits
- Rule: only accept changes that raise S or keep S ≥ 0.72 while reducing open [B2] items
- Result: design that continuously organizes itself around measured physics rather than fixed assumptions

## Workflow (apply this skill)

1. **Observe (3)**: Capture current state (geometry, CSV, FEM results, material data).
2. **Measure (6)**: Compute Ψ, Ω, S and CHI_1766 from the data.
3. **Test (9)**: Compare against locked thresholds and H₀/H₁; quantify Δ.
4. **Feedback (12)**: If Stage 12 criteria pass, update model / limits / BOM; otherwise park in B_n and iterate.
5. Return to 3 with the new observation.

## Output format
- Generation number (gen1–gen4)
- Current S, Ψ, Ω and which criteria are satisfied
- Physics / material / function deltas
- Next required measurement or FEM action
- Updated open [B1]/[B2] list

## References
- `docs/agent.md` — locked formulas and thresholds
- `docs/Ball_Toroid_Full_Physics_Spec_v1.2.3-OHW.md`
- Infinity Teknet diagram (3→6→9→12 measurable cycle)
- `references/generations.md` (this skill)
