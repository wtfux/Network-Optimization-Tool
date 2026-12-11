use crate::command::{run_hidden, run_netsh, run_powershell};
use crate::registry::{
    NETBT_INTERFACES_SUBKEY, NETBT_PARAMS_SUBKEY, NIC_CLASS_SUBKEY, TCPIP_INTERFACES_SUBKEY,
    TCPIP_PARAMS_SUBKEY, TCPIP6_PARAMS_SUBKEY, delete_hklm_value, read_hklm_dword, read_hklm_value,
    write_hklm_dword, write_hklm_sz,
};
use chrono::Utc;
use netopt_core::{
    AdapterSnapshot, AuditOperation, BackendError, BluetoothState, ExecutionReport,
    OptimizationPlan, StaticIpPlan, TweakCompliance, TweakExecutionResult, TweakId, TweakState,
    default_tweak_specs,
};

struct GlobalTcpTelemetry {
    chimney: String,
    rss: String,
}

fn read_global_tcp_telemetry() -> GlobalTcpTelemetry {
    let mut chimney = "disabled".to_string();
    let mut rss = "disabled".to_string();

    if let Ok((_, output)) = run_netsh(&["int", "tcp", "show", "global"]) {
        for line in output.lines() {
            let lower = line.to_ascii_lowercase();
            if lower.contains("chimney") {
                if lower.contains("enabled") || lower.contains("automatic") {
                    chimney = "enabled".into();
                } else if lower.contains("disabled") {
                    chimney = "disabled".into();
                }
            } else if lower.contains("receive-side scaling") {
                if lower.contains("enabled") {
                    rss = "enabled".into();
                } else if lower.contains("disabled") {
                    rss = "disabled".into();
                }
            }
        }
    }

    GlobalTcpTelemetry { chimney, rss }
}

fn nic_subkey(snapshot: &AdapterSnapshot) -> Option<String> {
    let inst = snapshot.primary_adapter.as_ref()?.registry_instance.as_deref()?;
    Some(format!(r"{NIC_CLASS_SUBKEY}\{inst}"))
}

fn inspect_nagle_values(snapshot: &AdapterSnapshot) -> (Option<u32>, Option<u32>, Option<u32>) {
    for guid in &snapshot.all_up_guids {
        let subkey = format!(r"{TCPIP_INTERFACES_SUBKEY}\{guid}");
        let ack = read_hklm_dword(&subkey, "TcpAckFrequency");
        if ack.is_some() {
            let nodelay = read_hklm_dword(&subkey, "TCPNoDelay");
            let delack = read_hklm_dword(&subkey, "TcpDelAckTicks");
            return (ack, nodelay, delack);
        }
    }
    (None, None, None)
}

