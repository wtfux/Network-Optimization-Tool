use serde::{Deserialize, Serialize};

/// A public DNS resolver entry tested by the benchmark engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DnsProvider {
    pub name: &'static str,
    pub family: &'static str,
    pub ip: &'static str,
    pub secondary_ip: Option<&'static str>,
    pub privacy_tag: &'static str,
}

/// Latency classification matching the reference script thresholds (<25ms, <50ms, >=50ms).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LatencyTier {
    Excellent, // < 25 ms
    Good,      // 25..50 ms
    High,      // >= 50 ms
    Timeout,
}

impl LatencyTier {
    pub fn from_ms(avg_ms: Option<f32>) -> Self {
        match avg_ms {
            None => Self::Timeout,
            Some(ms) if ms < 25.0 => Self::Excellent,
            Some(ms) if ms < 50.0 => Self::Good,
            Some(_) => Self::High,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Excellent => "Excellent",
            Self::Good => "Moderate",
            Self::High => "High",
            Self::Timeout => "Timeout",
        }
    }
}

/// Probe result for a single DNS provider after multi-sample ICMP/UDP measurement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DnsProbeResult {
    pub provider_name: String,
    pub family: String,
    pub ip: String,
    pub secondary_ip: Option<String>,
    pub privacy_tag: String,
    pub avg_ms: Option<f32>,
    pub min_ms: Option<f32>,
    pub max_ms: Option<f32>,
    pub jitter_ms: Option<f32>,
    pub samples_received: u8,
    pub samples_sent: u8,
    pub tier: LatencyTier,
}

impl DnsProbeResult {
    pub fn packet_loss_pct(&self) -> f32 {
        if self.samples_sent == 0 {
            return 0.0;
        }
        let lost = self.samples_sent.saturating_sub(self.samples_received);
        (lost as f32 / self.samples_sent as f32) * 100.0
    }
}

/// Summary metrics over a completed DNS benchmark run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DnsBenchSummary {
    pub results: Vec<DnsProbeResult>,
    pub best_ip: Option<String>,
    pub best_name: Option<String>,
    pub best_ms: Option<f32>,
    pub duration_ms: u64,
}

impl DnsBenchSummary {
    pub fn from_results(mut results: Vec<DnsProbeResult>, duration_ms: u64) -> Self {
        results.sort_by(|a, b| match (a.avg_ms, b.avg_ms) {
            (Some(la), Some(lb)) => la.partial_cmp(&lb).unwrap_or(std::cmp::Ordering::Equal),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.provider_name.cmp(&b.provider_name),
        });

        let (best_ip, best_name, best_ms) = results
            .iter()
            .find(|r| r.avg_ms.is_some())
            .map(|r| (Some(r.ip.clone()), Some(r.provider_name.clone()), r.avg_ms))
            .unwrap_or((None, None, None));

        Self {
            results,
            best_ip,
            best_name,
            best_ms,
            duration_ms,
        }
    }
}

/// All 20 DNS resolvers from `Network Optimization Tool.bat` with paired secondary metadata.
pub fn default_dns_providers() -> Vec<DnsProvider> {
    vec![
        DnsProvider {
            name: "Cloudflare",
            family: "Cloudflare",
            ip: "1.1.1.1",
            secondary_ip: Some("1.0.0.1"),
            privacy_tag: "No-Log Anycast",
        },
        DnsProvider {
            name: "Cloudflare Secondary",
            family: "Cloudflare",
            ip: "1.0.0.1",
            secondary_ip: Some("1.1.1.1"),
            privacy_tag: "No-Log Anycast",
        },
        DnsProvider {
            name: "Google",
            family: "Google",
            ip: "8.8.8.8",
            secondary_ip: Some("8.8.4.4"),
            privacy_tag: "Global Anycast",
        },
        DnsProvider {
            name: "Google Secondary",
            family: "Google",
            ip: "8.8.4.4",
            secondary_ip: Some("8.8.8.8"),
            privacy_tag: "Global Anycast",
        },
        DnsProvider {
            name: "Quad9",
            family: "Quad9",
            ip: "9.9.9.9",
            secondary_ip: Some("149.112.112.112"),
            privacy_tag: "Threat Blocking",
        },
        DnsProvider {
            name: "Quad9 Secondary",
            family: "Quad9",
            ip: "149.112.112.112",
            secondary_ip: Some("9.9.9.9"),
            privacy_tag: "Threat Blocking",
        },
        DnsProvider {
            name: "Control D",
            family: "Control D",
            ip: "76.76.2.0",
            secondary_ip: Some("76.76.10.0"),
            privacy_tag: "Unfiltered",
        },
        DnsProvider {
            name: "Control D Secondary",
            family: "Control D",
            ip: "76.76.10.0",
            secondary_ip: Some("76.76.2.0"),
            privacy_tag: "Unfiltered",
        },
        DnsProvider {
            name: "AdGuard",
            family: "AdGuard",
            ip: "94.140.14.14",
            secondary_ip: Some("94.140.15.15"),
            privacy_tag: "Ad Blocking",
        },
        DnsProvider {
            name: "AdGuard Secondary",
            family: "AdGuard",
            ip: "94.140.15.15",
            secondary_ip: Some("94.140.14.14"),
            privacy_tag: "Ad Blocking",
        },
        DnsProvider {
            name: "OpenDNS",
            family: "Cisco OpenDNS",
            ip: "208.67.222.222",
            secondary_ip: Some("208.67.220.220"),
            privacy_tag: "Phishing Shield",
        },
        DnsProvider {
            name: "OpenDNS Secondary",
            family: "Cisco OpenDNS",
            ip: "208.67.220.220",
            secondary_ip: Some("208.67.222.222"),
            privacy_tag: "Phishing Shield",
        },
        DnsProvider {
            name: "NextDNS",
            family: "NextDNS",
            ip: "45.90.28.0",
            secondary_ip: Some("45.90.30.0"),
            privacy_tag: "Customizable",
        },
        DnsProvider {
            name: "NextDNS Secondary",
            family: "NextDNS",
            ip: "45.90.30.0",
            secondary_ip: Some("45.90.28.0"),
            privacy_tag: "Customizable",
        },
        DnsProvider {
            name: "DNS.SB",
            family: "DNS.SB",
            ip: "185.222.222.222",
            secondary_ip: Some("45.11.45.11"),
            privacy_tag: "No-Log EU",
        },
        DnsProvider {
            name: "Level3",
            family: "Lumen / Level3",
            ip: "4.2.2.1",
            secondary_ip: Some("4.2.2.2"),
            privacy_tag: "Backbone",
        },
        DnsProvider {
            name: "Level3 Secondary",
            family: "Lumen / Level3",
            ip: "4.2.2.2",
            secondary_ip: Some("4.2.2.1"),
            privacy_tag: "Backbone",
        },
        DnsProvider {
            name: "Verisign",
            family: "Verisign",
            ip: "64.6.64.6",
            secondary_ip: Some("64.6.65.6"),
            privacy_tag: "Stability",
        },
        DnsProvider {
            name: "Mullvad",
            family: "Mullvad",
            ip: "194.242.2.2",
            secondary_ip: None,
            privacy_tag: "Zero-Log Privacy",
        },
        DnsProvider {
            name: "CleanBrowsing",
            family: "CleanBrowsing",
            ip: "185.228.168.9",
            secondary_ip: Some("185.228.169.9"),
            privacy_tag: "Security Filter",
        },
    ]
}
