//! Where keyhold keeps things, and who is allowed to look.
//!
//! Three directories, following the XDG spec, each with a different lifetime:
//!
//!  - **data** (`~/.local/share/keyhold`) — the vault file. Survives everything; this is the one
//!    that matters, and the one a backup tool will happily copy to somebody else's disk. Which is
//!    why every byte of secret inside it is ciphertext.
//!  - **state** (`~/.local/state/keyhold`) — the agent socket and anything else tied to a running
//!    process. Meaningless once keyhold exits.
//!  - **config** (`~/.config/keyhold`) — preferences. Never a secret, never a key.
//!
//! Every one of them is created `0700` and re-checked on open. On a multi-user machine the default
//! umask is enough to leave a directory group-readable, and a vault file readable by `staff` is a
//! vault with a second owner nobody chose.

use std::fs;
use std::io;
use std::io::Write;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

const APP: &str = "keyhold";

fn home() -> PathBuf {
    #[allow(deprecated)]
    std::env::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// Windows: `%USERPROFILE%\\.keyhold\\<kind>` (this machine's profile, readable only by this user by
/// its default permissions). Outside AppData on purpose: the Microsoft Store package would write
/// anything new under AppData to a private copy that the installer's Keyhold cannot see and that
/// uninstalling deletes, and the Store does not grant the capability that turns this off.
/// The XDG variable still wins when set, which is how tests (and anyone who wants the vault
/// elsewhere) move it.
#[cfg(windows)]
fn windows_dir(kind: &str, var: &str) -> PathBuf {
    if let Some(value) = std::env::var_os(var).filter(|v| !v.is_empty()) {
        return PathBuf::from(value).join(APP);
    }

    windows_root().join(kind)
}

#[cfg(windows)]
fn windows_root() -> PathBuf {
    home().join(".keyhold")
}

/// Up to 1.3 Keyhold on Windows kept its folders under `%LOCALAPPDATA%\\Keyhold`: where they were
/// and where they go now. `None` when an XDG variable says where things are.
#[cfg(windows)]
pub fn appdata_move() -> Option<(PathBuf, PathBuf)> {
    let moved = ["XDG_DATA_HOME", "XDG_CONFIG_HOME"].iter().any(|var| std::env::var_os(var).is_some_and(|v| !v.is_empty()));
    let appdata = std::env::var_os("LOCALAPPDATA").filter(|_| !moved)?;

    Some((PathBuf::from(appdata).join("Keyhold"), windows_root()))
}

/// Move the vault, then the preferences, from `old` to `new`. A rename, so each folder is either
/// wholly in one place or wholly in the other, and Windows refuses it while another Keyhold has the
/// vault open. A vault already at `new` is the one in use and nothing replaces it.
///
/// The caller must stop on an error: going on would open an empty vault beside the real one.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn move_folders(old: &Path, new: &Path) -> io::Result<()> {
    if old.join("data").join("vault.db").exists() && !new.join("data").join("vault.db").exists() {
        move_folder(&old.join("data"), &new.join("data"))?;
    }

    let config = new.join("config");
    let unused = fs::read_dir(&config).map_or(true, |mut entries| entries.next().is_none());
    if old.join("config").is_dir() && unused {
        move_folder(&old.join("config"), &config)?;
    }

    Ok(())
}

fn move_folder(old: &Path, new: &Path) -> io::Result<()> {
    if let Some(parent) = new.parent() {
        fs::create_dir_all(parent)?;
    }
    // Only an empty folder goes out of the way: `remove_dir` refuses any other.
    if new.is_dir() {
        fs::remove_dir(new)?;
    }

    fs::rename(old, new)
}

#[cfg_attr(windows, allow(dead_code))]
fn xdg(var: &str, fallback: &str) -> PathBuf {
    match std::env::var_os(var) {
        Some(value) if !value.is_empty() => PathBuf::from(value).join(APP),
        _ => home().join(fallback).join(APP),
    }
}

/// The vault lives here.
pub fn data_dir() -> PathBuf {
    #[cfg(windows)]
    return windows_dir("data", "XDG_DATA_HOME");

    #[cfg(not(windows))]
    return xdg("XDG_DATA_HOME", ".local/share");
}

