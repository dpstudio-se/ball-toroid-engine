# 100 kW Ball-Toroid Engine

[![License: CERN-OHL-S-2.0](https://img.shields.io/badge/License-CERN--OHL--S%202.0-blue.svg)](https://cern.ch/ohs)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![License: CC BY-SA 4.0](https://img.shields.io/badge/License-CC%20BY--SA%204.0-lightgrey.svg)](https://creativecommons.org/licenses/by-sa/4.0/)
[![CI](https://github.com/dpstudio-se/ball-toroid-engine/actions/workflows/ci.yml/badge.svg)](https://github.com/dpstudio-se/ball-toroid-engine/actions/workflows/ci.yml)

**Open-hardware toroidal engine with spherical silicon-nitride pistons, active magnetic bearing (AMB) bridge, 21/13 planetary gear stage, and vacuum mantle.**

---

**[Overview](#overview) · [Applications & Bridge Role](#applications--bridge-role) · [Specifications](#key-specifications-v123) · [Physics Tests](#physics-verification-tests) · [Performance Comparisons](#performance-comparisons) · [Variants](#model-variants) · [Visualizations](#concept-visualizations) · [Gen4 Loop](#gen4-self-organizing-loop) · [Documentation](#documentation-structure) · [AI Prompt](#remote-ai-prompt) · [Status](#maturity--verification-status)**

---

**Revision:** v1.2.3-OHW  
**Status:** Concept + cold-rig control logic. No load-tested hardware exists. All performance numbers are model-based until bench data is available.

> **This is not fantasy.**  
> Every number in this repository is either a locked geometric parameter, a calculated kinematic value, or explicitly tagged as a model hypothesis pending measurement ([B2]). The project uses a self-limiting feedback loop (Gen4) that only accepts changes which can be measured or formally verified. Claims that cannot be tested against the locked anchors are deferred.

> **Safety & Disclaimer**  
> This is an experimental open-hardware concept. High rotational speeds (≈93 m/s), vacuum systems, high contact stresses, and magnetic bearings present significant mechanical, thermal, and electrical hazards.  
> Do not attempt to build or operate any physical prototype without appropriate engineering review, FEA validation, safety interlocks, and compliance with local regulations. The authors and contributors accept no liability for injury, damage, or loss arising from use of this design.

## Remote AI Prompt

When working with this repository, any AI must follow the project governance:

1. Read `docs/BT-Core.md` and `docs/agent.md` first.
2. Respect all locked anchors (R = 198 mm, 8 × Ø60 mm Si₃N₄, 8.00 Hz, AMB gap 0.40–0.60 mm, 21/13 gear).
3. Only propose changes that hold or raise S ≥ 0.72.
4. Mark unmeasured claims as [B2]. Do not invent test data.
5. Prefer borrowing transferable components between model variants instead of creating incompatible forks.
6. Update `docs/BT-Core.md` when status changes.
7. If S would fall below 0.72, reject the change and stay at the locked baseline.

This prompt is the remote control interface for the project.

## Why This Is Interesting

- **Non-contact power transfer** via active magnetic bearings at high centrifugal loads.
- **Self-organizing development loop** (Gen4 trip-trapp-trull) that rejects unmeasurable claims.
- **Open hardware** with formal verification sensors (Lean 4 + Isabelle/HOL).
- Locked geometry that can be independently calculated and later measured.

## Core Philosophy

The Ball-Toroid is intended as a **competitive, future-proof, high-quality** power core with **few parts and minimal electronics** in the fundamental design. It forms its own ecosystem that can span domains (combustion, hybrid, electric) without requiring a complete redesign of the mechanical chain.

- Few moving parts in the power path (spheres, AMB, one gear stage).
- Electronics limited to control and magnetic bearings — not embedded in the primary energy conversion.
- Same mechanical ecosystem whether the input is combustion expansion or electric drive.
- Designed to remain relevant across fuel and energy transitions.

## Applications & Bridge Role

The Ball-Toroid is not intended to replace every existing power source. Its strongest position is as a **bridge** between fossil fuels and electric systems, using infrastructure that already exists.

### Where it is most useful

| Application | Why it fits | Existing infrastructure |
|-------------|-------------|--------------------------|
| **Range extender / series hybrid** | High mechanical efficiency, compact, can run on diesel, gasoline, gas, or hydrogen | Fuel stations, tank systems, existing vehicles |
| **Near-wheel / axle-mounted diesel** | Short driveline, magnetic coupling option, modular power | Existing axles, wheels, chassis |
| **Light to medium vehicles** (Golf-class to light truck) | 50–150 kW scalable, lower weight than conventional diesel | Current vehicle platforms |
| **Heavy vehicles** (truck, bus, construction) | Multiple units, distributed power, diesel fuel | Existing diesel logistics and service |
| **Stationary / genset** | Can replace or complement generators with higher mechanical efficiency | Fuel supply chains already in place |
| **Transition vehicle** | Runs on today’s fuels while providing electric-like functions (regeneration via magnetic coupling or hybrid) | No new fuel infrastructure required |

### Bridge characteristics

- **Fuel flexible**: Designed around combustion expansion. Can use diesel, gasoline, natural gas, or hydrogen without requiring a full electric conversion of the vehicle or site.
- **Mechanical efficiency**: Internal chain ≈96 % (model). Total system efficiency approaches conventional engines when gearbox losses are included, with potential for shorter driveline.
- **Placement flexibility**: Can sit centrally or near the wheel/axle with short shaft + magnetic coupling. Does not require full power through a long driveshaft.
- **Hybrid ready**: Magnetic coupling allows selective engagement. Can be combined with small electric motors for regeneration and torque vectoring without redesigning the core.
- **Infrastructure compatible**: Uses the same fuels, tanks, pumps, and service networks that already exist. No dependence on new charging networks or battery supply chains for the primary energy.
- **Combustion-to-electric path**: The mechanical core (torus, AMB bridge, 21/13 gear, output shaft) is largely independent of how energy is introduced. Replacing the combustion expansion stage with an electric drive of the spheres (or electromagnetic actuation) does not require redesigning the power transfer chain. The same locked anchors and Gen4 loop apply to both versions.

Even if pure electric systems eventually dominate in some segments, the Ball-Toroid offers a high-efficiency mechanical path that works with current fuels and can be deployed incrementally — from a single unit in a passenger car to multiple units in a heavy truck — without waiting for full electric infrastructure. The same architecture can later be converted to pure electric drive with limited changes to the core.

## Model Variants

The repository explores several topological variants. They are kept **separate** so that each can be evaluated independently inside the Gen4 loop. Transferable components (geometry, materials, AMB gap, 21/13 gear, vacuum mantle) may be borrowed between models when the physics is compatible.

| Model | Description | Transferable from baseline | Unique risk |
|-------|-------------|----------------------------|-------------|
| **Baseline (circular toroid)** | 8 × Ø60 mm Si₃N₄ on R = 198 mm, AMB 0.40–0.60 mm, 21/13 gear | — | Hertz contact, AMB dynamics |
| **∞ / Lemniscate path** | Figure-8 path with helical crossover | Geometry, materials, AMB gap, gear, vacuum | Crossover losses, timing |
| **Dual / Hybrid toroid** | Two parallel tracks with magnetic coupling | Geometry, materials, AMB, gear, vacuum | Coupling efficiency, differential load |
| **Halbach field concentration** | Permanent-magnet Halbach array for local field boost | Geometry, materials, gap, gear, vacuum | No active control, thermal stability |

**Shared locked anchors** (may be reused across models): R = 198 mm, 8 × Ø60 mm Si₃N₄, AMB gap 0.40–0.60 mm, 21/13 gear ratio, vacuum mantle 0.50–0.55 bar.

## Concept Visualizations

Generative concept aids based on locked parameters and `docs/Image_Generation_Schema.md`. They do not replace CAD or FEM. Recent additions explore variant topologies while preserving the locked anchors.

### Core geometry and physics overlays
![AMB close-up with field lines](docs/media/grok_1798508288478.jpg)
*Active magnetic bearing holding a Si₃N₄ sphere with visible flux lines (0.5 mm gap).*

![Cross-section of Ball-Toroid](docs/media/grok_1798508286724.jpg)
*Eight spheres on R = 198 mm torus with AMB bridge.*

![Exploded technical view](docs/media/grok_1798508284901.jpg)
*Exploded view of components according to Image_Generation_Schema.md.*

### Full assembly – without gear stage
![Full external overview (no gear)](docs/media/grok_1798508727730.jpg)
*Toroidal track with 8 spheres and AMB bridge, no mechanical gear.*

![Cutaway without gear](docs/media/grok_1798508730708.jpg)
*Cutaway showing direct toroidal ball configuration and 0.5 mm gap.*

![Side elevation without gear](docs/media/grok_1798508734157.jpg)
*Side elevation of the toroidal assembly (contactless via AMB).*

### Full assembly – with 21/13 gear stage and output shaft
![Full external overview with gear](docs/media/grok_1798508851154.jpg)
*Complete unit with 21/13 gear stage and splined output shaft.*

![Cutaway full assembly with gear](docs/media/grok_1798508860654.jpg)
*Cutaway of full assembly including planetary gear stage and central shaft.*

![Side elevation with gear](docs/media/grok_1798508871134.jpg)
*Side elevation of the complete unit with gear stage and protruding shaft.*

### Variant concepts (exploratory)
![Centered gear stage cutaway](docs/media/grok_1798511057745.jpg)
*21/13 gear stage precision-centered on the toroidal axis with thermal map and AMB field lines.*

![∞-path configuration](docs/media/grok_1798511457784.jpg)
*∞ / lemniscate path with helical crossover and spheres circulating over/under.*

![∞-path detail](docs/media/grok_1798511590382.jpg)
*Additional ∞-path view showing central gear and magnetic field lines along the figure-8 track.*

See `docs/Image_Generation_Schema.md` for the locked visual style. Full list in `docs/Media_Description.md`.

## Overview

The Ball-Toroid engine uses eight 60 mm Si₃N₄ spheres circulating in a closed toroidal track (R = 198 mm) at 45° phasing. Expansion work is transferred through an AMB (non-contact) bridge into a central cold zone, then extracted via a 21/13 spur gear stage. A 0.50–0.55 bar vacuum mantle reduces windage.

```
        8 × Ø60 mm Si₃N₄
       +--------------------+
       |   o o o o o o o o   |   Torus track  R = 0.198 m
       |      +------+     |
       |      | 21/13|     |   Planetary gear
       |      +------+     |
       |   AMB  0.40–0.60 mm   |
       +--------------------+
          Vacuum 0.50–0.55 bar
```

## Key Specifications (v1.2.3)

| Parameter | Value | Status |
|-----------|-------|--------|
| Spherical pistons | 8 × Ø60 mm Si₃N₄, Grade G5 | Locked |
| Mean torus radius | R = 198.0 mm | Locked |
| Angular spacing | 45.0° | Locked |
| Input speed | 4500 rpm | Design |
| Tangential velocity | ≈ 93.3 m/s | Calculated |
| Centrifugal acceleration | ≈ 44 km/s² | Calculated |
| Gear ratio | 21/13 ≈ 1.615 | Locked |
| Output speed | ≈ 2786 rpm | Calculated |
| Output torque @ 100 kW | ≈ 343 Nm | Calculated |
| AMB air gap | 0.40–0.60 mm (hard trip < 0.30 mm) | Spec |
| Vacuum mantle | 0.50–0.55 bar abs. | Spec |
| Target shaft power | 100 kW | Target |
| Internal transfer efficiency | ≈ 96.2 % (model) | Model |
| System efficiency target | 86–87 % | [B2] — requires measured P_in,total |

Full physics, formulas, and verification criteria are in [`docs/Ball_Toroid_Full_Physics_Spec_v1.2.3-OHW.md`](docs/Ball_Toroid_Full_Physics_Spec_v1.2.3-OHW.md) and [`docs/agent.md`](docs/agent.md).

**Independent verification of the core kinematics and forces:** see [`docs/Physics_Verification_Tests.md`](docs/Physics_Verification_Tests.md).

## Physics Verification Tests

Five reproducible classical-mechanics calculations that confirm the published kinematic and force numbers are consistent with standard physics. They use only the locked geometric parameters and publicly available formulas.

→ [Physics_Verification_Tests.md](docs/Physics_Verification_Tests.md)

## Performance Comparisons

Model-based comparisons against conventional power sources. All Ball-Toroid numbers are calculated from locked anchors or simple mechanical models and remain [B2] until measured on hardware.

### Efficiency (fuel → output shaft)

| Configuration | Approximate efficiency | Notes |
|---------------|------------------------|-------|
| Ball-Toroid internal chain | ≈ 96 % | Torus → AMB → gear |
| Ball-Toroid + diesel | ≈ 40 % | Assumes diesel thermal ≈ 42 % × 96 % |
| Conventional diesel + gearbox | ≈ 38 % | Typical |
| Ball-Toroid + gasoline | ≈ 31 % | Assumes Otto ≈ 32 % × 96 % |
| Conventional gasoline + gearbox | ≈ 29 % | Typical |
| Electric motor | ≈ 93 % | Direct |

### Weight (≈100 kW class)

| Machine | Approximate mass |
|---------|------------------|
| Ball-Toroid (estimate) | ≈ 90–130 kg |
| Electric motor | 100–180 kg |
| Gasoline engine | 150–250 kg |
| Diesel engine | 200–350 kg |

### Power-to-weight (indicative)

| Type | kW/kg |
|------|-------|
| Ball-Toroid (estimate) | ≈ 0.8–1.1 |
| Light aircraft piston | 0.6–1.2 |
| Turboprop | 2.5–4.5 |

These figures illustrate the mechanical advantage of the short internal chain and the potential mass reduction from eliminating a conventional block, crankshaft and long driveline. Real values require hardware measurement.

## Gen4 Self-Organizing Loop

All development is governed by the automatic trip-trapp-trull loop defined in `skills/trip-trapp-trull-loop/SKILL.md`.

- Changes are sorted by physics impact (Gold / Silver / Copper).
- Only changes that hold or raise S ≥ 0.72 and pass formal verification (Lean 4 + Isabelle/HOL) are accepted.
- The loop is self-limiting: if S falls, adaptation collapses toward the locked Gen1 baseline.
- Primary frequency anchor: 8.00 Hz. Secondary: 7.83 Hz.

This prevents ungrounded claims from entering the design.

## Maturity & Verification Status

| Layer | State | Notes |
|-------|-------|-------|
| Geometry & kinematics | Verified | 8 × 45°, 21/13, 2786 rpm |
| Control logic | Implemented | v1.2.3 hysteresis + hard trip |
| CHI_1766 definition | Locked | See docs/agent.md |
| S threshold | Locked | S ≥ 0.72 |
| Hertz contact | [B2] | Needs FEM lock of conformity k_c |
| Total efficiency | [B2] | Requires measured P_in,total |
| AMB dynamics | [B2] | Linear model pending validation |

**[B1]** = definition or calculation lock needed  
**[B2]** = model hypothesis pending experimental verification

## Documentation Structure

```
docs/
├── agent.md                          # Locked formulas, CHI_1766, thresholds
├── Ball_Toroid_Full_Physics_Spec_v1.2.3-OHW.md
├── Ball_Toroid_Physics_Summary.md
├── Physics_Verification_Tests.md       # Five independent classical-mechanics checks
├── Ball_Toroid_Prototype_Specification.md
├── blueprint.md
├── BT-Core.md                        # Self-organizing status core
├── BT-Core-Control.md                # LLM control layer (llm.asm + Mirage)
├── Whisper_Multitask.md              # Whisper multitask token format
├── Resonance_and_Alpha.md            # Frequency anchors and α
├── Media_Description.md
├── Image_Generation_Schema.md         # Consistent visual style for concept images
├── FEM_Hertz_Checklist.md
firmware/                              # Cold-rig control (Arduino/ESP32 compatible)
tools/
├── verify_bench_csv.py                # Bench log verification
└── whisper_demo.py                   # Whisper multitask demo
skills/trip-trapp-trull-loop/          # Gen4 self-organizing loop
formal/                                # Lean 4 and Isabelle/HOL sensors
.github/workflows/ci.yml               # Continuous integration
```

## Getting Started / Verification

The repository currently contains control logic, verification tooling, and complete physics specifications. No production CAD or FEM files are included yet.

```bash
# Syntax and basic check
python -m py_compile tools/verify_bench_csv.py

# Verify a bench CSV log (requires appropriate columns)
python tools/verify_bench_csv.py your_log.csv

# Whisper multitask demo
pip install faster-whisper
python tools/whisper_demo.py audio.wav sv translate
```

CI automatically runs syntax checks and basic validation on every push/PR to `main`.

## Bill of Materials (prototype, indicative)

| Item | Qty | Notes |
|------|-----|-------|
| Si₃N₄ ball Ø60 mm | 8 | Grade 5 or better |
| Toroidal track segments | 1 set | Conformity k_c to be locked |
| Planetary gear set 21/13 | 1 | Profile shift required on 13T |
| AMB coil set | 1 | 0.40–0.60 mm gap |
| AMB power amplifier | 1 | [B2] |
| Cooling hardware | 1 | [B2] |
| Vacuum pump | 1 | 0.25–0.45 kW, demand-controlled |
| Pressure transducer | 2 | Mantle + relief |
| Shaft torque transducer | 1 | For P_shaft metering |
| External power meter | 1 | For P_in,total |
| Cold-rig controller | 1 | ESP32 / Arduino compatible |
| Touchdown bearings | 2 | 0.25 mm radial clearance |

## Control Summary (v1.2.3)

- Hysteresis: `RPM_ON = 3000`, `RPM_OFF = 2800`
- Filtering: 3-point median + EMA (α = 0.2)
- Hard trip: raw gap < 0.30 mm (independent of filter)
- Fault mask (6 bits): GAP_LOW, I_PEAK_HIGH, T_COIL_HIGH, P_MANTEL_HI, VIB_HIGH, CHI_1766
- CHI_1766: vib_rms_g / vib_threshold over 3-cycle window, alarm ≥ 1.0
- CSV logging every cycle

## Evaluation Framework (3 → 6 → 9 → 12)

| Stage | Action | Criterion |
|-------|--------|-----------|
| 3 Observe | Raw CSV + telemetry | Data quality ≥ 95 % |
| 6 Measure | Ψ, Ω, S = Ψ · Ω | S ≥ 0.72 |
| 9 Test | H₀ vs H₁ vs baseline | p < 0.05, CI_low > 0.50 |
| 12 Feedback | Update limits or park in B_n | No silent deletion |

## Power Chain (model)

| Stage | Power | Status |
|-------|-------|--------|
| Torus | 104.0 kW | Model |
| AMB Bridge | 102.5 kW | Model |
| Output Shaft | 100.0 kW | Target |
| Auxiliaries | 2–3 kW | Estimate |

## Licensing

This project is released under a multi-license open-hardware model:

- **Hardware design & documentation**: CERN Open Hardware Licence Version 2 – Strongly Reciprocal (CERN-OHL-S-2.0)
- **Software / firmware / tools**: MIT License
- **Documentation & media**: Creative Commons Attribution-ShareAlike 4.0 International (CC BY-SA 4.0)

See the individual files for exact license headers. When redistributing or modifying, preserve all license notices and provide attribution.

The design is intended to remain free and open. Modifications must be shared under the same terms so that the community retains access to both the original and improved versions.

## Contributing

Contributions are welcome. Please:

1. Open an issue describing the change.
2. Fork the repository and create a feature branch.
3. Ensure any new code passes the CI checks.
4. Update relevant documentation and the B_n risk log if applicable.
5. Submit a pull request with a clear description.

All contributions must remain compatible with the existing licenses and must pass the Gen4 loop criteria.

## Citation / Attribution

If you use this design or documentation in research or derivative work, please cite:

```
100 kW Ball-Toroid Engine (v1.2.3-OHW), dpstudio-se / dpstudi0, 2026.
https://github.com/dpstudio-se/ball-toroid-engine
```

## Next Gates

1. Lock track conformity k_c and run Hertz + structural FEM
2. Measure P_in,total on cold bench
3. Update B_n log and close remaining [B2] items
4. Publish production-intent CAD under CERN-OHL-S

## Maintainers

- Primary: [dpstudio-se](https://github.com/dpstudio-se)
- Upstream: [dpstudi0](https://github.com/dpstudi0)

---

*Visualizations are generative concept aids only. They do not replace CAD, FEM, or bench measurement.*