/// Inspects live OS state for every tweak in the optimization catalog.
pub fn inspect_all_tweaks(snapshot: &AdapterSnapshot) -> Result<Vec<TweakState>, BackendError> {
    let nic_key = nic_subkey(snapshot);
    let global_tcp = read_global_tcp_telemetry();
    let (nagle_ack, nagle_nodelay, nagle_delack) = inspect_nagle_values(snapshot);

    let netdma = read_hklm_dword(TCPIP_PARAMS_SUBKEY, "EnableTCPA").unwrap_or(0);
    let ipv6_disabled = read_hklm_dword(TCPIP6_PARAMS_SUBKEY, "DisabledComponents");

    let primary_guid = snapshot.primary_adapter.as_ref().map(|a| a.guid.as_str());
    let netbios = primary_guid.and_then(|guid| {
        let sub = format!(r"{NETBT_INTERFACES_SUBKEY}\Tcpip_{guid}");
        read_hklm_dword(&sub, "NetbiosOptions")
    });
    let lmhosts = read_hklm_dword(NETBT_PARAMS_SUBKEY, "EnableLMHOSTS");

    let read_nic = |name: &str| -> Option<String> {
        nic_key.as_deref().and_then(|k| read_hklm_value(k, name))
    };

    let states = default_tweak_specs()
        .into_iter()
        .map(|spec| {
            let (current_value, compliance) = match spec.id {
                TweakId::LsoV2Ipv4 => eval_str_reg(read_nic("*LsoV2IPv4"), "0"),
                TweakId::LsoV2Ipv6 => eval_str_reg(read_nic("*LsoV2IPv6"), "0"),
                TweakId::LsoV1Ipv4 => eval_str_reg(read_nic("*LsoV1IPv4"), "0"),
                TweakId::TcpChecksumOffloadIpv6 => {
                    eval_str_reg(read_nic("*TCPChecksumOffloadIPv6"), "3")
                }
                TweakId::UdpChecksumOffloadIpv6 => {
                    eval_str_reg(read_nic("*UDPChecksumOffloadIPv6"), "3")
                }
                TweakId::InterruptModeration => {
                    eval_str_reg(read_nic("*InterruptModeration"), "1")
                }
                TweakId::JumboPacket => eval_str_reg(read_nic("*JumboPacket"), "1510"),
                TweakId::ReceiveBuffers => eval_str_reg(read_nic("*ReceiveBuffers"), "512"),
                TweakId::TransmitBuffers => eval_str_reg(read_nic("*TransmitBuffers"), "128"),
                TweakId::PnpCapabilities => {
                    let val = nic_key
                        .as_deref()
                        .and_then(|k| read_hklm_dword(k, "PnPCapabilities"));
                    match val {
                        Some(24) => ("24 (0x18)".into(), TweakCompliance::Optimal),
                        Some(v) => (format!("{v} (0x{v:X})"), TweakCompliance::NeedsChange),
                        None => ("Unset".into(), TweakCompliance::NeedsChange),
                    }
                }
                TweakId::EnergyEfficientEthernet => eval_str_reg(read_nic("*EEE"), "0"),
                TweakId::AdvancedEee => eval_str_reg(read_nic("AdvancedEEE"), "0"),
                TweakId::GreenEthernet => eval_str_reg(read_nic("EnableGreenEthernet"), "0"),
                TweakId::GigaLite => eval_str_reg(read_nic("GigaLite"), "0"),
                TweakId::UlpMode => eval_str_reg(read_nic("ULPMode"), "0"),
                TweakId::SipsEnabled => eval_str_reg(read_nic("SipsEnabled"), "0"),
                TweakId::TcpAckFrequency => eval_dword(nagle_ack, 1),
                TweakId::TcpNoDelay => eval_dword(nagle_nodelay, 1),
                TweakId::TcpDelAckTicks => eval_dword(nagle_delack, 0),
                TweakId::TcpChimneyOffload => {
                    let ok = global_tcp.chimney.eq_ignore_ascii_case("disabled");
                    (
                        global_tcp.chimney.clone(),
                        if ok {
                            TweakCompliance::Optimal
                        } else {
                            TweakCompliance::NeedsChange
                        },
                    )
                }
                TweakId::ReceiveSideScaling => {
                    let ok = global_tcp.rss.eq_ignore_ascii_case("enabled");
                    (
                        global_tcp.rss.clone(),
                        if ok {
                            TweakCompliance::Optimal
                        } else {
                            TweakCompliance::NeedsChange
                        },
                    )
                }
                TweakId::NetDma => (
                    netdma.to_string(),
                    if netdma == 0 {
                        TweakCompliance::Optimal
                    } else {
                        TweakCompliance::NeedsChange
                    },
                ),
                TweakId::PreferIpv4OverIpv6 => match ipv6_disabled {
                    Some(0x20) => ("0x20 (32)".into(), TweakCompliance::Optimal),
                    Some(v) => (format!("0x{v:X} ({v})"), TweakCompliance::NeedsChange),
                    None => ("Default (0x00)".into(), TweakCompliance::NeedsChange),
                },
                TweakId::DisableBluetooth => match snapshot.bluetooth {
                    BluetoothState::Missing => {
                        ("Not Present".into(), TweakCompliance::NotApplicable)
                    }
                    BluetoothState::Disabled => ("Disabled".into(), TweakCompliance::Optimal),
                    BluetoothState::Enabled => ("Enabled".into(), TweakCompliance::NeedsChange),
                },
                TweakId::StaticIpv4Address => {
                    if let Some(adapter) = &snapshot.primary_adapter {
                        let ip_str = adapter
                            .ip
                            .ipv4_address
                            .as_deref()
                            .unwrap_or("Unassigned");
                        let dns1 = adapter.ip.primary_dns.as_deref().unwrap_or("Auto");
                        let recommended = adapter.ip.recommended_static_ip();
                        let matches_static = adapter.ip.is_static
                            && recommended.as_deref() == adapter.ip.ipv4_address.as_deref()
                            && adapter.ip.primary_dns.as_deref() == Some("1.1.1.1")
                            && adapter.ip.secondary_dns.as_deref() == Some("1.0.0.1");
                        let mode = if adapter.ip.is_static { "Static" } else { "DHCP" };
                        (
                            format!("{mode} · {ip_str} (DNS {dns1})"),
                            if matches_static {
                                TweakCompliance::Optimal
                            } else {
                                TweakCompliance::NeedsChange
                            },
                        )
                    } else {
                        ("No Adapter".into(), TweakCompliance::NotApplicable)
                    }
                }
                TweakId::DisableNetBios => eval_dword(netbios, 2),
                TweakId::DisableLmHosts => eval_dword(lmhosts, 0),
            };

            let target_value = if spec.id == TweakId::StaticIpv4Address {
                snapshot
                    .primary_adapter
                    .as_ref()
                    .and_then(|a| a.ip.recommended_static_ip())
                    .map(|ip| format!("{ip} · 1.1.1.1 / 1.0.0.1"))
                    .unwrap_or_else(|| spec.target_display.to_string())
            } else {
                spec.target_display.to_string()
            };

            TweakState {
                id: spec.id,
                category: spec.category,
                name: spec.name.to_string(),
                mechanism: spec.registry_or_cmd.to_string(),
                current_value,
                target_value,
                default_value: spec.default_display.to_string(),
                impact_summary: spec.impact_summary.to_string(),
                compliance,
                requires_reboot: spec.requires_reboot,
            }
        })
        .collect();

    Ok(states)
}

