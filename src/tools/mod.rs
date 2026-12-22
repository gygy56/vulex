//! Implemented tools
//!
//! To add a "target in, report out" tool: write its module (a `SPEC` and a
//! `run` function), add a variant here, and point its `catalog` entry to it.
//! The input field, async execution, loading state, errors and scrolling are
//! already handled.

mod dns_lookup;
mod whois_lookup;

use crate::{error::ToolError, report::Report, validation::DomainName};

/// The texts that differ from one lookup screen to another.
pub struct LookupSpec {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub loading_label: &'static str,
    pub loading_message: &'static str,
    pub idle_message: &'static str,
    pub panel_title: &'static str,
    pub error_title: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolKind {
    DnsLookup,
    WhoisLookup,
}

impl ToolKind {
    pub fn spec(self) -> &'static LookupSpec {
        match self {
            Self::DnsLookup => &dns_lookup::SPEC,
            Self::WhoisLookup => &whois_lookup::SPEC,
        }
    }

    pub async fn run(self, target: DomainName) -> Result<Report, ToolError> {
        match self {
            Self::DnsLookup => dns_lookup::run(&target).await,
            Self::WhoisLookup => whois_lookup::run(&target).await,
        }
    }
}
