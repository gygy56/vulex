//! Input validation shared by the tools.

/// A syntactically valid domain name.
///
/// Network functions take this type instead of `&str`, so unchecked user input
/// cannot reach them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainName(String);

impl DomainName {
    /// Surrounding spaces are ignored. Non-ASCII letters are accepted (IDN).
    pub fn parse(input: &str) -> Option<Self> {
        let name = input.trim();
        if name.chars().count() > 253 || !name.split('.').all(is_valid_label) {
            return None;
        }

        // At least two labels, and a numeric last label means an IP address.
        let (_, tld) = name.rsplit_once('.')?;
        if tld.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }

        Some(Self(name.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.chars().count() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        // `_` is not a valid hostname character but is common in DNS (`_dmarc`).
        && label.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_domains_and_trims_them() {
        for input in ["google.com", "a.b.co.uk", "_dmarc.example.com", "café.fr"] {
            assert!(DomainName::parse(input).is_some(), "{input}");
        }
        let trimmed = DomainName::parse("  example.com ").unwrap();
        assert_eq!(trimmed.as_str(), "example.com");
    }

    #[test]
    fn rejects_invalid_input() {
        let long_label = format!("{}.com", "a".repeat(64));
        for input in [
            "",
            "localhost",
            ".com",
            "example.",
            "a..com",
            "https://example.com",
            "example.com/path",
            "exa mple.com",
            "-a.com",
            "a-.com",
            "8.8.8.8",
            long_label.as_str(),
        ] {
            assert!(DomainName::parse(input).is_none(), "{input}");
        }
    }
}
