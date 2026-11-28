//! Strict validation of the experimental, observation-only configuration.
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

const MAX_CONFIG_BYTES: u64 = 16 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum ReputationProvider {
    Disabled,
    MalwareBazaar,
    VirusTotal,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Settings {
    pub reputation_provider: ReputationProvider,
    pub cache_ttl_seconds: u32,
    pub cache_max_entries: u32,
}

impl Settings {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        if !path
            .metadata()
            .map_err(|e| format!("Cannot inspect config: {e}"))?
            .is_file()
        {
            return Err("Configuration must be a regular file".into());
        }
        let file = File::open(path).map_err(|e| format!("Cannot open config: {e}"))?;
        if !file
            .metadata()
            .map_err(|e| format!("Cannot inspect config: {e}"))?
            .is_file()
        {
            return Err("Configuration must be a regular file".into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_CONFIG_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("Cannot read config: {e}"))?;
        if bytes.len() as u64 > MAX_CONFIG_BYTES {
            return Err("Configuration exceeds 16 KiB".into());
        }
        let input = std::str::from_utf8(&bytes)
            .map_err(|_| "Configuration must be UTF-8".to_string())?;
        Self::parse(input)
    }

    /// This alpha format is deliberately small: one unquoted key=value per line.
    pub fn parse(input: &str) -> Result<Self, String> {
        if input.len() as u64 > MAX_CONFIG_BYTES {
            return Err("Configuration exceeds 16 KiB".into());
        }
        let mut fields = BTreeMap::new();
        for (index, line) in input.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| format!("Line {}: expected key=value", index + 1))?;
            let (key, value) = (key.trim(), value.trim());
            if !matches!(
                key,
                "mode" | "reputation_provider" | "cache_ttl_seconds" | "cache_max_entries"
            ) {
                return Err(format!("Line {}: unknown key", index + 1));
            }
            if fields.insert(key, value).is_some() {
                return Err(format!("Line {}: duplicate key", index + 1));
            }
        }
        if fields.get("mode") != Some(&"observe") {
            return Err("Only mode=observe is supported in this alpha".into());
        }
        let reputation_provider = match fields.get("reputation_provider").copied() {
            Some("disabled") => ReputationProvider::Disabled,
            Some("malwarebazaar") => ReputationProvider::MalwareBazaar,
            Some("virustotal") => ReputationProvider::VirusTotal,
            _ => return Err("Invalid or missing reputation_provider".into()),
        };
        let read_number = |key: &str| -> Result<u32, String> {
            fields
                .get(key)
                .ok_or_else(|| format!("Missing {key}"))?
                .parse::<u32>()
                .map_err(|_| format!("Invalid {key}; expected a nonnegative integer"))
        };
        let cache_ttl_seconds = read_number("cache_ttl_seconds")?;
        let cache_max_entries = read_number("cache_max_entries")?;
        if cache_ttl_seconds == 0 || cache_max_entries == 0 {
            return Err("Cache bounds must be positive".into());
        }
        Ok(Self {
            reputation_provider,
            cache_ttl_seconds,
            cache_max_entries,
        })
    }

    pub fn report_lines(&self) -> Vec<String> {
        vec![
            "Configuration valid (observation only)".into(),
            format!("Reputation provider preference: {:?}", self.reputation_provider),
            format!("Cache TTL: {} seconds", self.cache_ttl_seconds),
            format!("Cache maximum entries: {}", self.cache_max_entries),
            "External lookups and cache storage are not implemented in this alpha.".into(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = "mode=observe\nreputation_provider=malwarebazaar\ncache_ttl_seconds=3600\ncache_max_entries=100\n";

    #[test]
    fn validates_an_explicit_external_provider_preference() {
        let settings = Settings::parse(VALID).unwrap();
        assert_eq!(
            settings.reputation_provider,
            ReputationProvider::MalwareBazaar
        );
        assert_eq!(settings.cache_max_entries, 100);
    }

    #[test]
    fn rejects_unknown_and_duplicate_fields() {
        assert!(Settings::parse(&format!("{VALID}arbitrary=true\n")).is_err());
        assert!(Settings::parse(&format!("{VALID}mode=observe\n")).is_err());
    }

    #[test]
    fn rejects_unsupported_mode_and_invalid_cache_bounds() {
        for input in [
            VALID.replace("observe", "active"),
            VALID.replace("=3600", "=0"),
            VALID.replace("=100", "=-1"),
        ] {
            assert!(Settings::parse(&input).is_err());
        }
    }

    #[test]
    fn rejects_missing_fields_and_oversized_input() {
        assert!(Settings::parse("mode=observe").is_err());
        assert!(Settings::parse(&"x".repeat(MAX_CONFIG_BYTES as usize + 1)).is_err());
    }
}
