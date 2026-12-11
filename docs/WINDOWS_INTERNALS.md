# Windows Internals & Security Engineering (`netopt-win`)

This document specifies every Windows API, Registry hive, system service, and privilege boundary exercised by `crates/netopt-win`, maintaining 100% functional parity with `.ref/Network Optimization Tool.bat` while replacing slow shell loops with native Win32 and Registry calls.

---

## 1. Privilege & UAC Elevation Architecture (`privilege.rs`)

### 1.1 Native Token Elevation Query
Instead of spawning `net session >nul 2>&1` (which starts a subprocess and depends on the LanmanServer service), `current_privilege_level()` queries the process security token directly via Win32:

1. `OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)`
2. `GetTokenInformation(token, TokenElevation, &mut elevation, size_of::<TOKEN_ELEVATION>(), &mut len)`
3. `CloseHandle(token)`

This executes in microseconds, works offline, is locale-independent, and never triggers console flashes.

### 1.2 On-Demand UAC Elevation
When running as `PrivilegeLevel::StandardUser`, clicking **Elevate (UAC)** invokes:

```rust
ShellExecuteW(null_mut(), "runas\0", current_exe_utf16, null(), null(), SW_SHOWNORMAL)
```

If Windows returns a handle value `> 32`, the elevated process has been spawned by the OS UAC consent broker and the standard-user window exits cleanly.

---

## 2. Active Physical Adapter & NIC Class Discovery (`adapter.rs`, `registry.rs`)

### 2.1 Consolidated Hidden Telemetry Query
The legacy `.bat` script spawned 7 separate `powershell -NoProfile` processes sequentially (taking 4+ seconds). `netopt-win` consolidates adapter, connection profile/SSID, IPv4, default route, DHCP state, DNS servers, all `Up` interface GUIDs, and Bluetooth PnP status into **one** hidden PowerShell JSON invocation using Win32 `CREATE_NO_WINDOW` (`0x0800_0000`).

Virtual/tunnel adapters are filtered out using the exact exclusion regex from the reference script:
`Kernel|Debug|Virtual|Loopback|WAN|TAP|VPN|Hyper-V|VMware|VirtualBox`

### 2.2 Native Registry NIC Class Resolution
Once the physical adapter's `InterfaceGuid` and `InterfaceDescription` are known, `registry::find_nic_class_instance()` enumerates `HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}` natively via `winreg`:

1. Scans 4-digit subkeys (`0000`, `0001`, `0002`, ...).
2. **Primary match (deterministic):** Compares `NetCfgInstanceId` against the adapter's exact `InterfaceGuid` (case-insensitive).
3. **Fallback match:** Compares `DriverDesc` substring against `InterfaceDescription` (matching the `.bat` heuristic).

---

## 3. Complete 27-Tweak Registry & Command Specification (`tweaks.rs`)

### 3.1 Adapter Buffers & Offload (`HKLM\...\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}\<inst>`)

| TweakId | Value Name | Type | Target | Revert Default |
| :--- | :--- | :--- | :--- | :--- |
| `LsoV2Ipv4` | `*LsoV2IPv4` | `REG_SZ` | `"0"` | `"1"` |
| `LsoV2Ipv6` | `*LsoV2IPv6` | `REG_SZ` | `"0"` | `"1"` |
| `LsoV1Ipv4` | `*LsoV1IPv4` | `REG_SZ` | `"0"` | `"1"` |
| `TcpChecksumOffloadIpv6` | `*TCPChecksumOffloadIPv6` | `REG_SZ` | `"3"` | `"3"` |
| `UdpChecksumOffloadIpv6` | `*UDPChecksumOffloadIPv6` | `REG_SZ` | `"3"` | `"3"` |
| `InterruptModeration` | `*InterruptModeration` | `REG_SZ` | `"1"` | `"1"` |
| `JumboPacket` | `*JumboPacket` | `REG_SZ` | `"1510"` | `"1514"` |
| `ReceiveBuffers` | `*ReceiveBuffers` | `REG_SZ` | `"512"` | `"256"` |
| `TransmitBuffers` | `*TransmitBuffers` | `REG_SZ` | `"128"` | `"256"` |

