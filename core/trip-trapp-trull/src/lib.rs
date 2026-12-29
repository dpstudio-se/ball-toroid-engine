//! Self-limiting Gen4 trip-trapp-trull core.
//! Only accepts changes that hold or raise S ≥ 0.72.

use serde::{Deserialize, Serialize};

/// Locked anchors that cannot be changed by the loop.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockedAnchors {
    pub r_mm: f64,              // 198.0
    pub spheres: u32,           // 8
    pub diameter_mm: f64,       // 60.0
    pub primary_hz: f64,        // 8.00
    pub amb_gap_min_mm: f64,    // 0.40
    pub amb_gap_max_mm: f64,    // 0.60
    pub gear_ratio: f64,        // 21/13
}

impl Default for LockedAnchors {
    fn default() -> Self {
        Self {
            r_mm: 198.0,
            spheres: 8,
            diameter_mm: 60.0,
            primary_hz: 8.00,
            amb_gap_min_mm: 0.40,
            amb_gap_max_mm: 0.60,
            gear_ratio: 21.0 / 13.0,
        }
    }
}

/// A proposed change that must pass the S-threshold.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    pub id: String,
    pub description: String,
    pub delta_s: f64,
    pub is_b2: bool,
}

/// Result of evaluating a proposal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Decision {
    Accept { new_s: f64 },
    Reject { reason: String },
    ParkB2,
}

/// The self-limiting core.
pub struct TripTrappTrull {
    pub anchors: LockedAnchors,
    pub current_s: f64,
    pub threshold: f64,
}

impl Default for TripTrappTrull {
    fn default() -> Self {
        Self {
            anchors: LockedAnchors::default(),
            current_s: 0.72,
            threshold: 0.72,
        }
    }
}

impl TripTrappTrull {
    /// Evaluate a proposal. Only accepts if S holds or rises.
    pub fn evaluate(&self, proposal: &Proposal) -> Decision {
        if proposal.is_b2 {
            return Decision::ParkB2;
        }

        let new_s = self.current_s + proposal.delta_s;

        if new_s >= self.threshold {
            Decision::Accept { new_s }
        } else {
            Decision::Reject {
                reason: format!(
                    "S would fall to {:.3} (threshold {:.3})",
                    new_s, self.threshold
                ),
            }
        }
    }

    /// Apply an accepted decision (updates current_s).
    pub fn apply(&mut self, decision: &Decision) {
        if let Decision::Accept { new_s } = decision {
            self.current_s = *new_s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_neutral_or_positive() {
        let core = TripTrappTrull::default();
        let p = Proposal {
            id: "test".into(),
            description: "neutral".into(),
            delta_s: 0.0,
            is_b2: false,
        };
        match core.evaluate(&p) {
            Decision::Accept { .. } => {},
            _ => panic!("should accept"),
        }
    }

    #[test]
    fn rejects_negative_below_threshold() {
        let core = TripTrappTrull::default();
        let p = Proposal {
            id: "bad".into(),
            description: "drops s".into(),
            delta_s: -0.05,
            is_b2: false,
        };
        match core.evaluate(&p) {
            Decision::Reject { .. } => {},
            _ => panic!("should reject"),
        }
    }

    #[test]
    fn parks_b2() {
        let core = TripTrappTrull::default();
        let p = Proposal {
            id: "b2".into(),
            description: "unmeasured".into(),
            delta_s: 0.1,
            is_b2: true,
        };
        match core.evaluate(&p) {
            Decision::ParkB2 => {},
            _ => panic!("should park B2"),
        }
    }
}
