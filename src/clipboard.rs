//! Putting a secret on the desktop clipboard, and taking it back off.
//!
//! **Why this exists.** When somebody asks an assistant for a password, what they almost always
//! want is the password *in their hands* — to paste into a login form — not the password *in the
//! conversation*. Handing it back through the agent puts it in the model's context and out of this
//! machine, permanently, for a use that never needed it there. Copying puts it exactly where it was
//! wanted and tells the agent only that it worked.
//!
//! **What it is not.** The clipboard is a shared surface: another program running as this user can
//! read it, and some desktops keep a history that nothing here can reach. So the value is cleared
//! after a short window, and the interface says plainly that the operating system may have kept a
//! copy. It is better than the alternative, not perfect.
//!
//! **Only ours to clear.** When the window closes, what is on the clipboard is read back and
//! compared with a SHA-256 of what was put there; it is overwritten only when they match. Anything
//! the person copied in the meantime, here or in another program, is left exactly as it is. When the
//! clipboard cannot be read, nothing is overwritten either: the requirement is that an expired copy
//! never touches somebody else's text.

use std::io::Write;
use std::process::{Command, Stdio};

use anyhow::{bail, Result};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::tr;

/// How long a copied secret stays on the clipboard.
pub const CLEAR_AFTER_SECONDS: u64 = 45;

/// The tools that own the clipboard on a Linux desktop, in the order worth trying.
///
/// Wayland first because a session that has both is a Wayland session running an X11 bridge, and
/// writing through the bridge lands in the wrong place often enough to be worth avoiding.
fn writer() -> Option<(&'static str, Vec<&'static str>)> {
    // macOS has one clipboard and one tool for it, always installed.
    if cfg!(target_os = "macos") {
        return Some(("pbcopy", vec![]));
    }

    // Windows: PowerShell, reading the value from stdin as UTF-8. `clip.exe` would read it in the
    // console's code page and mangle anything outside ASCII.
    if cfg!(windows) {
        return Some((
            "powershell",
            vec![
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "[Console]::InputEncoding = [Text.Encoding]::UTF8; Set-Clipboard -Value ([Console]::In.ReadToEnd())",
            ],
        ));
    }

    let has = |program: &str| {
        Command::new("sh")
            .arg("-c")
            .arg(format!("command -v {program}"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    };

    if std::env::var_os("WAYLAND_DISPLAY").is_some() && has("wl-copy") {
        return Some(("wl-copy", vec![]));
    }

    if has("xclip") {
        return Some(("xclip", vec!["-selection", "clipboard"]));
    }

    if has("xsel") {
        return Some(("xsel", vec!["--clipboard", "--input"]));
    }

    if has("wl-copy") {
        return Some(("wl-copy", vec![]));
    }

    None
}

/// The tool that reads the clipboard back, matching the one [`writer`] picks.
fn reader() -> Option<(&'static str, Vec<&'static str>)> {
    if cfg!(target_os = "macos") {
        return Some(("pbpaste", vec![]));
    }

    if cfg!(windows) {
        return Some((
            "powershell",
            vec![
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "[Console]::OutputEncoding = [Text.Encoding]::UTF8; $v = Get-Clipboard -Raw; if ($v) { [Console]::Out.Write($v) }",
            ],
        ));
    }

    match writer()?.0 {
        // `-t text` asks for text whatever else is on offer; an image on the clipboard then fails to
        // read, which is the right answer: it is not ours.
        "wl-copy" => Some(("wl-paste", vec!["--no-newline", "-t", "text"])),
        "xclip" => Some(("xclip", vec!["-selection", "clipboard", "-o"])),
        "xsel" => Some(("xsel", vec!["--clipboard", "--output"])),
        _ => None,
    }
}

/// How long reading the clipboard back may take before it counts as unreadable.
const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

/// The clipboard's text right now, or `None` when it is empty, not text, or cannot be read.
async fn read() -> Option<String> {
    let (program, args) = reader()?;

    let child = tokio::process::Command::new(program)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .ok()?;

    let output = tokio::time::timeout(READ_TIMEOUT, child.wait_with_output())
        .await
        .ok()?
        .ok()?;

    if !output.status.success() {
        return None;
    }

    String::from_utf8(output.stdout).ok()
}

/// What identifies a copied value without keeping it: a SHA-256 of the text, with line endings
/// and a trailing newline evened out, because some clipboard tools add or convert them.
pub fn fingerprint(text: &str) -> [u8; 32] {
    let even = text.replace("\r\n", "\n");

    Sha256::digest(even.trim_end_matches('\n').as_bytes()).into()
}

/// What happened when an expired copy came to be cleared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cleared {
    /// The value was still there and has been overwritten.
    Cleared,
    /// Something else is on the clipboard now; it was left alone.
    Changed,
    /// The clipboard could not be read, so it was left alone.
    Unknown,
}

impl Cleared {
    pub fn as_str(self) -> &'static str {
        match self {
            Cleared::Cleared => "cleared",
            Cleared::Changed => "changed",
            Cleared::Unknown => "unknown",
        }
    }
}