### 3.2 Power Management (Same NIC Class Subkey)

| TweakId | Value Name | Type | Target | Revert Default |
| :--- | :--- | :--- | :--- | :--- |
| `PnpCapabilities` | `PnPCapabilities` | `REG_DWORD` | `24` (`0x18`) | `0` |
| `EnergyEfficientEthernet` | `*EEE` | `REG_SZ` | `"0"` | `"1"` |
| `AdvancedEee` | `AdvancedEEE` | `REG_SZ` | `"0"` | `"1"` |
| `GreenEthernet` | `EnableGreenEthernet` | `REG_SZ` | `"0"` | `"1"` |
| `GigaLite` | `GigaLite` | `REG_SZ` | `"0"` | Unchanged |
| `UlpMode` | `ULPMode` | `REG_SZ` | `"0"` | Unchanged |
| `SipsEnabled` | `SipsEnabled` | `REG_SZ` | `"0"` | Unchanged |

### 3.3 Nagle's Algorithm (`HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\<GUID>`)
Applied across **all** currently `Up` interface GUIDs; deleted from all active interfaces on revert.

| TweakId | Value Name | Type | Target | Revert Action |
| :--- | :--- | :--- | :--- | :--- |
| `TcpAckFrequency` | `TcpAckFrequency` | `REG_DWORD` | `1` | Delete value |
| `TcpNoDelay` | `TCPNoDelay` | `REG_DWORD` | `1` | Delete value |
| `TcpDelAckTicks` | `TcpDelAckTicks` | `REG_DWORD` | `0` | Delete value |

### 3.4 Global TCP, Protocol Preference, Bluetooth & Static IP / NetBIOS

| TweakId | Mechanism / Registry Path | Target | Revert Action |
| :--- | :--- | :--- | :--- |
| `TcpChimneyOffload` | `netsh int tcp set global chimney=...` | `disabled` | `default` |
| `ReceiveSideScaling` | `netsh int tcp set global rss=...` | `enabled` | `default` |
| `NetDma` | `HKLM\...\Tcpip\Parameters\EnableTCPA` (`REG_DWORD`) | `0` | Delete value |
| `PreferIpv4OverIpv6` | `HKLM\...\Tcpip6\Parameters\DisabledComponents` (`REG_DWORD`) | `32` (`0x20`) | Delete value |
| `DisableBluetooth` | `Disable-PnpDevice -Class Bluetooth` + `sc stop/config bthserv disabled` | Disabled | `Enable-PnpDevice` + `sc config bthserv demand` + `sc start` |
| `StaticIpv4Address` | `netsh interface ip set address/dns` + `ipconfig /flushdns` | `<a.b.c>.10` + `1.1.1.1`/`1.0.0.1` | `netsh ... dhcp` + `Set-DnsClientServerAddress -ResetServerAddresses` |
| `DisableNetBios` | `HKLM\...\NetBT\Parameters\Interfaces\Tcpip_<GUID>\NetbiosOptions` | `2` | Delete value |
| `DisableLmHosts` | `HKLM\...\NetBT\Parameters\EnableLMHOSTS` (`REG_DWORD`) | `0` | Delete value |

---

## 4. Concurrent Win32 ICMP DNS Benchmark (`dns.rs`)

- Uses `windows_sys::Win32::NetworkManagement::IpHelper::{IcmpCreateFile, IcmpSendEcho, IcmpCloseHandle, ICMP_ECHO_REPLY}`.
- Sends 3 echo probes per server (32-byte payload, 950 ms timeout, 35 ms inter-sample spacing) across all 20 gaming DNS providers concurrently via `std::thread::scope`.
- Computes fractional millisecond `avg_ms`, `min_ms`, `max_ms`, and `jitter_ms` (mean absolute difference between consecutive samples) using monotonic `std::time::Instant` cross-checked against kernel `RoundTripTime`.
- Validates IPv4 addresses via `std::net::Ipv4Addr::parse` before invoking `Set-DnsClientServerAddress`, preventing command injection even if custom DNS inputs are added in future releases.
