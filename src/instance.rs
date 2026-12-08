//! One vault, one process.
//!
//! Two keyholds over one file is not a cosmetic problem. They both open the same SQLite database,
//! both hold their own copy of the schema's assumptions, and both race for the agent socket — whose
//! path is fixed, so the last one to bind wins and every earlier one becomes a process an assistant
//! can no longer reach but that is still holding an unlocked key in memory. The failure is quiet,
//! which is the worst kind.
//!
//! So a run claims the machine before it opens anything, by creating a marker file no other process
//! can create at the same time. What the second run does about it is a question for the person:
//! taking over means the vault that is currently open locks and forgets its key, and nothing should
//! do that to somebody's session because they double-clicked an icon.
//!
//! The marker is not a lock in the kernel's sense — it is a note with a PID in it, and a note can
//! outlive its writer. Every read checks that the process named is alive *and* is a keyhold, so a
//! crash leaves at worst a file that the next run deletes.

use std::fs;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::{paths, procinfo, tr};

/// How long a replaced instance gets to close the vault properly before it is taken down.
const GRACE: Duration = Duration::from_secs(5);

/// What one running keyhold leaves behind so the next one can find it.
///
/// Nothing here is secret, and nothing here may become secret: the file is a note about a process,
/// not about a vault. The session token in particular stays in memory where it belongs — writing it
/// here would trade the whole "the token never touches the disk" property for the convenience of
/// reopening a tab.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Marker {
    pub pid: i32,
    /// The loopback port being served. Zero between claiming the machine and binding one.
    #[serde(default)]
    pub port: u16,
}

pub fn marker_path() -> PathBuf {
    paths::state_dir().join("instance.json")
}

/// The outcome of asking for the machine.
pub enum Claim {
    /// Nobody else was here. Hold on to this for as long as the process serves.
    Held(Held),
    /// Somebody else is, and this is who.
    Busy(Marker),
}

/// The claim itself. Dropping it releases the machine.
pub struct Held {
    pid: i32,
}

impl Held {
    /// Record the port, once the operating system has handed one over.
    pub fn note_port(&self, port: u16) {
        let _ = write_marker(&Marker { pid: self.pid, port });
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // Only ever remove a marker that is still ours. Between this process being replaced and
        // this line running, the file on disk may already belong to whoever replaced it — and
        // deleting *that* would hand the machine to a third instance.
        if matches!(read_marker(), Some(marker) if marker.pid == self.pid) {
            let _ = fs::remove_file(marker_path());
        }
    }
}

/// Ask for the machine.
pub fn claim() -> Result<Claim> {
    paths::ensure_private_dir(&paths::state_dir())?;

    let pid = std::process::id() as i32;
    let marker = Marker { pid, port: 0 };

    // Two attempts, and no more: the first may lose to a marker left by a process that is already
    // gone, and clearing that is the only reason to go round again. A loop here would spin against
    // an instance starting at the same moment instead of saying so.
    for attempt in 0..2 {
        match create_marker(&marker) {
            Ok(()) => return Ok(Claim::Held(Held { pid })),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                match read_marker() {
                    Some(other) if alive(&other) => return Ok(Claim::Busy(other)),
                    // Either nobody is behind it or the file is unreadable. Both are rubbish left
                    // by a run that did not get to clean up.
                    _ if attempt == 0 => {
                        let _ = fs::remove_file(marker_path());
                    }
                    _ => bail!("could not claim {}", marker_path().display()),
                }
            }
            Err(error) => {
                return Err(error).with_context(|| format!("could not write {}", marker_path().display()))
            }
        }
    }

    bail!("could not claim {}", marker_path().display())
}

/// Whether the process a marker names is really there, and really a keyhold.
///
/// PIDs are reused. Signalling one that a stale marker happens to name would take down whatever
/// unrelated program inherited the number, so liveness alone is not enough — on Linux the name is
/// checked too. Where the kernel says nothing, the signal test stands on its own; the marker is in a
/// directory only this user can write, which is the reason that is tolerable.
pub fn alive(marker: &Marker) -> bool {
    if marker.pid <= 1 || marker.pid == std::process::id() as i32 {
        return false;
    }

    if let Some(name) = procinfo::name(marker.pid) {
        return name == env!("CARGO_PKG_NAME");
    }

    exists(marker.pid)
}

