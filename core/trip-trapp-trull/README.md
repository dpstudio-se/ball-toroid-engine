# trip-trapp-trull (Rust core)

Self-limiting Gen4 core for the Ball-Toroid engine.

Only accepts changes that hold or raise `S ≥ 0.72`.  
Unmeasured claims are parked as `[B2]`.  
Locked anchors cannot be modified.

## Impact classification

| Variant | Meaning |
|---------|---------|
| `Gold` | Directly affects locked anchors or S |
| `Silver` | Affects transferable components |
| `Copper` | Documentation / tooling only |

## Usage

```rust
use trip_trapp_trull::{TripTrappTrull, Proposal, Impact};

let mut core = TripTrappTrull::default();

let proposal = Proposal {
    id: "alpha-update".into(),
    description: "Adjust accumulation factor".into(),
    delta_s: 0.01,
    is_b2: false,
    impact: Impact::Silver,
};

let decision = core.evaluate(&proposal);
core.apply(&proposal.id, &decision);

// Filter accepted decisions by impact
let silver = core.accepted_by_impact(Impact::Silver);
```

## Decision history

Every call to `apply` records a `HistoryEntry`.  
You can later filter accepted decisions with `accepted_by_impact`.

## Build & Test

```bash
cd core/trip-trapp-trull
cargo test
```
