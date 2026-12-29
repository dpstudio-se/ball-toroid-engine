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

/// Physics impact classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Impact {
    Gold,   // Directly affects locked anchors or S
    Silver, // Affects transferable components
    Copper, // Documentation / tooling only
}

/// A proposed change that must pass the S-threshold.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    pub id: String,
    pub description: String,
    pub delta_s: f64,
    pub is_b2: bool,
    pub impact: Impact,
}

/// Result of evaluating a proposal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Decision {
    Accept { new_s: f64, impact: Impact },
    Reject { reason: String, impact: Impact },
    ParkB2 { impact: Impact },
}

/// Record of a decision for history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub proposal_id: String,
    pub decision: Decision,
}

/// The self-limiting core.
pub struct TripTrappTrull {
    pub anchors: LockedAnchors,
    pub current_s: f64,
    pub threshold: f64,
    pub history: Vec<HistoryEntry>,
}

impl Default for TripTrappTrull {
    fn default() -> Self {
        Self {
            anchors: LockedAnchors::default(),
            current_s: 0.72,
            threshold: 0.72,
            history: Vec::new(),
        }
    }
}

impl TripTrappTrull {
    /// Evaluate a proposal. Only accepts if S holds or rises.
    pub fn evaluate(&self, proposal: &Proposal) -> Decision {
        if proposal.is_b2 {
            return Decision::ParkB2 { impact: proposal.impact };
        }

        let new_s = self.current_s + proposal.delta_s;

        if new_s >= self.threshold {
            Decision::Accept {
                new_s,
                impact: proposal.impact,
            }
        } else {
            Decision::Reject {
                reason: format!(
                    "S would fall to {:.3} (threshold {:.3})",
                    new_s, self.threshold
                ),
                impact: proposal.impact,
            }
        }
    }

    /// Apply a decision and record it in history.
    pub fn apply(&mut self, proposal_id: &str, decision: &Decision) {
        if let Decision::Accept { new_s, .. } = decision {
            self.current_s = *new_s;
        }
        self.history.push(HistoryEntry {
            proposal_id: proposal_id.to_string(),
            decision: decision.clone(),
        });
    }

    /// Return only accepted decisions of a given impact.
    pub fn accepted_by_impact(&self, impact: Impact) -> Vec<&HistoryEntry> {
        self.history
            .iter()
            .filter(|e| matches!(&e.decision, Decision::Accept { impact: i, .. } if *i == impact))
            .collect()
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
            impact: Impact::Silver,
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
            impact: Impact::Gold,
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
            impact: Impact::Copper,
        };
        match core.evaluate(&p) {
            Decision::ParkB2 { .. } => {},
            _ => panic!("should park B2"),
        }
    }

    #[test]
    fn records_history_and_filters_by_impact() {
        let mut core = TripTrappTrull::default();
        let p = Proposal {
            id: "gold-1".into(),
            description: "anchor safe".into(),
            delta_s: 0.01,
            is_b2: false,
            impact: Impact::Gold,
        };
        let d = core.evaluate(&p);
        core.apply(&p.id, &d);

        let gold = core.accepted_by_impact(Impact::Gold);
        assert_eq!(gold.len(), 1);
        assert_eq!(gold[0].proposal_id, "gold-1");
    }
}
