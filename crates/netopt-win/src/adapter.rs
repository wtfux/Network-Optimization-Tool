use crate::command::run_powershell;
use crate::registry::find_nic_class_instance;
use chrono::Utc;
use netopt_core::{
    AdapterSnapshot, AdapterType, BackendError, BluetoothState, IpConfiguration, PhysicalAdapter,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct PsTelemetryPayload {
    primary: Option<PsAdapter>,
    #[serde(default)]
    all_up_guids: Vec<String>,
    #[serde(default)]
    bluetooth_status: String,
}

#[derive(Debug, Deserialize)]
struct PsAdapter {
    alias: String,
    description: String,
    guid: String,
    if_index: Option<u32>,
    network_name: Option<String>,
    ipv4: Option<String>,
    gateway: Option<String>,
    dhcp: Option<String>,
    #[serde(default)]
    dns: Vec<String>,
}

/// Discovers the active physical network adapter, IPv4/DNS state, all active interface GUIDs,
/// and Bluetooth radio status in a single consolidated hidden telemetry query.
pub fn inspect_active_adapter() -> Result<AdapterSnapshot, BackendError> {
    const SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
$up = @(Get-NetAdapter | Where-Object { $_.Status -eq 'Up' })
$allGuids = @($up | Select-Object -ExpandProperty InterfaceGuid)
$phys = $up | Where-Object {
    $_.InterfaceDescription -notmatch 'Kernel|Debug|Virtual|Loopback|WAN|TAP|VPN|Hyper-V|VMware|VirtualBox'
} | Select-Object -First 1

$primaryObj = $null
if ($null -ne $phys) {
    $alias = $phys.Name
    $netName = $alias
    try {
        $prof = Get-NetConnectionProfile -InterfaceAlias $alias -ErrorAction Stop
        if ($prof -and $prof.Name) { $netName = $prof.Name }
    } catch {}

    $ip = (Get-NetIPAddress -InterfaceAlias $alias -AddressFamily IPv4 | Select-Object -First 1).IPAddress
    $gw = (Get-NetRoute -InterfaceAlias $alias -DestinationPrefix '0.0.0.0/0' | Select-Object -First 1).NextHop
    $dhcp = (Get-NetIPInterface -InterfaceAlias $alias -AddressFamily IPv4 | Select-Object -First 1).Dhcp
    $dnsServers = @((Get-DnsClientServerAddress -InterfaceAlias $alias -AddressFamily IPv4).ServerAddresses)

    $primaryObj = [PSCustomObject]@{
        alias        = [string]$alias
        description  = [string]$phys.InterfaceDescription
        guid         = [string]$phys.InterfaceGuid
        if_index     = [uint32]$phys.ifIndex
        network_name = [string]$netName
        ipv4         = if ($ip) { [string]$ip } else { $null }
        gateway      = if ($gw) { [string]$gw } else { $null }
        dhcp         = if ($dhcp) { [string]$dhcp } else { $null }
        dns          = $dnsServers
    }
}

$btDevices = @(Get-PnpDevice -Class Bluetooth)
$btStatus = 'Missing'
if ($btDevices.Count -gt 0) {
    if ($btDevices | Where-Object { $_.Status -eq 'OK' } | Select-Object -First 1) {
        $btStatus = 'Enabled'
    } else {
        $btStatus = 'Disabled'
    }
}

[PSCustomObject]@{
    primary          = $primaryObj
    all_up_guids     = $allGuids
    bluetooth_status = $btStatus
} | ConvertTo-Json -Depth 4 -Compress
"#;

    let raw_json = run_powershell(SCRIPT)?;
    if raw_json.is_empty() {
        return Ok(AdapterSnapshot::empty());
    }

    let payload: PsTelemetryPayload = serde_json::from_str(&raw_json).map_err(|err| {
        BackendError::Other(format!("Failed to parse adapter telemetry JSON: {err}"))
    })?;

    let bluetooth = match payload.bluetooth_status.as_str() {
        "Enabled" => BluetoothState::Enabled,
        "Disabled" => BluetoothState::Disabled,
        _ => BluetoothState::Missing,
    };

    let primary_adapter = payload.primary.map(|p| {
        let (reg_inst, reg_path) = match find_nic_class_instance(&p.description, &p.guid) {
            Some((inst, sub)) => (Some(inst), Some(format!(r"HKLM\{sub}"))),
            None => (None, None),
        };
        let is_static = p
            .dhcp
            .as_deref()
            .is_some_and(|d| d.eq_ignore_ascii_case("Disabled"));

        PhysicalAdapter {
            interface_alias: p.alias.clone(),
            adapter_type: AdapterType::from_description(&p.description),
            description: p.description,
            guid: p.guid,
            interface_index: p.if_index,
            network_name: p.network_name.unwrap_or(p.alias),
            registry_instance: reg_inst,
            registry_path: reg_path,
            ip: IpConfiguration {
                ipv4_address: p.ipv4,
                subnet_mask: "255.255.255.0".into(),
                gateway: p.gateway,
                is_static,
                primary_dns: p.dns.first().cloned(),
                secondary_dns: p.dns.get(1).cloned(),
            },
        }
    });

    Ok(AdapterSnapshot {
        primary_adapter,
        all_up_guids: payload.all_up_guids,
        bluetooth,
        captured_at: Utc::now(),
    })
}
