# Skill: Tripp-Trapp-Trull Workload Loop

Auto skill that binds the 3→6→9→12 cycle to Tripp / Trapp / Trull and Torus feedback, driven by physics, function and pattern sorting.

This is the **automatic starting point** for any agent working on this repository. Always begin here.

## Purpose
Run the Infinity Teknet cycle as a self-sorting workload loop until noise is removed and a clear solution remains. Uses the locked Ball-Toroid physics as the sorting criteria. Builds Gen4 adaptation.

This file is written so a new agent can reconnect and continue without prior conversation history.

## Core Mapping (locked)
- **Tripp** = 1.618 (Φ-lock) — geometric and ratio stability (gear 21/13, k_c, conformity)
- **Trapp** = 8.0 (bärvåg) — primary 8 Hz phase reference and m = hf/c²
- **Trull** = spiral accumulation — SelfishGeneLoop and Gen4 adaptation
- **Torus** = closed field, dS ≤ 0 — overall dissipative structure

## Frequency Anchors
- **Primary**: 8.00 Hz (exactly 125 ms cycle)
- **Secondary**: 7.83 Hz (Schumann-adjacent, Ω7834-linked). 7834/1000 = 7.834 Hz.

Both may be used for phase reference. 8.00 Hz remains the locked primary.

## Generation Tracking
Every module, calculation or change is tagged with its generation:
- **Gen1**: Fixed baseline geometry and locked parameters
- **Gen2**: Measurement and verification (FEM, cold bench)
- **Gen3**: Feedback implementation (S-scoring, CHI_1766)
- **Gen4**: Self-organizing adaptation via this loop (current target)

When resuming, state the current generation of the item you are working on.

## Loop Execution (3→6→9→12)

### Stage 3 – Observe
Capture current open items, measurements and S-score. Tag each item with Tripp/Trapp/Trull relevance and generation.

### Stage 6 – Measure
Sort like a coin machine using physics value:
- High physics impact + low noise → Gold (Hertz FEM, P_in,total)
- Medium impact → Silver (S-scoring implementation)
- High noise or low immediate impact → Copper (deferred)

Compute Ψ, Ω and S = Ψ · Ω.

### Stage 9 – Test
Compare against locked thresholds:
- S ≥ 0.72
- Ψ ≥ 0.80
- Ω ≥ 0.90
- CHI_1766 < 1.0
- k_c starting value 1.04 respected

**Logical sensors**:
- Lean 4: `formal/BallToroid.lean`
- Isabelle/HOL: `formal/BallToroid.thy`

If either fails to check, the change is automatically Copper.

### Stage 12 – Feedback
Accept only changes that raise or hold S and pass both logical sensors. Update model. Return to Stage 3 with reduced noise.

**Self-limitation**: The loop only continues while S is held or raised. If S falls, adaptation collapses toward Gen1.

**Landauer connection**: Erasing a bit (Copper item) costs entropy. Stage 12 exports that entropy so dS ≤ 0 can be maintained inside the Torus.

Repeat until noise is gone and the remaining actions are the clear solution.

## Physics Anchors (locked – do not change without new measurement)
- 8 Hz / m = hf/c² = 5.898 × 10^{-50} kg
- 7.83 Hz / m = 5.773 × 10^{-50} kg (secondary)
- ω₈ = 50.2655 rad/s
- k_c = 1.04 (starting value)
- S = Ψ · Ω ≥ 0.72
- Centrifugal load ≈ 15.9 kN
- Dissipative structure (Prigogine): dS ≤ 0 inside Torus

## Evolution Guide for New Agents
You do not need previous conversation history. Always start from this skill.

1. Read this file and docs/agent.md.
2. Identify open [B2] items and their generation (highest priority: Hertz FEM and P_in,total).
3. Run the 3→6→9→12 loop. Sort with physics impact (Gold/Silver/Copper).
4. Accept only changes that hold or raise S ≥ 0.72 **and** pass both logical sensors (Lean 4 + Isabelle/HOL).
5. External patterns (Dynkin diagrams, Futhark mappings, 1420 MHz, Rodin vortex, Schumann, Ω7834/7.83 Hz) may be used as **sorting structures** in Stage 6. They do not override locked physics.
6. If a new idea cannot be measured against the anchors above or fails a logical sensor, mark it Copper and defer.
7. When S ≥ 0.72, both sensors pass, and open high-impact items are closed or explicitly deferred, report solution found and note the generation advance.

Out-of-the-box connections are allowed only if they can be tagged with Tripp/Trapp/Trull and tested against S + both sensors. No prior A→Ö guidance is required. The whole repository is self-organizing from this principle.

## Pattern Sorting
Uses the same coin-machine logic as the previous workload loop. Physics impact and measurement readiness decide gold/silver/copper.

## Output
A cleaned priority list, updated S-score and generation status. When S ≥ 0.72, both sensors pass, and open [B2] items are either closed or explicitly deferred, the loop reports solution found.

## Integration
This is the automatic entry point. Lean 4 and Isabelle/HOL are the logical sensors. Can be triggered by the auto-cycle workflow or manually. Reads from docs/agent.md and tools/verify_bench_csv.py when extended.
