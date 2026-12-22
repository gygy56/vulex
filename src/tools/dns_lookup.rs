use std::fmt::Display;

use super::LookupSpec;
use crate::{
    error::ToolError,
    net::dns,
    report::{Field, Report},
    validation::DomainName,
};

pub const SPEC: LookupSpec = LookupSpec {
    title: "DNS LOOKUP",
    subtitle: "Domain name resolution",
    loading_label: "SEARCHING",
    loading_message: "Resolving domain...",
    idle_message: "DNS records will appear here",
    panel_title: "RESULTS",
    error_title: "DNS lookup failed",
};

pub async fn run(domain: &DomainName) -> Result<Report, ToolError> {
    let records = dns::lookup(domain).await?;
    report(records.ipv4, records.ipv6)
}

/// One address family failing must not hide the other one.
fn report<A: Display, B: Display>(
    ipv4: Result<Vec<A>, ToolError>,
    ipv6: Result<Vec<B>, ToolError>,
) -> Result<Report, ToolError> {
    if let (Err(error), Err(_)) = (&ipv4, &ipv6) {
        return Err(error.clone());
    }

    Ok(Report(vec![
        vec![field("IPv4", ipv4)],
        vec![field("IPv6", ipv6)],
    ]))
}

fn field<T: Display>(label: &'static str, records: Result<Vec<T>, ToolError>) -> Field {
    let values = match records {
        Ok(addresses) => addresses.iter().map(ToString::to_string).collect(),
        Err(error) => vec![format!("Lookup failed ({error})")],
    };
    Field::list(label, values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_results_when_one_family_fails() {
        let lines = report::<_, &str>(Ok(vec!["1.2.3.4"]), Err(ToolError::Timeout))
            .unwrap()
            .lines();

        assert_eq!(
            lines,
            [
                "IPv4: 1.2.3.4",
                "",
                "IPv6: Lookup failed (The request timed out)"
            ]
        );
    }

    #[test]
    fn fails_when_both_families_fail() {
        let result = report::<&str, &str>(Err(ToolError::Timeout), Err(ToolError::Internal));
        assert_eq!(result, Err(ToolError::Timeout));
    }
}
