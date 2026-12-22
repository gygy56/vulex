//! Offline tests against a local HTTP server, plus one opt-in live test.

use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

use super::*;

/// Shaped like the registry answer for google.com. Hand-written, not captured.
const GOOGLE: &str = r#"{
  "objectClassName": "domain",
  "ldhName": "GOOGLE.COM",
  "status": ["client delete prohibited", "server transfer prohibited"],
  "entities": [{
    "objectClassName": "entity",
    "handle": "292",
    "roles": ["registrar"],
    "vcardArray": ["vcard", [
      ["version", {}, "text", "4.0"],
      ["fn", {}, "text", "MarkMonitor Inc."]
    ]],
    "entities": [{
      "roles": ["abuse"],
      "vcardArray": ["vcard", [["fn", {}, "text", "Abuse desk"]]]
    }]
  }],
  "events": [
    {"eventAction": "last update of RDAP database", "eventDate": "2026-12-22T10:00:00Z"},
    {"eventAction": "expiration", "eventDate": "2028-09-14T04:00:00Z"},
    {"eventAction": "registration", "eventDate": "1997-09-15T04:00:00Z"},
    {"eventAction": "last changed", "eventDate": "2019-09-09T15:39:04Z"}
  ],
  "nameservers": [
    {"objectClassName": "nameserver", "ldhName": "NS1.GOOGLE.COM"},
    {"objectClassName": "nameserver", "ldhName": "NS2.GOOGLE.COM"}
  ]
}"#;

/// Serves a single canned response and returns the server's base URL.
fn serve(status: &'static str, body: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());

    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let _ = stream.read(&mut [0; 4096]);
        let _ = write!(
            stream,
            "HTTP/1.1 {status}\r\nContent-Type: application/rdap+json\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
    });
    url
}

async fn fetch(
    domain: &str,
    status: &'static str,
    body: &'static str,
) -> Result<Registration, ToolError> {
    let domain = DomainName::parse(domain).unwrap();
    query(&domain, Some(&serve(status, body))).await
}

#[tokio::test]
async fn extracts_every_field() {
    let data = fetch("google.com", "200 OK", GOOGLE).await.unwrap();

    assert_eq!(
        data,
        Registration {
            domain_name: Some("google.com".into()),
            registrar: Some("MarkMonitor Inc.".into()),
            nameservers: vec!["ns1.google.com".into(), "ns2.google.com".into()],
            statuses: vec![
                "client delete prohibited".into(),
                "server transfer prohibited".into()
            ],
            created: Some("1997-09-15T04:00:00Z".into()),
            expires: Some("2028-09-14T04:00:00Z".into()),
            updated: Some("2019-09-09T15:39:04Z".into()),
        }
    );
}

#[tokio::test]
async fn tolerates_missing_information() {
    let body = r#"{"objectClassName": "domain",
        "entities": [{"roles": ["registrar"]}, {"roles": ["registrant"]}]}"#;

    let data = fetch("example.com", "200 OK", body).await.unwrap();

    assert_eq!(data, Registration::default());
}

#[tokio::test]
async fn reports_unregistered_domains() {
    let result = fetch("nothing.com", "404 Not Found", "").await;

    assert_eq!(result, Err(ToolError::NotFound(NOT_REGISTERED)));
}

#[tokio::test]
async fn rejects_unexpected_responses() {
    for body in [
        "not json",
        r#"{"objectClassName": "ip network"}"#,
        r#"{"rdapConformance": []}"#,
        r#"{"objectClassName": "domain", "ldhName": "OTHER.COM"}"#,
    ] {
        let result = fetch("google.com", "200 OK", body).await;

        assert!(
            matches!(result, Err(ToolError::UnexpectedResponse(_))),
            "{body}: {result:?}"
        );
    }
}

#[tokio::test]
#[ignore = "needs Internet access: cargo test -- --ignored"]
async fn live_google_registrar() {
    let domain = DomainName::parse("google.com").unwrap();

    let data = lookup_domain(&domain).await.unwrap();

    assert_eq!(data.registrar.as_deref(), Some("MarkMonitor Inc."));
}