/// Overwrite the clipboard only if it still holds the value `copied` identifies.
pub async fn clear_if_still(copied: [u8; 32]) -> Cleared {
    let Some(now) = read().await else {
        return Cleared::Unknown;
    };

    if !bool::from(fingerprint(&now).ct_eq(&copied)) {
        return Cleared::Changed;
    }

    // A single space rather than an empty string: some clipboard tools treat empty as "leave it
    // alone", and a space is not the secret, which is the whole requirement.
    match write(" ") {
        Ok(()) => Cleared::Cleared,
        Err(_) => Cleared::Unknown,
    }
}

fn write(value: &str) -> Result<()> {
    let Some((program, args)) = writer() else {
        bail!(tr!("nenhuma ferramenta de área de transferência encontrada (instale wl-clipboard ou xclip)"));
    };

    let mut child = Command::new(program)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    // Through stdin, never as an argument: `/proc/*/cmdline` is readable by every process of this
    // user, and a password on a command line is a password anybody can watch go by.
    child
        .stdin
        .as_mut()
        .ok_or_else(|| anyhow::anyhow!(tr!("não foi possível escrever na área de transferência")))?
        .write_all(value.as_bytes())?;

    // xclip holds the selection by staying alive; waiting for it would block until the clipboard is
    // replaced. Waiting on the others is equally unnecessary — the write already happened.
    drop(child.stdin.take());

    Ok(())
}

/// Copy `value`, and clear it after [`CLEAR_AFTER_SECONDS`] if it is still there.
///
/// Only a fingerprint is kept until then, never the value: the clear compares what is on the
/// clipboard against it and leaves anything else alone (see the module notes).
pub fn copy_for_a_while(value: &str) -> Result<u64> {
    write(value)?;

    let copied = fingerprint(value);

    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(CLEAR_AFTER_SECONDS)).await;

        let _ = clear_if_still(copied).await;
    });

    Ok(CLEAR_AFTER_SECONDS)
}

/// Whether copying is possible at all here.
pub fn available() -> bool {
    writer().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_knows_whether_it_can_copy() {
        // Not an assertion about this machine — just that asking never panics and never blocks.
        let _ = available();
    }

    #[test]
    fn a_fingerprint_ignores_what_clipboard_tools_add() {
        assert_eq!(fingerprint("s3cret"), fingerprint("s3cret\n"));
        assert_eq!(fingerprint("a\nb"), fingerprint("a\r\nb\r\n"));
        assert_ne!(fingerprint("s3cret"), fingerprint("s3cret "));
        assert_ne!(fingerprint("s3cret"), fingerprint("other"));
    }

    #[test]
    fn the_window_is_short_enough_to_matter() {
        assert!(CLEAR_AFTER_SECONDS <= 60);
    }
}