fn eval_str_reg(value: Option<String>, expected: &str) -> (String, TweakCompliance) {
    match value {
        Some(v) if v.trim().eq_ignore_ascii_case(expected) => (v, TweakCompliance::Optimal),
        Some(v) => (v, TweakCompliance::NeedsChange),
        None => ("Unset".into(), TweakCompliance::NeedsChange),
    }
}

fn eval_dword(value: Option<u32>, expected: u32) -> (String, TweakCompliance) {
    match value {
        Some(v) if v == expected => (v.to_string(), TweakCompliance::Optimal),
        Some(v) => (v.to_string(), TweakCompliance::NeedsChange),
        None => ("Unset".into(), TweakCompliance::NeedsChange),
    }
}

/// Applies the selected tweaks from `plan`, recording per-tweak execution outcomes.
pub fn apply_optimization_plan(
    snapshot: &AdapterSnapshot,
    plan: &OptimizationPlan,
) -> Result<ExecutionReport, BackendError> {
    let started_at = Utc::now();
    let nic_key = nic_subkey(snapshot);
    let specs = default_tweak_specs();
    let mut results = Vec::new();
    let mut reboot_required = false;

    for spec in specs
        .into_iter()
        .filter(|s| plan.selected_tweaks.contains(&s.id))
    {
        if spec.requires_reboot {
            reboot_required = true;
        }

        if plan.dry_run {
            results.push(TweakExecutionResult {
                tweak_id: spec.id,
                label: spec.name.into(),
                previous_value: "Current".into(),
                new_value: spec.target_display.into(),
                succeeded: true,
                message: format!("[Dry-Run] Would apply {}", spec.registry_or_cmd),
            });
            continue;
        }

        let outcome: Result<String, BackendError> = match spec.id {
            TweakId::LsoV2Ipv4 => write_nic_sz(nic_key.as_deref(), "*LsoV2IPv4", "0"),
            TweakId::LsoV2Ipv6 => write_nic_sz(nic_key.as_deref(), "*LsoV2IPv6", "0"),
            TweakId::LsoV1Ipv4 => write_nic_sz(nic_key.as_deref(), "*LsoV1IPv4", "0"),
            TweakId::TcpChecksumOffloadIpv6 => {
                write_nic_sz(nic_key.as_deref(), "*TCPChecksumOffloadIPv6", "3")
            }
            TweakId::UdpChecksumOffloadIpv6 => {
                write_nic_sz(nic_key.as_deref(), "*UDPChecksumOffloadIPv6", "3")
            }
            TweakId::InterruptModeration => {
                write_nic_sz(nic_key.as_deref(), "*InterruptModeration", "1")
            }
            TweakId::JumboPacket => write_nic_sz(nic_key.as_deref(), "*JumboPacket", "1510"),
            TweakId::ReceiveBuffers => write_nic_sz(nic_key.as_deref(), "*ReceiveBuffers", "512"),
            TweakId::TransmitBuffers => write_nic_sz(nic_key.as_deref(), "*TransmitBuffers", "128"),
            TweakId::PnpCapabilities => write_nic_dword(nic_key.as_deref(), "PnPCapabilities", 24),
            TweakId::EnergyEfficientEthernet => write_nic_sz(nic_key.as_deref(), "*EEE", "0"),
            TweakId::AdvancedEee => write_nic_sz(nic_key.as_deref(), "AdvancedEEE", "0"),
            TweakId::GreenEthernet => {
                write_nic_sz(nic_key.as_deref(), "EnableGreenEthernet", "0")
            }
            TweakId::GigaLite => write_nic_sz(nic_key.as_deref(), "GigaLite", "0"),
            TweakId::UlpMode => write_nic_sz(nic_key.as_deref(), "ULPMode", "0"),
            TweakId::SipsEnabled => write_nic_sz(nic_key.as_deref(), "SipsEnabled", "0"),
            TweakId::TcpAckFrequency => apply_nagle_dword(snapshot, "TcpAckFrequency", 1),
            TweakId::TcpNoDelay => apply_nagle_dword(snapshot, "TCPNoDelay", 1),
            TweakId::TcpDelAckTicks => apply_nagle_dword(snapshot, "TcpDelAckTicks", 0),
            TweakId::TcpChimneyOffload => apply_netsh(&["int", "tcp", "set", "global", "chimney=disabled"]),
            TweakId::ReceiveSideScaling => apply_netsh(&["int", "tcp", "set", "global", "rss=enabled"]),
            TweakId::NetDma => write_hklm_dword(TCPIP_PARAMS_SUBKEY, "EnableTCPA", 0)
                .map(|()| "Set EnableTCPA=0".into()),
            TweakId::PreferIpv4OverIpv6 => {
                write_hklm_dword(TCPIP6_PARAMS_SUBKEY, "DisabledComponents", 32)
                    .map(|()| "Set DisabledComponents=0x20".into())
            }
            TweakId::DisableBluetooth => disable_bluetooth(snapshot.bluetooth),
            TweakId::StaticIpv4Address => apply_static_ip(snapshot, plan.static_ip.as_ref()),
            TweakId::DisableNetBios => {
                if let Some(adapter) = &snapshot.primary_adapter {
                    let sub = format!(r"{NETBT_INTERFACES_SUBKEY}\Tcpip_{}", adapter.guid);
                    write_hklm_dword(&sub, "NetbiosOptions", 2)
                        .map(|()| "Set NetbiosOptions=2".into())
                } else {
                    Err(BackendError::NoActiveAdapter)
                }
            }
            TweakId::DisableLmHosts => write_hklm_dword(NETBT_PARAMS_SUBKEY, "EnableLMHOSTS", 0)
                .map(|()| "Set EnableLMHOSTS=0".into()),
        };

        let (succeeded, message) = match outcome {
            Ok(msg) => (true, msg),
            Err(err) => (false, err.to_string()),
        };

        results.push(TweakExecutionResult {
            tweak_id: spec.id,
            label: spec.name.into(),
            previous_value: "Previous".into(),
            new_value: spec.target_display.into(),
            succeeded,
            message,
        });
    }

    Ok(ExecutionReport {
        operation: if plan.dry_run {
            AuditOperation::ApplyDryRun
        } else {
            AuditOperation::ApplyOptimizations
        },
        started_at,
        finished_at: Utc::now(),
        dry_run: plan.dry_run,
        reboot_required,
        results,
    })
}

