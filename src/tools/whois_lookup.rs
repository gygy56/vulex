use super::LookupSpec;
use crate::{
    error::ToolError,
    net::rdap::{self, Registration},
    report::{Field, Report, format_date},
    validation::DomainName,
};

pub const SPEC: LookupSpec = LookupSpec {
    title: "WHOIS LOOKUP",
    subtitle: "Domain registration information",
    loading_label: "QUERYING RDAP",
    loading_message: "Retrieving registration information...",
    idle_message: "No WHOIS data available",
    panel_title: "REGISTRATION INFORMATION",
    error_title: "WHOIS lookup failed",
};

pub async fn run(domain: &DomainName) -> Result<Report, ToolError> {
    Ok(report(rdap::lookup_domain(domain).await?))
}

fn report(data: Registration) -> Report {
    let date = |label, raw: Option<String>| Field::optional(label, raw.map(|d| format_date(&d)));

    Report(vec![
        vec![
            Field::optional("Domain name", data.domain_name),
            Field::optional("Registrar", data.registrar),
        ],
        vec![Field::list("Nameservers", data.nameservers)],
        vec![Field::list("Domain statuses", data.statuses)],
        vec![
            date("Creation date", data.created),
            date("Expiration date", data.expires),
            date("Last updated", data.updated),
        ],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_every_field_even_without_data() {
        let lines = report(Registration::default()).lines();

        for label in [
            "Domain name",
            "Registrar",
            "Nameservers",
            "Domain statuses",
            "Creation date",
            "Expiration date",
            "Last updated",
        ] {
            assert!(
                lines
                    .iter()
                    .any(|l| l.starts_with(label) && l.ends_with("Not available")),
                "{label}"
            );
        }
    }
}
