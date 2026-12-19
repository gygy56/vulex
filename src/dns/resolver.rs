use hickory_resolver::Resolver;

pub async fn lookup_a(domain: &str) -> Result<Vec<String>, String> {
    let resolver = Resolver::builder_tokio()
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;

    let response = resolver
        .ipv4_lookup(domain)
        .await
        .map_err(|e| e.to_string())?;

    let addresses = response
        .answers()
        .iter()
        .filter_map(|record| {
            if let hickory_resolver::proto::rr::RData::A(ip) = record.data {
                Some(ip.0.to_string())
            } else {
                None
            }
        })
        .collect();

    Ok(addresses)
}

pub async fn lookup_aaaa(domain: &str) -> Result<Vec<String>, String> {
    let resolver = Resolver::builder_tokio()
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;

    let response = resolver
        .ipv6_lookup(domain)
        .await
        .map_err(|e| e.to_string())?;

    let addresses = response
        .answers()
        .iter()
        .filter_map(|record| {
            if let hickory_resolver::proto::rr::RData::AAAA(ip) = record.data {
                Some(ip.0.to_string())
            } else {
                None
            }
        })
        .collect();

    Ok(addresses)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_lookup_a() {
        let result = lookup_a("example.com").await;

        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_lookup_aaaa() {
        let result = lookup_aaaa("example.com").await;

        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }
}