/// Restores all Windows defaults matching `:REVERT_OPT` in `Network Optimization Tool.bat`.
pub fn revert_all_optimizations(
    snapshot: &AdapterSnapshot,
    dry_run: bool,
) -> Result<ExecutionReport, BackendError> {
    let started_at = Utc::now();
    let nic_key = nic_subkey(snapshot);
    let mut results = Vec::new();

    if dry_run {
        for spec in default_tweak_specs() {
            results.push(TweakExecutionResult {
                tweak_id: spec.id,
                label: spec.name.into(),
                previous_value: "Optimized".into(),
                new_value: spec.default_display.into(),
                succeeded: true,
                message: format!("[Dry-Run] Would restore default ({})", spec.default_display),
            });
        }
        return Ok(ExecutionReport {
            operation: AuditOperation::RevertDefaults,
            started_at,
            finished_at: Utc::now(),
            dry_run: true,
            reboot_required: true,
            results,
        });
    }

    let nic_defaults_sz: &[(TweakId, &str, &str, &str)] = &[
        (TweakId::LsoV2Ipv4, "Large Send Offload v2 (IPv4)", "*LsoV2IPv4", "1"),
        (TweakId::LsoV2Ipv6, "Large Send Offload v2 (IPv6)", "*LsoV2IPv6", "1"),
        (TweakId::LsoV1Ipv4, "Large Send Offload v1 (IPv4)", "*LsoV1IPv4", "1"),
        (TweakId::TcpChecksumOffloadIpv6, "TCP Checksum Offload (IPv6)", "*TCPChecksumOffloadIPv6", "3"),
        (TweakId::UdpChecksumOffloadIpv6, "UDP Checksum Offload (IPv6)", "*UDPChecksumOffloadIPv6", "3"),
        (TweakId::InterruptModeration, "Interrupt Moderation", "*InterruptModeration", "1"),
        (TweakId::JumboPacket, "Jumbo Packet MTU", "*JumboPacket", "1514"),
        (TweakId::ReceiveBuffers, "Receive Buffers", "*ReceiveBuffers", "256"),
        (TweakId::TransmitBuffers, "Transmit Buffers", "*TransmitBuffers", "256"),
        (TweakId::EnergyEfficientEthernet, "Energy-Efficient Ethernet", "*EEE", "1"),
        (TweakId::AdvancedEee, "Advanced EEE", "AdvancedEEE", "1"),
        (TweakId::GreenEthernet, "Green Ethernet", "EnableGreenEthernet", "1"),
    ];

    for &(id, label, key_name, val) in nic_defaults_sz {
        let res = write_nic_sz(nic_key.as_deref(), key_name, val);
        push_outcome(&mut results, id, label, val, res);
    }

    push_outcome(
        &mut results,
        TweakId::PnpCapabilities,
        "NIC Power Saving (PnPCapabilities)",
        "0",
        write_nic_dword(nic_key.as_deref(), "PnPCapabilities", 0),
    );

    // Delete Nagle keys from all adapters
    let nagle_res = revert_nagle_all_adapters(snapshot);
    push_outcome(
        &mut results,
        TweakId::TcpNoDelay,
        "Nagle's Algorithm Overrides",
        "Removed",
        nagle_res,
    );

    // Global TCP + NetDMA + IPv6
    push_outcome(
        &mut results,
        TweakId::TcpChimneyOffload,
        "TCP Chimney Offload",
        "default",
        apply_netsh(&["int", "tcp", "set", "global", "chimney=default"]),
    );
    push_outcome(
        &mut results,
        TweakId::ReceiveSideScaling,
        "Receive-Side Scaling (RSS)",
        "default",
        apply_netsh(&["int", "tcp", "set", "global", "rss=default"]),
    );
    push_outcome(
        &mut results,
        TweakId::NetDma,
        "NetDMA (EnableTCPA)",
        "Removed",
        delete_hklm_value(TCPIP_PARAMS_SUBKEY, "EnableTCPA").map(|()| "Deleted EnableTCPA".into()),
    );
    push_outcome(
        &mut results,
        TweakId::PreferIpv4OverIpv6,
        "Prefer IPv4 over IPv6",
        "Removed",
        delete_hklm_value(TCPIP6_PARAMS_SUBKEY, "DisabledComponents")
            .map(|()| "Deleted DisabledComponents".into()),
    );

    // Revert Bluetooth
    push_outcome(
        &mut results,
        TweakId::DisableBluetooth,
        "Bluetooth Radio & Service",
        "Enabled (Demand)",
        enable_bluetooth(),
    );

    // Revert Static IP & DNS to DHCP
    let dhcp_res = revert_ip_and_dns_to_dhcp(snapshot);
    push_outcome(
        &mut results,
        TweakId::StaticIpv4Address,
        "Static IPv4 & DNS",
        "DHCP Automatic",
        dhcp_res,
    );

    // Revert NetBIOS / LMHOSTS
    push_outcome(
        &mut results,
        TweakId::DisableLmHosts,
        "LMHOSTS Lookup",
        "Removed",
        delete_hklm_value(NETBT_PARAMS_SUBKEY, "EnableLMHOSTS")
            .map(|()| "Deleted EnableLMHOSTS".into()),
    );
    push_outcome(
        &mut results,
        TweakId::DisableNetBios,
        "NetBIOS over TCP/IP",
        "Removed",
        revert_netbios_all_adapters(snapshot),
    );

    Ok(ExecutionReport {
        operation: AuditOperation::RevertDefaults,
        started_at,
        finished_at: Utc::now(),
        dry_run: false,
        reboot_required: true,
        results,
    })
}

