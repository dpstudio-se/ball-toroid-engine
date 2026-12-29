# trip-trapp-trull (Rust core)

Self-limiting Gen4 core for the Ball-Toroid engine.

Only accepts changes that hold or raise `S ≥ 0.72`.  
Unmeasured claims are parked as `[B2]`.  
Locked anchors cannot be modified.

## Usage

```rust
use trip_trapp_trull::{TripTrappTrull, Proposal};

let mut core = TripTrappTrull::default();

let proposal = Proposal {
    id: "alpha-update".into(),
    description: "Adjust accumulation factor".into(),
    delta_s: 0.01,
    is_b2: false,
};

let decision = core.evaluate(&proposal);
core.apply(&decision);
```

## Build & Test

```bash
cd core/trip-trapp-trull
cargo test
```