/// What to do about a Keyhold that is already open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Leave it running and bring its window to the front. The safe answer, and the default.
    Present,
    /// Close it and start over. The vault it holds open locks and its key is forgotten.
    Replace,
    /// Neither. This run ends here.
    Nothing,
}

/// Put the question to whoever is at the keyboard.
///
/// Continuing is offered first and is what a bare Enter picks, because it is the answer that loses
/// nothing: double-clicking an icon is not a decision to close an open vault, and until this
/// existed that was the only thing the dialog could offer.
///
/// Two surfaces, each in its own language, because they are read by different people in different
/// places: the terminal answers to the same audience as `--help` and the startup banner, and the
/// desktop dialog belongs to the same app as the window it is about.
pub fn ask(other: &Marker) -> Choice {
    // An older build cannot be brought forward — see `present`. Offering it and then refusing is a
    // dead end, so the question is asked without it.
    let can_present = same_build(other.pid);

    if std::io::stdin().is_terminal() {
        return ask_in_terminal(other, can_present);
    }

    ask_on_desktop(other, can_present)
}

fn ask_in_terminal(other: &Marker, can_present: bool) -> Choice {
    println!();
    println!("  Keyhold is already running (pid {}).", other.pid);
    println!();

    if can_present {
        println!("    c  continue in it — opens the vault that is already unlocked");
    } else {
        println!("  It is running a different build of this program, which cannot be brought");
        println!("  forward. Starting over is the only way in.");
        println!();
    }

    println!("    r  replace it — that vault locks and the key it holds is forgotten");
    println!("    n  do nothing");
    println!();
    print!("  Which? [{}] ", if can_present { "C/r/n" } else { "r/N" });
    let _ = std::io::stdout().flush();

    let mut answer = String::new();

    if std::io::stdin().read_line(&mut answer).is_err() {
        return Choice::Nothing;
    }

    match answer.trim().to_lowercase().as_str() {
        "" if can_present => Choice::Present,
        "c" | "continue" if can_present => Choice::Present,
        "r" | "replace" => Choice::Replace,
        _ => Choice::Nothing,
    }
}

