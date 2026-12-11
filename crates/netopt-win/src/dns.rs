use crate::command::{run_hidden, run_powershell};
use netopt_core::{BackendError, DnsBenchSummary, DnsProbeResult, DnsProvider, LatencyTier};
use std::net::Ipv4Addr;
use std::sync::Mutex;
use std::time::Instant;
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::NetworkManagement::IpHelper::{
    ICMP_ECHO_REPLY, IP_SUCCESS, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
};

const ICMP_TIMEOUT_MS: u32 = 950;
const ICMP_PAYLOAD: &[u8] = b"netopt-dns-latency-probe-32bytes";

/// Measures a single IPv4 ICMP echo round-trip in fractional milliseconds using native Win32
/// `IcmpSendEcho`, returning `None` on timeout or unreachable host.
fn icmp_ping_once(addr: Ipv4Addr) -> Option<f32> {
    // SAFETY: Standard Win32 ICMP Echo request with properly sized reply buffer.
    unsafe {
        let handle = IcmpCreateFile();
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            return None;
        }

        // IPAddr is a little-endian u32 representation of the 4 IPv4 octets in network byte order.
        let dest_ip = u32::from_ne_bytes(addr.octets());
        let reply_size = std::mem::size_of::<ICMP_ECHO_REPLY>() + ICMP_PAYLOAD.len() + 32;
        let mut reply_buf = vec![0u8; reply_size];

        let started = Instant::now();
        let count = IcmpSendEcho(
            handle,
            dest_ip,
            ICMP_PAYLOAD.as_ptr().cast(),
            ICMP_PAYLOAD.len() as u16,
            std::ptr::null(),
            reply_buf.as_mut_ptr().cast(),
            reply_size as u32,
            ICMP_TIMEOUT_MS,
        );
        let elapsed_ms = started.elapsed().as_secs_f32() * 1000.0;
        IcmpCloseHandle(handle);

        if count == 0 {
            return None;
        }

        let reply = &*(reply_buf.as_ptr().cast::<ICMP_ECHO_REPLY>());
        if reply.Status == IP_SUCCESS {
            // Prefer sub-millisecond monotonic timer when consistent with kernel RTT.
            let kernel_ms = reply.RoundTripTime as f32;
            let best = if (elapsed_ms - kernel_ms).abs() < 4.0 {
                elapsed_ms
            } else {
                kernel_ms.max(0.2)
            };
            Some((best * 10.0).round() / 10.0)
        } else {
            None
        }
    }
}

/// Probes a single DNS provider across `samples` ICMP echoes, computing avg, min, max, and jitter.
pub fn probe_single_provider(provider: &DnsProvider, samples: u8) -> DnsProbeResult {
    let samples = samples.max(1);
    let parsed_ip = provider.ip.parse::<Ipv4Addr>().ok();
    let mut rtts = Vec::with_capacity(samples as usize);

    if let Some(ip) = parsed_ip {
        for idx in 0..samples {
            if let Some(ms) = icmp_ping_once(ip) {
                rtts.push(ms);
            }
            if idx + 1 < samples {
                std::thread::sleep(std::time::Duration::from_millis(35));
            }
        }
    }

    let samples_received = rtts.len() as u8;
    let (avg_ms, min_ms, max_ms, jitter_ms) = if rtts.is_empty() {
        (None, None, None, None)
    } else {
        let sum: f32 = rtts.iter().sum();
        let avg = (sum / rtts.len() as f32 * 10.0).round() / 10.0;
        let min = rtts.iter().copied().fold(f32::INFINITY, f32::min);
        let max = rtts.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let jitter = if rtts.len() > 1 {
            let diff_sum: f32 = rtts.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
            Some((diff_sum / (rtts.len() - 1) as f32 * 10.0).round() / 10.0)
        } else {
            Some(0.0)
        };
        (Some(avg), Some(min), Some(max), jitter)
    };

    DnsProbeResult {
        provider_name: provider.name.to_string(),
        family: provider.family.to_string(),
        ip: provider.ip.to_string(),
        secondary_ip: provider.secondary_ip.map(str::to_string),
        privacy_tag: provider.privacy_tag.to_string(),
        avg_ms,
        min_ms,
        max_ms,
        jitter_ms,
        samples_received,
        samples_sent: samples,
        tier: LatencyTier::from_ms(avg_ms),
    }
}

/// Benchmarks all DNS providers **concurrently** using scoped threads (~1–1.5s total for 20 servers).
pub fn benchmark_all_providers(
    providers: &[DnsProvider],
    samples: u8,
    on_progress: Option<&(dyn Fn(DnsProbeResult) + Send + Sync)>,
) -> DnsBenchSummary {
    let started = Instant::now();
    let collected = Mutex::new(Vec::with_capacity(providers.len()));

    std::thread::scope(|scope| {
        for provider in providers {
            let collected_ref = &collected;
            scope.spawn(move || {
                let result = probe_single_provider(provider, samples);
                if let Some(cb) = on_progress {
                    cb(result.clone());
                }
                if let Ok(mut guard) = collected_ref.lock() {
                    guard.push(result);
                }
            });
        }
    });

    let results = collected.into_inner().unwrap_or_default();
    let duration_ms = started.elapsed().as_millis() as u64;
    DnsBenchSummary::from_results(results, duration_ms)
}

/// Applies primary (and optional secondary) DNS addresses to all active `Up` network adapters.
pub fn apply_dns_to_active_adapters(
    primary_ip: &str,
    secondary_ip: Option<&str>,
    dry_run: bool,
) -> Result<String, BackendError> {
    // Validate IPv4 addresses before invoking PowerShell
    primary_ip
        .parse::<Ipv4Addr>()
        .map_err(|_| BackendError::Other(format!("Invalid primary DNS IPv4: {primary_ip}")))?;
    if let Some(sec) = secondary_ip {
        sec.parse::<Ipv4Addr>()
            .map_err(|_| BackendError::Other(format!("Invalid secondary DNS IPv4: {sec}")))?;
    }

    if dry_run {
        return Ok(match secondary_ip {
            Some(sec) => format!("[Dry-Run] Would set DNS to {primary_ip}, {sec} and flush DNS"),
            None => format!("[Dry-Run] Would set DNS to {primary_ip} and flush DNS"),
        });
    }

    let servers_expr = match secondary_ip {
        Some(sec) => format!("@('{primary_ip}','{sec}')"),
        None => format!("@('{primary_ip}')"),
    };

    let script = format!(
        "Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' }} | ForEach-Object {{ Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ServerAddresses {servers_expr} }}"
    );
    run_powershell(&script)?;
    let _ = run_hidden("ipconfig.exe", &["/flushdns"]);

    Ok(match secondary_ip {
        Some(sec) => format!("Applied DNS {primary_ip} / {sec} to active adapters and flushed cache"),
        None => format!("Applied DNS {primary_ip} to active adapters and flushed cache"),
    })
}
