# ADR-0004: Concurrent Win32 `IcmpSendEcho` DNS Probing

- **Status:** Accepted
- **Date:** 2026-12-11

## Context
`.ref/Network Optimization Tool.bat` benchmarked 20 public DNS resolvers by spawning 20 sequential `powershell.exe -NoProfile -Command "Test-Connection ..."` processes, taking 40–70 seconds and blocking interaction.

## Decision
Implement DNS benchmarking in `crates/netopt-win/src/dns.rs` using direct Win32 `IcmpCreateFile` + `IcmpSendEcho` + `IcmpCloseHandle` across all 20 resolvers concurrently via `std::thread::scope`, streaming live `DnsProbeResult` structs to GPUI over `futures::channel::mpsc::unbounded`.

## Consequences
- **Positive:** Cuts total 20-server benchmark time from 40–70 seconds to ~0.5–1.5 seconds, adds fractional millisecond min/max/avg/jitter telemetry, and eliminates 20 subprocess spawns.
- **Negative:** Measures ICMP echo RTT rather than UDP/53 DNS packet resolution time; resolvers or firewalls that drop ICMP report `Timeout` (dual ICMP + UDP/53 mode is tracked in `DEFERRED_AND_ROADMAP.md`).