fn push_outcome(
    results: &mut Vec<TweakExecutionResult>,
    tweak_id: TweakId,
    label: &str,
    target: &str,
    outcome: Result<String, BackendError>,
) {
    let (succeeded, message) = match outcome {
        Ok(msg) => (true, msg),
        Err(err) => (false, err.to_string()),
    };
    results.push(TweakExecutionResult {
        tweak_id,
        label: label.into(),
        previous_value: "Previous".into(),
        new_value: target.into(),
        succeeded,
        message,
    });
}

fn write_nic_sz(nic_key: Option<&str>, name: &str, val: &str) -> Result<String, BackendError> {
    let subkey = nic_key.ok_or(BackendError::AdapterRegistryNotFound)?;
    write_hklm_sz(subkey, name, val)?;
    Ok(format!("Set {name}={val}"))
}

fn write_nic_dword(nic_key: Option<&str>, name: &str, val: u32) -> Result<String, BackendError> {
    let subkey = nic_key.ok_or(BackendError::AdapterRegistryNotFound)?;
    write_hklm_dword(subkey, name, val)?;
    Ok(format!("Set {name}={val}"))
}

fn apply_nagle_dword(
    snapshot: &AdapterSnapshot,
    name: &str,
    val: u32,
) -> Result<String, BackendError> {
    if snapshot.all_up_guids.is_empty() {
        return Err(BackendError::NoActiveAdapter);
    }
    for guid in &snapshot.all_up_guids {
        let sub = format!(r"{TCPIP_INTERFACES_SUBKEY}\{guid}");
        write_hklm_dword(&sub, name, val)?;
    }
    Ok(format!(
        "Set {name}={val} across {} interface(s)",
        snapshot.all_up_guids.len()
    ))
}

