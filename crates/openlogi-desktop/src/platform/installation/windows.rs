use std::path::Path;

use super::{InstallationSource, same_path};

#[cfg(target_os = "windows")]
pub(super) fn detect(executable: &Path) -> InstallationSource {
    use winreg::RegKey;
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};

    // Both shipped architectures use 64-bit MSI components. The receipt is
    // machine-wide: a per-user key could be written without admin rights.
    let location = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(r"Software\MouseKeyStudio", KEY_READ | KEY_WOW64_64KEY)
        .ok()
        .filter(|key| key.get_value::<u32, _>("Installed").ok() == Some(1))
        .and_then(|key| key.get_value::<String, _>("InstallLocation").ok());
    detect_in(executable, location.as_deref().map(Path::new))
}

fn detect_in(executable: &Path, msi_location: Option<&Path>) -> InstallationSource {
    // An MSI registration wins over a portable marker left in its directory.
    if msi_location.is_some_and(|location| {
        location.is_absolute()
            && same_path(
                &location.join(openlogi_core::brand::WINDOWS_GUI_EXECUTABLE),
                executable,
            )
    }) {
        return InstallationSource::WindowsMsi;
    }
    let Some(directory) = executable.parent() else {
        return InstallationSource::Unknown;
    };
    if same_path(
        &directory.join(openlogi_core::brand::WINDOWS_GUI_EXECUTABLE),
        executable,
    ) && openlogi_core::paths::is_portable_executable(executable).unwrap_or(false)
    {
        return InstallationSource::WindowsPortable;
    }
    InstallationSource::Unknown
}

#[cfg(test)]
mod tests;
