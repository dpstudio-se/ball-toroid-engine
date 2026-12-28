# Ball-Toroid Generations — Physics, Materials, Function → Self-Organization

| Gen | Stage Focus | Physics / Material | Function | Self-Organization Level |
|-----|-------------|--------------------|----------|-------------------------|
| 1   | Observe     | Si₃N₄ spheres, 100Cr6 raceway, 42CrMo4 housing, M270-35A AMB, R=198 mm | Torus → AMB bridge → 21/13 gear | Fixed concept |
| 2   | Measure     | Vacuum mantle 0.50–0.55 bar, AMB gap 0.40–0.60 mm, hard trip <0.30 mm | Cold-rig control + CSV verification | Data-driven thresholds |
| 3   | Test        | Hertz contact FEM (k_c lock), measured P_in,total, windage regime | Efficiency closure, AMB validation | Evidence-based model update |
| 4   | Feedback    | Adaptive gap/speed/cooling limits from Si₃N₄ thermal/mechanical data | Closed-loop parameter adjustment | Continuous S = Ψ·Ω scoring; only improving changes accepted |

## Transition Rules
- Gen1 → Gen2: geometry and CHI_1766 locked, control code running.
- Gen2 → Gen3: CSV logs achieve data quality ≥ 95 % and S can be computed.
- Gen3 → Gen4: Stage 12 criteria pass (S ≥ 0.72, Δ ≥ 0.50, statistical evidence) and remaining [B2] items closed or reduced.
- Gen4 loop: every subsequent change is scored; the system organizes itself around measured physics.

All numbers and thresholds are those locked in `docs/agent.md` (v1.2.3-OHW).
