use rdap::{QueryType, RdapClient, RdapObject, RdapRequest};

pub struct WhoisData {
    pub domain_name: String,
    pub nameservers: Vec<String>,
    pub statuses: Vec<String>,
    pub dates: Vec<String>,
    pub registrar_name: String,
}

pub async fn lookup_domain(domain: &str) -> rdap::Result<WhoisData> {
    let client = RdapClient::new()?;
    let request = RdapRequest::new(QueryType::Domain, domain);

    let response = client.query(&request).await?;

    match response {
        RdapObject::Domain(domain) => {
            let registrar = domain
                .entities
                .iter()
                .find(|entity| entity.roles.contains(&"registrar".to_string()));

            let registrar_name = registrar
                .and_then(|entity| entity.vcard.as_ref())
                .and_then(|vcard| vcard.org());

            let registrar_name = registrar_name.unwrap_or_else(|| "Unknown").to_string();

            let data = WhoisData {
                domain_name: domain.ldh_name.unwrap_or_else(|| "Unknown".to_string()),

                nameservers: domain
                    .nameservers
                    .iter()
                    .map(|ns| ns.ldh_name.as_deref().unwrap_or("Unknown").to_string())
                    .collect(),

                statuses: domain.status,
                dates: domain
                    .events
                    .iter()
                    .map(|event| format!("{}: {}", event.action, event.date))
                    .collect(),

                registrar_name,
            };
            Ok(data)
        }

        RdapObject::IpNetwork(_) => Err(rdap::RdapError::Other(
            "Expected a domain response, received an IP network".to_string(),
        )),

        _ => Err(rdap::RdapError::Other(
            "Unexpected RDAP response".to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_lookup_domain() {
        let result = lookup_domain("google.com").await;

        assert!(result.is_ok());
    }
}
