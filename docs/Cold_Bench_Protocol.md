# Cold Bench Protocol — P_in,total Measurement

## Goal
Measure actual total input power to close [B2] on system efficiency.

## Required Measurements
- Electrical input power to drive (P_in,total)
- Shaft output power (torque × speed)
- AMB gap (all channels)
- Vibration RMS (for CHI_1766)
- Vacuum pressure in mantle
- Key temperatures (raceway, housing)

## Procedure
1. Start at low speed, stabilize gap in 0.40–0.60 mm
2. Ramp to 4500 rpm with hysteresis (ON 3000 / OFF 2800)
3. Hold steady state ≥ 5 min
4. Log all channels at ≥ 10 Hz
5. Compute instantaneous and average η_sys = P_shaft / P_in,total
6. Run verify_bench_csv.py on the log
7. Calculate S = Ψ · Ω and check against ≥ 0.72

## Acceptance
- Data quality ≥ 95 %
- S ≥ 0.72
- No hard trips
- Document measured P_in,total and close [B2] if consistent

## Notes
8 Hz time stamps recommended for phase reference.
