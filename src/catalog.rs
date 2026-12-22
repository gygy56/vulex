//! The menu: 8 categories of 10 tools.
//!
//! A planned tool is only a name. An implemented one also points to its
//! [`ToolKind`].

use crate::tools::ToolKind;

pub struct Tool {
    pub name: &'static str,
    pub kind: Option<ToolKind>,
}

pub struct Category {
    pub name: &'static str,
    pub tools: [Tool; 10],
}

const fn ready(name: &'static str, kind: ToolKind) -> Tool {
    Tool {
        name,
        kind: Some(kind),
    }
}

const fn planned(name: &'static str) -> Tool {
    Tool { name, kind: None }
}

pub static CATALOG: [Category; 8] = [
    Category {
        name: "RECONNAISSANCE",
        tools: [
            ready("DNS LOOKUP", ToolKind::DnsLookup),
            ready("WHOIS LOOKUP", ToolKind::WhoisLookup),
            planned("Subdomain Discovery"),
            planned("IP Geolocation"),
            planned("ASN Lookup"),
            planned("Reverse DNS Lookup"),
            planned("Certificate Lookup"),
            planned("HTTP Headers Inspector"),
            planned("Technology Detector"),
            planned("Website Metadata Extractor"),
        ],
    },
    Category {
        name: "NETWORK",
        tools: [
            planned("NETWORK DISCOVERY"),
            planned("TCP Port Scanner"),
            planned("Service Identifier"),
            planned("Network Interface Inspector"),
            planned("Local IP Inspector"),
            planned("Public IP Inspector"),
            planned("Traceroute"),
            planned("Ping Monitor"),
            planned("ARP Table Inspector"),
            planned("Network Traffic Analyzer"),
        ],
    },
    Category {
        name: "WEB SECURITY",
        tools: [
            planned("HTTP Request Inspector"),
            planned("HTTP Response Inspector"),
            planned("Cookie Analyzer"),
            planned("Security Headers Checker"),
            planned("SSL/TLS Analyzer"),
            planned("CSP Analyzer"),
            planned("CORS Configuration Checker"),
            planned("Robots.txt Inspector"),
            planned("Sitemap Analyzer"),
            planned("URL Structure Analyzer"),
        ],
    },
    Category {
        name: "VULNERABILITY ANALYSIS",
        tools: [
            planned("CVE Search"),
            planned("CVSS Calculator"),
            planned("Vulnerability Database"),
            planned("Software Version Checker"),
            planned("Dependency Analyzer"),
            planned("Configuration Auditor"),
            planned("Outdated Software Detector"),
            planned("Security Advisory Search"),
            planned("Risk Assessment"),
            planned("Vulnerability Report Generator"),
        ],
    },
    Category {
        name: "OSINT",
        tools: [
            planned("Username Search"),
            planned("Domain Intelligence"),
            planned("Email Domain Inspector"),
            planned("Public DNS History"),
            planned("Public Certificate History"),
            planned("Metadata Extractor"),
            planned("Public Repository Search"),
            planned("Website Archive Lookup"),
            planned("Public IP Intelligence"),
            planned("Public Exposure Monitor"),
        ],
    },
    Category {
        name: "ANALYSIS",
        tools: [
            planned("Hash Calculator"),
            planned("File Metadata Inspector"),
            planned("File Signature Detector"),
            planned("String Extractor"),
            planned("Log Analyzer"),
            planned("JSON Inspector"),
            planned("Base64 Encoder/Decoder"),
            planned("URL Encoder/Decoder"),
            planned("Hexadecimal Converter"),
            planned("Entropy Analyzer"),
        ],
    },
    Category {
        name: "SYSTEM",
        tools: [
            planned("Process Inspector"),
            planned("System Information"),
            planned("Environment Inspector"),
            planned("Disk Information"),
            planned("Memory Monitor"),
            planned("Service Inspector"),
            planned("Firewall Status Checker"),
            planned("Permission Auditor"),
            planned("File Integrity Checker"),
            planned("System Log Viewer"),
        ],
    },
    Category {
        name: "PROJECT MANAGEMENT",
        tools: [
            planned("Project Manager"),
            planned("Target Manager"),
            planned("Scope Manager"),
            planned("Notes Manager"),
            planned("Evidence Manager"),
            planned("Scan History"),
            planned("Task Manager"),
            planned("Report Builder"),
            planned("PDF Exporter"),
            planned("HTML Exporter"),
        ],
    },
];