fn revert_nagle_all_adapters(snapshot: &AdapterSnapshot) -> Result<String, BackendError> {
    for guid in &snapshot.all_up_guids {
        let sub = format!(r"{TCPIP_INTERFACES_SUBKEY}\{guid}");
        let _ = delete_hklm_value(&sub, "TcpAckFrequency");
        let _ = delete_hklm_value(&sub, "TcpDelAckTicks");
        let _ = delete_hklm_value(&sub, "TCPNoDelay");
    }
    Ok("Removed custom Nagle registry overrides".into())
}

fn revert_netbios_all_adapters(snapshot: &AdapterSnapshot) -> Result<String, BackendError> {
    for guid in &snapshot.all_up_guids {
        let sub = format!(r"{NETBT_INTERFACES_SUBKEY}\Tcpip_{guid}");
        let _ = delete_hklm_value(&sub, "NetbiosOptions");
    }
    Ok("Restored default NetBIOS over TCP/IP".into())
}

fn apply_netsh(args: &[&str]) -> Result<String, BackendError> {
    let (ok, output) = run_netsh(args)?;
    if ok {
        Ok(if output.is_empty() {
            "Applied".into()
        } else {
            output
        })
    } else {
        Err(BackendError::CommandFailed {
            command: format!("netsh {}", args.join(" ")),
            detail: output,
        })
    }
}

