use netopt_core::BackendError;
use winreg::RegKey;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, REG_DWORD, REG_SZ};

pub const NIC_CLASS_SUBKEY: &str =
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}";
pub const TCPIP_INTERFACES_SUBKEY: &str =
    r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";
pub const TCPIP_PARAMS_SUBKEY: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters";
pub const TCPIP6_PARAMS_SUBKEY: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters";
pub const NETBT_PARAMS_SUBKEY: &str = r"SYSTEM\CurrentControlSet\Services\NetBT\Parameters";
pub const NETBT_INTERFACES_SUBKEY: &str =
    r"SYSTEM\CurrentControlSet\Services\NetBT\Parameters\Interfaces";

/// Reads a registry value under `HKLM` as a normalized string (handles both `REG_SZ` and `REG_DWORD`).
pub fn read_hklm_value(subkey: &str, name: &str) -> Option<String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm.open_subkey_with_flags(subkey, KEY_READ).ok()?;
    let raw = key.get_raw_value(name).ok()?;
    match raw.vtype {
        REG_SZ => key.get_value::<String, _>(name).ok(),
        REG_DWORD => key.get_value::<u32, _>(name).ok().map(|v| v.to_string()),
        _ => key
            .get_value::<String, _>(name)
            .ok()
            .or_else(|| key.get_value::<u32, _>(name).ok().map(|v| v.to_string())),
    }
}

/// Reads a `REG_DWORD` value under `HKLM`.
pub fn read_hklm_dword(subkey: &str, name: &str) -> Option<u32> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm.open_subkey_with_flags(subkey, KEY_READ).ok()?;
    key.get_value::<u32, _>(name).ok()
}

/// Writes a `REG_SZ` value under `HKLM`, creating the subkey if necessary.
pub fn write_hklm_sz(subkey: &str, name: &str, value: &str) -> Result<(), BackendError> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let (key, _) = hklm
        .create_subkey_with_flags(subkey, KEY_SET_VALUE | KEY_READ)
        .map_err(|source| BackendError::Registry {
            path: format!(r"HKLM\{subkey}\{name}"),
            source,
        })?;
    key.set_value(name, &value)
        .map_err(|source| BackendError::Registry {
            path: format!(r"HKLM\{subkey}\{name}"),
            source,
        })
}

/// Writes a `REG_DWORD` value under `HKLM`, creating the subkey if necessary.
pub fn write_hklm_dword(subkey: &str, name: &str, value: u32) -> Result<(), BackendError> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let (key, _) = hklm
        .create_subkey_with_flags(subkey, KEY_SET_VALUE | KEY_READ)
        .map_err(|source| BackendError::Registry {
            path: format!(r"HKLM\{subkey}\{name}"),
            source,
        })?;
    key.set_value(name, &value)
        .map_err(|source| BackendError::Registry {
            path: format!(r"HKLM\{subkey}\{name}"),
            source,
        })
}

/// Deletes a registry value under `HKLM` if it exists (treats missing key/value as success).
pub fn delete_hklm_value(subkey: &str, name: &str) -> Result<(), BackendError> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = match hklm.open_subkey_with_flags(subkey, KEY_SET_VALUE) {
        Ok(k) => k,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(source) => {
            return Err(BackendError::Registry {
                path: format!(r"HKLM\{subkey}\{name}"),
                source,
            });
        }
    };
    match key.delete_value(name) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(BackendError::Registry {
            path: format!(r"HKLM\{subkey}\{name}"),
            source,
        }),
    }
}

/// Locates the 4-digit NIC class registry instance (e.g. `"0001"`) matching `driver_desc` or `guid`.
pub fn find_nic_class_instance(driver_desc: &str, guid: &str) -> Option<(String, String)> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let class_key = hklm
        .open_subkey_with_flags(NIC_CLASS_SUBKEY, KEY_READ)
        .ok()?;

    let desc_lower = driver_desc.to_ascii_lowercase();
    let guid_lower = guid.to_ascii_lowercase();

    for sub_name in class_key.enum_keys().flatten() {
        if sub_name.len() != 4 || !sub_name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(subkey) = class_key.open_subkey_with_flags(&sub_name, KEY_READ) else {
            continue;
        };

        // First match by NetCfgInstanceId (exact GUID match — most reliable)
        if let Ok(cfg_id) = subkey.get_value::<String, _>("NetCfgInstanceId")
            && cfg_id.to_ascii_lowercase() == guid_lower
        {
            let full = format!(r"{NIC_CLASS_SUBKEY}\{sub_name}");
            return Some((sub_name, full));
        }

        // Fallback match by DriverDesc (matching the .bat script heuristic)
        if let Ok(desc) = subkey.get_value::<String, _>("DriverDesc")
            && !desc_lower.is_empty()
            && desc.to_ascii_lowercase().contains(&desc_lower)
        {
            let full = format!(r"{NIC_CLASS_SUBKEY}\{sub_name}");
            return Some((sub_name, full));
        }
    }

    None
}
