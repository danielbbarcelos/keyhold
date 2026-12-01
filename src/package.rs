//! Whether this Keyhold was installed from the Microsoft Store, and what that changes.
//!
//! The Store installs an MSIX package under `C:\Program Files\WindowsApps\<package_version>\`. That
//! folder changes with every update, and another program cannot run a file inside it directly: the
//! way in is the execution alias the package declares (`keyhold`, which Windows puts in
//! `%LOCALAPPDATA%\Microsoft\WindowsApps`, already on the PATH). So whatever Keyhold tells somebody
//! to run, it names the alias when it is packaged and its own path otherwise.

/// The alias the MSIX manifest declares for `keyhold.exe` (packaging/windows/msix).
pub const ALIAS: &str = "keyhold";

/// Whether this process runs with a package identity, i.e. it came from the MSIX.
#[cfg(windows)]
pub fn packaged() -> bool {
    use windows_sys::Win32::Foundation::APPMODEL_ERROR_NO_PACKAGE;
    use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;

    let mut length = 0u32;
    // SAFETY: a zero length with a null buffer only asks for the size; nothing is written.
    let answer = unsafe { GetCurrentPackageFullName(&mut length, std::ptr::null_mut()) };

    // Without a package the answer is APPMODEL_ERROR_NO_PACKAGE; with one, the buffer was too small.
    answer != APPMODEL_ERROR_NO_PACKAGE
}

#[cfg(not(windows))]
pub fn packaged() -> bool {
    false
}

/// How another program should start this Keyhold: the alias when packaged, the file otherwise.
pub fn program() -> String {
    program_for(packaged(), std::env::current_exe().ok())
}

fn program_for(packaged: bool, exe: Option<std::path::PathBuf>) -> String {
    if packaged {
        return ALIAS.to_string();
    }

    exe.map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_else(|| ALIAS.to_string())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn packaged_names_the_alias_never_the_versioned_folder() {
        let exe = PathBuf::from(r"C:\Program Files\WindowsApps\DBMV.Keyhold_1.3.0.0_x64__abc\keyhold.exe");

        assert_eq!(program_for(true, Some(exe)), "keyhold");
    }

    #[test]
    fn installed_otherwise_names_its_own_file() {
        let exe = PathBuf::from("/home/someone/.local/bin/keyhold");

        assert_eq!(program_for(false, Some(exe)), "/home/someone/.local/bin/keyhold");
        assert_eq!(program_for(false, None), "keyhold");
    }

    #[test]
    fn a_test_run_is_not_packaged() {
        assert!(!packaged());
    }
}