/// Sockets and other things that die with the process.
pub fn state_dir() -> PathBuf {
    #[cfg(windows)]
    return windows_dir("state", "XDG_STATE_HOME");

    #[cfg(not(windows))]
    return xdg("XDG_STATE_HOME", ".local/state");
}

/// Preferences. Nothing here is ever secret.
pub fn config_dir() -> PathBuf {
    #[cfg(windows)]
    return windows_dir("config", "XDG_CONFIG_HOME");

    #[cfg(not(windows))]
    return xdg("XDG_CONFIG_HOME", ".config");
}

/// The certificate `sudo keyhold set-host` made with mkcert, and its key. Present means HTTPS.
pub fn tls_files() -> (PathBuf, PathBuf) {
    let dir = config_dir().join("tls");

    (dir.join("cert.pem"), dir.join("key.pem"))
}

pub fn vault_file() -> PathBuf {
    data_dir().join("vault.db")
}

/// Write a file only its owner can read, creating it with that mode rather than fixing it after.
///
/// The order matters: creating a file and then tightening its permissions leaves a window in which
/// the contents are world-readable, and key material is exactly what would be read in it.
pub fn write_private_file(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        ensure_private_dir(&parent.to_path_buf())?;
    }

    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);

    #[cfg(unix)]
    options.mode(0o600);

    let mut file = options.open(path)?;
    file.write_all(contents)?;
    file.sync_all()?;

    Ok(())
}

/// Create a directory if missing and make sure it is ours alone.
///
/// The permission is re-applied on every call rather than only at creation: a directory that
/// already existed — restored from a backup, copied by hand, created by an older version — is
/// exactly the one whose mode nobody checked.
pub fn ensure_private_dir(path: &PathBuf) -> io::Result<()> {
    fs::create_dir_all(path)?;

    #[cfg(unix)]
    {
        let mut perms = fs::metadata(path)?.permissions();
        if perms.mode() & 0o077 != 0 {
            perms.set_mode(0o700);
            fs::set_permissions(path, perms)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod moving {
    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("keyhold-move-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            Self(dir)
        }

        fn put(&self, path: &str, text: &str) {
            let file = self.0.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }

        fn read(&self, path: &str) -> Option<String> {
            fs::read_to_string(self.0.join(path)).ok()
        }

        fn run(&self) -> io::Result<()> {
            move_folders(&self.0.join("old"), &self.0.join("new"))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_vault_its_sidecars_and_the_preferences_move() {
        let at = Scratch::new("all");
        at.put("old/data/vault.db", "vault");
        at.put("old/data/vault.db-wal", "wal");
        at.put("old/config/tls/cert.pem", "cert");
        fs::create_dir_all(at.0.join("new/data")).unwrap();

        at.run().unwrap();

        assert_eq!(at.read("new/data/vault.db").as_deref(), Some("vault"));
        assert_eq!(at.read("new/data/vault.db-wal").as_deref(), Some("wal"));
        assert_eq!(at.read("new/config/tls/cert.pem").as_deref(), Some("cert"));
        assert!(!at.0.join("old/data").exists());
        // Running again finds nothing to do.
        at.run().unwrap();
        assert_eq!(at.read("new/data/vault.db").as_deref(), Some("vault"));
    }

    #[test]
    fn a_vault_already_there_is_never_replaced() {
        let at = Scratch::new("both");
        at.put("old/data/vault.db", "old");
        at.put("new/data/vault.db", "new");

        at.run().unwrap();

        assert_eq!(at.read("new/data/vault.db").as_deref(), Some("new"));
        assert_eq!(at.read("old/data/vault.db").as_deref(), Some("old"));
    }

    #[test]
    fn what_cannot_move_is_an_error_and_stays_where_it_was() {
        let at = Scratch::new("stuck");
        at.put("old/data/vault.db", "vault");
        at.put("new/data/something-else", "x");

        assert!(at.run().is_err());
        assert_eq!(at.read("old/data/vault.db").as_deref(), Some("vault"));
    }

    #[cfg(windows)]
    #[test]
    fn a_vault_another_keyhold_has_open_does_not_move() {
        let at = Scratch::new("open");
        let vault = at.0.join("old/data/vault.db");
        let open = crate::db::Store::open(&vault).unwrap();

        assert!(at.run().is_err());
        assert!(vault.exists());
        drop(open);
        at.run().unwrap();
        assert!(at.0.join("new/data/vault.db").exists());
    }
}
