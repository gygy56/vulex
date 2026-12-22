//! Domain registration data over RDAP, the successor of WHOIS.

use rdap::{Domain, Entity, QueryType, RdapClient, RdapError, RdapObject, RdapRequest};

use crate::{error::ToolError, validation::DomainName};

const NOT_REGISTERED: &str = "No registration found for this domain";

/// The parts of an RDAP domain response that Vulex uses.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Registration {
    pub domain_name: Option<String>,
    pub registrar: Option<String>,
    pub nameservers: Vec<String>,
    pub statuses: Vec<String>,
    pub created: Option<String>,
    pub expires: Option<String>,
    pub updated: Option<String>,
}

pub async fn lookup_domain(domain: &DomainName) -> Result<Registration, ToolError> {
    query(domain, None).await
}

/// `server` replaces the IANA discovery; the tests use it to stay offline.
async fn query(domain: &DomainName, server: Option<&str>) -> Result<Registration, ToolError> {
    let client = RdapClient::new().map_err(tool_error)?;
    let mut request = RdapRequest::new(QueryType::Domain, domain.as_str());
    if let Some(server) = server {
        let url = server
            .parse()
            .map_err(|_| ToolError::Network(format!("invalid server URL {server}")))?;
        request = request.with_server(url);
    }

    match client.query(&request).await.map_err(tool_error)? {
        RdapObject::Domain(response) => registration(domain, response),
        RdapObject::Error(response) if response.error_code == Some(404) => {
            Err(ToolError::NotFound(NOT_REGISTERED))
        }
        _ => Err(ToolError::UnexpectedResponse(
            "the server did not return a domain".to_string(),
        )),
    }
}

fn tool_error(error: RdapError) -> ToolError {
    match error {
        RdapError::NotFound => ToolError::NotFound(NOT_REGISTERED),
        RdapError::Timeout => ToolError::Timeout,
        RdapError::Http(source) if source.is_timeout() => ToolError::Timeout,
        RdapError::Json(source) => ToolError::UnexpectedResponse(source.to_string()),
        other => ToolError::Network(other.to_string()),
    }
}

fn registration(queried: &DomainName, domain: Domain) -> Result<Registration, ToolError> {
    let domain_name = domain.ldh_name.as_deref().map(hostname);

    // Never show another domain's data. Non-ASCII queries are skipped because
    // the server answers with their punycode form.
    if let Some(name) = &domain_name
        && queried.as_str().is_ascii()
        && !name.eq_ignore_ascii_case(queried.as_str())
    {
        return Err(ToolError::UnexpectedResponse(format!(
            "received data for {name}"
        )));
    }

    // Exact match: "last update of RDAP database" or "registrar expiration"
    // are different events.
    let event = |action: &str| {
        domain
            .events
            .iter()
            .find(|event| event.action.eq_ignore_ascii_case(action))
            .map(|event| event.date.clone())
    };

    Ok(Registration {
        domain_name,
        registrar: registrar_name(&domain.entities),
        nameservers: domain
            .nameservers
            .iter()
            .filter_map(|server| server.ldh_name.as_deref().map(hostname))
            .collect(),
        created: event("registration"),
        expires: event("expiration"),
        updated: event("last changed"),
        statuses: domain.status,
    })
}

/// Host names are case-insensitive; registries often send them in capitals.
fn hostname(name: &str) -> String {
    name.trim_end_matches('.').to_ascii_lowercase()
}

/// The name is the vCard `fn` property; `org` is only a fallback.
fn registrar_name(entities: &[Entity]) -> Option<String> {
    entities
        .iter()
        .filter(|entity| {
            entity
                .roles
                .iter()
                .any(|role| role.eq_ignore_ascii_case("registrar"))
        })
        .filter_map(|entity| entity.vcard.as_ref())
        .flat_map(|vcard| [vcard.name(), vcard.org()])
        .flatten()
        .map(str::trim)
        .find(|name| !name.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests;