fn disable_bluetooth(state: BluetoothState) -> Result<String, BackendError> {
    if state == BluetoothState::Missing {
        return Ok("Bluetooth hardware not present — skipped".into());
    }
    let _ = run_powershell(
        "Get-PnpDevice -Class Bluetooth -ErrorAction SilentlyContinue | Disable-PnpDevice -Confirm:$false",
    );
    let _ = run_hidden("sc.exe", &["stop", "bthserv"]);
    let _ = run_hidden("sc.exe", &["config", "bthserv", "start=", "disabled"]);
    Ok("Disabled Bluetooth PnP devices and bthserv service".into())
}

fn enable_bluetooth() -> Result<String, BackendError> {
    let _ = run_powershell(
        "Get-PnpDevice -Class Bluetooth -ErrorAction SilentlyContinue | Enable-PnpDevice -Confirm:$false",
    );
    let _ = run_hidden("sc.exe", &["config", "bthserv", "start=", "demand"]);
    let _ = run_hidden("sc.exe", &["start", "bthserv"]);
    Ok("Restored Bluetooth PnP devices and bthserv to manual start".into())
}

fn apply_static_ip(
    snapshot: &AdapterSnapshot,
    custom: Option<&StaticIpPlan>,
) -> Result<String, BackendError> {
    let adapter = snapshot
        .primary_adapter
        .as_ref()
        .ok_or(BackendError::NoActiveAdapter)?;

    let (ip, mask, gw, dns1, dns2) = if let Some(plan) = custom {
        (
            plan.ipv4_address.clone(),
            plan.subnet_mask.clone(),
            plan.gateway.clone(),
            plan.primary_dns.clone(),
            plan.secondary_dns.clone(),
        )
    } else {
        let ip = adapter
            .ip
            .recommended_static_ip()
            .ok_or_else(|| BackendError::Other("Could not derive static IPv4 from adapter".into()))?;
        let gw = adapter
            .ip
            .gateway
            .clone()
            .ok_or_else(|| BackendError::Other("No default gateway detected on adapter".into()))?;
        (
            ip,
            "255.255.255.0".into(),
            gw,
            "1.1.1.1".into(),
            "1.0.0.1".into(),
        )
    };

    let name_arg = format!("name={}", adapter.interface_alias);
    let dns2_arg = format!("address={dns2}");

    let _ = run_netsh(&[
        "interface",
        "ip",
        "set",
        "address",
        &name_arg,
        "static",
        &ip,
        &mask,
        &gw,
        "1",
    ])?;
    let _ = run_netsh(&[
        "interface",
        "ip",
        "set",
        "dns",
        &name_arg,
        "static",
        &dns1,
        "validate=no",
    ])?;
    let _ = run_netsh(&[
        "interface",
        "ip",
        "add",
        "dnsserver",
        &name_arg,
        &dns2_arg,
        "index=2",
        "validate=no",
    ])?;
    let _ = run_hidden("ipconfig.exe", &["/flushdns"]);

    Ok(format!("Configured static IP {ip} (GW {gw}, DNS {dns1}/{dns2})"))
}

fn revert_ip_and_dns_to_dhcp(snapshot: &AdapterSnapshot) -> Result<String, BackendError> {
    if let Some(adapter) = &snapshot.primary_adapter {
        let name_arg = format!("name={}", adapter.interface_alias);
        let _ = run_netsh(&["interface", "ip", "set", "address", &name_arg, "dhcp"]);
        let _ = run_netsh(&["interface", "ip", "set", "dns", &name_arg, "dhcp"]);
    }
    let _ = run_powershell(
        "Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | ForEach-Object { Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ResetServerAddresses }",
    );
    let _ = run_hidden("ipconfig.exe", &["/flushdns"]);
    Ok("Restored DHCP IPv4 & Automatic DNS".into())
}
