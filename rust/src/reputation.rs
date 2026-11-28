//! External reputation results; no local threat database or network client yet.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    KnownBenign,
    KnownMalicious,
    Unknown,
    Unavailable,
}

/// The minimal metadata intended for a future cache. No file paths or contents.
#[derive(Debug, PartialEq, Eq)]
pub struct CacheRecord {
    pub sha256: [u8; 32],
    pub source: String,
    pub verdict: Verdict,
    pub queried_at: u64,
    pub expires_at: u64,
}

impl CacheRecord {
    pub fn is_fresh(&self, now: u64) -> bool {
        self.queried_at <= now && now < self.expires_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_stale_or_future_dated_cache_entries() {
        let record = CacheRecord {
            sha256: [0; 32],
            source: "test-provider".into(),
            verdict: Verdict::Unknown,
            queried_at: 10,
            expires_at: 20,
        };
        assert!(!record.is_fresh(9));
        assert!(record.is_fresh(10));
        assert!(record.is_fresh(19));
        assert!(!record.is_fresh(20));
    }
}