fn ask_on_desktop(other: &Marker, can_present: bool) -> Choice {
    let start_over = tr!("Encerrar e começar de novo");
    let open = tr!("Abrir e continuar");
    let cancel = tr!("Cancelar");

    let text = if can_present {
        tr!(
            "O Keyhold já está aberto (PID {pid}).\n\nAbrir e continuar traz para a frente o cofre \
             que já está destrancado, sem perder nada.\n\nComeçar de novo encerra a instância \
             atual: o cofre é trancado e a chave mantida por ela é descartada.",
            pid = other.pid
        )
    } else {
        tr!(
            "O Keyhold já está aberto (PID {pid}), em uma versão diferente do programa, que não pode \
             ser trazida para a frente.\n\nComeçar de novo encerra a instância atual: o cofre é \
             trancado e a chave mantida por ela é descartada.",
            pid = other.pid
        )
    };

    if cfg!(windows) {
        let question = if can_present {
            tr!("{text}\n\nSim: abrir e continuar.\nNão: encerrar e começar de novo.\nCancelar: não fazer nada.", text = text)
        } else {
            tr!("{text}\n\nOK: encerrar e começar de novo.\nCancelar: não fazer nada.", text = text)
        };

        return match (windows_dialog(&question, if can_present { "YesNoCancel" } else { "OKCancel" }).as_deref(), can_present) {
            (Some("Yes"), true) => Choice::Present,
            (Some("No"), true) | (Some("OK"), false) => Choice::Replace,
            _ => Choice::Nothing,
        };
    }

    if cfg!(target_os = "macos") {
        let buttons: &[&str] =
            if can_present { &[cancel.as_str(), start_over.as_str(), open.as_str()] } else { &[cancel.as_str(), start_over.as_str()] };
        let default = if can_present { open.as_str() } else { cancel.as_str() };

        return match mac_dialog(&text, buttons, default) {
            Some(answer) if answer == open => Choice::Present,
            Some(answer) if answer == start_over => Choice::Replace,
            _ => Choice::Nothing,
        };
    }

    // zenity has two buttons plus extras. An extra button exits non-zero and prints its own label,
    // which is how a three-way question fits into a yes/no dialog.
    let mut zenity = Command::new("zenity");
    zenity
        .args(["--question", "--title", "Keyhold", "--no-markup"])
        .arg("--text")
        .arg(&text);

    if can_present {
        zenity
            .args(["--ok-label", open.as_str(), "--cancel-label", cancel.as_str()])
            .arg("--extra-button")
            .arg(&start_over);
    } else {
        zenity.args(["--ok-label", start_over.as_str(), "--cancel-label", cancel.as_str()]);
    }

    if let Ok(output) = zenity.output() {
        if output.status.success() {
            return if can_present { Choice::Present } else { Choice::Replace };
        }

        return if String::from_utf8_lossy(&output.stdout).trim() == start_over {
            Choice::Replace
        } else {
            Choice::Nothing
        };
    }

    // kdialog counts its buttons for us: yes, no, cancel.
    let kdialog = if can_present {
        Command::new("kdialog")
            .args(["--title", "Keyhold", "--yesnocancel"])
            .arg(&text)
            .args(["--yes-label", open.as_str(), "--no-label", start_over.as_str()])
            .status()
    } else {
        Command::new("kdialog")
            .args(["--title", "Keyhold", "--yesno"])
            .arg(&text)
            .args(["--yes-label", start_over.as_str(), "--no-label", cancel.as_str()])
            .status()
    };

    if let Ok(status) = kdialog {
        return match (status.code(), can_present) {
            (Some(0), true) => Choice::Present,
            (Some(0), false) => Choice::Replace,
            (Some(1), true) => Choice::Replace,
            _ => Choice::Nothing,
        };
    }

    // No way to ask means no way to consent to the destructive half. Bringing the open vault
    // forward is not destructive, so that is what happens — and it is said out loud.
    if can_present {
        announce(&tr!(
            "O Keyhold já estava aberto (PID {pid}). A janela foi trazida para o seu navegador.",
            pid = other.pid
        ));

        return Choice::Present;
    }

    announce(&tr!(
        "O Keyhold já está aberto (PID {pid}), numa versão diferente, e não há como perguntar o que \
         fazer. Nada foi alterado.",
        pid = other.pid
    ));

    Choice::Nothing
}

/// Ask the running instance to show itself: it opens its own URL in the browser.
///
/// `USR1` rather than a second socket. The signal carries nothing, the kernel already restricts it
/// to this user, and the answer — a session token in a URL — is put where it always goes, into the
/// browser by the process that owns it. Nothing about the running vault comes back here.
///
/// The version check is not caution for its own sake. `USR1` **kills** a process that has not
/// installed a handler for it, so sending one to a build that predates this feature would close the
/// vault somebody just asked to keep open — the exact opposite of what they answered. A build that
/// cannot be asked is one to say so about.
pub fn present(other: &Marker) -> Result<()> {
    if !same_build(other.pid) {
        bail!(tr!(
            "o Keyhold aberto no PID {pid} é de outra versão do programa e não pode ser trazido para \
             a frente. Encerre e comece de novo.",
            pid = other.pid
        ));
    }

    if !ask_to_show(other) {
        bail!(tr!("não foi possível falar com o Keyhold no PID {pid}", pid = other.pid));
    }

    Ok(())
}

/// `USR1` on Unix. Windows has no such signal, so there the running Keyhold is asked over its own
/// port, at the same `/open-window` its page uses; it opens its own address, token and all, and
/// nothing comes back here.
#[cfg(unix)]
fn ask_to_show(other: &Marker) -> bool {
    signal(other.pid, libc::SIGUSR1)
}

