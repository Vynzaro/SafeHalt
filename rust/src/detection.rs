//! Synthetic advisory assessment; no scanner or enforcement logic.
use crate::reputation::Verdict;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observation {
    ResourceAnomaly,
    SuspiciousPattern,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assessment {
    InsufficientEvidence,
    NeedsReview,
    ConflictingEvidence,
    ThreatReportNeedsReview,
}

/// Resource consumption never constitutes a malware finding by itself.
/// Even a reported threat is advisory and needs review.
pub fn assess(observation: Observation, verdict: Verdict) -> Assessment {
    match (observation, verdict) {
        (_, Verdict::KnownMalicious) => Assessment::ThreatReportNeedsReview,
        (Observation::ResourceAnomaly, _) => Assessment::InsufficientEvidence,
        (Observation::SuspiciousPattern, Verdict::KnownBenign) => Assessment::ConflictingEvidence,
        (Observation::SuspiciousPattern, _) => Assessment::NeedsReview,
    }
}

pub fn simulation_lines() -> Vec<String> {
    let mut lines = vec!["Synthetic assessment only; no system changes.".into()];
    for (label, observation, reputation) in [
        (
            "resource usage alone",
            Observation::ResourceAnomaly,
            Verdict::Unknown,
        ),
        (
            "pattern match with unavailable reputation",
            Observation::SuspiciousPattern,
            Verdict::Unavailable,
        ),
        (
            "known malicious reputation",
            Observation::SuspiciousPattern,
            Verdict::KnownMalicious,
        ),
    ] {
        let assessment = assess(observation, reputation);
        lines.push(format!("{label}: {assessment:?}"));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heavy_workloads_without_malicious_evidence_are_not_threat_reports() {
        for verdict in [Verdict::KnownBenign, Verdict::Unknown, Verdict::Unavailable] {
            assert_eq!(
                assess(Observation::ResourceAnomaly, verdict),
                Assessment::InsufficientEvidence
            );
        }
    }

    #[test]
    fn reputation_outage_is_not_a_malicious_verdict() {
        assert_eq!(
            assess(Observation::SuspiciousPattern, Verdict::Unavailable),
            Assessment::NeedsReview
        );
    }

    #[test]
    fn benign_reputation_cannot_erase_other_evidence() {
        assert_eq!(
            assess(Observation::SuspiciousPattern, Verdict::KnownBenign),
            Assessment::ConflictingEvidence
        );
    }

    #[test]
    fn a_known_malicious_result_remains_advisory() {
        assert_eq!(
            assess(Observation::SuspiciousPattern, Verdict::KnownMalicious),
            Assessment::ThreatReportNeedsReview
        );
    }
}
