use std::net::{Ipv4Addr, Ipv6Addr};

use hickory_resolver::{Resolver, lookup::Lookup, net::NetError, proto::rr::RData};

use crate::{error::ToolError, validation::DomainName};

pub struct Records {
    pub ipv4: Result<Vec<Ipv4Addr>, ToolError>,
    pub ipv6: Result<Vec<Ipv6Addr>, ToolError>,
}

/// Queries the A and AAAA records concurrently with the system DNS settings.
pub async fn lookup(domain: &DomainName) -> Result<Records, ToolError> {
    let resolver = Resolver::builder_tokio()
        .and_then(|builder| builder.build())
        .map_err(|error| ToolError::Network(error.to_string()))?;

    let (ipv4, ipv6) = tokio::join!(
        resolver.ipv4_lookup(domain.as_str()),
        resolver.ipv6_lookup(domain.as_str()),
    );

    Ok(Records {
        ipv4: addresses(ipv4, |data| match data {
            RData::A(ip) => Some(ip.0),
            _ => None,
        }),
        ipv6: addresses(ipv6, |data| match data {
            RData::AAAA(ip) => Some(ip.0),
            _ => None,
        }),
    })
}

fn addresses<T>(
    response: Result<Lookup, NetError>,
    extract: impl Fn(&RData) -> Option<T>,
) -> Result<Vec<T>, ToolError> {
    match response {
        Ok(lookup) => Ok(lookup
            .answers()
            .iter()
            .filter_map(|record| extract(&record.data))
            .collect()),
        // Order matters: NXDOMAIN also counts as "no records found".
        Err(error) if error.is_nx_domain() => {
            Err(ToolError::NotFound("This domain does not exist"))
        }
        // The domain exists but has no record of this type (e.g. no IPv6).
        Err(error) if error.is_no_records_found() => Ok(Vec::new()),
        Err(error) => Err(ToolError::Network(error.to_string())),
    }
}