#[cfg(windows)]
fn ask_to_show(other: &Marker) -> bool {
    use std::io::{Read, Write as _};

    let Ok(mut stream) = std::net::TcpStream::connect(("127.0.0.1", other.port)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let host = format!("127.0.0.1:{}", other.port);
    let request = format!(
        "POST /open-window HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );

    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }

    let mut answer = String::new();
    let _ = stream.read_to_string(&mut answer);

    answer.starts_with("HTTP/1.1 200")
}

/// Whether another process is running the very same file this one is.
///
/// By device and inode rather than by path: reinstalling writes a new file at the same name, and
/// the process that was already running keeps the old one open. Two different builds, one path.
#[cfg(windows)]
fn same_build(pid: i32) -> bool {
    // A running program file cannot be replaced on Windows, so the same path is the same build.
    match (procinfo::exe(std::process::id() as i32), procinfo::exe(pid)) {
        (Some(ours), Some(theirs)) => ours.to_string_lossy().eq_ignore_ascii_case(&theirs.to_string_lossy()),
        _ => false,
    }
}

#[cfg(unix)]
fn same_build(pid: i32) -> bool {
    use std::os::unix::fs::MetadataExt;

    // On Linux the kernel's link opens the very file a process runs. macOS gives a path only, so a
    // reinstall over the same path reads as the same build there: `USR1` then reaches a build that
    // may predate its handler, which is the risk the Linux check avoids.
    let Some(ours) = procinfo::exe(std::process::id() as i32).and_then(|p| fs::metadata(p).ok()) else {
        return false;
    };

    match procinfo::exe(pid).and_then(|p| fs::metadata(p).ok()) {
        Some(theirs) => theirs.dev() == ours.dev() && theirs.ino() == ours.ino(),
        None => false,
    }
}

/// Ask, on the desktop, whether to bring the interface forward. `true` means "open it".
///
/// The same dialog a second start puts up, for the same reason: it lands on top of whatever has
/// focus, which a browser tab never does. The child is killed when this future is dropped, so the
/// caller takes the question back by dropping it.
///
/// Without zenity or kdialog it falls back to a notification, which cannot answer — and so the
/// answer is no, and the interface stays where it is.
pub async fn ask_to_open(text: &str) -> bool {
    let open = tr!("Abrir o Keyhold");
    let not_now = tr!("Agora não");

    if cfg!(windows) {
        let question = tr!("{text}\n\nSim: abrir o Keyhold.", text = text);
        let answer = tokio::task::spawn_blocking(move || windows_dialog(&question, "YesNo"))
            .await
            .ok()
            .flatten();

        return answer.as_deref() == Some("Yes");
    }

    if cfg!(target_os = "macos") {
        let output = tokio::process::Command::new("osascript")
            .args(mac_dialog_args(text, &[not_now.as_str(), open.as_str()], &open))
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .output()
            .await;

        return output.is_ok_and(|o| answered(&o.stdout).as_deref() == Some(open.as_str()));
    }

    let zenity = tokio::process::Command::new("zenity")
        .args(["--question", "--title", "Keyhold", "--no-markup"])
        .arg("--text")
        .arg(text)
        .args(["--ok-label", open.as_str(), "--cancel-label", not_now.as_str()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .status()
        .await;

    if let Ok(status) = zenity {
        return status.success();
    }

    let kdialog = tokio::process::Command::new("kdialog")
        .args(["--title", "Keyhold", "--yesno"])
        .arg(text)
        .args(["--yes-label", open.as_str(), "--no-label", not_now.as_str()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .status()
        .await;

    if let Ok(status) = kdialog {
        return status.success();
    }

    announce(text);

    false
}

/// The arguments for an AppleScript dialog. The text and the buttons arrive as `argv`, never
/// spliced into the script, so nothing in them can be read as AppleScript.
fn mac_dialog_args(text: &str, buttons: &[&str], default: &str) -> Vec<String> {
    let count = buttons.len();
    let list = (0..count).map(|i| format!("item {} of argv", i + 3)).collect::<Vec<_>>().join(", ");
    let script = format!(
        "on run argv\n  display dialog (item 1 of argv) with title \"Keyhold\" buttons {{{list}}} default button (item 2 of argv)\nend run"
    );

    let mut args = vec!["-e".to_string(), script, "--".to_string(), text.to_string(), default.to_string()];
    args.extend(buttons.iter().map(|b| b.to_string()));
    args
}

/// The button an AppleScript dialog answered with, from its "button returned:…" line.
fn answered(stdout: &[u8]) -> Option<String> {
    let out = String::from_utf8_lossy(stdout);

    out.trim().strip_prefix("button returned:").map(|b| b.split(',').next().unwrap_or(b).trim().to_string())
}

/// A Windows message box through PowerShell, answering "Yes", "No", "OK" or "Cancel". The text
/// travels in an environment variable, never inside the command, so nothing in it runs.
fn windows_dialog(text: &str, buttons: &str) -> Option<String> {
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         [System.Windows.Forms.MessageBox]::Show($env:KEYHOLD_DIALOG, 'Keyhold', '{buttons}', 'Question').ToString()"
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .env("KEYHOLD_DIALOG", text)
        .stderr(Stdio::null())
        .output()
        .ok()?;

    let answer = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!answer.is_empty()).then_some(answer)
}

/// Ask on the macOS desktop, and say which button was pressed (`None`: no answer).
fn mac_dialog(text: &str, buttons: &[&str], default: &str) -> Option<String> {
    let output = Command::new("osascript").args(mac_dialog_args(text, buttons, default)).stderr(Stdio::null()).output().ok()?;

    answered(&output.stdout)
}

/// Write the page that forwards a browser to `address`, and say where it is.
///
/// `address` carries a one-time code, and an address on a command line is readable by every user
/// of the machine (`/proc/<pid>/cmdline`, `ps`). A file in the state directory, `0600` inside
/// `0700`, is readable by this user alone, so the opener is handed this page's path instead. The
/// page has no script: a refresh to the address, and a link for a browser that ignores the refresh.
pub fn write_opener(address: &str) -> std::io::Result<std::path::PathBuf> {
    let dir = crate::paths::state_dir();

    // Pages left by an earlier one: only the newest code is ever outstanding, and a process that
    // stopped before removing its page left a code that was already dead.
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();

            if name.starts_with("open-") && name.ends_with(".html") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    let name = format!("open-{}.html", crate::session::SessionToken::generate().expose());
    let page = dir.join(name);

    // The address is built from our own scheme, name, port and a base64url code; escaping is a
    // belt for a name somebody gave `set-host`.
    let escaped = address.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;");
    let html = format!(
        "<!doctype html><meta charset=\"utf-8\"><meta name=\"referrer\" content=\"no-referrer\">\
         <meta http-equiv=\"refresh\" content=\"0;url={escaped}\"><title>Keyhold</title>\
         <a href=\"{escaped}\">{label}</a>\n",
        label = tr!("Abrir o Keyhold")
    );

    crate::paths::write_private_file(&page, html.as_bytes())?;

    Ok(page)
}

/// Hand an address or a file to the desktop's opener.
///
/// Never an address with a code in it: see `write_opener`, whose page is what goes through here.
pub fn open_browser(url: &str) {
    // On Windows, `start` would read the `&` in a URL as a second command; the URL protocol
    // handler takes the address as one argument.
    let (opener, first): (&str, &[&str]) = if cfg!(windows) {
        ("rundll32", &["url.dll,FileProtocolHandler"])
    } else if cfg!(target_os = "macos") {
        ("open", &[])
    } else {
        ("xdg-open", &[])
    };

    let _ = Command::new(opener)
        .args(first)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Something that stops Keyhold from opening, where it cannot be missed: on Windows the launcher
/// has no console, so a dialog; elsewhere the notification [`announce`] sends.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn alert(text: &str) {
    #[cfg(windows)]
    let _ = windows_dialog(text, "OK");
    #[cfg(not(windows))]
    announce(text);
}

/// Say something where the desktop can show it.
///
/// The browser tab is the thing people miss: a window that opens behind the one they are looking at
/// is a window that did not open, as far as they can tell. A notification lands on top of whatever
/// has focus, which is the one place this can be sure of.
pub fn announce(text: &str) {
    // Windows: no notification without an app identity to send it from. The log keeps it.
    if cfg!(windows) {
        eprintln!("{text}");
        return;
    }

    if cfg!(target_os = "macos") {
        let _ = Command::new("osascript")
            .args(["-e", "on run argv", "-e", "display notification (item 1 of argv) with title \"Keyhold\"", "-e", "end run", "--"])
            .arg(text)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        return;
    }

    let _ = Command::new("notify-send")
        .args(["--app-name", "Keyhold", "--icon", "keyhold", "Keyhold"])
        .arg(text)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Close the other instance and wait for it to actually be gone.
///
/// `TERM` first, because the running keyhold handles it: it stops serving, wipes the key on its way
/// out and removes its own marker. `KILL` only after the grace period, for a process too wedged to
/// do any of that — and then the marker is cleared here, since nothing ran to clear it.
pub fn replace(other: &Marker) -> Result<()> {
    if !terminate(other.pid) && alive(other) {
        bail!("could not signal the keyhold at pid {}", other.pid);
    }

    let deadline = Instant::now() + GRACE;

    while Instant::now() < deadline {
        if !alive(other) {
            break;
        }

        std::thread::sleep(Duration::from_millis(100));
    }

    if alive(other) {
        kill_hard(other.pid);
        std::thread::sleep(Duration::from_millis(300));
    }

    if alive(other) {
        bail!("the keyhold at pid {} would not close", other.pid);
    }

    // It may have exited before it could tidy up, and the marker it left would otherwise look like
    // a live instance to the claim that comes next.
    if matches!(read_marker(), Some(stale) if stale.pid == other.pid) {
        let _ = fs::remove_file(marker_path());
    }

    Ok(())
}

#[cfg(unix)]
fn signal(pid: i32, number: i32) -> bool {
    // SAFETY: `kill` takes two integers and touches nothing this process owns. A pid that no longer
    // exists is an error return, not undefined behaviour.
    unsafe { libc::kill(pid, number) == 0 }
}

/// Whether a pid is a running process.
fn exists(pid: i32) -> bool {
    #[cfg(unix)]
    return signal(pid, 0);

    #[cfg(windows)]
    return procinfo::start_mark(pid).is_some();
}

/// Ask a Keyhold to close. On Unix it is `TERM`, which it handles: it wipes the key and releases
/// its claim. Windows has nothing a console-less process can catch, so there it ends at once; the
/// key goes with the process's memory, and the claim is cleared by whoever asked.
fn terminate(pid: i32) -> bool {
    #[cfg(unix)]
    return signal(pid, libc::SIGTERM);

    #[cfg(windows)]
    return kill_hard(pid);
}

fn kill_hard(pid: i32) -> bool {
    #[cfg(unix)]
    return signal(pid, libc::SIGKILL);

    #[cfg(windows)]
    // SAFETY: the handle is opened for termination only and closed right after.
    unsafe {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid as u32);
        if handle.is_null() {
            return false;
        }
        let done = TerminateProcess(handle, 1) != 0;
        CloseHandle(handle);
        done
    }
}

fn create_marker(marker: &Marker) -> std::io::Result<()> {
    let body = serde_json::to_vec(marker).expect("a marker is two numbers");

    paths::write_private_file(&marker_path(), &body)
}

fn write_marker(marker: &Marker) -> std::io::Result<()> {
    let _ = fs::remove_file(marker_path());

    create_marker(marker)
}

pub fn read_marker() -> Option<Marker> {
    let body = fs::read(marker_path()).ok()?;

    serde_json::from_slice(&body).ok()
}

/// Who is running right now, if anybody. `None` covers "nobody" and "a marker nobody is behind".
pub fn running() -> Option<Marker> {
    read_marker().filter(alive)
}

/// Every keyhold process on this machine that belongs to this person, and what each is doing.
///
/// The interface shows this so that "why is my assistant talking to a vault I closed?" has an answer
/// on screen rather than in `ps`. It is also the place a leftover from an older build — one that
/// started before any of this existed and so claimed nothing — becomes visible.
///
/// Read from the kernel (`procinfo`) and filtered by owner: another user's processes are none of this window's
/// business, and would not be signallable anyway.
pub fn processes() -> Vec<Process> {
    let me = std::process::id() as i32;
    let marker = read_marker();

    let mut found: Vec<Process> = procinfo::all_pids()
        .into_iter()
        .filter(|pid| procinfo::is_mine(*pid))
        .filter(|pid| is_keyhold(*pid))
        .map(|pid| Process {
            pid,
            role: role_of(pid),
            running_for: procinfo::age_seconds(pid).unwrap_or(0),
            is_this_one: pid == me,
            holds_the_vault: matches!(&marker, Some(one) if one.pid == pid),
        })
        .collect();

    // This one first, then by age: the oldest leftover is the one worth looking at.
    found.sort_by_key(|one| (!one.is_this_one, std::cmp::Reverse(one.running_for)));
    found
}

/// What a keyhold process is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    /// Serving the vault and this window.
    Interface,
    /// `keyhold mcp` — the translator an assistant talks through. Holds no key.
    Agent,
    /// `keyhold run` — a command borrowing one secret for its own lifetime.
    Command,
    /// Something this build does not recognise, most likely from an older one.
    Other,
}

#[derive(Clone, Debug, Serialize)]
pub struct Process {
    pub pid: i32,
    pub role: Role,
    /// Seconds since it started.
    pub running_for: u64,
    /// The process answering this very request.
    pub is_this_one: bool,
    /// The one the marker names — the process that claimed the vault file.
    pub holds_the_vault: bool,
}

/// Close one of the others.
///
/// The pid arrives from a client, so it is never signalled on the client's word: a fresh scan has to
/// agree that it is a keyhold owned by this person, and that it is not this process. Between that
/// scan and the signal a pid could in principle be recycled — the window is microseconds wide and
/// the alternative is not signalling anything at all.
///
/// `TERM` only. A keyhold handles it: it stops serving, wipes the key and releases its claim. If it
/// will not go, that is worth saying rather than escalating behind somebody's back.
pub fn close(pid: i32) -> Result<()> {
    let target = processes()
        .into_iter()
        .find(|one| one.pid == pid)
        .ok_or_else(|| anyhow::anyhow!(tr!("nenhum Keyhold com o PID {pid} nesta máquina", pid = pid)))?;

    if target.is_this_one {
        bail!(tr!("esta é a instância desta janela. Use Trancar agora ou feche a janela"));
    }

    if !terminate(pid) {
        bail!(tr!("não foi possível pedir o encerramento do PID {pid}", pid = pid));
    }

    let deadline = Instant::now() + Duration::from_secs(3);

    while Instant::now() < deadline {
        if !exists(pid) {
            return Ok(());
        }

        std::thread::sleep(Duration::from_millis(100));
    }

    bail!(tr!("o PID {pid} não respondeu ao pedido de encerramento", pid = pid))
}

fn is_keyhold(pid: i32) -> bool {
    procinfo::name(pid).is_some_and(|name| name == env!("CARGO_PKG_NAME"))
}

fn role_of(pid: i32) -> Role {
    let Some(args) = procinfo::args(pid) else {
        return Role::Other;
    };

    let subcommand = args.into_iter().skip(1).find(|part| !part.starts_with('-'));

    match subcommand.as_deref() {
        None => Role::Interface,
        Some("mcp") => Role::Agent,
        Some("run") => Role::Command,
        Some(_) => Role::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// These tests point `XDG_STATE_HOME` at a temporary directory, which is process-wide. Holding
    /// this while one runs keeps two of them from claiming each other's marker.
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// A pid that certainly belongs to nobody: a process that has already been reaped.
    fn dead_pid() -> i32 {
        let mut child = if cfg!(windows) {
            Command::new("cmd").args(["/C", "exit 0"]).spawn().expect("spawn cmd")
        } else {
            Command::new("true").spawn().expect("spawn /bin/true")
        };
        let pid = child.id() as i32;

        child.wait().expect("reap");

        pid
    }

    fn in_a_temp_state_dir() -> (std::sync::MutexGuard<'static, ()>, tempfile::TempDir) {
        let guard = SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let dir = tempfile::tempdir().unwrap();

        std::env::set_var("XDG_STATE_HOME", dir.path());

        (guard, dir)
    }

    #[test]
    fn a_reaped_process_is_not_a_running_instance() {
        assert!(!alive(&Marker { pid: dead_pid(), port: 0 }));
    }

    #[test]
    fn this_process_never_counts_as_the_other_instance() {
        // Without this, a marker whose pid happens to match ours — a recycled number, a file copied
        // between machines — would make keyhold refuse to start and offer to kill itself.
        let mine = std::process::id() as i32;

        assert!(!alive(&Marker { pid: mine, port: 0 }));
        assert!(!alive(&Marker { pid: 1, port: 0 }));
    }

    #[test]
    fn a_claim_writes_a_marker_and_releases_it_when_dropped() {
        let (_serial, _dir) = in_a_temp_state_dir();

        let held = match claim().unwrap() {
            Claim::Held(held) => held,
            Claim::Busy(other) => panic!("nothing should hold an empty state dir, found {other:?}"),
        };

        let marker = read_marker().expect("a marker on disk");
        assert_eq!(marker.pid, std::process::id() as i32);
        assert_eq!(marker.port, 0);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            let mode = fs::metadata(marker_path()).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "the marker is nobody else's business");
        }

        held.note_port(7717);
        assert_eq!(read_marker().unwrap().port, 7717);

        drop(held);
        assert!(!marker_path().exists(), "releasing the claim removes the marker");
    }

    #[test]
    fn a_marker_left_by_a_crash_does_not_hold_the_machine() {
        let (_serial, _dir) = in_a_temp_state_dir();

        paths::ensure_private_dir(&paths::state_dir()).unwrap();
        create_marker(&Marker { pid: dead_pid(), port: 5274 }).unwrap();

        assert!(running().is_none(), "nobody is behind that marker");

        match claim().unwrap() {
            Claim::Held(_) => {
                assert_eq!(read_marker().unwrap().pid, std::process::id() as i32);
            }
            Claim::Busy(other) => panic!("a dead pid should not hold the machine, found {other:?}"),
        }
    }

    #[test]
    fn only_this_very_binary_can_be_asked_to_show_itself() {
        // `USR1` kills a process that installed no handler for it, so "same program" is not a
        // nicety here: a build that predates the handler must never be signalled.
        assert!(same_build(std::process::id() as i32), "this process is certainly the same build");
        assert!(!same_build(1), "init is not a Keyhold");
        assert!(!same_build(dead_pid()), "a reaped process has no /proc/<pid>/exe");
    }

    #[test]
    fn a_claim_does_not_delete_a_marker_that_is_no_longer_ours() {
        let (_serial, _dir) = in_a_temp_state_dir();

        let held = match claim().unwrap() {
            Claim::Held(held) => held,
            Claim::Busy(other) => panic!("unexpected {other:?}"),
        };

        // What a takeover looks like from this side: somebody else's marker is now on disk. Dropping
        // ours must leave it alone, or the machine ends up unclaimed while an instance is serving.
        write_marker(&Marker { pid: dead_pid(), port: 1 }).unwrap();

        drop(held);

        assert!(marker_path().exists(), "somebody else's claim survives our drop");
    }

    #[test]
    fn an_applescript_dialog_takes_its_words_as_arguments_never_as_script() {
        let args = mac_dialog_args("Abrir \" & do shell script \"x\"", &["Não", "Sim"], "Sim");

        assert!(!args[1].contains("do shell script"), "the text is never part of the script");
        assert_eq!(&args[3..], ["Abrir \" & do shell script \"x\"", "Sim", "Não", "Sim"]);
        assert!(args[1].contains("buttons {item 3 of argv, item 4 of argv}"));
        assert_eq!(answered(b"button returned:Sim\n").as_deref(), Some("Sim"));
        assert_eq!(answered(b"").as_deref(), None);
    }
}
